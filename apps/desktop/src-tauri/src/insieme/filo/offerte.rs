//! I brani che chi ospita chiede a un membro (`Messaggio::RichiestaBrani`), dai
//! due capi.
//!
//! Chi ospita vuole far suonare, o mettere in coda, un brano che vede nella sua
//! libreria unica ma che sta solo sul dispositivo di un membro. Non lo apre da
//! sé — offrirebbe agli altri un file che raggiunge solo attraverso un terzo
//! dispositivo (§4.7) —: lo chiede al membro, che lo offre come se lo
//! aggiungesse lui. I byte li serve il membro, chi ospita li inoltra agli
//! altri, e il membro li suona dal suo disco.
//!
//! - **Chi ospita** manda la richiesta e tiene in sospeso chi la aspetta (un
//!   comando, in `insieme::offerte`), finché il membro risponde o finché passa
//!   [`ATTESA_OFFERTE_MS`]. Le voci offerte le accoglie come quelle di un
//!   `Aggiungi` del membro (`accogli_le_voci`), e consegna le loro maniglie.
//! - **Chi segue** legge i brani fuori dal filo — database e disco — e li offre
//!   col percorso delle aggiunte proprie, gettoni e descrittori compresi: la
//!   risposta parte al posto dell'`Aggiungi`. Risponde sempre, anche vuota.

use std::collections::{HashMap, HashSet, VecDeque};
use std::sync::mpsc::Sender;

use rymembra_domain::errors::{AppError, ErrorCode};
use rymembra_insieme::messaggi::{Dove, Messaggio, VoceSulFilo};
use rymembra_insieme::{ChiavePubblica, IdConnessione};

use super::membro::offerta_vuota;
use super::{ATTESA_IN_CODA_MS, ATTESA_OFFERTE_MS, Filo, Offerta, Posta, ora};
use crate::insieme::fasi::Fase;
use crate::nota;
use crate::riproduzione::insieme as ponte;

/// Chi segue: quante richieste aspettano, al più, che finisca di leggere
/// quella di prima. Chi ospita ne manda una per gesto; oltre, la risposta è
/// vuota.
const IN_FILA: usize = 4;

/// Una richiesta di chi ospita: numero, righe, se il gesto suona.
type Chiesta = (u64, Vec<i64>, bool);

/// Le richieste di brani, dai due capi.
#[derive(Default)]
pub(super) struct Offerte {
    // chi ospita
    /// Il numero dell'ultima richiesta.
    ultima: u64,
    /// Le richieste mandate e non ancora risposte, per numero.
    in_attesa: HashMap<u64, InAttesa>,
    /// Le voci accolte da un membro e non ancora viste in coda, con la loro
    /// scadenza: vedi `Filo::accogli_le_voci`.
    accolte: HashMap<u64, u64>,
    // chi segue
    /// Si stanno leggendo i brani di una richiesta, su un filo a parte: uno
    /// alla volta, perché un host che ne mandasse a raffica non deve poter
    /// aprire un filo per ognuna.
    in_corso: bool,
    /// Le richieste arrivate intanto, in ordine: partono quando finisce quella
    /// in corso. Senza, la seconda di due clic ravvicinati riceveva una
    /// risposta vuota, e chi ospita diceva «non è nella sessione».
    in_fila: VecDeque<Chiesta>,
}

/// Chi ospita: una richiesta mandata a un membro.
struct InAttesa {
    /// Il membro a cui è andata.
    membro: u32,
    /// La sua connessione: la risposta deve arrivare da lì.
    conn: IdConnessione,
    /// Quante righe si sono chieste: un posto oltre non vale.
    righe: usize,
    /// Chi aspetta.
    risposta: Sender<Offerta>,
    /// Quando smettere di aspettare.
    scade: u64,
}

impl Offerte {
    /// Le voci accolte adesso: il campanello le tiene finché non sono in coda,
    /// al più per [`ATTESA_IN_CODA_MS`].
    pub(super) fn accolte(&mut self, uids: &[u64], adesso: u64) {
        let scade = adesso.saturating_add(ATTESA_IN_CODA_MS);
        for uid in uids {
            self.accolte.insert(*uid, scade);
        }
    }

