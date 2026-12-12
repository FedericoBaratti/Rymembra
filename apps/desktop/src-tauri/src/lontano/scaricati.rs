//! I download come Spotify, dal lato del guscio: tenere in pari le raccolte
//! con «Scarica» acceso.
//!
//! Le regole — quel che scende, quel che se ne va — stanno in
//! [`rymembra_app::scaricati`]. Lo scaricamento è la coda di «Scarica qui»
//! ([`super::scarico`]), coi lavori segnati «per una raccolta»: il file che
//! scrivono si ricorda, e quello di «Scarica qui» no, e non si toglie mai.
//!
//! # Quando
//!
//! Dopo ogni giro riuscito dello specchio (una playlist cambiata, un brano
//! nuovo nell'album, un cuore dato su un altro dispositivo), e subito quando
//! si accende o si spegne «Scarica». Un passo solo alla volta: i giri dei
//! dispositivi girano su fili loro, e due passi insieme metterebbero in coda
//! due volte e toglierebbero due volte.
//!
//! # Quel che non si fa
//!
//! Non si chiede niente a un dispositivo che adesso non risponde, e sul telefono
//! non si mette in coda niente con meno di [`super::cache::SEMPRE_LIBERO`]
//! libero. I guasti — la rete a consumo senza permesso, il nodo spento, nessuna
//! cartella — vanno nel diario col solo codice: il giro dopo riprova.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::UNIX_EPOCH;

use rymembra_app::library::{self, condivisa::BranoRemoto};
use rymembra_app::scaricati::{self, Destino, FileScaricato, RaccoltaScaricata};
use rymembra_app::specchio::scarico::righe_da_scaricare;
use rymembra_domain::errors::{AppError, Domain, ErrorCode, ErrorCodeKind};

use super::filo::leggi_a_parte;
use super::scarico::Fatto;
use super::{in_disparte, scarico};
use crate::errore::Esito;
use crate::nota;
use crate::nucleo::Nucleo;

/// Un passo sta girando.
static IN_CORSO: AtomicBool = AtomicBool::new(false);
/// Qualcuno l'ha chiesto mentre girava: se ne fa un altro.
static ANCORA: AtomicBool = AtomicBool::new(false);
/// L'ultima riga scritta nel diario sulla coda dei download: la stessa, a ogni
/// giro dello specchio (i dati mobili, il disco pieno), si scrive una volta sola.
static ULTIMA_NOTA: std::sync::Mutex<String> = std::sync::Mutex::new(String::new());

/// Quante volte un brano di una raccolta non è sceso, per brano e versione del
/// file: a [`TENTATIVI`] non si rimette più in coda, fino al riavvio o a una
/// versione nuova. Senza, un file che l'altro non può dare (un'estensione
/// rifiutata, una dimensione fuori misura) tornerebbe in coda a ogni giro, con la
/// sua notifica.
static FALLITI: std::sync::Mutex<BTreeMap<(String, i64, String), u32>> =
    std::sync::Mutex::new(BTreeMap::new());

/// Tre tentativi: un dispositivo che cade a metà, due volte, non basta a fermare
/// un brano.
const TENTATIVI: u32 = 3;

/// Un guasto che conta fra i [`TENTATIVI`]: quello che riprovando lo stesso file
/// tornerebbe uguale — un'estensione rifiutata, una dimensione fuori misura, un
/// rifiuto dell'altro.
///
/// Non contano quelli che dicono qualcosa del momento e non del brano: la rete
/// che cade o va a consumo senza permesso, il nodo spento, l'altro che non è più
/// collegato, il file cambiato a metà (ha già una versione nuova), il disco
/// senza il suo GB libero, un annullo. Contati, bastava uscire di casa tre volte
/// a metà di una raccolta lunga perché i brani rimasti non scendessero più fino
/// al riavvio, senza che niente lo dicesse.
fn conta_come_tentativo(err: &AppError) -> bool {
    let kind = err.code().kind();
    kind.domain() != Domain::Net
        && !matches!(
            kind,
            ErrorCodeKind::LontanoIrraggiungibile
                | ErrorCodeKind::LontanoReteAConsumo
                | ErrorCodeKind::LontanoSpento
                | ErrorCodeKind::LontanoNonAssociato
                | ErrorCodeKind::LontanoFileCambiato
                | ErrorCodeKind::FsDiskFull
                | ErrorCodeKind::InternalAborted
        )
}

