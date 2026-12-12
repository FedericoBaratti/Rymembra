//! Chi ospita mette in sessione un brano che sta solo sul dispositivo di un
//! membro: lo chiede a lui, e il gesto aspetta la risposta.
//!
//! Prima di questa strada un gesto di chi ospita con una riga della libreria
//! unica senza copia di qui si fermava con `insieme.braniAltrui`: il PC che
//! ospitava non poteva suonare un brano del telefono che lo seguiva, né il
//! telefono un brano del PC. Adesso la riga si chiede al dispositivo che la
//! ha, se è nella sessione (`Messaggio::RichiestaBrani`), e il gesto prosegue
//! con le voci che quello offre, al posto delle righe da cui sono nate. Il
//! filo della sessione fa la sua parte in `filo::offerte`.
//!
//! # Quando non si può
//!
//! Il gesto si ferma col perché, invece di aspettare per niente:
//! `insieme.braniAltrui` se chi ha il brano non è nella sessione, o non l'ha
//! offerto; `insieme.braniVersione` se il collegamento dice che la sua
//! versione la richiesta non la capisce; `insieme.braniSenzaRisposta` se la
//! risposta non arriva in [`ATTESA_OFFERTE_MS`]. Un brano di un terzo
//! dispositivo che **segue** — non chi ospita — resta `insieme.braniAltrui`
//! anche lui: lo nomina chi segue, e per lui la strada è un'altra
//! (`brani_per_la_sessione`).

use std::cell::Cell;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc::channel;
use std::time::Duration;

use crate::nucleo::Nucleo;
use rymembra_domain::errors::{AppError, ErrorCode};
use rymembra_insieme::messaggi::MASSIMO_AGGIUNTE;
use rymembra_lontano::protocollo::CAPACITA_INSIEME_OFFERTE;

use super::filo::{ATTESA_OFFERTE_MS, Posta};
use super::{Ruolo, StatoInsieme, VociCreate, ruolo};
use crate::riproduzione::insieme::{self as ponte, Altrove};

/// I `suona` di chi ospita, contati: un `suona` che ha aspettato le offerte di
/// un membro e intanto è stato superato da un altro non fa più partire niente,
/// e non è un guasto. Senza, il brano chiesto per primo partiva per ultimo,
/// sopra quello scelto dopo.
static SUONA_DI_CHI_OSPITA: AtomicU64 = AtomicU64::new(0);

thread_local! {
    /// Su questo filo un gesto non aspetta le offerte di un membro: vedi
    /// [`senza_aspettare`].
    static SENZA_ATTESA: Cell<bool> = const { Cell::new(false) };
}

/// Esegue `giro` senza che un gesto di chi ospita aspetti i brani di un
/// membro: un brano che stia solo sul suo dispositivo ferma il gesto subito.
///
/// Per i gesti di Android Auto, che passano tutti da un filo solo con i tasti
/// multimediali: otto secondi di attesa lì lascerebbero senza risposta la
/// pausa premuta subito dopo.
#[cfg_attr(
    not(mobile),
    allow(dead_code, reason = "Android Auto c'è solo sul telefono")
)]
pub fn senza_aspettare<T>(giro: impl FnOnce() -> T) -> T {
    /// Rimette il filo com'era anche se `giro` cade.
    struct Rimetti(bool);
    impl Drop for Rimetti {
        fn drop(&mut self) {
            SENZA_ATTESA.with(|senza| senza.set(self.0));
        }
    }
    let _rimetti = Rimetti(SENZA_ATTESA.with(|senza| senza.replace(true)));
    giro()
}

