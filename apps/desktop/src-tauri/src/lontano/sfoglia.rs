//! La rete delle righe di un altro dispositivo: la sorgente a blocchi con cui si
//! suonano, «Solo Wi-Fi», gli ascolti mandati al proprietario, e la cartella delle
//! copertine che una versione di prima teneva in cache.
//!
//! «Sfoglia <dispositivo>» era qui: la pagina della finestra e i comandi con cui
//! chiedeva gli elenchi all'altro. Con la libreria unica (`specchio.rs`) i brani
//! dell'altro sono righe di `tracks`, e quella pagina è un filtro: non c'è più
//! niente da chiedere a pagine, e le voci «lontane» del registro del lettore se
//! ne sono andate con lei. Il server (`servizio.rs`) risponde ancora alle
//! domande di elenco: un dispositivo con una versione di prima sfoglia **questo**
//! con quelle.
//!
//! # L'ascolto
//!
//! Una riga di un altro dispositivo si apre in rete con [`DaLontano`], una
//! sorgente a blocchi come quella d'«Ascolta insieme» sotto lo stesso lettore
//! dei cataloghi (`apri_in_rete`, usato da `specchio::apri_riga`) — ma con la
//! politica larga: il file è di chi ascolta, e davanti al cursore se ne tiene
//! in memoria quanto serve a non sentire la linea (`riproduzione::tampone`).
//! I byte di un blocco si consegnano mentre arrivano ([`Pezzi::pezzo_a_tratti`]).
//! Fino alla 3.3.0 niente cache **su disco** dei brani, e un brano
//! riascoltato si richiedeva. Dalla 3.3.1, sul telefono, i byte passano dalla
//! cache dei brani (`super::cache`), come su Spotify.
//!
//! # Gli ascolti
//!
//! Misurati qui, contati là: `playback::record_play_specchio_e_in_fila` li
//! mette in fila nella libreria — insieme alla cronologia, in una presa sola
//! ([`ascolto_in_fila`] sveglia il filo) — e [`manda_gli_ascolti`] li manda
//! quando l'altro risponde. La chiave di ogni ascolto rende innocuo un invio
//! ripetuto.
//!
//! # I dati mobili, come Spotify
//!
//! Dalla 3.3.1 ascoltare sui dati mobili non chiede niente: un brano
//! dell'altro si apre su ogni rete, e su una a consumo arriva al livello di
//! «Qualità in streaming sui dati mobili» (vedi [`kbps_da_chiedere`]).
//! Così anche «Ascolta insieme» via internet. Fino alla 3.3.0 c'era «Chiedi /
//! Sì / Solo Wi-Fi», con la finestrella «Usare i dati mobili?» e le righe
//! saltate dove nessuno poteva rispondere: la ripresa da sola dopo un buco di
//! rete, che non ha nessuno a cui chiedere, sui dati mobili non sarebbe mai
//! ripartita.
//!
//! Resta una scelta sola, «Download con rete mobile», spenta di serie: gli
//! scaricamenti aspettano il Wi-Fi ([`scaricamenti_permessi`]). Vedi
//! `rymembra_app::dispositivi::DatiMobili`. Su Windows la rete non è mai a
//! consumo.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use crate::nucleo::{ComeNucleo, Nucleo};
use rymembra_app::dispositivi::{self, Livello};
use rymembra_domain::errors::{AppError, ErrorCode};
use rymembra_lontano::protocollo::MASSIMO_PEZZO;
use rymembra_lontano::{Domanda, Risposta};
use rymembra_net::flusso::Sorgente;
use rymembra_net::http::Pezzo;

use super::cache::{CacheLontana, Servita};
use super::comune;
use super::filo::{ATTESA_LIBRERIA, Comune, Posta, in_libreria, prendi};
use crate::nota;
use crate::riproduzione::insieme::ApriInRete;

/// Quanto si chiede all'altro per volta, e quanto si aspetta un salto: vedi
/// `crate::insieme::flusso`, che fa lo stesso per la stessa ragione.
const BLOCCO: u64 = 256 * 1024;

/// Quanto si aspetta un blocco. Via relay, sui dati mobili, un quarto di
/// mebibyte può chiedere qualche secondo; oltre, la rete non c'è.
const ATTESA_BLOCCO: Duration = Duration::from_secs(20);

/// Quanto si aspetta fra un tratto e l'altro di una lettura a tratti, prima
/// di dire che l'altro non risponde. Gli stessi venti secondi di un blocco:
/// lì coprivano il blocco intero, qui il silenzio — una lettura da due
/// mebibyte su una linea lenta dura più di venti secondi senza che la rete
/// manchi, ma venti secondi senza un byte sono una rete che non c'è.
const SILENZIO: Duration = ATTESA_BLOCCO;

/// Quanto si aspetta l'altro per un ascolto.
const ATTESA_ASCOLTO: Duration = Duration::from_secs(10);

// ── la sorgente ─────────────────────────────────────────────────────────────

/// Chi legge i pezzi di un brano dell'altro: il nodo; nelle prove, un file in
/// memoria. Restituisce i byte, la dimensione del file e la sua versione.
///
/// `avanti` risponde `false` quando il pezzo non serve più: chi lo sa fare
/// lascia la richiesta **anche se è già partita**, e risponde
/// `internal.aborted`. Guardarlo solo fra un blocco e l'altro voleva dire che
/// un salto aspettava la fine del blocco in volo — fino a venti secondi, su
/// una rete lenta — prima di poter chiedere il punto nuovo.
pub(crate) trait Pezzi: Send + Sync + std::fmt::Debug + 'static {
    fn pezzo(
        &self,
        brano: i64,
        da: u64,
        quanti: u64,
        avanti: &dyn Fn() -> bool,
    ) -> Result<(Vec<u8>, u64, String), AppError>;

    /// Lo stesso pezzo, coi byte consegnati **mentre arrivano**: `testa`
    /// riceve prima di ogni byte la dimensione del file e la sua versione — e
    /// può fermare tutto, se il file è cambiato —, `arriva` i byte in ordine.
    /// Torna quanti ne sono arrivati.
    ///
    /// Di serie li consegna tutti insieme, come [`Pezzi::pezzo`]: così fanno
    /// le finte delle prove. Il nodo li consegna davvero a tratti
    /// (`Nodo::leggi_a_tratti`).
    fn pezzo_a_tratti(
        &self,
        brano: i64,
        da: u64,
        quanti: u64,
        avanti: &dyn Fn() -> bool,
        testa: &mut dyn FnMut(u64, &str) -> Result<(), AppError>,
        arriva: &mut dyn FnMut(&[u8]),
    ) -> Result<u64, AppError> {
        let (byte, totale, versione) = self.pezzo(brano, da, quanti, avanti)?;
        testa(totale, &versione)?;
        arriva(&byte);
        Ok(u64::try_from(byte.len()).unwrap_or(u64::MAX))
    }

    /// [`Pezzi::pezzo`], chiedendo la versione leggera del brano a `kbps`
    /// kbit/s se c'è (vedi [`kbps_da_chiedere`]). L'ultimo valore dice se i
    /// byte sono della versione leggera: chi risponde può non averla, e manda
    /// l'originale.
    ///
    /// Di serie la versione leggera non si sa chiedere e arriva l'originale:
    /// così fanno le finte delle prove, e le sorgenti che non parlano col nodo.
    fn pezzo_con_qualita(
        &self,
        brano: i64,
        da: u64,
        quanti: u64,
        kbps: Option<u32>,
        avanti: &dyn Fn() -> bool,
    ) -> Result<(Vec<u8>, u64, String, bool), AppError> {
        let _ = kbps;
        let (byte, totale, versione) = self.pezzo(brano, da, quanti, avanti)?;
        Ok((byte, totale, versione, false))
    }

    /// [`Pezzi::pezzo_a_tratti`], chiedendo la versione leggera se `kbps`:
    /// `testa` riceve anche se lo è. Di serie, l'originale, come
    /// [`Pezzi::pezzo_con_qualita`].
    #[expect(
        clippy::too_many_arguments,
        reason = "gli argomenti di `pezzo_a_tratti` e la qualità chiesta"
    )]
    fn pezzo_a_tratti_con_qualita(
        &self,
        brano: i64,
        da: u64,
        quanti: u64,
        kbps: Option<u32>,
        avanti: &dyn Fn() -> bool,
        testa: &mut dyn FnMut(u64, &str, bool) -> Result<(), AppError>,
        arriva: &mut dyn FnMut(&[u8]),
    ) -> Result<u64, AppError> {
        let _ = kbps;
        self.pezzo_a_tratti(
            brano,
            da,
            quanti,
            avanti,
            &mut |totale, versione| testa(totale, versione, false),
            arriva,
        )
    }
}

/// Il nodo, preso a ogni blocco e lasciato subito: spento «Raggiungibile da
/// internet», il filo lo deve poter fermare davvero, e una sorgente aperta
/// che lo tenesse lo terrebbe acceso finché il brano non finisce.
pub(super) struct ViaNodo {
    pub(super) comune: Arc<Comune>,
    pub(super) chiave: String,
}

impl std::fmt::Debug for ViaNodo {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ViaNodo").finish_non_exhaustive()
    }
}

impl Pezzi for ViaNodo {
    fn pezzo(
        &self,
        brano: i64,
        da: u64,
        quanti: u64,
        avanti: &dyn Fn() -> bool,
    ) -> Result<(Vec<u8>, u64, String), AppError> {
        let (byte, totale, versione, _) =
            self.pezzo_con_qualita(brano, da, quanti, None, avanti)?;
        Ok((byte, totale, versione))
    }

    fn pezzo_a_tratti(
        &self,
        brano: i64,
        da: u64,
        quanti: u64,
        avanti: &dyn Fn() -> bool,
        testa: &mut dyn FnMut(u64, &str) -> Result<(), AppError>,
        arriva: &mut dyn FnMut(&[u8]),
    ) -> Result<u64, AppError> {
        self.pezzo_a_tratti_con_qualita(
            brano,
            da,
            quanti,
            None,
            avanti,
            &mut |totale, versione, _| testa(totale, versione),
            arriva,
        )
    }

    fn pezzo_con_qualita(
        &self,
        brano: i64,
        da: u64,
        quanti: u64,
        kbps: Option<u32>,
        avanti: &dyn Fn() -> bool,
    ) -> Result<(Vec<u8>, u64, String, bool), AppError> {
        // Il cancello anche da questa parte, a ogni blocco: dopo «Dimentica»
        // il brano di quel dispositivo che stava suonando gli chiedeva ancora
        // i pezzi, e `connessione()` gliene riapriva una (reperto R01-5).
        if !self.comune.associato(&self.chiave) {
            return Err(AppError::new(ErrorCode::LontanoNonAssociato));
        }
        let nodo = self
            .comune
            .nodo()
            .ok_or_else(|| AppError::new(ErrorCode::LontanoSpento))?;
        match nodo.chiedi_finche(
            &self.chiave,
            Domanda::Leggi {
                brano,
                da,
                quanti,
                leggera: kbps.is_some(),
                kbps,
            },
            ATTESA_BLOCCO,
            avanti,
        )? {
            Risposta::Byte {
                byte,
                totale,
                versione,
                leggera,
            } => Ok((byte, totale, versione, leggera)),
            _ => Err(AppError::new(ErrorCode::LontanoProtocollo)
                .with_cause("a una lettura non si risponde con dei byte")),
        }
    }

