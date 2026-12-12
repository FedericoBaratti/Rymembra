//! La cache su disco dei brani degli altri dispositivi (dalla 3.3.1), come
//! Spotify: un brano sentito dal telefono resta sul telefono, e la volta dopo
//! riparte senza la rete — tutto senza la rete, se la copia è completa.
//!
//! Fino alla 3.3.0 non c'era: ogni ascolto richiedeva tutti i byte all'altro,
//! anche il brano sentito un minuto prima, e senza l'altro non suonava niente.
//!
//! # Sopra la cache del cloud
//!
//! È la stessa `rymembra_cloud::musica::cache::Cache` dei brani del cloud,
//! con le sue regole — i byte in fila, le scritture atomiche, «mai un guasto
//! per colpa della cache» —, in una cartella sua e senza misure: il volume
//! e l'impronta di un brano dell'altro li misura chi lo ha (`Cache::
//! senza_misure`). La chiave è la chiave del dispositivo, il brano col
//! livello di qualità chiesto (`7:96`, `7:originale`) e la versione
//! dell'elenco: un file cambiato e riletto dall'altro è un'altra chiave, e un
//! livello è un'altra copia.
//!
//! # Quel che l'elenco non sa
//!
//! La versione dell'elenco viene dal database dell'altro, che può essere
//! indietro rispetto al disco (vedi `DaLontano::fissata`), e la qualità chiesta
//! non è sempre quella che arriva: una copia leggera non pronta in otto
//! secondi, un dispositivo di prima. Una copia a metà cucita coi byte di un
//! altro file suonerebbe rotta. Allora, per ogni chiave, si ricorda quel che
//! l'altro ha servito davvero — la versione e la qualità della prima risposta —
//! in [`FILE_DEI_RICORDI`], **prima** che quei byte arrivino alla cache. La
//! volta dopo la voce parte fissata lì, e una risposta diversa è un file
//! cambiato: la copia si butta, il ricordo con lei, e la voce si riapre dalla
//! rete.
//!
//! Così vale sempre: ci sono byte di una chiave ⇒ c'è il suo ricordo. Un
//! file dei ricordi illeggibile svuota la cache; uno che non si scrive la
//! spegne fino al prossimo avvio.
//!
//! # Il tetto, e lo spazio libero
//!
//! Fino a [`TETTO`], e lasciando sempre [`SEMPRE_LIBERO`] sul disco: a ogni
//! apertura il tetto si abbassa a quel che lo spazio libero permette, e se ne
//! vanno le copie usate meno di recente. Lo spazio libero lo dice Android
//! (`sistema.spazioLibero`).
//!
//! # Solo sul telefono
//!
//! È il telefono che ascolta fuori casa, attraverso il relay o sui dati
//! mobili. Sul PC i brani del telefono passano diretti, come prima.
//!
//! Nel diario si scrivono solo numeri: quanti byte, se completa.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, OnceLock, PoisonError};

use rymembra_cloud::musica::cache::{Cache, Chiave};
use rymembra_domain::errors::AppError;
use rymembra_net::flusso::Sorgente;
use serde::{Deserialize, Serialize};

use crate::nota;
use crate::nucleo::Nucleo;

/// Il tetto: due gigabyte, qualche centinaio di brani in versione leggera.
pub(crate) const TETTO: u64 = 2 * 1024 * 1024 * 1024;

/// Lo spazio che la cache lascia sempre libero sul disco.
pub(crate) const SEMPRE_LIBERO: u64 = 1024 * 1024 * 1024;

/// I ricordi, accanto alla cartella delle copie (che butterebbe un file che
/// non conosce).
const FILE_DEI_RICORDI: &str = "servite.json";

/// La cartella delle copie, dentro quella della cache.
const CARTELLA_DELLE_COPIE: &str = "copie";

/// Oltre tanti ricordi se ne vanno i più vecchi, con le loro copie: il file
/// resta di qualche megabyte.
const RICORDI_MASSIMI: usize = 20_000;

/// Quanti ne restano dopo: un decimo di posto, per non potare a ogni brano.
const RICORDI_DOPO_LA_POTATURA: usize = 18_000;

