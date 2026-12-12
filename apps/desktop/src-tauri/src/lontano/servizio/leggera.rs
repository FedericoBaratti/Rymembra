//! La versione leggera di un brano: la fa chi lo possiede, per chi lo ascolta
//! su una linea lenta.
//!
//! # Il difetto che chiude
//!
//! Un relay pubblico porta circa un megabit al secondo in tutto, e un FLAC da
//! CD ne chiede altrettanto: nel diario del telefono del 1° dicembre la musica,
//! in macchina, si fermava di continuo. Fra una casa dietro al NAT del gestore
//! e un PC in un'altra rete il relay è l'unica strada: lì un FLAC non passa.
//!
//! # Cosa si fa
//!
//! Chi ascolta lo chiede (`Domanda::Leggi { leggera: true, kbps }`, vedi
//! `sfoglia::kbps_da_chiedere`). Qui il brano si decodifica e si ricodifica
//! tutto in un Ogg Opus al bitrate chiesto — uno dei livelli di
//! `rymembra_play::leggera::BITRATI_KBPS`, 160 kbit/s se chi chiede è di
//! prima —, in una cartella di cache, e se ne servono i pezzi come quelli del
//! file. Il bitrate è nel nome della copia e nella sua versione: due livelli
//! dello stesso brano sono due copie. La copia
//! ha la sua versione e la sua lunghezza, e la testa della risposta dice che è
//! leggera: chi ascolta la fissa alla prima risposta e la tiene fino in fondo.
//!
//! # Perché intera, prima della prima risposta
//!
//! Perché chi ascolta deve sapere la lunghezza alla prima risposta, e il
//! lettore Ogg all'apertura legge la fine del file per sapere quanto dura. Una
//! copia fatta a pezzi, mentre la si serve, non avrebbe né l'una né l'altra.
//! Un brano di quattro minuti si fa in qualche secondo; uno oltre
//! [`DURATA_MASSIMA_MS`] non si fa.
//!
//! # Quando non si fa in tempo
//!
//! La prima domanda aspetta la copia al più [`ATTESA`]. Se non è pronta si
//! manda l'originale, come farebbe un dispositivo di prima: chi ascolta lo
//! legge dalla testa e tiene l'originale per tutto il brano. La copia intanto
//! si finisce, e il prossimo ascolto la trova. Un brano che non si riesce a
//! copiare — un file rotto — non si ritenta fino al prossimo avvio.
//!
//! Nel diario, una riga per apertura: si manda la copia, o l'originale col suo
//! motivo ([`Originale`]).
//!
//! # Anche per «Ascolta insieme»
//!
//! Chi segue una sessione via internet chiede la copia del file servito sotto
//! un gettone (`rymembra_insieme::Copiatore`, [`pezzo_per_insieme`]): stessa
//! cache, stessi nomi, stessa attesa, a 160 kbit/s. Un brano ascoltato nei due
//! modi si copia una volta sola. La copia ha i campioni dell'originale allo
//! stesso posto, anche dopo un salto (`rymembra_play::leggera`, la prova
//! `dopo_un_salto_la_copia_e_allineata_all_originale`): chi ospita suona il
//! file e chi segue la copia, e restano insieme.
//!
//! # La cache
//!
//! Una cartella locale (`versioni-leggere`), un file per brano e versione del
//! file, col nome dall'impronta di quei due: il nome non dice niente del
//! brano. Sopra [`TETTO`] si buttano le copie usate meno di recente.

use std::collections::{HashMap, HashSet};
use std::fs::{self, File};
use std::io::{BufWriter, Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Condvar, Mutex, PoisonError};
use std::time::{Duration, Instant, SystemTime};

use rymembra_app::library::condivisa::{self, FileCondiviso};
use rymembra_app::playback::{self, Collocazione, SchedaSorgente};
use rymembra_domain::errors::{AppError, ErrorCode};
use rymembra_lontano::Risposta;
use rymembra_lontano::protocollo::MASSIMO_PEZZO;

use super::{cambiato, come_sta, leggi_la_libreria};
use crate::nota;
use crate::nucleo::Nucleo;