    fn pezzo_a_tratti_con_qualita(
        &self,
        brano: i64,
        da: u64,
        quanti: u64,
        kbps: Option<u32>,
        avanti: &dyn Fn() -> bool,
        testa: &mut dyn FnMut(u64, &str, bool) -> Result<(), AppError>,
        arriva: &mut dyn FnMut(&[u8]),
    ) -> Result<u64, AppError> {
        // Lo stesso cancello di `pezzo`, per la stessa ragione (R01-5).
        if !self.comune.associato(&self.chiave) {
            return Err(AppError::new(ErrorCode::LontanoNonAssociato));
        }
        let nodo = self
            .comune
            .nodo()
            .ok_or_else(|| AppError::new(ErrorCode::LontanoSpento))?;
        nodo.leggi_a_tratti(
            &self.chiave,
            brano,
            da,
            quanti,
            kbps.is_some(),
            kbps,
            SILENZIO,
            avanti,
            testa,
            arriva,
        )
    }
}

/// Finché c'è, il nodo del telefono resta acceso anche a schermo spento: vedi
/// `Comune::in_volo`.
pub(super) struct InVolo(Arc<Comune>);

impl InVolo {
    pub(super) fn nuovo(comune: Arc<Comune>) -> Self {
        comune.in_volo.fetch_add(1, Ordering::Relaxed);
        tieni_il_wifi(&comune);
        Self(comune)
    }
}

impl Drop for InVolo {
    fn drop(&mut self) {
        self.0.in_volo.fetch_sub(1, Ordering::Relaxed);
        tieni_il_wifi(&self.0);
    }
}

/// Sul telefono, finché arriva qualcosa dall'altro il Wi-Fi resta sveglio
/// (`rymembra_android::sistema::wifi`). Sotto un lucchetto che rilegge il
/// conto: due fili che aprono e chiudono insieme non lasciano il Wi-Fi nello
/// stato del primo dei due.
#[cfg(target_os = "android")]
fn tieni_il_wifi(comune: &Comune) {
    static PRESO: Mutex<bool> = Mutex::new(false);
    let mut preso = prendi(&PRESO);
    let voluto = comune.in_volo();
    if *preso == voluto {
        return;
    }
    match rymembra_android::sistema::wifi("lontano", voluto) {
        Ok(()) => *preso = voluto,
        Err(err) => nota!("[lontano] il lucchetto del Wi-Fi non si cambia: {err}"),
    }
}

#[cfg(not(target_os = "android"))]
const fn tieni_il_wifi(_: &Comune) {}

impl std::fmt::Debug for InVolo {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("InVolo")
    }
}

/// La cache di una voce e la sua chiave (solo il telefono): vedi
/// `super::cache`. La prima risposta si ricorda prima che i suoi byte arrivino
/// alla cache, e una risposta di un altro file butta la copia.
#[derive(Debug, Clone)]
struct Ricordo {
    cache: Arc<CacheLontana>,
    chiave: rymembra_cloud::musica::cache::Chiave,
}

impl Ricordo {
    fn ricorda(&self, fissata: &Fissata) {
        self.cache.ricorda(
            &self.chiave,
            Servita {
                versione: fissata.versione.clone(),
                leggera: fissata.leggera,
                kbps: fissata.kbps,
            },
        );
    }

    fn dimentica(&self) {
        self.cache.dimentica(&self.chiave);
    }
}

/// La cache di un'apertura: la chiave della voce, scelta alla prima apertura
/// (`della_voce`), e la voce fissata a quel che aveva servito i byte che ci
/// sono già, perché un file diverso non ci si cucia.
fn ricordo_per_aprire(
    cache: &Arc<CacheLontana>,
    della_voce: &Mutex<Option<rymembra_cloud::musica::cache::Chiave>>,
    fissata: &Mutex<Option<Fissata>>,
    dispositivo: &str,
    brano: i64,
    kbps: Option<u32>,
    versione: &str,
) -> Ricordo {
    let chiave = prendi(della_voce)
        .get_or_insert_with(|| {
            let (scelta, completa) = cache.chiave_per_aprire(dispositivo, brano, kbps, versione);
            nota!(
                "[lontano] cache dei brani: {}",
                if completa {
                    "copia completa"
                } else if cache.servita(&scelta).is_some() {
                    "copia a metà"
                } else {
                    "niente"
                }
            );
            scelta
        })
        .clone();
    let mut ora = prendi(fissata);
    if ora.is_none()
        && let Some(servita) = cache.servita(&chiave)
    {
        *ora = Some(Fissata {
            versione: servita.versione,
            leggera: servita.leggera,
            kbps: servita.kbps,
        });
    }
    drop(ora);
    Ricordo {
        cache: Arc::clone(cache),
        chiave,
    }
}

/// La sorgente di una voce, dalla cache se c'è.
fn con_la_cache(ricordo: Option<Ricordo>, sorgente: Box<dyn Sorgente>) -> Box<dyn Sorgente> {
    match ricordo {
        Some(ricordo) => ricordo.cache.con(ricordo.chiave, sorgente),
        None => sorgente,
    }
}

/// Quel che la prima risposta fissa per tutte le letture di una voce.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Fissata {
    /// La versione del file: vedi [`DaLontano::fissata`].
    versione: String,
    /// I byte sono della versione leggera: vedi [`kbps_da_chiedere`].
    leggera: bool,
    /// A quanti kbit/s la si era chiesta, se è leggera: si continua a
    /// chiederla così. Il bitrate vero lo dice la versione, che lo porta.
    kbps: Option<u32>,
}

impl Fissata {
    /// La testa di una risposta, contro quel che è già fissato: la prima la
    /// fissa, le altre devono dire la stessa cosa. Un file cambiato — o una
    /// qualità diversa, che è un altro file — non si cuce con quello di prima.
    ///
    /// `chiesti` dice se questa domanda voleva la versione leggera: la prima
    /// risposta a una domanda così scrive nel diario che cosa è arrivato. Qui
    /// e non in chi legge, perché le strade di lettura sono due (`pezzo` e
    /// `pezzo_a_tratti`) e la prima testa può arrivare dall'una o dall'altra:
    /// la riga stava solo nella seconda, e un giro in macchina con la prima ha
    /// lasciato il diario muto proprio sulla domanda che serviva.
    fn controlla(
        fissata: &Mutex<Option<Self>>,
        versione: &str,
        leggera: bool,
        chiesti: Option<u32>,
        ricordo: Option<&Ricordo>,
    ) -> Result<(), AppError> {
        let mut fissata = prendi(fissata);
        match fissata.as_ref() {
            Some(prima) if prima.versione != versione || prima.leggera != leggera => {
                // I byte in cache sono dell'altro file: non si cuciono.
                if let Some(ricordo) = ricordo {
                    ricordo.dimentica();
                }
                Err(AppError::new(ErrorCode::LontanoFileCambiato))
            }
            Some(_) => Ok(()),
            None => {
                let nuova = Self {
                    versione: versione.to_owned(),
                    leggera,
                    kbps: chiesti.filter(|_| leggera),
                };
                // Prima che i byte arrivino alla cache: vedi `super::cache`.
                if let Some(ricordo) = ricordo {
                    ricordo.ricorda(&nuova);
                }
                *fissata = Some(nuova);
                if let Some(kbps) = chiesti {
                    nota!(
                        "[lontano] versione leggera chiesta a {kbps} kbit/s: {}",
                        if leggera {
                            "arriva"
                        } else {
                            "arriva l'originale"
                        }
                    );
                }
                Ok(())
            }
        }
    }

    /// Si chiede la versione leggera, e a quanti kbit/s? Quel che è fissato,
    /// se lo è; se no, quel che si vorrebbe.
    fn da_chiedere(fissata: &Mutex<Option<Self>>, vorrebbe: Option<u32>) -> Option<u32> {
        prendi(fissata)
            .as_ref()
            .map_or(vorrebbe, |fissata| fissata.kbps)
    }
}

/// I byte di un brano dell'altro, come [`Sorgente`]: vedi il `//!`.
#[derive(Debug)]
struct DaLontano<P: Pezzi = ViaNodo> {
    pezzi: P,
    brano: i64,
    /// La versione del file e la sua qualità, fissate dalla prima risposta e
    /// comuni a tutte le aperture della stessa voce: un file cambiato nel
    /// frattempo non si cuce con quello di prima, e nemmeno la versione
    /// leggera con l'originale.
    ///
    /// Non la versione dell'elenco (`BranoRemoto::versione`): viene dal
    /// database dell'altro, che può essere indietro rispetto al disco — dopo
    /// «Rileggi tutti i tag» (`date_modified = -1`), o con un file ritoccato da
    /// fuori dopo l'ultima scansione — e ogni lettura sarebbe `fileCambiato`.
    fissata: Arc<Mutex<Option<Fissata>>>,
    /// Questa apertura vorrebbe la versione leggera a tanti kbit/s: vedi
    /// [`kbps_da_chiedere`]. Conta solo finché la prima risposta non ha
    /// fissato niente.
    kbps: Option<u32>,
    /// La cache di questa voce, sul telefono.
    ricordo: Option<Ricordo>,
    _in_volo: Option<InVolo>,
}

impl<P: Pezzi> DaLontano<P> {
    /// Come `crate::insieme::flusso::DaPari::leggi`: a blocchi, chiedendo
    /// `avanti()` fra l'uno e l'altro e passandolo a chi legge, che lascia
    /// anche il blocco già partito. Gli errori passano senza causa: il
    /// lettore li scrive nel diario, e una causa di rete può dire un indirizzo.
    fn leggi(&self, da: u64, quanti: u64, avanti: &dyn Fn() -> bool) -> Result<Pezzo, AppError> {
        let capienza = usize::try_from(quanti.min(MASSIMO_PEZZO)).unwrap_or(0);
        let mut byte = Vec::with_capacity(capienza);
        let mut totale = None;
        let mut letti = 0_u64;
        while letti < quanti {
            if !avanti() {
                return Err(AppError::new(ErrorCode::InternalAborted {
                    what: Some("lettura in rete".to_owned()),
                }));
            }
            let chiesti = quanti.saturating_sub(letti).min(BLOCCO);
            let kbps = Fissata::da_chiedere(&self.fissata, self.kbps);
            let (mut blocco, dimensione, versione, arrivata_leggera) = self
                .pezzi
                .pezzo_con_qualita(self.brano, da.saturating_add(letti), chiesti, kbps, avanti)
                .map_err(|err| AppError::new(err.code().clone()))?;
            Fissata::controlla(
                &self.fissata,
                &versione,
                arrivata_leggera,
                kbps,
                self.ricordo.as_ref(),
            )?;
            totale = Some(dimensione);
            // Mai più di quanto chiesto: l'altro non decide quanto si
            // alloca qui.
            blocco.truncate(usize::try_from(chiesti).unwrap_or(usize::MAX));
            let arrivati = u64::try_from(blocco.len()).unwrap_or(u64::MAX);
            byte.extend_from_slice(&blocco);
            letti = letti.saturating_add(arrivati);
            // Meno di quanti chiesti è la fine del file.
            if arrivati < chiesti {
                break;
            }
        }
        Ok(Pezzo {
            byte,
            totale,
            url_finale: None,
        })
    }
}