/// I livelli fra cui cercare una copia completa, dal migliore: `None` è
/// l'originale.
const LIVELLI: [Option<u32>; 5] = [None, Some(256), Some(160), Some(96), Some(64)];

/// Quel che l'altro ha servito davvero per una chiave: la versione e la
/// qualità della prima risposta. Vedi il `//!`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Servita {
    /// La versione nella testa della risposta.
    pub versione: String,
    /// I byte erano della versione leggera.
    pub leggera: bool,
    /// A quanti kbit/s la si era chiesta, se leggera.
    pub kbps: Option<u32>,
}

/// Quel che la scheda «Dispositivi» mostra della cache: i byte usati, e il
/// tetto di adesso (che lo spazio libero può abbassare).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct CacheDeiBrani {
    pub usati: u64,
    pub tetto: u64,
}

/// Il file dei ricordi.
#[derive(Debug, Default, Serialize, Deserialize)]
struct Ricordi {
    /// Il nome della chiave ([`nome`]) → quel che è arrivato, col giro in cui
    /// lo si è scritto: i più vecchi se ne vanno per primi.
    voci: HashMap<String, (Servita, u64)>,
    /// Cresce a ogni ricordo nuovo.
    giro: u64,
}

/// La cache dei brani degli altri dispositivi. Vedi il `//!`.
pub(crate) struct CacheLontana {
    cache: Arc<Cache>,
    ricordi: Mutex<Ricordi>,
    file: PathBuf,
    /// I byte liberi sul disco, se si sanno.
    libero: fn() -> Option<u64>,
    /// I ricordi non si scrivono: la cache resta spenta fino al prossimo avvio.
    spenta: AtomicBool,
}

impl std::fmt::Debug for CacheLontana {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("CacheLontana").finish_non_exhaustive()
    }
}

/// Il nome di una chiave nei ricordi.
fn nome(chiave: &Chiave) -> String {
    format!("{}|{}|{}", chiave.conto, chiave.id, chiave.versione)
}

impl CacheLontana {
    /// Apre la cache in `cartella`, con le copie e i ricordi dell'ultima volta.
    ///
    /// # Errori
    ///
    /// `fs.*` se la cartella non si crea o non si legge.
    pub(crate) fn apri(
        cartella: &Path,
        libero: fn() -> Option<u64>,
    ) -> Result<Arc<Self>, AppError> {
        let cache = Cache::apri(cartella.join(CARTELLA_DELLE_COPIE), TETTO, true)?;
        cache.senza_misure();
        let file = cartella.join(FILE_DEI_RICORDI);
        let ricordi = match std::fs::read(&file) {
            Ok(byte) => serde_json::from_slice::<Ricordi>(&byte).ok(),
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => Some(Ricordi::default()),
            Err(_) => None,
        };
        // Copie senza ricordi non si sa da che file vengano: via tutte.
        let ricordi = match ricordi {
            Some(ricordi) if !ricordi.voci.is_empty() || cache.stato().0 == 0 => ricordi,
            _ => {
                if cache.stato().0 > 0 {
                    nota!("[lontano] cache dei brani senza ricordi: si svuota");
                }
                cache.svuota()?;
                Ricordi::default()
            }
        };
        let cache_lontana = Arc::new(Self {
            cache,
            ricordi: Mutex::new(ricordi),
            file,
            libero,
            spenta: AtomicBool::new(false),
        });
        cache_lontana.fai_posto();
        Ok(cache_lontana)
    }

    /// La chiave di un brano dell'altro, al livello chiesto (`None` è
    /// l'originale) e alla versione dell'elenco.
    pub(crate) fn chiave(
        dispositivo: &str,
        brano: i64,
        kbps: Option<u32>,
        versione: &str,
    ) -> Chiave {
        let livello = kbps.map_or_else(|| "originale".to_owned(), |kbps| kbps.to_string());
        Chiave {
            conto: dispositivo.to_owned(),
            id: format!("{brano}:{livello}"),
            versione: versione.to_owned(),
        }
    }