/// Il nome della cartella di cache.
const CARTELLA: &str = "versioni-leggere";

/// Quanto la prima domanda aspetta la copia, prima di mandare l'originale.
///
/// Otto secondi: chi ascolta dà quindici secondi all'apertura di un brano, e
/// dopo questi deve ancora arrivare il primo pezzo. Un brano di quattro minuti
/// si copia in meno.
const ATTESA: Duration = Duration::from_secs(8);

/// Oltre questa durata la copia non si fa: un brano da un'ora sono minuti di
/// lavoro, e chi aspetta ha già avuto l'originale.
const DURATA_MASSIMA_MS: i64 = 30 * 60 * 1000;

/// Quanto può pesare la cartella. Un brano di quattro minuti a 160 kbit/s
/// sono meno di cinque megabyte: mezzo gigabyte è un centinaio di brani.
const TETTO: u64 = 512 * 1024 * 1024;

/// Quante copie si fanno insieme: quella del brano che si ascolta e quella del
/// brano dopo, che chi ascolta apre prima della fine.
const LAVORI_INSIEME: usize = 2;

/// Una copia a metà più vecchia di così è di una sessione caduta, e si butta.
const PARZIALE_ORFANA: Duration = Duration::from_secs(60 * 60);

/// Perché, a chi ha chiesto la versione leggera, si manda l'originale.
///
/// Per il diario: prima queste strade tornavano tutte un `None` muto, e dopo il
/// giro in macchina del 2 dicembre il PC non poteva dire se la domanda non gli
/// fosse arrivata o se l'avesse lasciata cadere lui.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Originale {
    /// Non è un file di qui: un catalogo, o un pezzo d'immagine CD.
    NonUnFile,
    /// Una durata che non si sa, o oltre [`DURATA_MASSIMA_MS`].
    Durata,
    /// Nessuna cartella di cache.
    Cartella,
    /// La copia non è riuscita, adesso o prima in questa sessione.
    NonRiuscita,
    /// Il filo della copia non è partito.
    NonPartita,
    /// La copia non è pronta in [`ATTESA`]: si finisce, e la trova il
    /// prossimo ascolto.
    NonPronta,
    /// La copia c'era, ma non si è letta: la cache si è potata nel frattempo.
    Illeggibile,
    /// «Ascolta insieme»: il file non è più quello del gettone. L'originale lo
    /// rifiuta con `insieme.fileCambiato`.
    Cambiato,
    /// «Ascolta insieme»: la libreria non ha risposto.
    Libreria,
}

impl Originale {
    /// Il codice nel diario.
    pub(super) const fn codice(self) -> &'static str {
        match self {
            Self::NonUnFile => "non_un_file",
            Self::Durata => "durata",
            Self::Cartella => "cartella",
            Self::NonRiuscita => "non_riuscita",
            Self::NonPartita => "non_partita",
            Self::NonPronta => "non_pronta",
            Self::Illeggibile => "illeggibile",
            Self::Cambiato => "cambiato",
            Self::Libreria => "libreria",
        }
    }
}

/// La riga di diario di una domanda di versione leggera: la copia, o
/// l'originale e perché. Una per apertura — la lettura dal byte zero — e non
/// una per pezzo: vedi `servizio::leggi`.
pub(super) fn riga_della_risposta(perche: Option<Originale>) -> String {
    match perche {
        None => "[lontano] versione leggera chiesta: si manda la copia".to_owned(),
        Some(perche) => format!(
            "[lontano] versione leggera chiesta: si manda l'originale motivo={}",
            perche.codice()
        ),
    }
}