fn falliti() -> std::sync::MutexGuard<'static, BTreeMap<(String, i64, String), u32>> {
    FALLITI
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

/// Se un brano ha finito i tentativi.
fn lasciato(dispositivo: &str, brano: &BranoRemoto) -> bool {
    falliti()
        .get(&(dispositivo.to_owned(), brano.id, brano.versione.clone()))
        .is_some_and(|n| *n >= TENTATIVI)
}

/// Scrive `riga` nel diario se non è quella di prima. Una riga vuota non si
/// scrive: dice che è tornato tutto a posto, e la prossima uguale si riscrive.
fn nota_se_nuova(riga: String) {
    let mut ultima = ULTIMA_NOTA
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    if *ultima != riga {
        if !riga.is_empty() {
            nota!("{riga}");
        }
        *ultima = riga;
    }
}

/// Tiene in pari le raccolte scaricate: toglie quel che non serve più, e mette
/// in coda quel che manca. Aspetta il disco e il database, non la rete.
pub(crate) fn tieni_in_pari(app: &Nucleo) {
    if IN_CORSO.swap(true, Ordering::SeqCst) {
        ANCORA.store(true, Ordering::SeqCst);
        return;
    }
    let _posto = crate::disparte::AllaFine::sempre(|| IN_CORSO.store(false, Ordering::SeqCst));
    loop {
        ANCORA.store(false, Ordering::SeqCst);
        if let Err(err) = un_passo(app) {
            nota!(
                "[lontano] i download non si tengono in pari codice={}",
                err.code().kind().code()
            );
        }
        if !ANCORA.swap(false, Ordering::SeqCst) {
            break;
        }
    }
}

fn un_passo(app: &Nucleo) -> Result<(), AppError> {
    if !leggi_a_parte(app, scaricati::c_e_qualcosa)? {
        return Ok(());
    }
    togli_quel_che_non_serve(app)?;
    metti_in_coda_quel_che_manca(app)
}

/// La dimensione e la data di modifica di un file, in ms: com'è sul disco.
fn com_e(percorso: &Path) -> Option<(u64, i64)> {
    let dati = std::fs::metadata(percorso).ok()?;
    let modificato = dati
        .modified()
        .ok()?
        .duration_since(UNIX_EPOCH)
        .ok()
        .and_then(|d| i64::try_from(d.as_millis()).ok())?;
    Some((dati.len(), modificato))
}