    /// La chiave da usare per aprire un brano: una copia completa a qualunque
    /// livello, se c'è — prima quella del livello di adesso, poi la migliore —,
    /// che suona senza la rete; se no quella del livello di adesso. Il
    /// secondo valore dice se è completa.
    pub(crate) fn chiave_per_aprire(
        &self,
        dispositivo: &str,
        brano: i64,
        kbps: Option<u32>,
        versione: &str,
    ) -> (Chiave, bool) {
        let di_adesso = Self::chiave(dispositivo, brano, kbps, versione);
        if self.cache.copia_completa(&di_adesso).is_some() {
            return (di_adesso, true);
        }
        LIVELLI
            .iter()
            .filter(|&&livello| livello != kbps)
            .map(|&livello| Self::chiave(dispositivo, brano, livello, versione))
            .find(|chiave| self.cache.copia_completa(chiave).is_some())
            .map_or((di_adesso, false), |completa| (completa, true))
    }

    /// C'è una copia completa del brano, a un livello qualunque.
    pub(crate) fn completa(&self, dispositivo: &str, brano: i64, versione: &str) -> bool {
        LIVELLI.iter().any(|&livello| {
            self.cache
                .copia_completa(&Self::chiave(dispositivo, brano, livello, versione))
                .is_some()
        })
    }

    /// Quel che l'altro aveva servito per questa chiave, se ce ne sono ancora
    /// dei byte: la voce parte fissata lì. Senza byte il ricordo non serve, e
    /// la prima risposta lo riscrive.
    pub(crate) fn servita(&self, chiave: &Chiave) -> Option<Servita> {
        if !self.cache.contiene(chiave) {
            return None;
        }
        self.blocca()
            .voci
            .get(&nome(chiave))
            .map(|(servita, _)| servita.clone())
    }

    /// Ricorda quel che l'altro ha servito per questa chiave. Va chiamata
    /// prima che i byte della risposta arrivino alla cache.
    pub(crate) fn ricorda(&self, chiave: &Chiave, servita: Servita) {
        let mut ricordi = self.blocca();
        ricordi.giro = ricordi.giro.saturating_add(1);
        let giro = ricordi.giro;
        ricordi.voci.insert(nome(chiave), (servita, giro));
        if ricordi.voci.len() > RICORDI_MASSIMI {
            let mut per_eta: Vec<(u64, String)> = ricordi
                .voci
                .iter()
                .map(|(nome, (_, giro))| (*giro, nome.clone()))
                .collect();
            per_eta.sort_unstable();
            let via = ricordi.voci.len().saturating_sub(RICORDI_DOPO_LA_POTATURA);
            for (_, nome) in per_eta.into_iter().take(via) {
                ricordi.voci.remove(&nome);
                if let Some(chiave) = chiave_dal_nome(&nome) {
                    self.cache.scarta(&chiave);
                }
            }
        }
        if let Err(err) = scrivi(&self.file, &ricordi) {
            nota!(
                "[lontano] i ricordi della cache non si scrivono, si spegne: {:?}",
                err.kind()
            );
            self.spenta.store(true, Ordering::Relaxed);
            self.cache.imposta(TETTO, false);
            self.cache.scarta(chiave);
        }
    }

    /// I byte di questa chiave non sono più buoni: la copia se ne va, e il
    /// ricordo con lei.
    pub(crate) fn dimentica(&self, chiave: &Chiave) {
        self.cache.scarta(chiave);
        let mut ricordi = self.blocca();
        if ricordi.voci.remove(&nome(chiave)).is_some() {
            // Se non si scrive resta un ricordo senza byte: non fa danni.
            let _ = scrivi(&self.file, &ricordi);
        }
    }

    /// Un dispositivo dimenticato: via le sue copie, e i loro ricordi. Prima
    /// le copie e poi i ricordi, perché valga sempre «byte ⇒ ricordo». Torna
    /// quante copie se ne sono andate.
    pub(crate) fn togli_dispositivo(&self, dispositivo: &str) -> usize {
        let tolte = self.cache.togli_conto(dispositivo);
        let prefisso = format!("{dispositivo}|");
        let mut ricordi = self.blocca();
        let prima = ricordi.voci.len();
        ricordi.voci.retain(|nome, _| !nome.starts_with(&prefisso));
        if ricordi.voci.len() != prima {
            let _ = scrivi(&self.file, &ricordi);
        }
        tolte
    }