impl<P: Pezzi> Sorgente for DaLontano<P> {
    fn pezzo(&self, da: u64, quanti: u64) -> Result<Pezzo, AppError> {
        self.leggi(da, quanti, &|| true)
    }

    /// I byte consegnati mentre arrivano: una lettura sola per `quanti` byte
    /// — o più d'una, se superano [`MASSIMO_PEZZO`] — invece di un blocco alla
    /// volta. La versione si controlla sulla testa di ogni lettura, prima che
    /// arrivi un byte: un file cambiato non consegna niente del file nuovo.
    fn pezzo_a_tratti(
        &self,
        da: u64,
        quanti: u64,
        avanti: &dyn Fn() -> bool,
        arriva: &mut dyn FnMut(&[u8], Option<u64>),
    ) -> Result<Option<u64>, AppError> {
        let mut totale = None;
        let mut letti = 0_u64;
        while letti < quanti {
            if !avanti() {
                return Err(AppError::new(ErrorCode::InternalAborted {
                    what: Some("lettura in rete".to_owned()),
                }));
            }
            let chiesti = quanti.saturating_sub(letti).min(MASSIMO_PEZZO);
            let mut di_questa = 0_u64;
            // In una cella: la scrive chi riceve la testa, la legge chi
            // riceve i byte.
            let dimensione = std::cell::Cell::new(0_u64);
            let kbps = Fissata::da_chiedere(&self.fissata, self.kbps);
            let esito = self.pezzi.pezzo_a_tratti_con_qualita(
                self.brano,
                da.saturating_add(letti),
                chiesti,
                kbps,
                avanti,
                &mut |quanto_e_lungo, versione, arrivata_leggera| {
                    Fissata::controlla(
                        &self.fissata,
                        versione,
                        arrivata_leggera,
                        kbps,
                        self.ricordo.as_ref(),
                    )?;
                    dimensione.set(quanto_e_lungo);
                    Ok(())
                },
                &mut |byte| {
                    // Mai più di quanto chiesto: l'altro non decide quanto si
                    // consegna qui.
                    let posto =
                        usize::try_from(chiesti.saturating_sub(di_questa)).unwrap_or(usize::MAX);
                    let buoni = byte.get(..byte.len().min(posto)).unwrap_or(&[]);
                    di_questa = di_questa.saturating_add(u64::try_from(buoni.len()).unwrap_or(0));
                    arriva(buoni, Some(dimensione.get()));
                },
            );
            // Senza causa, come in `leggi`: una causa di rete può dire un
            // indirizzo.
            esito.map_err(|err| AppError::new(err.code().clone()))?;
            totale = Some(dimensione.get());
            letti = letti.saturating_add(di_questa);
            // Meno di quanti chiesti è la fine del file.
            if di_questa < chiesti {
                break;
            }
        }
        Ok(totale)
    }

    fn pezzo_finche(
        &self,
        da: u64,
        quanti: u64,
        avanti: &dyn Fn() -> bool,
    ) -> Result<Pezzo, AppError> {
        self.leggi(da, quanti, avanti)
    }
}

/// La sorgente di una riga di un altro dispositivo, sopra dei pezzi qualunque.
///
/// Per il banco di prova dello streaming (`riproduzione/banco.rs`), che ci
/// mette sotto una linea finta: quel che si misura dev'essere [`DaLontano`]
/// vero, col suo modo di chiedere i blocchi, e non una sua imitazione.
#[cfg(test)]
pub(crate) fn sorgente_di_prova(pezzi: impl Pezzi, brano: i64) -> Box<dyn Sorgente> {
    Box::new(DaLontano {
        pezzi,
        brano,
        fissata: Arc::new(Mutex::new(None)),
        kbps: None,
        ricordo: None,
        _in_volo: None,
    })
}

// ── «Solo Wi-Fi» ────────────────────────────────────────────────────────────

/// La rete di adesso è a consumo. Se il telefono non risponde si dice di no:
/// un ponte rotto non deve togliere la musica, e il sistema stesso avvisa dei
/// dati che corrono.
#[cfg(target_os = "android")]
pub(crate) fn rete_a_consumo() -> bool {
    rymembra_android::sistema::rete_a_consumo().unwrap_or_else(|err| {
        nota!("[lontano] la rete a consumo non si sa: {err}");
        false
    })
}

#[cfg(not(target_os = "android"))]
pub(crate) const fn rete_a_consumo() -> bool {
    false
}

/// Uno scaricamento dall'altro si può fare su questa rete: sui dati mobili
/// solo con «Download con rete mobile» acceso. Vedi il `//!`.
pub(super) fn scaricamenti_permessi(comune: &Comune) -> Result<(), AppError> {
    if !rete_a_consumo()
        || prendi(&comune.vetrina)
            .dati_mobili
            .scarica_con_rete_mobile()
    {
        return Ok(());
    }
    Err(AppError::new(ErrorCode::LontanoReteAConsumo))
}

/// La rete di adesso, per scegliere quale copia di un brano si suona: vedi
/// `rymembra_app::specchio::scelta::scegli_con_la_rete`.
pub(super) fn rete_di_adesso() -> rymembra_app::specchio::scelta::Rete {
    rete_per(rete_a_consumo())
}

/// La regola di [`rete_di_adesso`]: sui dati mobili si ascolta sempre, e la
/// scelta della copia sa che la linea è a consumo — è lì che sceglie la
/// versione leggera. Vedi il `//!`.
pub(super) const fn rete_per(a_consumo: bool) -> rymembra_app::specchio::scelta::Rete {
    use rymembra_app::specchio::scelta::Rete;
    if a_consumo {
        Rete::AConsumo
    } else {
        Rete::Libera
    }
}

thread_local! {
    /// Chi sta eseguendo un gesto che parte dalla finestra: vedi [`ConLaPagina`].
    static DALLA_PAGINA: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// Il filo di chi la tiene sta eseguendo un comando che **la finestra** ha
/// chiesto, e a cui la finestra sa dire che un brano non si apre: `suona`,
/// `radio`, `riprendi`, `alterna`, `prossimo`, `precedente`, `coda_vai`. Lì un
/// brano che non si apre torna come errore, e non si salta
/// (`riproduzione::si_passa_oltre`).
///
/// È un'etichetta sul filo e non un parametro, perché fra il comando e la scelta
/// della copia di un brano ci sono sei funzioni — il gesto sulla coda, la
/// partenza, l'apertura — che non hanno altra ragione di sapere da dove si è
/// partiti. La apre il comando e la chiude la sua fine, anche con un panico;
/// ogni altro filo — tasti, notifica, Android Auto, il preparatore del brano
/// dopo, il filo che riprova a fine brano — non la porta, e per loro il brano
/// che non si apre si salta.
#[derive(Debug)]
pub(crate) struct ConLaPagina {
    prima: bool,
}

impl ConLaPagina {
    /// Da qui, su questo filo, la finestra può rispondere a una domanda.
    pub(crate) fn nuova() -> Self {
        Self {
            prima: DALLA_PAGINA.with(|dentro| dentro.replace(true)),
        }
    }
}

impl Drop for ConLaPagina {
    fn drop(&mut self) {
        DALLA_PAGINA.with(|dentro| dentro.set(self.prima));
    }
}

/// Su questo filo c'è la finestra, che sa dire che un brano non si apre.
pub(crate) fn la_pagina_puo_chiedere() -> bool {
    DALLA_PAGINA.with(std::cell::Cell::get)
}

/// L'estensione di un brano dell'altro, se ha la forma di un'estensione.
pub(super) fn estensione_buona(estensione: &str) -> Option<String> {
    let estensione = estensione
        .trim()
        .trim_start_matches('.')
        .to_ascii_lowercase();
    (!estensione.is_empty()
        && estensione.len() <= 8
        && estensione.bytes().all(|b| b.is_ascii_alphanumeric()))
    .then_some(estensione)
}

/// Una chiave di dispositivo: sessantaquattro cifre esadecimali minuscole.
fn e_una_chiave(chiave: &str) -> bool {
    chiave.len() == 64
        && chiave
            .bytes()
            .all(|c| c.is_ascii_digit() || (b'a'..=b'f').contains(&c))
}

// ── la versione leggera ─────────────────────────────────────────────────────

/// Sopra quanti kbit/s un brano merita la versione leggera.
///
/// Quattrocento: un MP3 a 320 passa già da un relay, e un Opus a 160 ne
/// risparmierebbe la metà al prezzo di una seconda compressione. Un FLAC da CD
/// sta fra settecento e mille, e uno ad alta risoluzione molto sopra.
const PESANTE_KBPS: i64 = 400;

/// Le estensioni di un file senza perdita: pesanti anche senza un bitrate
/// nel catalogo.
const SENZA_PERDITA: [&str; 7] = ["flac", "wav", "aiff", "aif", "ape", "wv", "alac"];

/// Quanto pesa il file di un brano dell'altro, per scegliere la qualità da
/// chiedere: i dati della riga, senza aprire niente.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct PesoDelFile {
    /// Il bitrate del catalogo, se c'è.
    kbps: Option<i64>,
    /// L'estensione è di un formato senza perdita.
    senza_perdita: bool,
    /// Un pezzo d'immagine CD: si suona come pezzo dell'immagine intera, e la
    /// versione leggera è di un brano solo. Mai leggero.
    d_immagine: bool,
}

impl PesoDelFile {
    /// Il peso di un file dalla sua estensione, dal bitrate del catalogo e
    /// dall'essere un pezzo d'immagine CD.
    pub(crate) fn di(estensione: &str, kbps: Option<i64>, d_immagine: bool) -> Self {
        Self {
            kbps,
            senza_perdita: SENZA_PERDITA
                .iter()
                .any(|senza| estensione.eq_ignore_ascii_case(senza)),
            d_immagine,
        }
    }