/// Un pezzo della versione leggera del brano, se c'è o si fa in tempo; se no,
/// perché si manda l'originale.
///
/// # Errori
///
/// `lontano.fileCambiato` per un brano che non è più condiviso; quelli della
/// libreria. Un guasto della copia non è un errore: è [`Originale`].
pub(super) fn pezzo(
    app: &Nucleo,
    brano: i64,
    da: u64,
    quanti: u64,
    bitrate_bps: i32,
) -> Result<Result<Risposta, Originale>, AppError> {
    let FileCondiviso { percorso, .. } =
        leggi_la_libreria(app, |c| condivisa::file_del_brano(c, brano))?
            .ok_or_else(|| cambiato("il brano non è più condiviso"))?;
    let (dimensione, modificato) = come_sta(&File::open(&percorso).map_err(cambiato)?)?;
    let versione = condivisa::versione(i64::try_from(dimensione).unwrap_or(i64::MAX), modificato);
    let copia = match copia_pronta(app, brano, &versione, bitrate_bps)? {
        Ok(copia) => copia,
        Err(perche) => return Ok(Err(perche)),
    };
    // Sparita fra la domanda e la lettura — la cache si è potata —: si manda
    // l'originale. Chi aveva già fissato la copia se ne accorge dalla versione,
    // e riapre.
    Ok(leggi_la_copia(&copia, da, quanti)
        .map(|(byte, totale)| Risposta::Byte {
            byte,
            totale,
            versione: versione_della_copia(&versione, bitrate_bps),
            leggera: true,
        })
        .map_err(|_| Originale::Illeggibile))
}

/// La copia del brano alla `versione` del suo file: c'è già, o la si fa
/// adesso e la si aspetta al più [`ATTESA`]. Se no, perché.
///
/// # Errori
///
/// Quelli della libreria.
fn copia_pronta(
    app: &Nucleo,
    brano: i64,
    versione: &str,
    bitrate_bps: i32,
) -> Result<Result<PathBuf, Originale>, AppError> {
    let scheda = leggi_la_libreria(app, |c| playback::scheda_sorgente(c, brano))?;
    if let Err(perche) = si_fa(&scheda) {
        return Ok(Err(perche));
    }
    let Some(cartella) = crate::cartella_di_cache(app, CARTELLA) else {
        return Ok(Err(Originale::Cartella));
    };
    let nome = nome_della_copia(brano, versione, bitrate_bps);
    let copia = cartella.join(format!("{nome}.opus"));
    if !copia.is_file()
        && let Err(perche) = aspetta_la_copia(&cartella, &nome, scheda, bitrate_bps)
    {
        return Ok(Err(perche));
    }
    Ok(Ok(copia))
}

/// «Ascolta insieme» via internet: un pezzo della copia del file servito sotto
/// un gettone, a 160 kbit/s, e la sua lunghezza. Vedi il `//!`.
///
/// Il file dev'essere ancora quello del gettone, con la dimensione e la data
/// di quando lo si è dato: un file riscritto avrebbe un'altra copia, e chi
/// segue riceverebbe un'altra musica sotto lo stesso gettone. Se è cambiato si
/// manda l'originale, che lo rifiuta.
pub(super) fn pezzo_per_insieme(
    app: &Nucleo,
    file: &rymembra_insieme::FileServito,
    da: u64,
    quanti: u64,
) -> Result<(Vec<u8>, u64), Originale> {
    let brano = file.brano.ok_or(Originale::NonUnFile)?;
    let (dimensione, modificato) = File::open(&file.percorso)
        .ok()
        .and_then(|aperto| come_sta(&aperto).ok())
        .ok_or(Originale::Cambiato)?;
    if dimensione != file.dimensione || modificato != file.modificato_ms {
        return Err(Originale::Cambiato);
    }
    let versione = condivisa::versione(i64::try_from(dimensione).unwrap_or(i64::MAX), modificato);
    let bitrate = rymembra_play::leggera::BITRATE_BPS;
    let copia = copia_pronta(app, brano, &versione, bitrate).map_err(|_| Originale::Libreria)??;
    leggi_la_copia(&copia, da, quanti).map_err(|_| Originale::Illeggibile)
}