/// Le voci di un gesto di chi ospita (`Suona`, `Accoda`, `Dopo`), ciascuna al
/// posto della riga da cui è nata: quelle di qui le crea la libreria, quelle
/// che stanno [altrove](Altrove) le offre il membro che le ha. Si aspetta
/// prima di creare quelle di qui: un gesto che non si potrà fare non lascia
/// voci a metà.
///
/// `suona` è il posto del brano che il gesto fa partire, per `Suona`: il
/// membro aspetta meno i descrittori, la richiesta si fa attorno a lui, e un
/// `suona` arrivato intanto vince.
///
/// `None` se mentre si aspettava il gesto ha smesso di servire — un altro
/// `suona` ha scelto un altro brano, o la sessione è finita —: il comando
/// non fa niente, e non è un guasto.
///
/// # Errori
///
/// Quelli della libreria e del registro; quelli della [strada](self) se una
/// riga sta altrove e non arriva.
pub(super) fn voci_di_chi_ospita(
    app: &Nucleo,
    ids: &[i64],
    suona: Option<usize>,
) -> Result<Option<VociCreate>, AppError> {
    let turno = suona.map(|_| {
        SUONA_DI_CHI_OSPITA
            .fetch_add(1, Ordering::AcqRel)
            .wrapping_add(1)
    });
    let aperture = ponte::aperture_da_libreria(app, ids)?;
    let altrui = if aperture.altrove.is_empty() {
        Vec::new()
    } else {
        let chiesti = chiedi_ai_membri(app, &aperture.altrove, suona);
        let superato =
            turno.is_some_and(|turno| SUONA_DI_CHI_OSPITA.load(Ordering::Acquire) != turno);
        if superato || ruolo(app) != Ruolo::Host {
            // Il gesto non serve più, comunque sia andata l'attesa: anche se
            // l'ha interrotta la fine della sessione, che risponde con un
            // errore a chi aspetta (il ruolo cambia prima, vedi
            // `Filo::esci_dal_lettore`). Le voci offerte non entrano in coda:
            // il campanello le lascia andare allo scadere (vedi
            // `Filo::accogli_le_voci`).
            return Ok(None);
        }
        chiesti?
    };
    let mut voci = ponte::registra_di_qui(app, aperture.qui)?;
    for (posto, maniglia) in altrui {
        if let Some(voce) = voci.get_mut(posto) {
            *voce = Some(maniglia);
        }
    }
    Ok(Some(VociCreate::allineate(voci)))
}