fn togli_quel_che_non_serve(app: &Nucleo) -> Result<(), AppError> {
    let file = leggi_a_parte(app, scaricati::file_scaricati)?;
    if file.is_empty() {
        return Ok(());
    }
    // Il disco fuori dal database: uno `stat` per file, senza tenere niente.
    let sul_disco: Vec<(FileScaricato, Option<(u64, i64)>)> = file
        .into_iter()
        .map(|f| {
            let com_e = com_e(Path::new(&f.percorso));
            (f, com_e)
        })
        .collect();
    let destini: Vec<(String, Destino)> = leggi_a_parte(app, |c| {
        let tenere = scaricati::gruppi_da_tenere(c)?;
        sul_disco
            .iter()
            .map(|(f, com_e)| {
                Ok((
                    f.percorso.clone(),
                    scaricati::destino(c, &tenere, f, *com_e)?,
                ))
            })
            .collect()
    })?;
    let mut tolti: Vec<String> = Vec::new();
    let mut dimenticati: Vec<String> = Vec::new();
    let mut trattenuti = 0_usize;
    for (percorso, destino) in destini {
        match destino {
            Destino::Tieni => {}
            Destino::Dimentica => dimenticati.push(percorso),
            Destino::Togli => match std::fs::remove_file(&percorso) {
                Ok(()) => tolti.push(percorso),
                // Già andato: è come tolto.
                Err(err) if err.kind() == std::io::ErrorKind::NotFound => tolti.push(percorso),
                // Aperto (su Windows un file che suona non si toglie), o
                // protetto: resta, e il giro dopo riprova.
                Err(_) => trattenuti += 1,
            },
        }
    }
    if tolti.is_empty() && dimenticati.is_empty() {
        if trattenuti > 0 {
            nota!("[lontano] download: {trattenuti} file da togliere non si tolgono adesso");
        }
        return Ok(());
    }
    let stato = app
        .try_state::<crate::stato::Stato>()
        .ok_or_else(|| AppError::new(ErrorCode::InternalAborted { what: None }))?;
    let righe_tolte = crate::stato::con_libreria(&stato, |l| {
        // Le righe dei file tolti se ne vanno subito, con la rimozione di chi
        // conferma: senza, la scelta della copia suonerebbe un file che non c'è.
        // Prima le righe e poi i ricordi: se la rimozione cade, i ricordi
        // restano, e il giro dopo — col file che non c'è più — li dimentica.
        let righe = scaricati::righe_dei_file(&l.connection, &tolti)?;
        let tolte = library::applica_rimozioni(&mut l.connection, &righe)?;
        let mut via = tolti.clone();
        via.extend(dimenticati.iter().cloned());
        scaricati::dimentica(&l.connection, &via)?;
        Ok(tolte)
    })?;
    nota!(
        "[lontano] download: {} file tolti, {righe_tolte} righe, {} dimenticati, {trattenuti} trattenuti",
        tolti.len(),
        dimenticati.len()
    );
    if righe_tolte > 0 {
        app.emetti("scarico:in_libreria", 0_usize);
        app.con_finestra(crate::cartelle::cambiate);
    }
    Ok(())
}

/// C'è posto per scaricare `byte`: sul telefono, scritti quelli, resta almeno
/// [`super::cache::SEMPRE_LIBERO`] libero, come per la cache dei brani.
///
/// Si guarda prima di mettere in coda, con zero, e di nuovo prima di ogni file
/// di una raccolta, col suo peso: guardato solo all'inizio, una raccolta di
/// otto GB su un telefono con uno e mezzo libero scendeva fino all'ultimo byte,
/// e poi era il database a non poter più scrivere.
pub(super) fn c_e_posto(byte: u64) -> bool {
    super::cache::spazio_libero()
        .is_none_or(|libero| libero.saturating_sub(byte) >= super::cache::SEMPRE_LIBERO)
}

fn metti_in_coda_quel_che_manca(app: &Nucleo) -> Result<(), AppError> {
    let righe = leggi_a_parte(app, scaricati::righe_mancanti)?;
    if righe.is_empty() {
        return Ok(());
    }
    if !c_e_posto(0) {
        nota_se_nuova(
            "[lontano] download: dei brani aspettano, ma sul disco c'è meno di un GB libero"
                .to_owned(),
        );
        return Ok(());
    }
    let gruppi: Vec<(String, Vec<BranoRemoto>)> =
        leggi_a_parte(app, |c| righe_da_scaricare(c, &righe))?;
    let raggiungibili = super::specchio::raggiungibili_adesso(app);
    let mut codici: BTreeSet<&'static str> = BTreeSet::new();
    for (dispositivo, brani) in gruppi {
        if !raggiungibili.contains(&dispositivo) {
            continue;
        }
        let brani: Vec<BranoRemoto> = brani
            .into_iter()
            .filter(|b| !lasciato(&dispositivo, b))
            .collect();
        if brani.is_empty() {
            continue;
        }
        if let Err(err) = scarico::accoda_per_raccolta(app, &dispositivo, brani) {
            codici.insert(err.code().kind().code());
        }
    }
    if codici.is_empty() {
        nota_se_nuova(String::new());
    } else {
        let codici: Vec<&str> = codici.into_iter().collect();
        nota_se_nuova(format!(
            "[lontano] download: la coda non parte codice={}",
            codici.join(",")
        ));
    }
    Ok(())
}