/// Il brano si può copiare: un file intero, di una durata nota e non troppo
/// lunga. Un pezzo d'immagine CD si suona dall'immagine, e chi ascolta non
/// chiede la sua copia; un catalogo non è un file di qui.
fn si_fa(scheda: &SchedaSorgente) -> Result<(), Originale> {
    if !matches!(scheda.collocazione, Collocazione::File(_)) {
        return Err(Originale::NonUnFile);
    }
    if scheda.durata_ms <= 0 || scheda.durata_ms > DURATA_MASSIMA_MS {
        return Err(Originale::Durata);
    }
    Ok(())
}

/// Il nome della copia: l'impronta del formato (col bitrate), del brano e
/// della versione del file. Non dice niente del brano a chi guarda la
/// cartella.
fn nome_della_copia(brano: i64, versione: &str, bitrate_bps: i32) -> String {
    let chiave = format!("{}|{brano}|{versione}", formato(bitrate_bps));
    rymembra_app::backup::impronta(chiave.as_bytes())
        .chars()
        .take(32)
        .collect()
}

/// Il formato delle copie: cambia, e le copie di prima non si riusano più. A
/// 160 kbit/s è quello della 3.3.0, e le sue copie restano buone.
fn formato(bitrate_bps: i32) -> String {
    format!(
        "opus{}k-v{}",
        bitrate_bps.checked_div(1000).unwrap_or(0),
        rymembra_play::leggera::VERSIONE
    )
}

/// La versione che chi ascolta fissa per la copia: diversa da quella del file,
/// perché sono byte diversi, e uguale finché il file, il formato e il bitrate
/// non cambiano.
fn versione_della_copia(versione: &str, bitrate_bps: i32) -> String {
    format!("leggera-{}-{versione}", formato(bitrate_bps))
}

/// Legge `[da, da + quanti)` della copia, al più [`MASSIMO_PEZZO`]. Alla prima
/// lettura la copia si segna usata adesso, per la potatura.
fn leggi_la_copia(copia: &Path, da: u64, quanti: u64) -> std::io::Result<(Vec<u8>, u64)> {
    let mut file = File::open(copia)?;
    let totale = file.metadata()?.len();
    if da == 0 {
        // Il tempo dell'ultima modifica fa da «usata di recente»: chi la pota
        // butta le più vecchie. Se non si riesce non importa.
        if let Ok(scrivibile) = File::options().write(true).open(copia) {
            let _ = scrivibile.set_modified(SystemTime::now());
        }
    }
    if da >= totale {
        return Ok((Vec::new(), totale));
    }
    let quanti = quanti.min(MASSIMO_PEZZO).min(totale.saturating_sub(da));
    file.seek(SeekFrom::Start(da))?;
    let mut byte = Vec::with_capacity(usize::try_from(quanti).unwrap_or(0));
    file.take(quanti).read_to_end(&mut byte)?;
    Ok((byte, totale))
}

// ── i lavori ────────────────────────────────────────────────────────────────

/// Come sta una copia in lavorazione.
#[derive(Debug, Default)]
struct Lavoro {
    /// `None` finché si lavora; poi se è riuscita.
    esito: Mutex<Option<bool>>,
    finito: Condvar,
}

/// Le copie in lavorazione e quelle non riuscite in questa sessione.
#[derive(Debug, Default)]
struct Lavori {
    in_corso: HashMap<String, Arc<Lavoro>>,
    fallite: HashSet<String>,
    /// Quante copie si stanno facendo davvero: vedi [`LAVORI_INSIEME`].
    attive: usize,
}

static LAVORI: Mutex<Option<Lavori>> = Mutex::new(None);

/// Si libera un posto fra le [`LAVORI_INSIEME`].
static POSTO: Condvar = Condvar::new();

fn con_i_lavori<R>(fai: impl FnOnce(&mut Lavori) -> R) -> R {
    let mut lavori = LAVORI.lock().unwrap_or_else(PoisonError::into_inner);
    fai(lavori.get_or_insert_with(Lavori::default))
}