    /// Pesante per una linea lenta, per il livello «Automatica»: senza
    /// perdita, o sopra [`PESANTE_KBPS`].
    pub(crate) const fn pesante(self) -> bool {
        if self.d_immagine {
            return false;
        }
        match self.kbps {
            Some(kbps) => kbps > PESANTE_KBPS,
            None => self.senza_perdita,
        }
    }

    /// Più pesante di una copia a `kbps`, con un quarto di margine: un MP3 a
    /// 192 kbit/s non si ricodifica a 160, che toglierebbe qualità per
    /// risparmiare poco.
    pub(crate) fn supera(self, kbps: u32) -> bool {
        if self.d_immagine {
            return false;
        }
        // del_file > kbps × 5/4, senza dividere.
        let soglia = i64::from(kbps).saturating_mul(5);
        self.kbps.map_or(self.senza_perdita, |del_file| {
            del_file.saturating_mul(4) > soglia
        })
    }
}

/// Il bitrate che «Automatica» chiede su una linea lenta: quello della 3.3.0.
const KBPS_AUTOMATICA: u32 = 160;

/// Si chiede all'altro una versione leggera del brano — un Ogg Opus che fa lui,
/// al posto del file —, e a quanti kbit/s? `None` è l'originale.
///
/// # Il difetto che chiude
///
/// Un relay pubblico porta circa un megabit al secondo in tutto, e un FLAC da
/// CD ne chiede altrettanto: nel diario del 1° dicembre, in macchina, la
/// musica si fermava di continuo. Fra due case dietro al NAT del gestore il
/// relay è l'unica strada, e lì un FLAC non passerà mai.
///
/// # La regola, coi livelli di Spotify (3.3.1)
///
/// Vale il livello scelto per la rete di adesso (`dispositivi::Qualita`):
/// - «Originale»: il file, sempre;
/// - «Automatica», di serie: la copia a [`KBPS_AUTOMATICA`] di un file pesante
///   quando l'altro è il relay o si è sui dati mobili, se no il file — quel che
///   faceva la 3.3.0;
/// - un livello fisso: la copia a quei kbit/s, se il file pesa di più
///   ([`PesoDelFile::supera`]).
///
/// È chi ascolta a decidere, all'apertura: la strada si sa adesso, e un salto
/// o un «Riprova» riaprono con la decisione di allora (vedi [`Fissata`]). Chi
/// non sa fare la versione leggera — un dispositivo di prima — manda
/// l'originale, e chi la sa fare solo a 160 — una 3.3.0 — manda quella: le
/// loro teste lo dicono.
pub(crate) fn kbps_da_chiedere(
    file: PesoDelFile,
    livello: Livello,
    via_relay: bool,
    a_consumo: bool,
) -> Option<u32> {
    match livello {
        Livello::Originale => None,
        Livello::Automatica => {
            (file.pesante() && (via_relay || a_consumo)).then_some(KBPS_AUTOMATICA)
        }
        fisso => fisso.kbps().filter(|&kbps| file.supera(kbps)),
    }
}

/// Il nome di un livello nel diario.
const fn nome_del_livello(livello: Livello) -> &'static str {
    match livello {
        Livello::Automatica => "automatica",
        Livello::Bassa => "bassa",
        Livello::Normale => "normale",
        Livello::Alta => "alta",
        Livello::Altissima => "altissima",
        Livello::Originale => "originale",
    }
}

/// La riga di diario della decisione di [`kbps_da_chiedere`], coi suoi
/// motivi: numeri, sì e no, niente del brano.
fn riga_della_decisione(
    file: PesoDelFile,
    livello: Livello,
    via_relay: bool,
    a_consumo: bool,
) -> String {
    let si_no = |vero: bool| if vero { "sì" } else { "no" };
    let chiesta = kbps_da_chiedere(file, livello, via_relay, a_consumo)
        .map_or_else(|| "l'originale".to_owned(), |kbps| format!("{kbps} kbit/s"));
    format!(
        "[lontano] qualità: si chiede {chiesta} livello={} pesante={} relay={} consumo={}",
        nome_del_livello(livello),
        si_no(file.pesante()),
        si_no(via_relay),
        si_no(a_consumo),
    )
}

/// Come si aprono i byte di un brano di un altro dispositivo: la sorgente a
/// blocchi sul nodo, dopo aver guardato «Solo Wi-Fi». Per le voci di Sfoglia e
/// per le righe della libreria unica (`lontano://`), che si aprono allo
/// stesso modo.
///
/// `file` dice quanto pesa il brano, per la qualità da chiedere: vedi
/// [`kbps_da_chiedere`]. Con `cache` (il telefono), i byte passano dalla cache
/// dei brani, con la chiave della versione dell'elenco `versione`: vedi
/// `super::cache`.
pub(super) fn apri_in_rete(
    comune: &Arc<Comune>,
    dispositivo: &str,
    brano: i64,
    file: PesoDelFile,
    versione: &str,
    cache: Option<Arc<CacheLontana>>,
) -> ApriInRete {
    let per_aprire = Arc::clone(comune);
    let chiave = dispositivo.to_owned();
    let versione = versione.to_owned();
    // Fissata alla prima apertura: vedi `DaLontano::fissata`.
    let fissata = Arc::new(Mutex::new(None::<Fissata>));
    // La chiave della cache, scelta alla prima apertura: le altre aperture
    // della voce leggono e scrivono la stessa copia.
    let della_voce = Arc::new(Mutex::new(None::<rymembra_cloud::musica::cache::Chiave>));
    Arc::new(move || {
        let via_relay = per_aprire
            .nodo()
            .and_then(|nodo| nodo.via(&chiave))
            .is_some_and(|(via, _)| via == rymembra_lontano::Via::Relay);
        let a_consumo = rete_a_consumo();
        let livello = prendi(&per_aprire.vetrina).qualita.per(a_consumo);
        let kbps = kbps_da_chiedere(file, livello, via_relay, a_consumo);
        let ricordo = cache.as_ref().map(|cache| {
            ricordo_per_aprire(
                cache,
                &della_voce,
                &fissata,
                &chiave,
                brano,
                kbps,
                &versione,
            )
        });
        // Finché nessuna risposta ha fissato la qualità, la decisione di questa
        // apertura è quella che conta: nel diario, coi suoi quattro motivi.
        // Senza, il giro in macchina del 2 dicembre — un FLAC a 1,8 Mbit/s sui
        // dati mobili, attraverso il relay — non ha detto né se il telefono
        // avesse chiesto la versione leggera né perché no.
        if prendi(&fissata).is_none() {
            nota!(
                "{}",
                riga_della_decisione(file, livello, via_relay, a_consumo)
            );
        }
        // Per il diario: la strada verso quel dispositivo, adesso e mentre il
        // brano suona. Una domanda senza nome — chi la fa non sa né la chiave
        // né l'indirizzo, e nel diario finisce solo «diretta» o «relay».
        let (per_la_strada, della_strada) = (Arc::clone(&per_aprire), chiave.clone());
        crate::riproduzione::misure::annota_la_strada(Arc::new(move || {
            let (via, rtt) = per_la_strada.nodo()?.via(&della_strada)?;
            let nome = match via {
                rymembra_lontano::Via::Diretta => "diretta",
                rymembra_lontano::Via::Relay => "relay",
            };
            Some((nome, u64::try_from(rtt.as_millis()).unwrap_or(u64::MAX)))
        }));
        let sorgente: Box<dyn Sorgente> = Box::new(DaLontano {
            pezzi: ViaNodo {
                comune: Arc::clone(&per_aprire),
                chiave: chiave.clone(),
            },
            brano,
            fissata: Arc::clone(&fissata),
            kbps,
            ricordo: ricordo.clone(),
            _in_volo: Some(InVolo::nuovo(Arc::clone(&per_aprire))),
        });
        Ok(con_la_cache(ricordo, sorgente))
    })
}

// ── gli ascolti ─────────────────────────────────────────────────────────────

/// C'è un ascolto nuovo, fatto qui, di un brano dell'altro: il filo lo manda
/// appena l'altro risponde.
///
/// L'ascolto è già in fila: l'ha scritto `playback::record_play_specchio_e_in_fila`,
/// nella stessa presa e nella stessa transazione della cronologia. Prima era una
/// seconda presa con due secondi di pazienza, e un lotto lungo della libreria
/// faceva perdere l'ascolto (S11-2). Qui resta solo da svegliare il filo.
pub fn ascolto_in_fila(app: &Nucleo) {
    if let Ok(comune) = comune(app) {
        comune.sveglia(Posta::Ascolti);
    }
}

/// C'è un giro di invii in corso.
static POSTINO: AtomicBool = AtomicBool::new(false);

/// Il nome del filo degli ascolti, nel diario dei panici e nella salute dei fili.
const FILO_ASCOLTI: &str = "rymembra-lontano-ascolti";

/// Un invio non è riuscito, o un giro non è partito: il filo riprova al
/// prossimo giro.
static DA_RIPROVARE: AtomicBool = AtomicBool::new(false);

/// Il filo deve riprovare gli invii; lo dice una volta sola.
pub(super) fn da_riprovare() -> bool {
    DA_RIPROVARE.swap(false, Ordering::AcqRel)
}

/// Manda gli ascolti in fila ai dispositivi che rispondono adesso — a `solo`,
/// se è detto. Su un filo suo: il filo del collegamento non aspetta la rete.
pub(super) fn manda_gli_ascolti(app: &Nucleo, comune: &Arc<Comune>, solo: Option<&str>) {
    if comune.nodo().is_none() {
        return;
    }
    let presenti: Vec<String> = match solo {
        Some(chiave) => vec![chiave.to_owned()],
        None => prendi(&comune.presenze).keys().cloned().collect(),
    };
    if presenti.is_empty() {
        return;
    }
    if POSTINO.swap(true, Ordering::AcqRel) {
        DA_RIPROVARE.store(true, Ordering::Release);
        return;
    }
    let app = app.clone();
    let comune = Arc::clone(comune);
    let partito = std::thread::Builder::new()
        .name(FILO_ASCOLTI.to_owned())
        .spawn(move || {
            // La bandiera si abbassa quando il filo finisce comunque finisca: con un
            // panico dentro `manda_a` (un ascolto che il parser o SQLite non si
            // aspettavano) restava alzata, e gli ascolti in coda non partivano più
            // verso nessun pari fino al riavvio (S7-3).
            let _posto =
                crate::disparte::AllaFine::sempre(|| POSTINO.store(false, Ordering::Release));
            for chiave in presenti {
                // Un dispositivo che fa cadere il giro non ferma quelli dopo di lui; e
                // un giro caduto è un invio da riprovare.
                let riuscito =
                    crate::stato::sorvegliato(FILO_ASCOLTI, || manda_a(&app, &comune, &chiave));
                if riuscito != Some(true) {
                    DA_RIPROVARE.store(true, Ordering::Release);
                }
            }
        });
    if let Err(err) = partito {
        nota!("[lontano] il filo degli ascolti non parte: {err}");
        POSTINO.store(false, Ordering::Release);
        DA_RIPROVARE.store(true, Ordering::Release);
    }
}