/// Un brano della coda è finito: se era per una raccolta e si è scritto, il
/// file si ricorda; se era per «Scarica qui», chi l'ha chiesto lo vuole
/// tenere, e un file già sceso per una raccolta non è più di Rymembra.
///
/// `annullato`: la coda è stata svuotata mentre scendeva, e il suo guasto è
/// quello dell'annullo, non del brano.
pub(super) fn dopo_il_brano(
    app: &Nucleo,
    per_raccolta: bool,
    dispositivo: &str,
    brano: &BranoRemoto,
    esito: &Result<Fatto, AppError>,
    annullato: bool,
) {
    let id_remoto = brano.id;
    let scrittura = match (per_raccolta, esito) {
        (true, Err(err)) => {
            if annullato || !conta_come_tentativo(err) {
                return;
            }
            let mut falliti = falliti();
            let n = falliti
                .entry((dispositivo.to_owned(), id_remoto, brano.versione.clone()))
                .or_insert(0);
            *n = n.saturating_add(1);
            return;
        }
        (true, Ok(Fatto::Scritto(percorso))) => {
            let Some((dimensione, modificato_ms)) = com_e(percorso) else {
                return;
            };
            let file = FileScaricato {
                percorso: percorso.to_string_lossy().into_owned(),
                dispositivo: dispositivo.to_owned(),
                id_remoto,
                dimensione,
                modificato_ms,
            };
            super::filo::scrivi_in_libreria(app, move |c| {
                scaricati::registra(c, &file, crate::stato::adesso_ms())
            })
        }
        (false, Ok(_)) => super::filo::scrivi_in_libreria(app, |c| {
            scaricati::dimentica_il_brano(c, dispositivo, id_remoto).map(|_| ())
        }),
        _ => return,
    };
    if let Err(err) = scrittura {
        nota!(
            "[lontano] download: un file sceso non si ricorda codice={}",
            err.code().kind().code()
        );
    }
}

/// Le raccolte con «Scarica» acceso, per i tasti delle loro pagine.
#[tauri::command]
pub async fn raccolte_scaricate(app: Nucleo) -> Esito<Vec<RaccoltaScaricata>> {
    in_disparte(move || leggi_a_parte(&app, scaricati::scaricate)).await
}

/// Accende o spegne «Scarica» su una raccolta, e la tiene subito in pari: i
/// brani che mancano vanno in coda, o i file che non servono più se ne vanno.
///
/// # Errori
///
/// Quelli di [`scaricati::accendi`] e [`scaricati::spegni`].
#[tauri::command]
pub async fn raccolta_scarica(
    app: Nucleo,
    tipo: String,
    chiave: String,
    accesa: bool,
) -> Esito<Vec<RaccoltaScaricata>> {
    in_disparte(move || {
        super::filo::scrivi_in_libreria(&app, |c| {
            if accesa {
                scaricati::accendi(c, &tipo, &chiave, crate::stato::adesso_ms())
            } else {
                scaricati::spegni(c, &tipo, &chiave).map(|_| ())
            }
        })?;
        let raccolte = leggi_a_parte(&app, scaricati::scaricate)?;
        let per_il_filo = app.clone();
        let partito = std::thread::Builder::new()
            .name("rymembra-download".to_owned())
            .spawn(move || tieni_in_pari(&per_il_filo));
        if let Err(err) = partito {
            nota!("[lontano] download: il filo non parte: {err}");
        }
        Ok(raccolte)
    })
    .await
}