/// Aspetta la copia `nome`, cominciandola se nessuno la sta facendo, al più
/// [`ATTESA`]. `Ok` se è pronta; se no, perché.
fn aspetta_la_copia(
    cartella: &Path,
    nome: &str,
    scheda: SchedaSorgente,
    bitrate_bps: i32,
) -> Result<(), Originale> {
    let lavoro = con_i_lavori(|lavori| {
        if lavori.fallite.contains(nome) {
            return Err(Originale::NonRiuscita);
        }
        if let Some(lavoro) = lavori.in_corso.get(nome) {
            return Ok(Arc::clone(lavoro));
        }
        let lavoro = Arc::new(Lavoro::default());
        lavori.in_corso.insert(nome.to_owned(), Arc::clone(&lavoro));
        let (dove, di_chi, per_il_filo) =
            (cartella.to_path_buf(), nome.to_owned(), Arc::clone(&lavoro));
        let partito = std::thread::Builder::new()
            .name("rymembra-leggera".to_owned())
            .spawn(move || fai_la_copia(&dove, &di_chi, &scheda, bitrate_bps, &per_il_filo));
        if partito.is_err() {
            lavori.in_corso.remove(nome);
            return Err(Originale::NonPartita);
        }
        Ok(lavoro)
    })?;
    let scadenza = Instant::now() + ATTESA;
    let mut esito = lavoro.esito.lock().unwrap_or_else(PoisonError::into_inner);
    loop {
        match *esito {
            Some(true) => return Ok(()),
            Some(false) => return Err(Originale::NonRiuscita),
            None => {}
        }
        let resta = scadenza.saturating_duration_since(Instant::now());
        if resta.is_zero() {
            return Err(Originale::NonPronta);
        }
        esito = lavoro
            .finito
            .wait_timeout(esito, resta)
            .unwrap_or_else(PoisonError::into_inner)
            .0;
    }
}

/// Il filo di una copia: aspetta il suo posto, la fa in un file a parte, la
/// mette al suo nome solo intera, e dice com'è andata a chi aspetta.
fn fai_la_copia(
    cartella: &Path,
    nome: &str,
    scheda: &SchedaSorgente,
    bitrate_bps: i32,
    lavoro: &Lavoro,
) {
    {
        let mut lavori = LAVORI.lock().unwrap_or_else(PoisonError::into_inner);
        loop {
            let tutti = lavori.get_or_insert_with(Lavori::default);
            if tutti.attive < LAVORI_INSIEME {
                tutti.attive = tutti.attive.saturating_add(1);
                break;
            }
            lavori = POSTO.wait(lavori).unwrap_or_else(PoisonError::into_inner);
        }
    }
    let inizio = Instant::now();
    let esito = copia(cartella, nome, scheda, bitrate_bps);
    let riuscita = match &esito {
        Ok((campioni, byte)) => {
            let ms = u64::try_from(inizio.elapsed().as_millis())
                .unwrap_or(u64::MAX)
                .max(1);
            // Quarantotto campioni per millisecondo.
            let durata_ms = campioni.checked_div(48).unwrap_or(0);
            nota!(
                "[lontano] versione leggera pronta ms={ms} durata_s={} kib={} velocita={}x",
                durata_ms.checked_div(1000).unwrap_or(0),
                byte.checked_div(1024).unwrap_or(0),
                durata_ms.checked_div(ms).unwrap_or(0)
            );
            true
        }
        Err(err) => {
            nota!(
                "[lontano] versione leggera non riuscita codice={}",
                err.code().kind().code()
            );
            false
        }
    };
    con_i_lavori(|lavori| {
        lavori.in_corso.remove(nome);
        lavori.attive = lavori.attive.saturating_sub(1);
        if !riuscita {
            lavori.fallite.insert(nome.to_owned());
        }
    });
    POSTO.notify_one();
    *lavoro.esito.lock().unwrap_or_else(PoisonError::into_inner) = Some(riuscita);
    lavoro.finito.notify_all();
    pota(cartella);
}