/// Le righe di un dispositivo che entrano in una richiesta: al più
/// [`MASSIMO_AGGIUNTE`], come un'aggiunta — oltre, chi le riceve scarterebbe
/// la richiesta intera. Quelle a partire dal brano che il gesto fa partire (il
/// primo che non sta prima di `da`), e se dopo non ce ne sono abbastanza anche
/// alcune prima. Le altre restano fuori, come oltre ogni tetto.
pub(super) fn da_chiedere<'a>(righe: &'a [&'a Altrove], da: usize) -> &'a [&'a Altrove] {
    if righe.len() <= MASSIMO_AGGIUNTE {
        return righe;
    }
    let primo = righe
        .iter()
        .position(|riga| riga.posto >= da)
        .unwrap_or(righe.len());
    let inizio = primo.min(righe.len().saturating_sub(MASSIMO_AGGIUNTE));
    righe
        .get(inizio..inizio.saturating_add(MASSIMO_AGGIUNTE))
        .unwrap_or(righe)
}

/// Le righe che stanno altrove, raggruppate per dispositivo, ciascun gruppo
/// con la chiave di «Ascolta insieme» del suo dispositivo. Prima di chiedere
/// a chiunque: un brano che nessuno potrà offrire ferma il gesto subito.
///
/// `dichiara` dice se il collegamento ha visto un dispositivo dichiarare una
/// capacità (vedi `crate::lontano::dichiara`): `Some(false)` è una versione
/// che non capisce la richiesta, `None` non si sa e si prova.
///
/// # Errori
///
/// `insieme.braniAltrui` per una riga di un dispositivo che non ha dato la sua
/// chiave di «Ascolta insieme» (o è stato revocato): non può essere nella
/// sessione; `insieme.braniVersione` per uno che non sa offrire.
pub(super) fn gruppi_da_chiedere(
    altrove: &[Altrove],
    dichiara: impl Fn(&str) -> Option<bool>,
) -> Result<Vec<(&str, Vec<&Altrove>)>, AppError> {
    let mut gruppi: Vec<(&str, Vec<&Altrove>)> = Vec::new();
    for riga in altrove {
        let Some(chiave) = riga.chiave_insieme.as_deref() else {
            return Err(AppError::new(ErrorCode::InsiemeBraniAltrui));
        };
        if dichiara(&riga.dispositivo) == Some(false) {
            return Err(AppError::new(ErrorCode::InsiemeBraniVersione));
        }
        match gruppi
            .iter_mut()
            .find(|(gia, _)| gia.eq_ignore_ascii_case(chiave))
        {
            Some((_, righe)) => righe.push(riga),
            None => gruppi.push((chiave, vec![riga])),
        }
    }
    Ok(gruppi)
}

/// Chiede le righe che stanno altrove ai membri che le hanno, un dispositivo
/// alla volta, e restituisce le maniglie delle voci offerte col posto della
/// loro riga fra gli id del gesto. Le righe che un membro non offre — non
/// condivise, il file sparito — restano fuori come una riga che non c'è; se
/// non ne offre nessuna, il gesto si ferma.
///
/// # Errori
///
/// Vedi il `//!`; `internal.aborted` senza il filo della sessione.
fn chiedi_ai_membri(
    app: &Nucleo,
    altrove: &[Altrove],
    suona: Option<usize>,
) -> Result<Vec<(usize, i64)>, AppError> {
    let gruppi = gruppi_da_chiedere(altrove, |dispositivo| {
        crate::lontano::dichiara(app, dispositivo, CAPACITA_INSIEME_OFFERTE)
    })?;
    if SENZA_ATTESA.with(Cell::get) {
        return Err(AppError::new(ErrorCode::InsiemeGestoNonDisponibile {
            gesto: "suona".to_owned(),
        }));
    }
    let Some(stato) = app.try_state::<StatoInsieme>() else {
        return Err(AppError::new(ErrorCode::InternalAborted {
            what: Some("insieme".to_owned()),
        }));
    };
    let mut maniglie = Vec::with_capacity(altrove.len());
    for (chiave_insieme, righe) in gruppi {
        let righe = da_chiedere(&righe, suona.unwrap_or(0));
        let (risposta, attesa) = channel();
        let chiesta = Posta::ChiediBrani {
            chiave_insieme: chiave_insieme.to_owned(),
            righe: righe.iter().map(|riga| riga.riga).collect(),
            suona: suona.is_some(),
            risposta,
        };
        if stato.posta.send(chiesta).is_err() {
            return Err(AppError::new(ErrorCode::InternalAborted {
                what: Some("insieme".to_owned()),
            }));
        }
        let offerte = match attesa.recv_timeout(Duration::from_millis(ATTESA_OFFERTE_MS)) {
            Ok(offerte) => offerte?,
            Err(_) => return Err(AppError::new(ErrorCode::InsiemeBraniSenzaRisposta)),
        };
        if offerte.is_empty() {
            return Err(AppError::new(ErrorCode::InsiemeBraniAltrui));
        }
        for (posto, maniglia) in offerte {
            let riga = usize::try_from(posto)
                .ok()
                .and_then(|posto| righe.get(posto));
            if let Some(riga) = riga {
                maniglie.push((riga.posto, maniglia));
            }
        }
    }
    Ok(maniglie)
}

#[cfg(test)]
mod prove {
    use super::*;
    use rymembra_domain::errors::ErrorCodeKind;

    fn altrove(posto: usize, dispositivo: &str, chiave: Option<&str>, riga: i64) -> Altrove {
        Altrove {
            posto,
            dispositivo: dispositivo.to_owned(),
            chiave_insieme: chiave.map(str::to_owned),
            riga,
        }
    }

    #[test]
    fn le_righe_altrove_si_chiedono_per_dispositivo_nell_ordine() {
        let righe = [
            altrove(0, "telefono", Some("AA"), 7),
            altrove(2, "tablet", Some("bb"), 9),
            altrove(3, "telefono", Some("aa"), 8),
        ];
        let gruppi = gruppi_da_chiedere(&righe, |_| Some(true)).expect("si chiedono");
        let in_breve: Vec<(&str, Vec<(usize, i64)>)> = gruppi
            .iter()
            .map(|(chiave, righe)| (*chiave, righe.iter().map(|r| (r.posto, r.riga)).collect()))
            .collect();
        assert_eq!(
            in_breve,
            vec![("AA", vec![(0, 7), (3, 8)]), ("bb", vec![(2, 9)])],
            "la chiave in testo si confronta senza maiuscole"
        );
        // Un collegamento spento non sa dire la versione: si prova.
        assert!(gruppi_da_chiedere(&righe, |_| None).is_ok());
    }

    #[test]
    fn un_brano_che_nessuno_potra_offrire_ferma_il_gesto_prima_di_chiedere() {
        let codice = |righe: &[Altrove], dichiara: bool| {
            gruppi_da_chiedere(righe, |_| Some(dichiara))
                .expect_err("si ferma")
                .code()
                .kind()
        };
        // Senza chiave di «Ascolta insieme» non può essere nella sessione.
        let senza = [
            altrove(0, "telefono", Some("aa"), 7),
            altrove(1, "pc", None, 3),
        ];
        assert_eq!(codice(&senza, true), ErrorCodeKind::InsiemeBraniAltrui);
        // Una versione che non la capisce: subito, invece di otto secondi.
        let vecchia = [altrove(0, "telefono", Some("aa"), 7)];
        assert_eq!(codice(&vecchia, false), ErrorCodeKind::InsiemeBraniVersione);
    }

    #[test]
    fn una_richiesta_porta_al_piu_un_aggiunta_attorno_al_brano_che_parte() {
        use rymembra_insieme::messaggi::Messaggio;
        let righe: Vec<Altrove> = (0..300)
            .map(|posto| {
                altrove(
                    posto,
                    "telefono",
                    Some("aa"),
                    1_000 + i64::try_from(posto).unwrap(),
                )
            })
            .collect();
        let tutte: Vec<&Altrove> = righe.iter().collect();
        let posti = |da| {
            let scelte = da_chiedere(&tutte, da);
            (
                scelte.len(),
                scelte.first().map(|r| r.posto),
                scelte.last().map(|r| r.posto),
            )
        };
        assert_eq!(
            posti(0),
            (MASSIMO_AGGIUNTE, Some(0), Some(199)),
            "dall'inizio"
        );
        assert_eq!(
            posti(10),
            (MASSIMO_AGGIUNTE, Some(10), Some(209)),
            "dal cliccato"
        );
        assert_eq!(
            posti(250),
            (MASSIMO_AGGIUNTE, Some(100), Some(299)),
            "il cliccato resta dentro"
        );
        // E la richiesta che ne esce passa i tetti di chi la riceve.
        let richiesta = Messaggio::RichiestaBrani {
            richiesta: 1,
            righe: da_chiedere(&tutte, 250).iter().map(|r| r.riga).collect(),
            suona: true,
        };
        assert_eq!(richiesta.valida(), Ok(()));
        // Sotto il tetto, tutte.
        assert_eq!(da_chiedere(&tutte[..3], 2).len(), 3);
    }

    #[test]
    fn senza_aspettare_vale_solo_dentro_e_si_rimette() {
        assert!(!SENZA_ATTESA.with(Cell::get));
        let dentro = senza_aspettare(|| SENZA_ATTESA.with(Cell::get));
        assert!(dentro);
        assert!(!SENZA_ATTESA.with(Cell::get));
        // Anche annidato, e anche se il giro cade.
        let caduto = std::panic::catch_unwind(|| {
            senza_aspettare(|| senza_aspettare(|| panic!("il giro cade")))
        });
        assert!(caduto.is_err());
        assert!(!SENZA_ATTESA.with(Cell::get));
    }
}