    /// Le voci accolte da tenere ancora, per il campanello. Quelle già in
    /// `coda` le tiene la coda, quelle scadute non arriveranno più: si
    /// dimenticano tutte e due.
    pub(super) fn da_tenere(&mut self, coda: &[u64], adesso: u64) -> Vec<u64> {
        if self.accolte.is_empty() {
            return Vec::new();
        }
        let in_coda: HashSet<u64> = coda.iter().copied().collect();
        self.accolte
            .retain(|uid, scade| *scade > adesso && !in_coda.contains(uid));
        self.accolte.keys().copied().collect()
    }

    /// Quando scade la prima richiesta in sospeso.
    pub(super) fn prossima_scadenza(&self) -> Option<u64> {
        self.in_attesa.values().map(|attesa| attesa.scade).min()
    }

    /// Le richieste che hanno aspettato abbastanza: chi le aspettava sente
    /// `insieme.braniSenzaRisposta`. Una risposta che arriva dopo non trova
    /// più la sua richiesta, e le sue voci non entrano.
    pub(super) fn scadute(&mut self, adesso: u64) {
        self.in_attesa.retain(|_, attesa| {
            if attesa.scade > adesso {
                return true;
            }
            let _ = attesa
                .risposta
                .send(Err(AppError::new(ErrorCode::InsiemeBraniSenzaRisposta)));
            false
        });
    }

    /// Il membro è uscito: chi aspettava i suoi brani sente che non li può più
    /// offrire.
    pub(super) fn membro_uscito(&mut self, membro: u32) {
        self.in_attesa.retain(|_, attesa| {
            if attesa.membro != membro {
                return true;
            }
            let _ = attesa
                .risposta
                .send(Err(AppError::new(ErrorCode::InsiemeBraniAltrui)));
            false
        });
    }

    /// La sessione finisce, o ne comincia una: niente resta in sospeso.
    pub(super) fn svuota(&mut self) {
        for (_, attesa) in self.in_attesa.drain() {
            let _ = attesa
                .risposta
                .send(Err(AppError::new(ErrorCode::InsiemeBraniAltrui)));
        }
        self.accolte.clear();
        self.in_corso = false;
        self.in_fila.clear();
    }

    /// Chi segue: una richiesta da leggere. `Some` se si può cominciare
    /// adesso; `None` se si aspetta in fila, o se la fila è piena — allora la
    /// si dice vuota, nel secondo elemento.
    fn prendi(&mut self, chiesta: Chiesta) -> (Option<Chiesta>, Option<u64>) {
        if !self.in_corso {
            self.in_corso = true;
            return (Some(chiesta), None);
        }
        if self.in_fila.len() < IN_FILA {
            self.in_fila.push_back(chiesta);
            return (None, None);
        }
        (None, Some(chiesta.0))
    }

    /// Chi segue: la lettura in corso è finita; la prossima della fila, se
    /// c'è, comincia.
    fn finita(&mut self) -> Option<Chiesta> {
        let prossima = self.in_fila.pop_front();
        self.in_corso = prossima.is_some();
        prossima
    }
}

/// Chi ospita: le voci di una risposta che valgono, coi loro posti: un posto
/// fra le `righe` chieste, e la prima voce per ciascuno. Le altre si scartano.
fn al_loro_posto(
    voci: Vec<VoceSulFilo>,
    posti: Vec<u32>,
    righe: usize,
) -> (Vec<u32>, Vec<VoceSulFilo>) {
    let mut visti = HashSet::new();
    posti
        .into_iter()
        .zip(voci)
        .filter(|(posto, _)| {
            usize::try_from(*posto).is_ok_and(|posto| posto < righe) && visti.insert(*posto)
        })
        .unzip()
}

impl Filo {
    // ── chi ospita ──────────────────────────────────────────────────────────