/// La copia vera: in `<nome>.parziale`, poi rinominata. Torna i campioni a
/// 48 kHz e i byte.
fn copia(
    cartella: &Path,
    nome: &str,
    scheda: &SchedaSorgente,
    bitrate_bps: i32,
) -> Result<(u64, u64), AppError> {
    // Il percorso no: è una cartella di questa macchina, e la riga va nel
    // diario.
    let scrittura = |err: std::io::Error| {
        AppError::new(ErrorCode::FsWriteFailed {
            path: String::new(),
            detail: Some(err.kind().to_string()),
        })
    };
    fs::create_dir_all(cartella).map_err(scrittura)?;
    let parziale = cartella.join(format!("{nome}.parziale"));
    let finale = cartella.join(format!("{nome}.opus"));
    let sorgente = playback::sorgente_da_scheda(&rymembra_app::files::LocalFiles, scheda)?;
    let fatta = (|| {
        let mut scrittore = BufWriter::new(File::create(&parziale).map_err(scrittura)?);
        let fermo = AtomicBool::new(false);
        let trascritta =
            rymembra_play::leggera::trascodifica(sorgente, &mut scrittore, &fermo, bitrate_bps)?;
        scrittore.flush().map_err(scrittura)?;
        let file = scrittore
            .into_inner()
            .map_err(|err| scrittura(err.into_error()))?;
        file.sync_all().map_err(scrittura)?;
        drop(file);
        fs::rename(&parziale, &finale).map_err(scrittura)?;
        Ok((trascritta.campioni_48k, trascritta.byte))
    })();
    if fatta.is_err() {
        let _ = fs::remove_file(&parziale);
    }
    fatta
}

/// Tiene la cartella sotto [`TETTO`], buttando le copie usate meno di
/// recente, e butta le copie a metà rimaste da una sessione caduta. Una copia
/// che non si riesce a buttare — la si sta leggendo — resta.
fn pota(cartella: &Path) {
    let Ok(voci) = fs::read_dir(cartella) else {
        return;
    };
    let mut copie: Vec<(SystemTime, u64, PathBuf)> = Vec::new();
    for voce in voci.flatten() {
        let percorso = voce.path();
        let Ok(metadati) = voce.metadata() else {
            continue;
        };
        let quando = metadati.modified().unwrap_or(SystemTime::UNIX_EPOCH);
        match percorso.extension().and_then(|e| e.to_str()) {
            Some("opus") => copie.push((quando, metadati.len(), percorso)),
            Some("parziale")
                if quando
                    .elapsed()
                    .is_ok_and(|da_quanto| da_quanto > PARZIALE_ORFANA) =>
            {
                let _ = fs::remove_file(&percorso);
            }
            _ => {}
        }
    }
    let mut peso: u64 = copie.iter().map(|(_, byte, _)| *byte).sum();
    if peso <= TETTO {
        return;
    }
    copie.sort_by_key(|(quando, _, _)| *quando);
    for (_, byte, percorso) in copie {
        if peso <= TETTO {
            break;
        }
        if fs::remove_file(&percorso).is_ok() {
            peso = peso.saturating_sub(byte);
        }
    }
}

#[cfg(test)]
mod prove {
    use super::*;

    #[test]
    fn il_nome_della_copia_non_dice_niente_e_cambia_col_file() {
        let b = rymembra_play::leggera::BITRATE_BPS;
        let nome = nome_della_copia(7, "1000-42", b);
        assert_eq!(nome.len(), 32);
        assert!(nome.bytes().all(|c| c.is_ascii_hexdigit()));
        assert_eq!(nome, nome_della_copia(7, "1000-42", b));
        assert_ne!(nome, nome_della_copia(7, "1000-43", b));
        assert_ne!(nome, nome_della_copia(8, "1000-42", b));
        assert_ne!(
            nome,
            nome_della_copia(7, "1000-42", 96_000),
            "un altro livello è un'altra copia"
        );
    }

    #[test]
    fn la_versione_della_copia_non_e_quella_del_file() {
        let copia = versione_della_copia("1000-42", rymembra_play::leggera::BITRATE_BPS);
        assert_ne!(copia, "1000-42");
        assert!(copia.ends_with("-1000-42"));
        assert!(
            copia.starts_with("leggera-opus160k-v"),
            "a 160 è la versione della 3.3.0"
        );
        assert!(versione_della_copia("1000-42", 96_000).starts_with("leggera-opus96k-v"));
    }