/// Manda a `chiave` i suoi ascolti in fila, dal più vecchio. `false` se si è
/// fermato prima della fine.
///
/// Solo a un dispositivo ancora collegato, guardato a ogni ascolto: a uno
/// dimenticato non si chiede più niente, e non è un invio da riprovare
/// (reperto R01-5).
fn manda_a(app: &Nucleo, comune: &Comune, chiave: &str) -> bool {
    if !comune.associato(chiave) {
        return true;
    }
    let da_mandare = match in_libreria(app, ATTESA_LIBRERIA, |c| {
        dispositivi::ascolti_da_mandare(c, chiave)
    }) {
        Ok(da_mandare) => da_mandare,
        Err(_) => return false,
    };
    for ascolto in da_mandare {
        if !comune.associato(chiave) {
            return true;
        }
        let Some(nodo) = comune.nodo() else {
            return false;
        };
        let esito = nodo.chiedi(
            chiave,
            Domanda::Ascoltato {
                brano: ascolto.brano,
                quando_ms: ascolto.quando_ms,
                ascoltato_ms: ascolto.ascoltato_ms,
                chiave: ascolto.chiave.clone(),
            },
            ATTESA_ASCOLTO,
        );
        drop(nodo);
        if let Err(err) = esito {
            nota!(
                "[lontano] un ascolto non è arrivato codice={}: si riprova",
                err.code().kind().code()
            );
            return false;
        }
        if let Err(err) = in_libreria(app, ATTESA_LIBRERIA, |c| {
            dispositivi::ascolto_arrivato(c, &ascolto.chiave)
        }) {
            // Resta in fila: rimandato, l'altro lo riconosce dalla chiave.
            nota!(
                "[lontano] un ascolto arrivato non si toglie codice={}",
                err.code().kind().code()
            );
            return false;
        }
    }
    true
}

// ── le copertine ────────────────────────────────────────────────────────────
//
// Di copertine, qui, resta poco: la cartella dove stanno e il modo di toglierle.
// Le copertine di un altro dispositivo non passano più di qui: per le righe della
// libreria unica si chiedono all'altro una volta e si tengono nello store, sotto
// la loro impronta (`specchio::copertina_di_una_riga`). La cartella
// `copertine-lontane` serve adesso alle copertine delle voci di una sessione di
// «Ascolta insieme» (`insieme/su_file.rs`) — che Android serve da una seconda
// radice, `Copertine.kt` — e basta: quel che una versione di prima, con
// «Sfoglia», vi aveva lasciato si toglie una volta all'avvio
// ([`ripulisci_le_copertine_di_prima`]).

/// Dove stanno le copertine lontane: accanto alla cache dei brani del cloud,
/// e per la stessa ragione fuori dai dati che vanno in giro coi profili. La
/// regola è quella di [`crate::cartella_di_cache`]; `None` vuol dire nessuna
/// cache.
pub(crate) fn cartella_copertine(app: &impl ComeNucleo) -> Option<PathBuf> {
    let app = &app.come_nucleo();
    crate::cartella_di_cache(app, "copertine-lontane")
}

/// Toglie dalla cache le copertine di un dispositivo: la sua cartella
/// `copertine-lontane/<dispositivo>/`, quella che «Sfoglia» riempiva.
///
/// Per «Dimentica» e «Dimenticami». Con la libreria unica nessuno ci scrive più,
/// ma una cartella lasciata da prima può esserci ancora, e chi non passa da un
/// cancello — la scheda di ripresa, il fornitore di Android (reperto di F1) — la
/// leggerebbe: dimenticato il dispositivo, non deve più uscirne niente.
pub(crate) fn togli_le_copertine_di(app: &Nucleo, dispositivo: &str) {
    if let Some(cartella) = cartella_copertine(app) {
        togli_la_cartella_di(&cartella, dispositivo);
    }
}

/// [`togli_le_copertine_di`] dentro `cartella`. `true` se c'era e se n'è
/// andata. La chiave dev'essere di 64 cifre esadecimali minuscole, e solo
/// allora diventa un nome di cartella: niente `..`, niente separatori.
fn togli_la_cartella_di(cartella: &Path, dispositivo: &str) -> bool {
    if !e_una_chiave(dispositivo) {
        return false;
    }
    match std::fs::remove_dir_all(cartella.join(dispositivo)) {
        Ok(()) => true,
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => false,
        Err(err) => {
            nota!("[lontano] le copertine di un dispositivo dimenticato non si tolgono: {err}");
            false
        }
    }
}

/// Quel che [`ripulisci_la_cartella`] ha tolto.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
struct Ripulita {
    /// I file piatti.
    file: usize,
    /// Le cartelle intere, coi loro file.
    cartelle: usize,
}

/// Una volta per processo, **all'avvio**: toglie da `copertine-lontane` quel che
/// le versioni di prima vi hanno lasciato e che adesso non serve a nessuno.
///
/// La cartella aveva una cache con la sua potatura, per le copertine di
/// «Sfoglia». Con la libreria unica quelle copertine stanno nello store, la
/// potatura è andata, e nessuno toglieva più i file piatti
/// `<dispositivo>-<impronta>.jpg` della 3.2.1 (fino a 50 MiB), né le cartelle
/// `<dispositivo>/` della versione dopo, né la cartella di zeri — le copertine di
/// una sessione di «Ascolta insieme» — rimasta da un processo morto a metà
/// sessione (`insieme/su_file.rs`). All'avvio non può esserci una sessione, e
/// vale comunque la domanda: con una in corso non si tocca niente
/// ([`si_ripulisce`]).
///
/// Va su un filo suo, per non fermare l'avvio: sono pochi file, ma su un disco
/// lento sono secondi.
pub(crate) fn ripulisci_le_copertine_di_prima(app: &Nucleo) {
    let sessione_in_corso = crate::insieme::ruolo(app) != crate::insieme::Ruolo::Fuori;
    if !si_ripulisce(sessione_in_corso, &RIPULITA) {
        return;
    }
    let Some(cartella) = cartella_copertine(app) else {
        return;
    };
    drop(tauri::async_runtime::spawn_blocking(move || {
        let ripulita = ripulisci_la_cartella(&cartella);
        if ripulita != Ripulita::default() {
            nota!(
                "[lontano] copertine lontane di una versione di prima tolte: {} file, {} cartelle",
                ripulita.file,
                ripulita.cartelle
            );
        }
    }));
}

/// Se [`ripulisci_le_copertine_di_prima`] ha già fatto, o ha rinunciato.
static RIPULITA: AtomicBool = AtomicBool::new(false);

/// Si ripulisce adesso? Una volta per processo, e mai con una sessione in corso:
/// con una sessione non si segna nemmeno fatta, e la prima occasione senza la
/// farà. Pura, per provarla senza un'applicazione.
fn si_ripulisce(sessione_in_corso: bool, fatta: &AtomicBool) -> bool {
    !sessione_in_corso && !fatta.swap(true, Ordering::AcqRel)
}

/// [`ripulisci_le_copertine_di_prima`] dentro `cartella`.
///
/// Toglie **solo** quel che una versione di Rymembra ci ha messo: i file piatti
/// `.jpg` e `.part` — `<dispositivo>-<impronta>.jpg`, `<impronta>.jpg` — e le
/// cartelle col nome di una chiave di dispositivo (64 cifre esadecimali
/// minuscole: quelle dei dispositivi, e quella di zeri delle sessioni). Quel che
/// ha un altro nome resta com'è, e i collegamenti simbolici non si seguono né si
/// toccano: `file_type` non li risolve. Fuori da `cartella` non si esce mai: i
/// nomi sono quelli letti qui, non composti da fuori.
///
/// Una cartella che non c'è non è un guasto. Un file che non si toglie — su
/// Windows, tenuto aperto da qualcuno — si dice nel diario e resta: alla prossima.
fn ripulisci_la_cartella(cartella: &Path) -> Ripulita {
    let mut ripulita = Ripulita::default();
    let Ok(voci) = std::fs::read_dir(cartella) else {
        return ripulita;
    };
    for voce in voci.filter_map(Result::ok) {
        let Ok(tipo) = voce.file_type() else {
            continue;
        };
        let nome = voce.file_name();
        let nome = nome.to_string_lossy();
        let da_togliere = if tipo.is_file() {
            nome.ends_with(".jpg") || nome.ends_with(".part")
        } else {
            tipo.is_dir() && e_una_chiave(&nome)
        };
        if !da_togliere {
            continue;
        }
        let esito = if tipo.is_file() {
            std::fs::remove_file(voce.path())
        } else {
            std::fs::remove_dir_all(voce.path())
        };
        match esito {
            Ok(()) if tipo.is_file() => ripulita.file = ripulita.file.saturating_add(1),
            Ok(()) => ripulita.cartelle = ripulita.cartelle.saturating_add(1),
            Err(err) => nota!("[lontano] una copertina lontana di prima non si toglie: {err}"),
        }
    }
    ripulita
}

#[cfg(test)]
mod prove {
    use std::sync::atomic::AtomicUsize;

    use super::*;

    /// Un file finto in memoria, con la sua versione.
    #[derive(Debug)]
    struct Finto {
        byte: Vec<u8>,
        versione: Mutex<String>,
        richieste: Mutex<Vec<(u64, u64)>>,
    }

    impl Finto {
        fn di(n: usize) -> Self {
            Self {
                byte: (0..n).map(|i| u8::try_from(i % 251).unwrap()).collect(),
                versione: Mutex::new("v1".to_owned()),
                richieste: Mutex::new(Vec::new()),
            }
        }
    }

    impl Pezzi for Arc<Finto> {
        fn pezzo(
            &self,
            _brano: i64,
            da: u64,
            quanti: u64,
            _avanti: &dyn Fn() -> bool,
        ) -> Result<(Vec<u8>, u64, String), AppError> {
            self.richieste.lock().unwrap().push((da, quanti));
            let inizio = usize::try_from(da).unwrap().min(self.byte.len());
            let fine = inizio
                .saturating_add(usize::try_from(quanti).unwrap())
                .min(self.byte.len());
            Ok((
                self.byte[inizio..fine].to_vec(),
                u64::try_from(self.byte.len()).unwrap(),
                self.versione.lock().unwrap().clone(),
            ))
        }
    }

    fn sorgente(finto: &Arc<Finto>) -> DaLontano<Arc<Finto>> {
        DaLontano {
            pezzi: Arc::clone(finto),
            brano: 7,
            fissata: Arc::new(Mutex::new(Some(Fissata {
                versione: "v1".to_owned(),
                leggera: false,
                kbps: None,
            }))),
            kbps: None,
            ricordo: None,
            _in_volo: None,
        }
    }