    /// Chiede al membro con la chiave di «Ascolta insieme» `chiave_insieme` di
    /// offrire le `righe` della sua libreria. Se non è nella sessione, risponde
    /// subito `insieme.braniAltrui`.
    pub(super) fn chiedi_brani(
        &mut self,
        chiave_insieme: &str,
        righe: Vec<i64>,
        suona: bool,
        risposta: Sender<Offerta>,
    ) {
        let Fase::Ospita(o) = &self.s.fase else {
            let _ = risposta.send(Err(AppError::new(ErrorCode::InsiemeBraniAltrui)));
            return;
        };
        let trovato = o.membri.iter().find_map(|m| {
            let (_, chiave) = self.capi.get(&m.conn)?;
            chiave
                .in_testo()
                .eq_ignore_ascii_case(chiave_insieme)
                .then_some((m.membro, m.conn))
        });
        let Some((membro, conn)) = trovato else {
            let _ = risposta.send(Err(AppError::new(ErrorCode::InsiemeBraniAltrui)));
            return;
        };
        self.offerte.ultima = self.offerte.ultima.wrapping_add(1);
        let richiesta = self.offerte.ultima;
        let quante = righe.len();
        self.manda(
            conn,
            &Messaggio::RichiestaBrani {
                richiesta,
                righe,
                suona,
            },
        );
        self.offerte.in_attesa.insert(
            richiesta,
            InAttesa {
                membro,
                conn,
                righe: quante,
                risposta,
                scade: ora().saturating_add(ATTESA_OFFERTE_MS),
            },
        );
        nota!("[insieme] chiesti {quante} brani al membro {membro}");
    }

    /// La risposta di un membro a una richiesta: le voci si accolgono come
    /// quelle di un suo `Aggiungi`, e chi aspettava riceve le loro maniglie.
    pub(super) fn brani_offerti(
        &mut self,
        da: IdConnessione,
        membro: u32,
        richiesta: u64,
        voci: Vec<VoceSulFilo>,
        posti: Vec<u32>,
    ) {
        let Some(attesa) = self.offerte.in_attesa.remove(&richiesta) else {
            nota!("[insieme] brani offerti dal membro {membro} fuori tempo: non entrano");
            return;
        };
        if attesa.conn != da || attesa.membro != membro {
            // Non è la sua: la richiesta resta, la risposta no.
            self.offerte.in_attesa.insert(richiesta, attesa);
            return;
        }
        let (posti, voci) = al_loro_posto(voci, posti, attesa.righe);
        if voci.is_empty() {
            nota!("[insieme] il membro {membro} non offre i brani chiesti");
            let _ = attesa.risposta.send(Ok(Vec::new()));
            return;
        }
        let accolte = self
            .chiave_del_membro(membro)
            .and_then(|chiave| self.accogli_le_voci(membro, chiave, voci));
        let Some(uids) = accolte else {
            let _ = attesa
                .risposta
                .send(Err(AppError::new(ErrorCode::InsiemeRifiutato)));
            return;
        };
        let maniglie: Vec<(u32, i64)> = posti
            .into_iter()
            .zip(&uids)
            .filter_map(|(posto, uid)| {
                let dal = self.dal_filo.as_ref()?;
                let maniglia = dal.registrate.get(uid).and_then(|(_, m)| *m)?;
                Some((posto, maniglia))
            })
            .collect();
        nota!(
            "[insieme] il membro {membro} offre {} brani",
            maniglie.len()
        );
        if attesa.risposta.send(Ok(maniglie)).is_err() {
            // Chi aspettava non c'è più: le voci non entreranno in coda.
            self.togli_l_aggiunta(&uids, &HashSet::new());
        }
    }

    // ── chi segue ───────────────────────────────────────────────────────────

    /// Chi ospita chiede alcuni brani di questo PC: si leggono su un filo a
    /// parte — il database e il disco non si aspettano qui, dove arrivano le
    /// ancore — e tornano con [`Posta::Offerti`]. Una alla volta: quelle che
    /// arrivano intanto aspettano in fila (al più [`IN_FILA`]). Se la fila è
    /// piena, o il filo non parte, la risposta è vuota.
    pub(super) fn offri_brani(&mut self, richiesta: u64, righe: Vec<i64>, suona: bool) {
        let Fase::Membro(m) = &self.s.fase else {
            return;
        };
        let host = m.host;
        match self.offerte.prendi((richiesta, righe, suona)) {
            (Some(chiesta), _) => self.leggi_l_offerta(chiesta),
            (None, Some(piena)) => self.manda(host, &offerta_vuota(piena)),
            (None, None) => {}
        }
    }