    #[test]
    fn la_potatura_butta_le_copie_piu_vecchie_e_le_parziali_orfane() {
        let cartella = tempfile::tempdir().unwrap();
        let scrivi = |nome: &str, byte: usize, secondi_fa: u64| {
            let percorso = cartella.path().join(nome);
            fs::write(&percorso, vec![0_u8; byte]).unwrap();
            let file = File::options().write(true).open(&percorso).unwrap();
            file.set_modified(SystemTime::now() - Duration::from_secs(secondi_fa))
                .unwrap();
        };
        // Sotto il tetto non si tocca niente.
        scrivi("a.opus", 10, 30);
        pota(cartella.path());
        assert!(cartella.path().join("a.opus").exists());
        // Una parziale di due ore fa è orfana; una di un minuto fa no.
        scrivi("vecchia.parziale", 10, 7_200);
        scrivi("nuova.parziale", 10, 60);
        pota(cartella.path());
        assert!(!cartella.path().join("vecchia.parziale").exists());
        assert!(cartella.path().join("nuova.parziale").exists());
    }

    #[test]
    fn la_lettura_della_copia_si_ferma_alla_fine() {
        let cartella = tempfile::tempdir().unwrap();
        let copia = cartella.path().join("x.opus");
        fs::write(&copia, (0..100_u8).collect::<Vec<_>>()).unwrap();
        let (byte, totale) = leggi_la_copia(&copia, 90, 50).unwrap();
        assert_eq!(totale, 100);
        assert_eq!(byte, (90..100_u8).collect::<Vec<_>>());
        let (byte, _) = leggi_la_copia(&copia, 100, 50).unwrap();
        assert!(byte.is_empty());
    }
    /// Un WAV stereo a 44,1 kHz con una sinusoide: passa dal ricampionatore.
    fn un_wav(percorso: &Path, secondi: u32) {
        let frequenza: u32 = 44_100;
        let fotogrammi = frequenza * secondi;
        let dati = fotogrammi * 4;
        let mut byte = Vec::new();
        byte.extend_from_slice(b"RIFF");
        byte.extend_from_slice(&(36 + dati).to_le_bytes());
        byte.extend_from_slice(b"WAVEfmt ");
        byte.extend_from_slice(&16_u32.to_le_bytes());
        byte.extend_from_slice(&1_u16.to_le_bytes());
        byte.extend_from_slice(&2_u16.to_le_bytes());
        byte.extend_from_slice(&frequenza.to_le_bytes());
        byte.extend_from_slice(&(frequenza * 4).to_le_bytes());
        byte.extend_from_slice(&4_u16.to_le_bytes());
        byte.extend_from_slice(&16_u16.to_le_bytes());
        byte.extend_from_slice(b"data");
        byte.extend_from_slice(&dati.to_le_bytes());
        for n in 0..fotogrammi {
            let t = f64::from(n) / f64::from(frequenza);
            let v = (t * 440.0 * std::f64::consts::TAU).sin() * 8_000.0;
            #[expect(clippy::cast_possible_truncation, reason = "un campione di prova")]
            let campione = v as i16;
            byte.extend_from_slice(&campione.to_le_bytes());
            byte.extend_from_slice(&campione.to_le_bytes());
        }
        fs::write(percorso, byte).unwrap();
    }

    fn scheda(percorso: &Path, durata_ms: i64) -> SchedaSorgente {
        SchedaSorgente {
            track_id: 1,
            collocazione: Collocazione::File(percorso.to_string_lossy().into_owned()),
            durata_ms,
            replaygain_db: None,
            picco: None,
        }
    }

    #[test]
    fn si_copia_solo_un_file_intero_di_durata_nota_e_non_troppo_lunga() {
        let file = scheda(Path::new("C:/m/a.flac"), 180_000);
        assert_eq!(si_fa(&file), Ok(()));
        assert_eq!(
            si_fa(&scheda(Path::new("C:/m/a.flac"), 0)),
            Err(Originale::Durata)
        );
        assert_eq!(
            si_fa(&scheda(Path::new("C:/m/a.flac"), DURATA_MASSIMA_MS + 1)),
            Err(Originale::Durata)
        );
        // Un percorso UNC — un NAS — è un file come un altro: i brani del giro
        // in macchina del 2 dicembre stavano lì.
        assert_eq!(
            si_fa(&scheda(Path::new(r"\\nas\musica\a.flac"), 180_000)),
            Ok(())
        );
    }