    /// Quanto usa, e il tetto di adesso.
    pub(crate) fn stato(&self) -> CacheDeiBrani {
        self.fai_posto();
        let (usati, tetto, _) = self.cache.stato();
        CacheDeiBrani { usati, tetto }
    }

    /// Butta tutte le copie, e i ricordi con loro.
    ///
    /// # Errori
    ///
    /// `fs.*` se la cartella non si legge.
    pub(crate) fn svuota(&self) -> Result<(), AppError> {
        let mut ricordi = self.blocca();
        self.cache.svuota()?;
        ricordi.voci.clear();
        // Senza ricordi e senza copie: anche se il file non si scrive, alla
        // riapertura i ricordi vecchi non trovano niente da proteggere.
        let _ = scrivi(&self.file, &ricordi);
        Ok(())
    }

    /// Una sorgente che passa da questa cache.
    pub(crate) fn con(&self, chiave: Chiave, sorgente: Box<dyn Sorgente>) -> Box<dyn Sorgente> {
        self.fai_posto();
        Box::new(self.cache.con(Some(chiave), sorgente))
    }

    /// Abbassa il tetto a quel che lo spazio libero permette.
    fn fai_posto(&self) {
        if self.spenta.load(Ordering::Relaxed) {
            return;
        }
        let (usati, _, _) = self.cache.stato();
        self.cache.imposta(tetto_con(usati, (self.libero)()), true);
    }

    fn blocca(&self) -> std::sync::MutexGuard<'_, Ricordi> {
        self.ricordi.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// Il tetto, con `usati` byte in cache e `libero` sul disco: mai oltre
/// [`TETTO`], e sempre [`SEMPRE_LIBERO`] libero.
const fn tetto_con(usati: u64, libero: Option<u64>) -> u64 {
    match libero {
        Some(libero) => {
            let possibile = usati.saturating_add(libero).saturating_sub(SEMPRE_LIBERO);
            if possibile < TETTO { possibile } else { TETTO }
        }
        None => TETTO,
    }
}

/// La chiave di un nome dei ricordi.
fn chiave_dal_nome(nome: &str) -> Option<Chiave> {
    let mut parti = nome.splitn(3, '|');
    Some(Chiave {
        conto: parti.next()?.to_owned(),
        id: parti.next()?.to_owned(),
        versione: parti.next()?.to_owned(),
    })
}

/// Scrive i ricordi: in un file accanto, poi rinominato sopra.
fn scrivi(file: &Path, ricordi: &Ricordi) -> std::io::Result<()> {
    let byte = serde_json::to_vec(ricordi).map_err(std::io::Error::other)?;
    let accanto = file.with_extension("json.nuovo");
    std::fs::write(&accanto, byte)?;
    std::fs::rename(&accanto, file)
}

/// I byte liberi sul disco del telefono.
#[cfg(target_os = "android")]
pub(super) fn spazio_libero() -> Option<u64> {
    rymembra_android::sistema::spazio_libero().ok()
}

#[cfg(not(target_os = "android"))]
pub(super) const fn spazio_libero() -> Option<u64> {
    None
}

/// La cache dei brani degli altri dispositivi, aperta alla prima domanda.
/// `None` sul PC, o se la cartella non c'è.
pub(crate) fn della_app(app: &Nucleo) -> Option<Arc<CacheLontana>> {
    static CACHE: OnceLock<Option<Arc<CacheLontana>>> = OnceLock::new();
    CACHE
        .get_or_init(|| {
            if !cfg!(target_os = "android") {
                return None;
            }
            let cartella = crate::cartella_di_cache(app, "lontano-cache")?;
            match CacheLontana::apri(&cartella, spazio_libero) {
                Ok(cache) => Some(cache),
                Err(err) => {
                    // Il codice e basta: il guasto porta il percorso della cartella.
                    nota!(
                        "[lontano] la cache dei brani non si apre codice={}",
                        err.code().kind().code()
                    );
                    None
                }
            }
        })
        .clone()
}

#[cfg(test)]
mod prove {
    use super::*;
    use rymembra_net::http::Pezzo;

    /// Un brano in memoria.
    #[derive(Debug)]
    struct InMemoria(Vec<u8>);