    /// Legge su un filo a parte i brani di una richiesta: vedi
    /// [`Self::offri_brani`].
    fn leggi_l_offerta(&mut self, (richiesta, righe, suona): Chiesta) {
        let (Fase::Membro(m), Some(seguendo)) = (&self.s.fase, &self.seguendo) else {
            // Non si segue più nessuno: la fila era di chi ospitava prima.
            self.offerte.in_corso = false;
            self.offerte.in_fila.clear();
            return;
        };
        let (host, per) = (m.host, seguendo.chiave);
        let (app, posta, chi_ospita) = (self.app.clone(), self.posta.clone(), per.in_testo());
        let avviato = std::thread::Builder::new()
            .name("rymembra-insieme-offerta".to_owned())
            .spawn(move || {
                let letti = crate::stato::sorvegliato("rymembra-insieme-offerta", || {
                    ponte::brani_da_offrire(&app, &righe, &chi_ospita)
                });
                let brani = match letti {
                    Some(Ok(brani)) => brani,
                    Some(Err(err)) => {
                        nota!(
                            "[insieme] brani da offrire non letti codice={}",
                            err.code().kind().code()
                        );
                        Vec::new()
                    }
                    None => Vec::new(),
                };
                let _ = posta.send(Posta::Offerti {
                    richiesta,
                    per,
                    brani,
                    suona,
                });
            });
        if let Err(err) = avviato {
            nota!("[insieme] il filo dei brani da offrire non è partito: {err}");
            self.manda(host, &offerta_vuota(richiesta));
            if let Some(prossima) = self.offerte.finita() {
                self.leggi_l_offerta(prossima);
            }
        }
    }

    /// I brani letti per una richiesta di chi ospita partono come un'aggiunta
    /// propria — serviti, coi descrittori — e al posto dell'`Aggiungi` parte la
    /// risposta. Se intanto si segue un altro host, non partono: la richiesta
    /// era del primo, che smetterà di aspettare da sé.
    pub(super) fn offerti(
        &mut self,
        richiesta: u64,
        per: ChiavePubblica,
        brani: Vec<(u32, ponte::BranoDiQuesto)>,
        suona: bool,
    ) {
        self.manda_l_offerta(richiesta, per, brani, suona);
        if let Some(prossima) = self.offerte.finita() {
            self.leggi_l_offerta(prossima);
        }
    }

    /// La parte di [`Self::offerti`] che offre i brani letti.
    fn manda_l_offerta(
        &mut self,
        richiesta: u64,
        per: ChiavePubblica,
        brani: Vec<(u32, ponte::BranoDiQuesto)>,
        suona: bool,
    ) {
        let stesso_host = self.seguendo.as_ref().is_some_and(|s| s.chiave == per);
        if !stesso_host || !matches!(self.s.fase, Fase::Membro(_)) {
            return;
        }
        nota!(
            "[insieme] chi ospita chiede brani: se ne offrono {}",
            brani.len()
        );
        let (posti, brani): (Vec<u32>, Vec<ponte::DaAggiungere>) = brani
            .into_iter()
            .map(|(posto, brano)| (posto, ponte::DaAggiungere::Mio(brano)))
            .unzip();
        // Il posto in coda lo sceglie chi ospita: `dove` qui non conta.
        self.aggiungi_proprie(
            brani,
            Dove::InFondo,
            suona,
            Some(per),
            Some((richiesta, posti)),
        );
    }
}

#[cfg(test)]
mod prove {
    use super::super::{ATTESA_DESCRITTORI, ATTESA_DESCRITTORI_SUONA, ATTESA_ECO_MS};
    use super::*;
    use std::sync::mpsc::channel;

    fn voce(uid: u64) -> VoceSulFilo {
        let scheda = ponte::SchedaVoce {
            titolo: "Titolo".to_owned(),
            artista: "Interprete".to_owned(),
            album: "Album".to_owned(),
            durata_ms: 200_000,
            numero: None,
            anno: None,
            copertina: None,
            replaygain_db: None,
            picco: None,
        };
        crate::insieme::voci::descrivi(
            uid,
            &scheda,
            rymembra_insieme::messaggi::SorgenteSulFilo::DiChiOspita { riga: 1 },
            None,
        )
    }