    #[test]
    fn la_riga_della_risposta_dice_la_copia_o_il_motivo_dell_originale() {
        assert_eq!(
            riga_della_risposta(None),
            "[lontano] versione leggera chiesta: si manda la copia"
        );
        assert_eq!(
            riga_della_risposta(Some(Originale::NonPronta)),
            "[lontano] versione leggera chiesta: si manda l'originale motivo=non_pronta"
        );
    }

    #[test]
    fn la_copia_si_scrive_intera_al_suo_nome_e_si_legge_a_pezzi() {
        let cartella = tempfile::tempdir().unwrap();
        let wav = cartella.path().join("brano.wav");
        un_wav(&wav, 3);
        let copie = cartella.path().join(CARTELLA);
        let (campioni, byte) = copia(
            &copie,
            "prova",
            &scheda(&wav, 3_000),
            rymembra_play::leggera::BITRATE_BPS,
        )
        .unwrap();
        // Tre secondi a 48 kHz, esatti: la copia dura quanto il brano.
        assert_eq!(campioni, 144_000);
        let finale = copie.join("prova.opus");
        assert_eq!(fs::metadata(&finale).unwrap().len(), byte);
        assert!(!copie.join("prova.parziale").exists());
        // Tre secondi di WAV da CD sono 529 kB; la copia, a 160 kbit/s, una
        // sessantina. Meno di un sesto, in ogni caso.
        assert!(byte < 88_000, "{byte} byte");
        let (testa, totale) = leggi_la_copia(&finale, 0, 4).unwrap();
        assert_eq!(testa, b"OggS");
        assert_eq!(totale, byte);
    }

    #[test]
    fn una_copia_che_non_riesce_non_lascia_niente() {
        let cartella = tempfile::tempdir().unwrap();
        let rotto = cartella.path().join("rotto.flac");
        fs::write(&rotto, b"non sono un flac").unwrap();
        let copie = cartella.path().join(CARTELLA);
        assert!(
            copia(
                &copie,
                "rotta",
                &scheda(&rotto, 3_000),
                rymembra_play::leggera::BITRATE_BPS
            )
            .is_err()
        );
        assert!(!copie.join("rotta.opus").exists());
        assert!(!copie.join("rotta.parziale").exists());
    }

    #[test]
    fn chi_aspetta_la_copia_la_trova_e_una_rotta_non_si_ritenta() {
        let cartella = tempfile::tempdir().unwrap();
        let wav = cartella.path().join("brano.wav");
        un_wav(&wav, 2);
        let copie = cartella.path().join(CARTELLA);
        assert_eq!(
            aspetta_la_copia(
                &copie,
                "aspettata-buona",
                scheda(&wav, 2_000),
                rymembra_play::leggera::BITRATE_BPS
            ),
            Ok(())
        );
        assert!(copie.join("aspettata-buona.opus").is_file());

        let rotto = cartella.path().join("rotto.flac");
        fs::write(&rotto, b"non sono un flac").unwrap();
        assert_eq!(
            aspetta_la_copia(
                &copie,
                "aspettata-rotta",
                scheda(&rotto, 2_000),
                rymembra_play::leggera::BITRATE_BPS
            ),
            Err(Originale::NonRiuscita)
        );
        let inizio = Instant::now();
        assert_eq!(
            aspetta_la_copia(
                &copie,
                "aspettata-rotta",
                scheda(&rotto, 2_000),
                rymembra_play::leggera::BITRATE_BPS
            ),
            Err(Originale::NonRiuscita)
        );
        assert!(
            inizio.elapsed() < Duration::from_millis(100),
            "una rotta si ritentava"
        );
    }
}