    /// Un altro dispositivo che non consegna mai: aspetta finché chi chiede
    /// non smette di volere il pezzo, come fa il nodo con una domanda in volo.
    #[derive(Debug, Default)]
    struct Muto {
        lasciate: AtomicUsize,
    }

    impl Pezzi for Arc<Muto> {
        fn pezzo(
            &self,
            _brano: i64,
            _da: u64,
            _quanti: u64,
            avanti: &dyn Fn() -> bool,
        ) -> Result<(Vec<u8>, u64, String), AppError> {
            let fine = std::time::Instant::now() + Duration::from_secs(5);
            while std::time::Instant::now() < fine {
                if !avanti() {
                    self.lasciate.fetch_add(1, Ordering::Relaxed);
                    return Err(AppError::new(ErrorCode::InternalAborted { what: None }));
                }
                std::thread::sleep(Duration::from_millis(2));
            }
            Err(AppError::new(ErrorCode::LontanoIrraggiungibile))
        }
    }

    /// Il difetto: `avanti()` si guardava solo fra un blocco e l'altro, e un
    /// salto chiesto mentre un blocco arrivava a goccia aspettava quel blocco
    /// — fino a venti secondi — prima di poter chiedere il punto nuovo.
    #[test]
    fn un_salto_lascia_anche_il_blocco_in_volo() {
        let muto = Arc::new(Muto::default());
        let sorgente = DaLontano {
            pezzi: Arc::clone(&muto),
            brano: 7,
            fissata: Arc::new(Mutex::new(None)),
            kbps: None,
            ricordo: None,
            _in_volo: None,
        };
        let inizio = std::time::Instant::now();
        let esito = sorgente.pezzo_finche(0, 2 * BLOCCO, &|| {
            inizio.elapsed() < Duration::from_millis(60)
        });
        let passato = inizio.elapsed();
        assert_eq!(
            esito.unwrap_err().code().kind().code(),
            "internal.aborted",
            "un annullo, non un guasto di rete"
        );
        assert!(
            passato < Duration::from_millis(500),
            "il blocco in volo è stato lasciato dopo {passato:?}"
        );
        assert_eq!(muto.lasciate.load(Ordering::Relaxed), 1);
    }

    /// A tratti arrivano gli stessi byte, la versione si fissa e si controlla
    /// come per i blocchi, e un file cambiato non consegna niente di sé.
    #[test]
    fn a_tratti_arrivano_gli_stessi_byte_e_la_versione_si_controlla() {
        let finto = Arc::new(Finto::di(700_000));
        let sorgente = DaLontano {
            pezzi: Arc::clone(&finto),
            brano: 7,
            fissata: Arc::new(Mutex::new(None)),
            kbps: None,
            ricordo: None,
            _in_volo: None,
        };
        let mut byte = Vec::new();
        let totale = sorgente
            .pezzo_a_tratti(100, 600_000, &|| true, &mut |tratto, totale| {
                assert_eq!(totale, Some(700_000));
                byte.extend_from_slice(tratto);
            })
            .unwrap();
        assert_eq!(totale, Some(700_000));
        assert_eq!(byte, finto.byte[100..600_100]);
        assert_eq!(
            finto.richieste.lock().unwrap().as_slice(),
            &[(100, 600_000)],
            "una lettura sola, non un blocco alla volta"
        );
        // In fondo al file ne arrivano meno, e non è un guasto.
        let mut coda = Vec::new();
        sorgente
            .pezzo_a_tratti(699_000, 5_000, &|| true, &mut |tratto, _| {
                coda.extend_from_slice(tratto);
            })
            .unwrap();
        assert_eq!(coda.len(), 1_000);

        // Il file cambia: la lettura dopo lo dice, e non consegna un byte.
        *finto.versione.lock().unwrap() = "v2".to_owned();
        let mut dopo = 0_usize;
        let err = sorgente
            .pezzo_a_tratti(0, 1_000, &|| true, &mut |tratto, _| dopo += tratto.len())
            .unwrap_err();
        assert_eq!(err.code().kind().code(), "lontano.fileCambiato");
        assert_eq!(dopo, 0, "del file nuovo non è arrivato niente");
    }

    /// Una lettura grande va a blocchi, e torna intera.
    #[test]
    fn si_legge_a_blocchi() {
        let finto = Arc::new(Finto::di(700 * 1024));
        let pezzo = sorgente(&finto).pezzo(10, 600 * 1024).unwrap();
        assert_eq!(pezzo.byte.len(), 600 * 1024);
        assert_eq!(pezzo.byte.as_slice(), &finto.byte[10..10 + 600 * 1024]);
        assert_eq!(pezzo.totale, Some(700 * 1024));
        let richieste = finto.richieste.lock().unwrap().clone();
        assert_eq!(richieste.len(), 3);
        assert!(richieste.iter().all(|(_, quanti)| *quanti <= BLOCCO));
    }

    /// La fine del file ferma la lettura senza una richiesta vuota.
    #[test]
    fn la_fine_del_file_non_e_un_guasto() {
        let finto = Arc::new(Finto::di(1000));
        let pezzo = sorgente(&finto).pezzo(900, 1024 * 1024).unwrap();
        assert_eq!(pezzo.byte.len(), 100);
        assert_eq!(finto.richieste.lock().unwrap().len(), 1);
    }

    /// Chi ha smesso di volere i byte non aspetta il blocco dopo.
    #[test]
    fn un_salto_ferma_la_lettura() {
        let finto = Arc::new(Finto::di(2 * 1024 * 1024));
        let chiesti = AtomicUsize::new(0);
        let esito = sorgente(&finto).pezzo_finche(0, 2 * 1024 * 1024, &|| {
            chiesti.fetch_add(1, Ordering::Relaxed) < 1
        });
        assert!(esito.is_err());
        assert_eq!(finto.richieste.lock().unwrap().len(), 1);
    }

    /// Un file cambiato fra un blocco e l'altro non si cuce.
    #[test]
    fn un_file_cambiato_si_dice() {
        let finto = Arc::new(Finto::di(1000));
        *finto.versione.lock().unwrap() = "v2".to_owned();
        let errore = sorgente(&finto).pezzo(0, 100).unwrap_err();
        assert_eq!(
            errore.code().kind(),
            rymembra_domain::errors::ErrorCodeKind::LontanoFileCambiato
        );
    }

    /// La versione dell'elenco può essere vecchia: conta quella del disco,
    /// fissata alla prima lettura e comune alle aperture della voce.
    #[test]
    fn la_versione_si_fissa_alla_prima_lettura() {
        let finto = Arc::new(Finto::di(1000));
        *finto.versione.lock().unwrap() = "v9".to_owned();
        let fissata = Arc::new(Mutex::new(None));
        let apri = || DaLontano {
            pezzi: Arc::clone(&finto),
            brano: 7,
            fissata: Arc::clone(&fissata),
            kbps: None,
            ricordo: None,
            _in_volo: None,
        };
        assert_eq!(apri().pezzo(0, 100).unwrap().byte.len(), 100);
        assert_eq!(
            fissata
                .lock()
                .unwrap()
                .as_ref()
                .map(|fissata| fissata.versione.as_str()),
            Some("v9")
        );
        // Un'altra apertura della stessa voce, dopo un salto: stessa versione.
        assert_eq!(apri().pezzo(500, 100).unwrap().byte.len(), 100);
        // Il file cambia sotto: non si cuce.
        *finto.versione.lock().unwrap() = "v10".to_owned();
        assert_eq!(
            apri().pezzo(600, 100).unwrap_err().code().kind(),
            rymembra_domain::errors::ErrorCodeKind::LontanoFileCambiato
        );
    }

    #[test]
    fn le_estensioni() {
        assert_eq!(estensione_buona("FLAC").as_deref(), Some("flac"));
        assert_eq!(estensione_buona(".mp3").as_deref(), Some("mp3"));
        assert_eq!(estensione_buona(""), None);
        assert_eq!(estensione_buona("a/b"), None);
        assert_eq!(estensione_buona("lunghissima"), None);
    }

    #[test]
    fn una_voce_di_un_dispositivo_dimenticato_non_chiede_piu() {
        // Reperto R01-5: dopo «Dimentica» il brano di quel dispositivo che
        // stava suonando gli chiedeva ancora i pezzi, e `connessione()` gliene
        // riapriva una.
        let (posta, _cassetta) = super::super::filo::nuova_cassetta();
        let comune = Arc::new(Comune::nuovo(posta));
        let chiave = "c".repeat(64);
        comune.ammetti(&chiave, false);
        let voce = ViaNodo {
            comune: Arc::clone(&comune),
            chiave,
        };
        assert_eq!(
            voce.pezzo(1, 0, 1024, &|| true)
                .map_err(|err| err.code().kind()),
            Err(rymembra_domain::errors::ErrorCodeKind::LontanoNonAssociato)
        );
    }