    impl Sorgente for InMemoria {
        fn pezzo(&self, da: u64, quanti: u64) -> Result<Pezzo, AppError> {
            let inizio = usize::try_from(da).unwrap().min(self.0.len());
            let fine = inizio
                .saturating_add(usize::try_from(quanti).unwrap())
                .min(self.0.len());
            Ok(Pezzo {
                byte: self.0[inizio..fine].to_vec(),
                totale: Some(u64::try_from(self.0.len()).unwrap()),
                url_finale: None,
            })
        }
    }

    fn servita(versione: &str) -> Servita {
        Servita {
            versione: versione.to_owned(),
            leggera: false,
            kbps: None,
        }
    }

    const fn senza_spazio() -> Option<u64> {
        None
    }

    #[test]
    fn la_chiave_porta_il_livello_e_la_versione_dell_elenco() {
        let a = CacheLontana::chiave("pc", 7, Some(96), "1000-42");
        assert_eq!(a.id, "7:96");
        assert_eq!(
            CacheLontana::chiave("pc", 7, None, "1000-42").id,
            "7:originale"
        );
        assert_eq!(chiave_dal_nome(&nome(&a)), Some(a));
    }

    #[test]
    fn il_tetto_lascia_sempre_un_gigabyte_libero() {
        let giga = 1024 * 1024 * 1024;
        assert_eq!(tetto_con(0, None), TETTO);
        assert_eq!(tetto_con(0, Some(10 * giga)), TETTO);
        assert_eq!(tetto_con(0, Some(giga + 500)), 500);
        assert_eq!(tetto_con(300, Some(giga)), 300, "quel che c'è può restare");
        assert_eq!(
            tetto_con(300, Some(512 * 1024 * 1024)),
            0,
            "sotto il gigabyte si butta tutto"
        );
    }

    #[test]
    fn una_copia_completa_si_trova_a_qualunque_livello_e_il_ricordo_resta() {
        let cartella = tempfile::tempdir().unwrap();
        let cache = CacheLontana::apri(cartella.path(), senza_spazio).unwrap();
        let a96 = CacheLontana::chiave("pc", 7, Some(96), "v1");
        cache.ricorda(&a96, servita("leggera-96"));
        let sorgente = cache.con(a96.clone(), Box::new(InMemoria(vec![3; 500])));
        assert_eq!(sorgente.pezzo(0, 1000).unwrap().byte.len(), 500);
        assert!(cache.completa("pc", 7, "v1"));
        assert!(!cache.completa("pc", 7, "v2"), "un'altra versione no");
        // Sul Wi-Fi si vorrebbe l'originale: c'è la copia a 96, e suona quella.
        assert_eq!(
            cache.chiave_per_aprire("pc", 7, None, "v1"),
            (a96.clone(), true)
        );
        assert_eq!(
            cache.chiave_per_aprire("pc", 8, None, "v1"),
            (CacheLontana::chiave("pc", 8, None, "v1"), false)
        );
        assert_eq!(cache.servita(&a96), Some(servita("leggera-96")));
        // Riaperta: copie e ricordi ci sono ancora. Prima si chiude chi la
        // usa, che tiene la cartella.
        drop((sorgente, cache));
        let cache = CacheLontana::apri(cartella.path(), senza_spazio).unwrap();
        assert!(cache.completa("pc", 7, "v1"));
        assert_eq!(cache.servita(&a96), Some(servita("leggera-96")));
        // Dimenticata: niente copia e niente ricordo.
        cache.dimentica(&a96);
        assert!(!cache.completa("pc", 7, "v1"));
        assert_eq!(cache.servita(&a96), None);
    }