    #[test]
    fn chi_ospita_aspetta_piu_dei_descrittori_e_meno_dell_eco() {
        // Il membro aspetta i descrittori prima di rispondere: chi ospita deve
        // aspettare di più, col margine di un viaggio nel relay e di una
        // lettura del disco.
        const { assert!(ATTESA_DESCRITTORI.saturating_add(3_000) <= ATTESA_OFFERTE_MS) };
        const { assert!(ATTESA_DESCRITTORI_SUONA < ATTESA_DESCRITTORI) };
        // E smettere prima che il membro smetta di servire le voci offerte.
        const { assert!(ATTESA_OFFERTE_MS.saturating_add(ATTESA_IN_CODA_MS) < ATTESA_ECO_MS) };
    }

    #[test]
    fn una_risposta_vale_solo_coi_posti_chiesti_e_uno_per_posto() {
        let (posti, voci) = al_loro_posto(
            vec![voce(1), voce(2), voce(3), voce(4)],
            vec![0, 5, 0, 2],
            3,
        );
        assert_eq!(
            posti,
            vec![0, 2],
            "il posto 5 è fuori, il secondo 0 è doppio"
        );
        assert_eq!(voci.iter().map(|v| v.uid).collect::<Vec<_>>(), vec![1, 4]);
    }

    #[test]
    fn le_voci_accolte_si_tengono_finche_non_sono_in_coda_o_scadono() {
        let mut offerte = Offerte::default();
        offerte.accolte(&[7, 8, 9], 1_000);
        let mut tenute = offerte.da_tenere(&[8], 1_500);
        tenute.sort_unstable();
        assert_eq!(tenute, vec![7, 9], "la 8 la tiene già la coda");
        assert_eq!(
            offerte.da_tenere(&[], 1_000 + ATTESA_IN_CODA_MS),
            Vec::<u64>::new()
        );
    }

    #[test]
    fn chi_segue_legge_una_richiesta_alla_volta_e_le_altre_in_fila() {
        let mut offerte = Offerte::default();
        let chiesta = |numero| (numero, vec![1], false);
        assert_eq!(
            offerte.prendi(chiesta(1)),
            (Some(chiesta(1)), None),
            "subito"
        );
        for numero in 2..=5 {
            assert_eq!(offerte.prendi(chiesta(numero)), (None, None), "in fila");
        }
        assert_eq!(
            offerte.prendi(chiesta(6)),
            (None, Some(6)),
            "la fila è piena"
        );
        for numero in 2..=5 {
            assert_eq!(offerte.finita(), Some(chiesta(numero)), "nell'ordine");
            assert!(offerte.in_corso);
        }
        assert_eq!(offerte.finita(), None);
        assert!(!offerte.in_corso);
        assert_eq!(offerte.prendi(chiesta(7)), (Some(chiesta(7)), None));
        offerte.svuota();
        assert!(!offerte.in_corso && offerte.in_fila.is_empty());
    }

    #[test]
    fn chi_aspetta_sente_sempre_un_perche() {
        let mut offerte = Offerte::default();
        let mut attese = Vec::new();
        for (numero, membro, scade) in [(1, 4, 100), (2, 4, 900), (3, 5, 900)] {
            let (risposta, attesa) = channel();
            offerte.in_attesa.insert(
                numero,
                InAttesa {
                    membro,
                    conn: IdConnessione(numero),
                    righe: 1,
                    risposta,
                    scade,
                },
            );
            attese.push(attesa);
        }
        assert_eq!(offerte.prossima_scadenza(), Some(100));
        let codice = |attesa: &std::sync::mpsc::Receiver<Offerta>| {
            attesa
                .try_recv()
                .expect("una risposta")
                .expect_err("un no")
                .code()
                .kind()
        };
        offerte.scadute(500);
        assert_eq!(
            codice(&attese[0]),
            rymembra_domain::errors::ErrorCodeKind::InsiemeBraniSenzaRisposta
        );
        offerte.membro_uscito(4);
        assert_eq!(
            codice(&attese[1]),
            rymembra_domain::errors::ErrorCodeKind::InsiemeBraniAltrui
        );
        offerte.svuota();
        assert_eq!(
            codice(&attese[2]),
            rymembra_domain::errors::ErrorCodeKind::InsiemeBraniAltrui
        );
        assert_eq!(offerte.prossima_scadenza(), None);
    }
}