    /// «Dimentica» e «Dimenticami» tolgono la cartella delle copertine del
    /// dispositivo, e solo la sua.
    #[test]
    fn dimenticare_un_dispositivo_toglie_le_sue_copertine_e_solo_quelle() {
        let cartella = std::env::temp_dir().join(format!(
            "rymembra-prova-togli-copertine-{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&cartella);
        let (a, b) = ("a".repeat(64), "b".repeat(64));
        for dispositivo in [&a, &b] {
            let dentro = cartella.join(dispositivo);
            std::fs::create_dir_all(&dentro).unwrap();
            std::fs::write(dentro.join("0123456789abcdef.jpg"), b"x").unwrap();
        }
        std::fs::write(cartella.join("vecchia.jpg"), b"x").unwrap();

        assert!(togli_la_cartella_di(&cartella, &a));
        assert!(!cartella.join(&a).exists(), "le sue copertine se ne vanno");
        assert!(
            cartella.join(&b).join("0123456789abcdef.jpg").exists(),
            "quelle di un altro restano"
        );
        assert!(cartella.join("vecchia.jpg").exists());
        assert!(
            !togli_la_cartella_di(&cartella, &a),
            "due volte è una volta"
        );

        // Una chiave che non è una chiave non diventa un percorso.
        for storta in ["", "..", "../b", &b.to_uppercase(), &"b".repeat(63)] {
            assert!(!togli_la_cartella_di(&cartella, storta), "{storta:?}");
        }
        assert!(cartella.join(&b).exists());
        let _ = std::fs::remove_dir_all(&cartella);
    }

    /// FR2: la cartella `copertine-lontane` non si pota più — la potatura c'era
    /// per le copertine di «Sfoglia» — e quel che le versioni di prima vi hanno
    /// lasciato resta: i file piatti `<dispositivo>-<impronta>.jpg`, le cartelle
    /// `<dispositivo>/` (le copertine delle righe di un altro dispositivo stanno
    /// nello store), e la cartella di zeri delle sessioni di un processo morto.
    /// Si toglie una volta all'avvio, e solo quello: niente di quel che sta fuori
    /// dalla cartella, e niente di quel che nessuna versione ci ha mai messo.
    #[test]
    fn la_cartella_delle_copertine_lontane_si_ripulisce_di_quel_che_ci_hanno_lasciato() {
        let fuori = tempfile::tempdir().unwrap();
        let cartella = fuori.path().join("copertine-lontane");
        let (a, b) = ("a".repeat(64), "b".repeat(64));
        let zeri = "0".repeat(64);
        let impronta = "0123456789abcdef";
        // Quel che c'era: i file piatti di tre forme, le cartelle di due dispositivi, e
        // quella di zeri con una copertina di sessione e un `.part` a metà.
        std::fs::create_dir_all(&cartella).unwrap();
        for nome in [
            format!("{a}-{impronta}.jpg"),
            format!("{impronta}.jpg"),
            format!("{b}-{impronta}.part"),
        ] {
            std::fs::write(cartella.join(nome), b"x").unwrap();
        }
        for dispositivo in [&a, &b, &zeri] {
            let dentro = cartella.join(dispositivo);
            std::fs::create_dir_all(&dentro).unwrap();
            std::fs::write(dentro.join(format!("{impronta}.jpg")), b"x").unwrap();
        }
        std::fs::write(cartella.join(&zeri).join("abc.part"), b"x").unwrap();
        // Quel che nessuna versione ci ha messo, e che non è nostro da togliere.
        std::fs::write(cartella.join("appunti.txt"), b"x").unwrap();
        std::fs::create_dir_all(cartella.join("una-cartella")).unwrap();
        std::fs::write(cartella.join("una-cartella").join("dentro.jpg"), b"x").unwrap();
        let quasi = "c".repeat(63);
        std::fs::create_dir_all(cartella.join(&quasi)).unwrap();
        std::fs::write(cartella.join(&quasi).join("dentro.jpg"), b"x").unwrap();
        // E fuori dalla cartella, accanto a lei e dentro un'altra.
        std::fs::write(fuori.path().join("copertine.jpg"), b"x").unwrap();
        std::fs::create_dir_all(fuori.path().join("altra")).unwrap();
        std::fs::write(
            fuori
                .path()
                .join("altra")
                .join(format!("{a}-{impronta}.jpg")),
            b"x",
        )
        .unwrap();

        let ripulita = ripulisci_la_cartella(&cartella);
        assert_eq!(
            ripulita,
            Ripulita {
                file: 3,
                cartelle: 3
            }
        );

        let rimasti: std::collections::BTreeSet<String> = std::fs::read_dir(&cartella)
            .unwrap()
            .map(|v| v.unwrap().file_name().to_string_lossy().into_owned())
            .collect();
        assert_eq!(
            rimasti,
            [
                "appunti.txt".to_owned(),
                "una-cartella".to_owned(),
                quasi.clone()
            ]
            .into_iter()
            .collect(),
            "resta quel che nessuna versione ci ha messo"
        );
        assert!(cartella.join("una-cartella").join("dentro.jpg").exists());
        assert!(cartella.join(&quasi).join("dentro.jpg").exists());
        assert!(
            fuori.path().join("copertine.jpg").exists(),
            "fuori non si tocca"
        );
        assert!(
            fuori
                .path()
                .join("altra")
                .join(format!("{a}-{impronta}.jpg"))
                .exists(),
            "nemmeno un'altra cartella"
        );

        // Una seconda volta non trova più niente, e una cartella che non c'è non è un guasto.
        assert_eq!(ripulisci_la_cartella(&cartella), Ripulita::default());
        assert_eq!(
            ripulisci_la_cartella(&fuori.path().join("non-c-e")),
            Ripulita::default()
        );
    }

    /// FR2: una volta per processo, e mai con una sessione in corso — le
    /// copertine di «Ascolta insieme» stanno proprio in quella cartella.
    #[test]
    fn la_pulizia_si_fa_una_volta_e_non_con_una_sessione_in_corso() {
        let fatta = AtomicBool::new(false);
        assert!(
            !si_ripulisce(true, &fatta),
            "con una sessione non si tocca niente"
        );
        assert!(
            !fatta.load(Ordering::Acquire),
            "e non si segna fatta: la prima occasione senza sessione la fa"
        );
        assert!(si_ripulisce(false, &fatta), "la prima volta sì");
        assert!(!si_ripulisce(false, &fatta), "poi più");
        assert!(!si_ripulisce(true, &fatta));
    }

    /// Dalla 3.3.1, come su Spotify: sui dati mobili si ascolta sempre, e la
    /// scelta della copia sa solo che la linea è a consumo.
    #[test]
    fn sui_dati_mobili_si_ascolta_sempre() {
        use rymembra_app::specchio::scelta::Rete;
        assert_eq!(rete_per(true), Rete::AConsumo);
        assert_eq!(rete_per(false), Rete::Libera);
    }

    /// L'etichetta «lo sta chiedendo la finestra» sta sul filo di chi la apre, si
    /// richiude anche con un panico, e un'etichetta dentro un'altra non
    /// spegne quella di fuori.
    #[test]
    fn l_etichetta_della_pagina_sta_sul_filo_e_si_richiude() {
        assert!(!la_pagina_puo_chiedere(), "di serie nessuno risponde");
        {
            let _fuori = ConLaPagina::nuova();
            assert!(la_pagina_puo_chiedere());
            {
                let _dentro = ConLaPagina::nuova();
                assert!(la_pagina_puo_chiedere());
            }
            assert!(
                la_pagina_puo_chiedere(),
                "chiudere quella di dentro ha spento quella di fuori"
            );
            // Un altro filo non la eredita.
            let altrove = std::thread::spawn(la_pagina_puo_chiedere)
                .join()
                .expect("il filo finisce");
            assert!(!altrove, "l'etichetta è del filo, non del processo");
        }
        assert!(!la_pagina_puo_chiedere());
        // Con un panico si richiude lo stesso.
        let caduto = std::thread::spawn(|| {
            let _pagina = ConLaPagina::nuova();
            std::panic::resume_unwind(Box::new("caduta di prova"));
        })
        .join();
        assert!(caduto.is_err());
        assert!(!la_pagina_puo_chiedere());
    }

    /// S7-3: il filo degli ascolti libera il suo «posto» — la bandiera `POSTINO` —
    /// anche se cade in un panico (un ascolto che il parser o SQLite non si
    /// aspettavano), e un giro che cade non ferma i dispositivi dopo di lui.
    /// Senza, la bandiera restava alzata: gli ascolti in coda non partivano più
    /// verso nessun pari fino al riavvio.
    #[test]
    fn il_filo_degli_ascolti_libera_il_posto_anche_in_un_panico() {
        let sorgente = include_str!("sfoglia.rs");
        let sorgente = sorgente
            .split("\n#[cfg(test)]\nmod prove")
            .next()
            .unwrap_or(sorgente);
        let inizio = sorgente
            .find("pub(super) fn manda_gli_ascolti(")
            .expect("manda_gli_ascolti");
        let resto = &sorgente[inizio..];
        let corpo = &resto[..resto.find("\n}\n").expect("fine")];
        assert!(
            corpo.contains("AllaFine::sempre("),
            "il filo degli ascolti non ha una guardia che libera `POSTINO` in un panico"
        );
        assert!(
            corpo.contains("sorvegliato("),
            "un giro che cade ferma i dispositivi dopo di lui"
        );
    }
    // ── la versione leggera ──

    #[test]
    fn pesante_e_un_file_senza_perdita_o_sopra_i_quattrocento() {
        let pesante =
            |estensione, kbps, d_immagine| PesoDelFile::di(estensione, kbps, d_immagine).pesante();
        assert!(pesante("flac", None, false));
        assert!(pesante("FLAC", None, false));
        assert!(pesante("mp3", Some(900), false));
        assert!(pesante("flac", Some(1000), false));
        assert!(!pesante("mp3", Some(320), false));
        assert!(!pesante("mp3", None, false));
        assert!(!pesante("m4a", None, false));
        // Il bitrate del catalogo vince sull'estensione.
        assert!(!pesante("flac", Some(380), false));
        // Un pezzo d'immagine CD si suona dall'immagine: mai leggero.
        assert!(!pesante("flac", Some(1000), true));
    }

    #[test]
    fn automatica_chiede_la_leggera_solo_su_una_linea_lenta_come_la_3_3_0() {
        let flac = PesoDelFile::di("flac", Some(900), false);
        let mp3 = PesoDelFile::di("mp3", Some(320), false);
        let auto = Livello::Automatica;
        assert_eq!(kbps_da_chiedere(flac, auto, true, false), Some(160));
        assert_eq!(kbps_da_chiedere(flac, auto, false, true), Some(160));
        assert_eq!(kbps_da_chiedere(flac, auto, false, false), None);
        assert_eq!(kbps_da_chiedere(mp3, auto, true, true), None);
        // «Originale» è il file su ogni linea: la «sempre originale» di prima.
        assert_eq!(kbps_da_chiedere(flac, Livello::Originale, true, true), None);
    }

    #[test]
    fn un_livello_fisso_chiede_la_sua_copia_se_il_file_pesa_di_piu() {
        let flac = PesoDelFile::di("flac", None, false);
        let mp3_320 = PesoDelFile::di("mp3", Some(320), false);
        let mp3_192 = PesoDelFile::di("mp3", Some(192), false);
        let mp3_senza = PesoDelFile::di("mp3", None, false);
        let cd = PesoDelFile::di("flac", Some(1000), true);
        // Anche in diretta sul Wi-Fi: il livello è una scelta, non la linea.
        assert_eq!(
            kbps_da_chiedere(flac, Livello::Bassa, false, false),
            Some(64)
        );
        assert_eq!(
            kbps_da_chiedere(mp3_320, Livello::Normale, false, false),
            Some(96)
        );
        assert_eq!(
            kbps_da_chiedere(flac, Livello::Altissima, false, false),
            Some(256)
        );
        // Un MP3 a 320 è già vicino a 256: ricodificarlo toglierebbe qualità
        // per risparmiare un quinto.
        assert_eq!(
            kbps_da_chiedere(mp3_320, Livello::Altissima, true, true),
            None
        );
        // Un quarto di margine: un MP3 a 192 non diventa un Opus a 160.
        assert_eq!(kbps_da_chiedere(mp3_192, Livello::Alta, true, true), None);
        assert_eq!(
            kbps_da_chiedere(mp3_192, Livello::Normale, true, true),
            Some(96)
        );
        // Senza il bitrate di un formato con perdita non si sa: il file.
        assert_eq!(
            kbps_da_chiedere(mp3_senza, Livello::Bassa, true, true),
            None
        );
        assert_eq!(kbps_da_chiedere(cd, Livello::Bassa, true, true), None);
    }

    #[test]
    fn la_riga_della_decisione_dice_livello_e_motivi_e_niente_altro() {
        let flac = PesoDelFile::di("flac", None, false);
        assert_eq!(
            riga_della_decisione(flac, Livello::Automatica, false, true),
            "[lontano] qualità: si chiede 160 kbit/s livello=automatica pesante=sì relay=no \
             consumo=sì"
        );
        assert_eq!(
            riga_della_decisione(flac, Livello::Originale, true, true),
            "[lontano] qualità: si chiede l'originale livello=originale pesante=sì relay=sì \
             consumo=sì"
        );
    }

    /// Un altro dispositivo che sa fare la versione leggera, o no.
    #[derive(Debug)]
    struct ConLeggera {
        sa_farla: AtomicBool,
        chieste: Mutex<Vec<Option<u32>>>,
    }

    impl Pezzi for Arc<ConLeggera> {
        fn pezzo(
            &self,
            brano: i64,
            da: u64,
            quanti: u64,
            avanti: &dyn Fn() -> bool,
        ) -> Result<(Vec<u8>, u64, String), AppError> {
            let (byte, totale, versione, _) =
                self.pezzo_con_qualita(brano, da, quanti, None, avanti)?;
            Ok((byte, totale, versione))
        }

        fn pezzo_con_qualita(
            &self,
            _: i64,
            da: u64,
            quanti: u64,
            kbps: Option<u32>,
            _: &dyn Fn() -> bool,
        ) -> Result<(Vec<u8>, u64, String, bool), AppError> {
            self.chieste.lock().unwrap().push(kbps);
            // Come il server: il bitrate sta nella versione della copia.
            let (totale, versione) = match kbps.filter(|_| self.sa_farla.load(Ordering::Relaxed)) {
                Some(kbps) => (400, format!("leggera-opus{kbps}k-v1")),
                None => (1000, "v1".to_owned()),
            };
            let leggera = totale == 400;
            let fine = da.saturating_add(quanti).min(totale);
            let byte = vec![7; usize::try_from(fine.saturating_sub(da)).unwrap()];
            Ok((byte, totale, versione, leggera))
        }
    }

    fn con_leggera(sa_farla: bool) -> Arc<ConLeggera> {
        Arc::new(ConLeggera {
            sa_farla: AtomicBool::new(sa_farla),
            chieste: Mutex::new(Vec::new()),
        })
    }

    #[test]
    fn la_qualita_della_prima_risposta_vale_per_tutta_la_voce() {
        let altro = con_leggera(true);
        let fissata = Arc::new(Mutex::new(None));
        let apri = |kbps| DaLontano {
            pezzi: Arc::clone(&altro),
            brano: 7,
            fissata: Arc::clone(&fissata),
            kbps,
            ricordo: None,
            _in_volo: None,
        };
        let pezzo = apri(Some(96)).pezzo(0, 100).unwrap();
        assert_eq!(pezzo.totale, Some(400));
        // Riaperta dopo un salto, con la strada diventata diretta o il livello
        // cambiato: si chiede ancora la stessa copia, perché la voce l'ha già.
        assert_eq!(apri(None).pezzo(100, 100).unwrap().totale, Some(400));
        assert_eq!(apri(Some(256)).pezzo(150, 50).unwrap().totale, Some(400));
        assert_eq!(
            altro.chieste.lock().unwrap().as_slice(),
            &[Some(96), Some(96), Some(96)]
        );
        // Se a metà l'altro manda l'originale, è un altro file: non si cuce.
        altro.sa_farla.store(false, Ordering::Relaxed);
        assert_eq!(
            apri(Some(96)).pezzo(200, 100).unwrap_err().code().kind(),
            rymembra_domain::errors::ErrorCodeKind::LontanoFileCambiato
        );
    }

    /// Una voce nuova sullo stesso brano, con la cache: come la apre
    /// `apri_in_rete`.
    fn apri_con_la_cache(
        altro: &Arc<ConLeggera>,
        cache: &Arc<CacheLontana>,
        kbps: Option<u32>,
        versione: &str,
    ) -> Box<dyn Sorgente> {
        let (della_voce, fissata) = (Mutex::new(None), Arc::new(Mutex::new(None)));
        let ricordo = ricordo_per_aprire(cache, &della_voce, &fissata, "pc", 7, kbps, versione);
        let sorgente = Box::new(DaLontano {
            pezzi: Arc::clone(altro),
            brano: 7,
            fissata,
            kbps,
            ricordo: Some(ricordo.clone()),
            _in_volo: None,
        });
        con_la_cache(Some(ricordo), sorgente)
    }

    #[test]
    fn un_brano_sentito_risuona_dalla_cache_senza_chiedere_niente() {
        let cartella = tempfile::tempdir().unwrap();
        let cache = CacheLontana::apri(cartella.path(), || None).unwrap();
        let altro = con_leggera(true);
        let prima = apri_con_la_cache(&altro, &cache, Some(96), "1000-42");
        assert_eq!(prima.pezzo(0, 1000).unwrap().byte.len(), 400);
        let chieste = altro.chieste.lock().unwrap().len();
        // Riaperto sul Wi-Fi, dove si vorrebbe l'originale: c'è la copia
        // completa a 96, e suona quella, senza la rete.
        let dopo = apri_con_la_cache(&altro, &cache, None, "1000-42");
        let pezzo = dopo.pezzo(0, 1000).unwrap();
        assert_eq!((pezzo.byte.len(), pezzo.totale), (400, Some(400)));
        assert_eq!(
            altro.chieste.lock().unwrap().len(),
            chieste,
            "niente alla rete"
        );
    }

    /// Un dispositivo che non risponde: ogni domanda è un guasto.
    #[derive(Debug)]
    struct Spento;

    impl Pezzi for Arc<Spento> {
        fn pezzo(
            &self,
            _: i64,
            _: u64,
            _: u64,
            _: &dyn Fn() -> bool,
        ) -> Result<(Vec<u8>, u64, String), AppError> {
            Err(AppError::new(ErrorCode::LontanoIrraggiungibile))
        }
    }

    #[test]
    fn una_copia_completa_suona_col_dispositivo_spento_letta_come_la_legge_il_lettore() {
        use rymembra_net::flusso::FlussoHttp;
        use std::io::{Read as _, Seek as _, SeekFrom};
        let cartella = tempfile::tempdir().unwrap();
        let cache = CacheLontana::apri(cartella.path(), || None).unwrap();
        let altro = con_leggera(true);
        // Il primo ascolto, intero, letto come lo legge il lettore.
        let mut primo =
            FlussoHttp::da(apri_con_la_cache(&altro, &cache, Some(96), "1000-42")).unwrap();
        let mut sentiti = Vec::new();
        primo.read_to_end(&mut sentiti).unwrap();
        // Il finto, letto a tratti, manda l'originale: quel che conta è che la
        // seconda volta torni lo stesso.
        let lunghezza = u64::try_from(sentiti.len()).unwrap();
        assert!(lunghezza > 0);
        drop(primo);
        // L'ultima scrittura arriva un attimo dopo l'ultimo byte: vedi la prova
        // `un_flusso_dalla_cache_suona_due_volte…` della cache del cloud.
        let mut attesa = 0;
        while !cache.completa("pc", 7, "1000-42") && attesa < 200 {
            std::thread::sleep(Duration::from_millis(10));
            attesa += 1;
        }
        assert!(cache.completa("pc", 7, "1000-42"));
        // Poi il dispositivo non risponde più, e sul Wi-Fi si vorrebbe
        // l'originale: suona la copia completa, ogni volta, senza una domanda.
        let spento = Arc::new(Spento);
        for _ in 0..20 {
            let (della_voce, fissata) = (Mutex::new(None), Arc::new(Mutex::new(None)));
            let ricordo =
                ricordo_per_aprire(&cache, &della_voce, &fissata, "pc", 7, None, "1000-42");
            let sorgente = con_la_cache(
                Some(ricordo.clone()),
                Box::new(DaLontano {
                    pezzi: Arc::clone(&spento),
                    brano: 7,
                    fissata,
                    kbps: None,
                    ricordo: Some(ricordo),
                    _in_volo: None,
                }),
            );
            let mut flusso = FlussoHttp::da(sorgente).unwrap();
            assert_eq!(flusso.lunghezza(), Some(lunghezza));
            let mut letti = Vec::new();
            flusso.read_to_end(&mut letti).unwrap();
            assert_eq!(letti, sentiti);
            assert_eq!(flusso.seek(SeekFrom::End(-10)).unwrap(), lunghezza - 10);
            let mut coda = Vec::new();
            flusso.read_to_end(&mut coda).unwrap();
            assert_eq!(coda.len(), 10);
        }
    }

    #[test]
    fn una_copia_a_meta_di_un_file_cambiato_non_si_cuce() {
        let cartella = tempfile::tempdir().unwrap();
        let cache = CacheLontana::apri(cartella.path(), || None).unwrap();
        let altro = con_leggera(true);
        // La prima volta si ferma a metà: la testa della copia a 96.
        let prima = apri_con_la_cache(&altro, &cache, Some(96), "1000-42");
        assert_eq!(prima.pezzo(0, 100).unwrap().byte.len(), 100);
        drop(prima);
        // Intanto l'altro non sa più fare la leggera (una copia non pronta):
        // la voce nuova parte fissata alla leggera, e l'originale che arriva è
        // un altro file. La copia a metà se ne va, e la riapertura va alla rete.
        altro.sa_farla.store(false, Ordering::Relaxed);
        let dopo = apri_con_la_cache(&altro, &cache, Some(96), "1000-42");
        assert_eq!(
            dopo.pezzo(100, 100).unwrap_err().code().kind(),
            rymembra_domain::errors::ErrorCodeKind::LontanoFileCambiato
        );
        drop(dopo);
        assert!(!cache.completa("pc", 7, "1000-42"));
        let ancora = apri_con_la_cache(&altro, &cache, Some(96), "1000-42");
        let pezzo = ancora.pezzo(0, 2000).unwrap();
        assert_eq!(pezzo.totale, Some(1000), "l'originale, intero");
        assert_eq!(pezzo.byte.len(), 1000);
    }

    #[test]
    fn chi_non_sa_fare_la_leggera_manda_l_originale_e_la_voce_lo_tiene() {
        let altro = con_leggera(false);
        let fissata = Arc::new(Mutex::new(None));
        let apri = |kbps| DaLontano {
            pezzi: Arc::clone(&altro),
            brano: 7,
            fissata: Arc::clone(&fissata),
            kbps,
            ricordo: None,
            _in_volo: None,
        };
        assert_eq!(apri(Some(160)).pezzo(0, 100).unwrap().totale, Some(1000));
        // Fissato l'originale, non lo si chiede più leggero: se l'altro
        // finisse la versione leggera adesso, la voce non cambierebbe file.
        altro.sa_farla.store(true, Ordering::Relaxed);
        assert_eq!(apri(Some(160)).pezzo(100, 100).unwrap().totale, Some(1000));
        assert_eq!(altro.chieste.lock().unwrap().as_slice(), &[Some(160), None]);
    }
}