    #[test]
    fn dimenticare_un_dispositivo_toglie_solo_le_sue_copie() {
        let cartella = tempfile::tempdir().unwrap();
        let cache = CacheLontana::apri(cartella.path(), senza_spazio).unwrap();
        let (del_pc, del_tablet) = (
            CacheLontana::chiave("pc", 7, None, "v1"),
            CacheLontana::chiave("tablet", 7, None, "v1"),
        );
        for chiave in [&del_pc, &del_tablet] {
            cache.ricorda(chiave, servita("v1"));
            let sorgente = cache.con(chiave.clone(), Box::new(InMemoria(vec![1; 300])));
            sorgente.pezzo(0, 300).unwrap();
        }
        assert_eq!(cache.togli_dispositivo("pc"), 1);
        assert!(!cache.completa("pc", 7, "v1"));
        assert!(cache.completa("tablet", 7, "v1"));
        assert_eq!(cache.servita(&del_pc), None);
        assert_eq!(cache.servita(&del_tablet), Some(servita("v1")));
        assert_eq!(
            cache.togli_dispositivo("pc"),
            0,
            "una seconda volta non c'è niente"
        );
    }

    #[test]
    fn svuota_toglie_copie_e_ricordi() {
        let cartella = tempfile::tempdir().unwrap();
        let cache = CacheLontana::apri(cartella.path(), senza_spazio).unwrap();
        let a = CacheLontana::chiave("pc", 7, None, "v1");
        cache.ricorda(&a, servita("v1"));
        let sorgente = cache.con(a.clone(), Box::new(InMemoria(vec![1; 300])));
        sorgente.pezzo(0, 300).unwrap();
        drop(sorgente);
        assert_eq!(
            cache.stato(),
            CacheDeiBrani {
                usati: 300,
                tetto: TETTO
            }
        );
        cache.svuota().unwrap();
        assert_eq!(cache.stato().usati, 0);
        assert!(!cache.completa("pc", 7, "v1"));
        assert_eq!(cache.servita(&a), None);
        assert_eq!(
            serde_json::to_value(cache.stato()).unwrap(),
            serde_json::json!({ "usati": 0, "tetto": TETTO }),
            "i nomi che la finestra legge"
        );
    }

    #[test]
    fn senza_byte_il_ricordo_non_fissa_niente() {
        let cartella = tempfile::tempdir().unwrap();
        let cache = CacheLontana::apri(cartella.path(), senza_spazio).unwrap();
        let a = CacheLontana::chiave("pc", 7, None, "v1");
        cache.ricorda(&a, servita("v1"));
        assert_eq!(cache.servita(&a), None, "nessun byte da proteggere");
    }

    #[test]
    fn copie_senza_ricordi_o_ricordi_illeggibili_svuotano_la_cache() {
        let cartella = tempfile::tempdir().unwrap();
        let a = CacheLontana::chiave("pc", 7, None, "v1");
        {
            let cache = CacheLontana::apri(cartella.path(), senza_spazio).unwrap();
            cache.ricorda(&a, servita("v1"));
            let sorgente = cache.con(a.clone(), Box::new(InMemoria(vec![1; 300])));
            sorgente.pezzo(0, 300).unwrap();
        }
        std::fs::write(cartella.path().join(FILE_DEI_RICORDI), b"{").unwrap();
        let cache = CacheLontana::apri(cartella.path(), senza_spazio).unwrap();
        assert!(!cache.completa("pc", 7, "v1"), "illeggibili: via le copie");
        let sorgente = cache.con(a.clone(), Box::new(InMemoria(vec![1; 300])));
        sorgente.pezzo(0, 300).unwrap();
        drop((sorgente, cache));
        std::fs::remove_file(cartella.path().join(FILE_DEI_RICORDI)).unwrap();
        let cache = CacheLontana::apri(cartella.path(), senza_spazio).unwrap();
        assert!(!cache.completa("pc", 7, "v1"), "mancanti: via le copie");
    }

    #[test]
    fn senza_spazio_libero_non_si_tiene_niente() {
        const fn pieno() -> Option<u64> {
            Some(512 * 1024 * 1024)
        }
        let cartella = tempfile::tempdir().unwrap();
        let cache = CacheLontana::apri(cartella.path(), pieno).unwrap();
        let a = CacheLontana::chiave("pc", 7, None, "v1");
        cache.ricorda(&a, servita("v1"));
        let sorgente = cache.con(a, Box::new(InMemoria(vec![1; 300])));
        assert_eq!(
            sorgente.pezzo(0, 300).unwrap().byte.len(),
            300,
            "suona lo stesso"
        );
        assert!(!cache.completa("pc", 7, "v1"));
    }
}
