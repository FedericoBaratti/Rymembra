//! I brani di questo PC come voci di sessione: le schede dalla libreria, e i file da mandare
//! in rete letti dal database e dal disco, con una scadenza sola. Il lettore qui non si tocca.

use crate::nucleo::Nucleo;
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};

use rymembra_app::library::TrackSummary;
use rymembra_app::playback::{Collocazione, SchedaSorgente};
use rymembra_domain::errors::{AppError, ErrorCode};
use rymembra_insieme::messaggi::{MASSIMO_AGGIUNTE, MASSIMO_VOCI};

use crate::nota;
use crate::riproduzione::ospiti::{self, Apertura, Registro, SchedaVoce, Voce};
use crate::stato::con_libreria;

/// Un brano di **questo** PC, con quel che serve per mandarlo in rete come
/// voce di sessione: chi ospita per i suoi, chi segue (fase 2) per quelli che
/// aggiunge.
#[derive(Debug, Clone)]
pub struct BranoDiQuesto {
    /// La riga della libreria.
    pub track_id: i64,
    /// Quel che serve a disegnarla.
    pub scheda: SchedaVoce,
    /// Il file, se è un file. `None` per un brano di catalogo.
    pub file: Option<FileDellaVoce>,
    /// Il riferimento, se è un brano di catalogo.
    ///
    /// La forma è `<fonte>:<indirizzo>`, con il nome stabile della fonte
    /// (`internet-archive:https://archive.org/download/…`): la scrive e la
    /// rilegge `riproduzione::flusso`, e chi la riceve la ripassa dalla propria
    /// lista dei cataloghi ammessi. Per la sessione è opaca: va sul filo così
    /// com'è.
    pub riferimento: Option<String>,
    /// L'impronta della copertina nella libreria, se ce n'è una.
    pub copertina: Option<String>,
}

/// Perché una voce non si può mandare: la risposta di [`voci_di_questo`].
///
/// Quattro casi perché sono quattro decisioni diverse per chi la manda: le
/// prime tre non cambiano riprovando, l'ultima sì.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mancanza {
    /// La voce non è un brano della libreria di questo PC: è di un altro, o
    /// è un brano di catalogo di qualcun altro, o il registro non la conosce.
    NonDiQuesto,
    /// La riga non c'è più in libreria: tolta o cancellata da quando è
    /// entrata in coda.
    RigaSparita,
    /// Il file non c'è più dove la riga dice (`NotFound`, che comprende la
    /// cartella sparita): riprovare non serve finché qualcuno non lo rimette.
    FileAssente,
    /// Il disco non ha risposto come si deve — un altro errore, la cartella di
    /// rete che non risponde — o la scadenza del blocco è arrivata prima di
    /// questa voce: riprovare più tardi può bastare.
    Irraggiungibile,
}

/// Il file di un [`BranoDiQuesto`].
#[derive(Debug, Clone)]
pub struct FileDellaVoce {
    /// Il percorso **del file da aprire**: per un brano d'immagine CD
    /// l'immagine, non il `…\Album.cue|03` che lo nomina in tabella.
    pub percorso: PathBuf,
    /// Quanti byte.
    pub dimensione: u64,
    /// L'ultima modifica, ms dall'epoca Unix.
    pub modificato_ms: i64,
    /// L'estensione.
    pub estensione: Option<String>,
    /// Il tratto, per un brano d'immagine CD: inizio e fine in ms.
    pub segmento: Option<(u64, Option<u64>)>,
}

/// Una riga di un gesto di chi ospita che sta solo su un altro dispositivo
/// collegato: una riga della libreria unica senza una copia di qui.
///
/// Chi ospita non la apre da sé — offrirebbe agli altri un file che raggiunge
/// solo attraverso un terzo dispositivo (§4.7) —: la chiede al dispositivo che
/// ce l'ha, se è nella sessione, che la offre come se la aggiungesse lui (vedi
/// `rymembra_insieme::messaggi::Messaggio::RichiestaBrani`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Altrove {
    /// Il posto fra gli id chiesti.
    pub posto: usize,
    /// Il dispositivo, con la sua chiave del collegamento.
    pub dispositivo: String,
    /// La sua chiave di «Ascolta insieme», se l'ha data col QR associandosi:
    /// è quella con cui sta in una sessione. `None` se non l'ha data, o se il
    /// collegamento è stato revocato.
    pub chiave_insieme: Option<String>,
    /// L'id della riga nella sua libreria.
    pub riga: i64,
}

/// Le righe di un gesto di chi ospita, lette dalla libreria e non ancora
/// diventate voci: vedi [`aperture_da_libreria`].
#[derive(Debug, Default)]
pub struct Aperture {
    /// Al posto di ciascun id chiesto: la riga di qui che la voce aprirà, con
    /// la sua scheda. `None` dove la riga non c'è (più), dove l'id non è una
    /// riga della libreria, e dove la riga sta in [`Self::altrove`].
    pub qui: Vec<Option<(i64, SchedaVoce)>>,
    /// Le righe che stanno solo su un altro dispositivo, nell'ordine.
    pub altrove: Vec<Altrove>,
}

/// Chi ospita: le righe di un gesto (`Suona`, `Accoda`, `Dopo`) lette dalla
/// libreria, al più [`MASSIMO_VOCI`]: oltre, la sessione non le potrebbe
/// mandare. Le voci non si creano qui: quelle di qui le crea
/// [`registra_di_qui`], quelle che stanno [altrove](Altrove) le offre il
/// dispositivo che le ha. Così un gesto che non si potrà fare non lascia voci
/// a metà.
///
/// # Errori
///
/// Quelli della libreria.
pub fn aperture_da_libreria(app: &Nucleo, ids: &[i64]) -> Result<Aperture, AppError> {
    let ids = ids.get(..ids.len().min(MASSIMO_VOCI)).unwrap_or_default();
    if !ids.iter().any(|id| ospiti::e_di_libreria(*id)) {
        return Ok(Aperture {
            qui: vec![None; ids.len()],
            altrove: Vec::new(),
        });
    }
    let stato = super::libreria_di(app, "voci di sessione")?;
    con_libreria(&stato, |libreria| {
        righe_da_aprire(&libreria.connection, ids)
    })
}

/// Chi ospita: le voci delle righe di qui di [`Aperture::qui`], al loro posto:
/// la maniglia, o `None` dove non c'era niente da aprire. Il registro si prende
/// qui, mai col database in mano: è un lucchetto foglia.
///
/// # Errori
///
/// `internal.aborted` senza registro.
pub fn registra_di_qui(
    app: &Nucleo,
    qui: Vec<Option<(i64, SchedaVoce)>>,
) -> Result<Vec<Option<i64>>, AppError> {
    ospiti::con_registro(app, |registro| registra_le_voci(registro, qui)).ok_or_else(|| {
        AppError::new(ErrorCode::InternalAborted {
            what: Some("voci di sessione".to_owned()),
        })
    })
}

/// Chi comincia a ospitare: le voci della coda, allineate agli id chiesti —
/// `None` dove la riga non c'è —, e quante righe restano fuori perché stanno
/// solo su un altro dispositivo. Serve a chi deve ritrovare la voce di un
/// posto preciso: il brano corrente, entrando.
///
/// Le righe che stanno altrove restano fuori invece di fermare la sessione:
/// chi le ha non è ancora entrato, e non le può offrire. La coda di prima della
/// sessione le conserva, e all'uscita tornano.
///
/// Una riga di un altro dispositivo che ha una copia di qui entra con **la
/// copia di qui**: è un file di questo PC, e la sessione lo offre e lo conta
/// come qualunque altro (`da_contare` è la riga della copia). Per questo chi
/// cerca la voce di un brano non può confrontare gli id: la voce apre una riga
/// diversa da quella chiesta, e il posto è l'unico dato che non cambia.
pub(super) fn voci_allineate(
    app: &Nucleo,
    ids: &[i64],
) -> Result<(Vec<Option<i64>>, usize), AppError> {
    let aperture = aperture_da_libreria(app, ids)?;
    let fuori = aperture.altrove.len();
    Ok((registra_di_qui(app, aperture.qui)?, fuori))
}

/// Per ogni id chiesto, al suo posto: la riga che la voce aprirà e la sua
/// scheda, o la riga che sta [altrove](Altrove). Vedi [`Aperture`].
///
/// La riga che si apre davvero è quella di qui, se la riga chiesta era di un
/// altro dispositivo con una copia di qui: vedi [`voci_allineate`].
///
/// # Errori
///
/// Quelli della libreria.
pub(super) fn righe_da_aprire(
    connection: &rusqlite::Connection,
    ids: &[i64],
) -> Result<Aperture, AppError> {
    let righe: Vec<i64> = ids
        .iter()
        .copied()
        .filter(|id| ospiti::e_di_libreria(*id))
        .collect();
    let (di_qui, lontane) = le_righe_di_qui(connection, &righe)?;
    let effettive: Vec<i64> = righe
        .iter()
        .filter(|id| !lontane.contains_key(id))
        .map(|id| di_qui.get(id).copied().unwrap_or(*id))
        .collect();
    let schede = leggi_schede(connection, &effettive)?;
    let chiavi = if lontane.is_empty() {
        HashMap::new()
    } else {
        chiavi_insieme_dei_collegati(connection)?
    };
    let mut aperture = Aperture {
        qui: Vec::with_capacity(ids.len()),
        altrove: Vec::new(),
    };
    for (posto, id) in ids.iter().enumerate() {
        if let Some((dispositivo, riga)) = lontane.get(id) {
            aperture.altrove.push(Altrove {
                posto,
                dispositivo: dispositivo.clone(),
                chiave_insieme: chiavi.get(&dispositivo.to_ascii_lowercase()).cloned(),
                riga: *riga,
            });
            aperture.qui.push(None);
            continue;
        }
        let riga = di_qui.get(id).copied().unwrap_or(*id);
        aperture
            .qui
            .push(schede.get(&riga).map(|scheda| (riga, scheda.clone())));
    }
    Ok(aperture)
}

/// I dispositivi collegati e non revocati che, associandosi col QR, hanno dato
/// la loro chiave di «Ascolta insieme»: chiave del collegamento in minuscolo →
/// chiave di «Ascolta insieme».
///
/// # Errori
///
/// Quelli della libreria.
fn chiavi_insieme_dei_collegati(
    connection: &rusqlite::Connection,
) -> Result<HashMap<String, String>, AppError> {
    Ok(rymembra_app::dispositivi::tutti(connection)?
        .into_iter()
        .filter(|d| !d.revocato)
        .filter_map(|d| {
            let insieme = d.chiave_insieme?;
            Some((d.chiave.to_ascii_lowercase(), insieme))
        })
        .collect())
}

/// Le voci di sessione per le righe da aprire, nell'ordine e al posto di ciascuna:
/// la maniglia, o `None` dove non c'era niente da aprire.
pub(super) fn registra_le_voci(
    registro: &mut Registro,
    da_aprire: Vec<Option<(i64, SchedaVoce)>>,
) -> Vec<Option<i64>> {
    da_aprire
        .into_iter()
        .map(|riga| {
            let (riga, scheda) = riga?;
            let uid = registro.nuovo_uid();
            Some(registro.registra(Voce {
                uid,
                proprietario: None,
                scheda,
                apertura: Apertura::Libreria { track_id: riga },
                da_contare: Some(riga),
            }))
        })
        .collect()
}

/// Le righe specchio che stanno solo sul loro dispositivo: `riga specchio →
/// (dispositivo, id là)`. Vedi [`le_righe_di_qui`].
pub(super) type Lontane = HashMap<i64, (String, i64)>;

/// Le righe della libreria unica (`lontano://…`) fra `righe`, divise in due:
/// quelle con una copia di qui, `riga specchio → riga di questo PC`, e quelle
/// che stanno solo sul loro dispositivo, `riga specchio → (dispositivo, id
/// là)`.
///
/// Chi ospita non apre da sé una riga di un altro dispositivo: offrirebbe agli
/// altri `Apertura::Libreria` per un file che raggiunge solo attraverso un
/// terzo dispositivo (§4.7). Il controllo sta sullo schema del percorso: con le
/// righe specchio, che hanno un id positivo, il cancello sulle maniglie non le
/// vedrebbe. Quelle righe le offre il dispositivo che le ha (vedi
/// [`Altrove`]).
///
/// Ma un brano che c'è anche qui — la libreria unica mostra una voce sola, e il
/// suo rappresentante può essere la riga del PC — non è «un brano di un altro
/// dispositivo»: è un file di questa macchina, e entra con quella riga. Una
/// riga specchio di cui non si legge il proprietario non sta in nessuna delle
/// due, e resta fuori come una riga che non c'è.
///
/// # Errori
///
/// Quelli della libreria.
pub(super) fn le_righe_di_qui(
    connection: &rusqlite::Connection,
    righe: &[i64],
) -> Result<(HashMap<i64, i64>, Lontane), AppError> {
    use rymembra_app::specchio::scelta::{copia_di_qui, proprietario_di};
    let specchio = rymembra_app::specchio::archivio::righe_specchio_fra(connection, righe)?;
    let mut di_qui = HashMap::with_capacity(specchio.len());
    let mut lontane = HashMap::new();
    for id in specchio {
        if let Some(copia) = copia_di_qui(connection, id)? {
            di_qui.insert(id, copia);
        } else if let Some((dispositivo, riga)) = proprietario_di(connection, id)?
            && ospiti::e_di_libreria(riga)
        {
            lontane.insert(id, (dispositivo, riga));
        }
    }
    Ok((di_qui, lontane))
}

/// La parte di [`voci_per_un_membro`] che legge il database: per ogni riga, al
/// suo posto, la riga da aprire con la sua scheda, o `None` per una che non
/// entra.
///
/// # Errori
///
/// `insieme.braniAltrui` se il membro non è un dispositivo collegato (o non lo
/// è più); quelli della libreria.
pub(super) fn righe_per_un_membro(
    connection: &rusqlite::Connection,
    righe: &[i64],
    chiave_del_membro: &str,
) -> Result<Vec<Option<(i64, SchedaVoce)>>, AppError> {
    if collegato_con_la_chiave(connection, chiave_del_membro)?.is_none() {
        return Err(AppError::new(ErrorCode::InsiemeBraniAltrui));
    }
    let mut condivise = Vec::with_capacity(righe.len());
    for riga in righe {
        let condivisa = ospiti::e_di_libreria(*riga)
            && rymembra_app::library::condivisa::brano(connection, *riga)?.is_some();
        // Lo zero non è una riga della libreria: `righe_da_aprire` gli mette
        // `None` al suo posto, come a una riga che non c'è.
        condivise.push(if condivisa { *riga } else { 0 });
    }
    // Una riga condivisa è un file di qui: non sta mai altrove.
    Ok(righe_da_aprire(connection, &condivise)?.qui)
}

/// Chi segue: i brani propri che chi ospita chiede di offrire alla sessione
/// (`Messaggio::RichiestaBrani`), ciascuno col suo posto fra le `righe`. Le
/// righe che non si offrono mancano: vedi [`righe_da_offrire`]. Al più
/// [`MASSIMO_AGGIUNTE`], come un'aggiunta.
///
/// `chi_ospita` è la sua chiave di «Ascolta insieme», in testo: quella che la
/// stretta Noise ha provato.
///
/// # Errori
///
/// Quelli della libreria.
pub fn brani_da_offrire(
    app: &Nucleo,
    righe: &[i64],
    chi_ospita: &str,
) -> Result<Vec<(u32, BranoDiQuesto)>, AppError> {
    let righe = righe
        .get(..righe.len().min(MASSIMO_AGGIUNTE))
        .unwrap_or_default();
    if righe.is_empty() {
        return Ok(Vec::new());
    }
    let stato = super::libreria_di(app, "brani da offrire alla sessione")?;
    let da_offrire = con_libreria(&stato, |libreria| {
        righe_da_offrire(&libreria.connection, righe, chi_ospita)
    })?;
    let ids: Vec<i64> = da_offrire.iter().map(|(_, riga)| *riga).collect();
    let lette = leggi_brani(app, &ids)?;
    Ok(da_offrire
        .into_iter()
        .zip(lette)
        .filter_map(|((posto, _), letta)| letta.ok().map(|brano| (posto, brano)))
        .collect())
}

/// La parte di [`brani_da_offrire`] che legge il database: le righe che si
/// offrono, col loro posto.
///
/// È la porta di [`righe_per_un_membro`] vista dall'altra parte: si offre solo
/// a un dispositivo collegato col QR — la libreria di qui la vede già nella
/// sua libreria unica — e solo i brani che il collegamento gli condivide
/// (`rymembra_app::library::condivisa`). A un altro host non si offre niente:
/// la risposta resta vuota, e chi ospita lo dice con `insieme.braniAltrui`.
///
/// # Errori
///
/// Quelli della libreria.
pub(super) fn righe_da_offrire(
    connection: &rusqlite::Connection,
    righe: &[i64],
    chi_ospita: &str,
) -> Result<Vec<(u32, i64)>, AppError> {
    if collegato_con_la_chiave(connection, chi_ospita)?.is_none() {
        return Ok(Vec::new());
    }
    let mut da_offrire = Vec::with_capacity(righe.len());
    for (posto, riga) in righe.iter().enumerate() {
        let Ok(posto) = u32::try_from(posto) else {
            break;
        };
        if ospiti::e_di_libreria(*riga)
            && rymembra_app::library::condivisa::brano(connection, *riga)?.is_some()
        {
            da_offrire.push((posto, *riga));
        }
    }
    Ok(da_offrire)
}

/// Le schede di alcune righe, dal database, con un'occhiata sola per tutte
/// le righe e una per brano per il livello.
///
/// Il livello è quello del brano (`scheda_sorgente`), non quello scelto dalla
/// normalizzazione di questo PC: viaggia agli altri, e ciascuno lo usa con la
/// sua normalizzazione. Il livello d'album non c'è perché dipende dai vicini
/// in coda, cioè da una scelta di chi ascolta.
fn leggi_schede(
    connection: &rusqlite::Connection,
    righe: &[i64],
) -> Result<std::collections::HashMap<i64, SchedaVoce>, AppError> {
    let lette = rymembra_app::library::summaries_by_id(connection, righe)?;
    Ok(lette
        .into_iter()
        .map(|riga| {
            let livello = rymembra_app::playback::scheda_sorgente(connection, riga.id).ok();
            (riga.id, scheda_da_riga(&riga, livello.as_ref()))
        })
        .collect())
}

/// La scheda di una voce, da una riga della libreria e dal suo livello.
#[expect(
    clippy::cast_possible_truncation,
    reason = "decibel e un picco lineare: la precisione di un f32 basta e avanza, ed è quella \
              che il motore usa"
)]
pub(super) fn scheda_da_riga(riga: &TrackSummary, livello: Option<&SchedaSorgente>) -> SchedaVoce {
    SchedaVoce {
        titolo: riga.title.clone(),
        artista: riga.artist.clone(),
        album: riga.album.clone(),
        durata_ms: u64::try_from(riga.duration_ms).unwrap_or(0),
        numero: riga.track_number.and_then(|n| u32::try_from(n).ok()),
        anno: riga.year.and_then(|anno| i32::try_from(anno).ok()),
        copertina: riga.cover_art_hash.clone(),
        replaygain_db: livello.and_then(|l| l.replaygain_db).map(|db| db as f32),
        picco: livello.and_then(|l| l.picco).map(|picco| picco as f32),
    }
}

/// I dettagli delle voci che sono brani di questo PC, per mandarle in rete, in
/// blocco e col perché: per ogni `uid`, nello stesso ordine e uno per uno, il
/// brano da mandare o la [`Mancanza`]. Legge il database e il disco, come
/// [`brani_per_la_sessione`]: fuori dal lucchetto del lettore.
///
/// # Perché in blocco
///
/// Perché una voce per volta voleva dire un filo, una scadenza e una lettura
/// del disco per voce: con la coda di un NAS dove trentotto file non c'erano
/// più, trentotto attese, e alla fine un `None` che non diceva se riprovare o
/// rinunciare. Qui il registro si guarda una volta, il database una volta, e il
/// disco su un filo solo con **una** scadenza per tutto il blocco — quella dei
/// flussi. I brani di catalogo il disco non lo toccano.
///
/// # Come si classifica
///
/// - nel registro la voce non apre una riga di questo PC: [`Mancanza::NonDiQuesto`];
/// - la riga non c'è più: [`Mancanza::RigaSparita`];
/// - il file risponde `NotFound`: [`Mancanza::FileAssente`];
/// - ogni altro errore del disco, o la scadenza arrivata prima di quella voce:
///   [`Mancanza::Irraggiungibile`]. Anche il database che non risponde dà
///   questo, per tutte: è un «non adesso», non un «no».
#[must_use]
pub fn voci_di_questo(app: &Nucleo, uids: &[u64]) -> Vec<(u64, Result<BranoDiQuesto, Mancanza>)> {
    let righe = ospiti::con_registro(app, |registro| righe_dei_uid(registro, uids))
        .unwrap_or_else(|| uids.iter().map(|uid| (*uid, None)).collect());
    let da_leggere: Vec<i64> = righe.iter().filter_map(|(_, riga)| *riga).collect();
    let lette = leggi_brani(app, &da_leggere).unwrap_or_else(|err| {
        nota!(
            "[insieme] voci da mandare non lette: {}",
            err.code().kind().code()
        );
        vec![Err(Mancanza::Irraggiungibile); da_leggere.len()]
    });
    let mut lette = lette.into_iter();
    righe
        .into_iter()
        .map(|(uid, riga)| {
            let esito = match riga {
                None => Err(Mancanza::NonDiQuesto),
                Some(_) => lette.next().unwrap_or(Err(Mancanza::Irraggiungibile)),
            };
            (uid, esito)
        })
        .collect()
}

/// La riga della libreria di questo PC dietro ogni `uid`, nell'ordine: solo
/// le voci di questo PC che si aprono da una riga. Una voce di un altro PC,
/// un `uid` che il registro non conosce, la calibrazione: `None`.
pub(super) fn righe_dei_uid(registro: &ospiti::Registro, uids: &[u64]) -> Vec<(u64, Option<i64>)> {
    uids.iter()
        .map(|uid| {
            let riga = registro
                .maniglia(*uid)
                .and_then(|maniglia| registro.voce(maniglia))
                .filter(|voce| voce.proprietario.is_none())
                .and_then(|voce| voce.apertura_di_libreria())
                .filter(|riga| ospiti::e_di_libreria(*riga));
            (*uid, riga)
        })
        .collect()
}

/// Un brano che chi segue aggiunge alla sessione (fase 2): vedi
/// [`brani_per_la_sessione`].
#[derive(Debug, Clone)]
pub enum DaAggiungere {
    /// Un brano di questo dispositivo: lo serve chi segue.
    Mio(BranoDiQuesto),
    /// Un brano della libreria di chi ospita, che qui è una riga della
    /// libreria unica (`lontano://…`): chi ospita lo apre dalla sua, e lo
    /// serve lui.
    DiChiOspita {
        /// L'id del brano nella libreria di chi ospita.
        riga: i64,
        /// Come lo vede questo dispositivo: chi ospita la rilegge dalla sua.
        scheda: SchedaVoce,
    },
}

/// Dove sta il brano di una riga chiesta da chi segue.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Smistata {
    /// Una riga di questo dispositivo: quella chiesta, o la copia di qui di
    /// una riga specchio.
    Qui(i64),
    /// Una riga specchio di chi ospita, senza copia di qui: l'id là.
    DiChiOspita(i64),
    /// Una riga specchio di un terzo dispositivo, senza copia di qui.
    Altrui,
}

/// Chi segue (fase 2): i brani da aggiungere alla sessione per le righe
/// chieste, nell'ordine, ciascuno con la riga chiesta accanto (per sapere se
/// è quello cliccato); quelli che non ci sono più si saltano. Legge il
/// database e il disco (dimensione e data del file): fuori dal lucchetto del
/// lettore.
///
/// # Le righe della libreria unica
///
/// Una riga specchio (`lontano://…`) è il brano di un altro dispositivo
/// collegato col QR:
///
/// - se ce n'è una copia di qui, entra quella, come per chi ospita (vedi
///   [`le_righe_di_qui`]);
/// - se no, e quel dispositivo è chi ospita, entra come brano **suo**
///   ([`DaAggiungere::DiChiOspita`]): è lì che il file c'è. Prima si scartava
///   come un file che non c'è, e il telefono che sceglieva un brano del PC che
///   ospitava si sentiva dire che il brano non era più in libreria;
/// - se no, resta fuori: un terzo dispositivo la sessione non lo raggiunge.
///
/// `chi_ospita` è la chiave di «Ascolta insieme» di chi ospita, in testo: è
/// chi ospita il dispositivo collegato che l'ha data associandosi, e nessun
/// altro.
///
/// # Il disco, con una scadenza
///
/// Dimensione e data si chiedono al file system, e un file su una cartella di
/// rete che dorme può farsi aspettare quanto Windows vuole. Si chiedono tutte
/// su un filo solo con la scadenza dei flussi: se passa, quelli già letti si
/// tengono e quelli non letti si saltano, come quelli che non ci sono — la
/// sessione non li può servire, e il servente rileggerebbe comunque dimensione
/// e data a ogni lettura. I brani di catalogo il disco non lo toccano, e non
/// aspettano.
///
/// # Errori
///
/// `insieme.braniAltrui` se non resta niente e qualche riga era di un terzo
/// dispositivo; poi quelli della libreria.
pub fn brani_per_la_sessione(
    app: &Nucleo,
    ids: &[i64],
    chi_ospita: Option<&str>,
) -> Result<Vec<(i64, DaAggiungere)>, AppError> {
    let righe: Vec<i64> = ids
        .iter()
        .copied()
        .filter(|id| ospiti::e_di_libreria(*id))
        .collect();
    if righe.is_empty() {
        return Ok(Vec::new());
    }
    let stato = super::libreria_di(app, "brani da mandare in sessione")?;
    let (smistate, schede) = con_libreria(&stato, |libreria| {
        let smistate = smista(&libreria.connection, &righe, chi_ospita)?;
        let di_chi_ospita: Vec<i64> = righe
            .iter()
            .zip(&smistate)
            .filter(|(_, smistata)| matches!(smistata, Smistata::DiChiOspita(_)))
            .map(|(id, _)| *id)
            .collect();
        let schede = leggi_schede(&libreria.connection, &di_chi_ospita)?;
        Ok((smistate, schede))
    })?;
    let di_qui: Vec<i64> = smistate
        .iter()
        .filter_map(|smistata| match smistata {
            Smistata::Qui(riga) => Some(*riga),
            Smistata::DiChiOspita(_) | Smistata::Altrui => None,
        })
        .collect();
    let lette = leggi_brani(app, &di_qui)?;
    ricomponi(&righe, &smistate, lette, &schede)
}

/// Le righe smistate e i brani letti di nuovo in fila, nell'ordine chiesto:
/// il cuore di [`brani_per_la_sessione`] senza database né disco. `lette` sono
/// gli esiti delle righe [`Smistata::Qui`], nel loro ordine.
///
/// # Errori
///
/// `insieme.braniAltrui` se non resta niente e qualche riga era di un terzo
/// dispositivo.
pub(super) fn ricomponi(
    righe: &[i64],
    smistate: &[Smistata],
    lette: Vec<Result<BranoDiQuesto, Mancanza>>,
    schede: &HashMap<i64, SchedaVoce>,
) -> Result<Vec<(i64, DaAggiungere)>, AppError> {
    let mut lette = lette.into_iter();
    let mut brani = Vec::with_capacity(righe.len());
    let mut altrui = false;
    for (chiesta, smistata) in righe.iter().zip(smistate) {
        match smistata {
            Smistata::Qui(_) => {
                if let Some(Ok(brano)) = lette.next() {
                    brani.push((*chiesta, DaAggiungere::Mio(brano)));
                }
            }
            Smistata::DiChiOspita(riga) => {
                if let Some(scheda) = schede.get(chiesta) {
                    brani.push((
                        *chiesta,
                        DaAggiungere::DiChiOspita {
                            riga: *riga,
                            scheda: scheda.clone(),
                        },
                    ));
                }
            }
            Smistata::Altrui => altrui = true,
        }
    }
    if brani.is_empty() && altrui {
        return Err(AppError::new(ErrorCode::InsiemeBraniAltrui));
    }
    Ok(brani)
}

/// Dove sta il brano di ciascuna riga chiesta: vedi [`brani_per_la_sessione`].
///
/// # Errori
///
/// Quelli della libreria.
pub(super) fn smista(
    connection: &rusqlite::Connection,
    righe: &[i64],
    chi_ospita: Option<&str>,
) -> Result<Vec<Smistata>, AppError> {
    use rymembra_app::specchio::scelta::{copia_di_qui, proprietario_di};
    let specchio: HashSet<i64> =
        rymembra_app::specchio::archivio::righe_specchio_fra(connection, righe)?
            .into_iter()
            .collect();
    if specchio.is_empty() {
        return Ok(righe.iter().map(|id| Smistata::Qui(*id)).collect());
    }
    let dispositivo = match chi_ospita {
        Some(chiave) => collegato_con_la_chiave(connection, chiave)?,
        None => None,
    };
    righe
        .iter()
        .map(|id| {
            if !specchio.contains(id) {
                return Ok(Smistata::Qui(*id));
            }
            if let Some(copia) = copia_di_qui(connection, *id)? {
                return Ok(Smistata::Qui(copia));
            }
            Ok(match proprietario_di(connection, *id)? {
                Some((di, riga))
                    if ospiti::e_di_libreria(riga)
                        && dispositivo
                            .as_deref()
                            .is_some_and(|dispositivo| dispositivo.eq_ignore_ascii_case(&di)) =>
                {
                    Smistata::DiChiOspita(riga)
                }
                _ => Smistata::Altrui,
            })
        })
        .collect()
}

/// Il dispositivo collegato col QR che, associandosi, ha dato la chiave di
/// «Ascolta insieme» `chiave_insieme` (in testo): la sua chiave del
/// collegamento. `None` se non c'è, o se non ci si fida più (revocato).
///
/// # Errori
///
/// Quelli della libreria.
pub(super) fn collegato_con_la_chiave(
    connection: &rusqlite::Connection,
    chiave_insieme: &str,
) -> Result<Option<String>, AppError> {
    Ok(rymembra_app::dispositivi::tutti(connection)?
        .into_iter()
        .find(|d| {
            !d.revocato
                && d.chiave_insieme
                    .as_deref()
                    .is_some_and(|chiave| chiave.eq_ignore_ascii_case(chiave_insieme))
        })
        .map(|d| d.chiave))
}

/// Chi ospita (fase 2): le voci per i brani della sua libreria che un membro
/// aggiunge per id ([`rymembra_insieme::messaggi::SorgenteSulFilo::DiChiOspita`]),
/// al posto di ciascuno: `uid` e maniglia, o `None` per un brano che non
/// entra.
///
/// # Chi può, e che cosa
///
/// Un membro qualunque non deve poter chiedere per numero i brani di questo PC
/// e farseli servire. Può farlo un dispositivo collegato col QR, che la
/// libreria di qui la vede già nella sua libreria unica, e solo per i brani
/// che il collegamento gli condivide (`rymembra_app::library::condivisa`):
/// un file di una cartella sorvegliata, non del cloud, non di catalogo, non di
/// un altro dispositivo. Gli altri non entrano, come un brano che non c'è più.
/// `chiave_del_membro` è quella che la stretta Noise ha provato.
///
/// # Errori
///
/// `insieme.braniAltrui` se il membro non è un dispositivo collegato (o non lo
/// è più); `internal.aborted` senza registro; quelli della libreria.
pub fn voci_per_un_membro(
    app: &Nucleo,
    righe: &[i64],
    chiave_del_membro: &str,
) -> Result<Vec<Option<(u64, i64)>>, AppError> {
    let righe = righe
        .get(..righe.len().min(MASSIMO_VOCI))
        .unwrap_or_default();
    let stato = super::libreria_di(app, "voci di sessione di un membro")?;
    let da_aprire = con_libreria(&stato, |libreria| {
        righe_per_un_membro(&libreria.connection, righe, chiave_del_membro)
    })?;
    ospiti::con_registro(app, |registro| {
        registra_le_voci(registro, da_aprire)
            .into_iter()
            .map(|maniglia| {
                let maniglia = maniglia?;
                Some((registro.voce(maniglia)?.uid, maniglia))
            })
            .collect()
    })
    .ok_or_else(|| {
        AppError::new(ErrorCode::InternalAborted {
            what: Some("voci di sessione di un membro".to_owned()),
        })
    })
}

/// Una riga letta dal database, pronta per il disco.
type Letta = (TrackSummary, SchedaSorgente);

/// Il cuore di [`brani_per_la_sessione`] e [`voci_di_questo`]: per ogni riga,
/// nell'ordine e una per una, il brano o il perché no. Il database con una
/// presa sola, il disco con una scadenza sola.
///
/// # Errori
///
/// Quelli della libreria.
fn leggi_brani(
    app: &Nucleo,
    righe: &[i64],
) -> Result<Vec<Result<BranoDiQuesto, Mancanza>>, AppError> {
    if righe.is_empty() {
        return Ok(Vec::new());
    }
    let stato = super::libreria_di(app, "brani da mandare in sessione")?;
    let lette = con_libreria(&stato, |libreria| leggi_righe(&libreria.connection, righe))?;
    // I brani del cloud non si chiedono al disco: dimensione e data vengono
    // dallo specchio, e i byte li darà il lettore del cloud (vedi
    // `insieme::filo::ospita`). Gli altri passano da `classifica` come sempre, e
    // l'ordine si ricompone alla fine.
    let archivio = crate::nuvola_musica::archivio(app);
    let quante = lette.len();
    let mut esiti: Vec<Option<Result<BranoDiQuesto, Mancanza>>> = vec![None; quante];
    let mut posti = Vec::new();
    let mut del_disco = Vec::new();
    for (posto, letta) in lette.into_iter().enumerate() {
        match letta {
            Some((riga, sorgente)) if del_cloud(&sorgente).is_some() => {
                if let Some(casella) = esiti.get_mut(posto) {
                    *casella = Some(brano_del_cloud(&riga, &sorgente, archivio.as_deref()));
                }
            }
            altra => {
                posti.push(posto);
                del_disco.push(altra);
            }
        }
    }
    let classificati = classifica(del_disco, super::APERTURA_FLUSSO, |percorso: &Path| {
        std::fs::metadata(percorso)
    });
    for (posto, esito) in posti.into_iter().zip(classificati) {
        if let Some(casella) = esiti.get_mut(posto) {
            *casella = Some(esito);
        }
    }
    Ok(esiti
        .into_iter()
        .map(|esito| esito.unwrap_or(Err(Mancanza::Irraggiungibile)))
        .collect())
}

/// Il file del cloud di una voce, se lo è: il brano, o la sua immagine CD.
fn del_cloud(sorgente: &SchedaSorgente) -> Option<&str> {
    sorgente
        .collocazione
        .file_audio()
        .filter(|file| rymembra_domain::nuvola::e_nuvola(file))
}

/// Un [`BranoDiQuesto`] per un brano del cloud, dallo specchio.
///
/// Dimensione e data quelle dello specchio, che sono quelle con cui il
/// lettore del cloud ricontrolla a ogni lettura che il file non sia cambiato.
/// Un conto non collegato su questo PC vale «irraggiungibile»: riprovare dopo
/// averlo collegato basta.
fn brano_del_cloud(
    riga: &TrackSummary,
    sorgente: &SchedaSorgente,
    archivio: Option<&rymembra_cloud::musica::ArchivioNuvola>,
) -> Result<BranoDiQuesto, Mancanza> {
    let segmento = match &sorgente.collocazione {
        Collocazione::Segmento {
            inizio_cd, fine_cd, ..
        } => Some((ms_da_cd(*inizio_cd), fine_cd.map(ms_da_cd))),
        Collocazione::File(_) | Collocazione::Catalogo { .. } => None,
    };
    let percorso = del_cloud(sorgente).ok_or(Mancanza::NonDiQuesto)?;
    let archivio = archivio.ok_or(Mancanza::Irraggiungibile)?;
    let (conto, voce) = archivio.voce_di(percorso).ok_or(Mancanza::FileAssente)?;
    if archivio.deposito(&conto).is_none() {
        return Err(Mancanza::Irraggiungibile);
    }
    let percorso = PathBuf::from(percorso);
    Ok(BranoDiQuesto {
        track_id: riga.id,
        scheda: scheda_da_riga(riga, Some(sorgente)),
        file: Some(FileDellaVoce {
            estensione: estensione_di(&percorso),
            dimensione: voce.dimensione,
            modificato_ms: voce.modificato_ms,
            segmento,
            percorso,
        }),
        riferimento: None,
        copertina: riga.cover_art_hash.clone(),
    })
}

/// Le righe dal database, nell'ordine chiesto e coi doppioni: `None` per una
/// riga che non c'è più (o che non si sa più aprire).
pub(super) fn leggi_righe(
    connection: &rusqlite::Connection,
    righe: &[i64],
) -> Result<Vec<Option<Letta>>, AppError> {
    let schede = rymembra_app::library::summaries_by_id(connection, righe)?;
    let per_id: std::collections::HashMap<i64, TrackSummary> =
        schede.into_iter().map(|riga| (riga.id, riga)).collect();
    Ok(righe
        .iter()
        .map(|id| {
            let riga = per_id.get(id)?.clone();
            let sorgente = rymembra_app::playback::scheda_sorgente(connection, *id).ok()?;
            Some((riga, sorgente))
        })
        .collect())
}

/// Dalle righe lette ai brani, col disco su un filo solo e una scadenza sola
/// per tutto il blocco.
///
/// Il filo mette da parte quel che legge man mano: alla scadenza si tiene
/// quel che c'è, e le voci non ancora lette sono [`Mancanza::Irraggiungibile`]
/// — il filo, se è ancora appeso a una cartella, finisce da sé e quel che
/// aggiunge dopo non lo legge più nessuno. I brani di catalogo si fanno prima e
/// subito: il disco non lo toccano, e non aspettano dietro a un NAS che dorme.
///
/// `stat` è la lettura del disco: `std::fs::metadata`, o una finta nelle prove.
pub(super) fn classifica<S>(
    lette: Vec<Option<Letta>>,
    scadenza: std::time::Duration,
    stat: S,
) -> Vec<Result<BranoDiQuesto, Mancanza>>
where
    S: Fn(&Path) -> std::io::Result<std::fs::Metadata> + Send + 'static,
{
    let mut esiti: Vec<Option<Result<BranoDiQuesto, Mancanza>>> = vec![None; lette.len()];
    let mut sul_disco = Vec::new();
    for (posto, letta) in lette.into_iter().enumerate() {
        let esito = match letta {
            None => Err(Mancanza::RigaSparita),
            Some((riga, sorgente)) => {
                if matches!(sorgente.collocazione, Collocazione::Catalogo { .. }) {
                    brano_di_questo(&riga, &sorgente, &stat)
                } else {
                    sul_disco.push((posto, riga, sorgente));
                    continue;
                }
            }
        };
        if let Some(casella) = esiti.get_mut(posto) {
            *casella = Some(esito);
        }
    }
    if !sul_disco.is_empty() {
        let quanti = sul_disco.len();
        let raccolti = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
        let nel_filo = std::sync::Arc::clone(&raccolti);
        let esito =
            rymembra_app::scadenza::con_scadenza_o_caduta("insieme-file", scadenza, move || {
                for (posto, riga, sorgente) in sul_disco {
                    let esito = brano_di_questo(&riga, &sorgente, &stat);
                    nel_filo
                        .lock()
                        .unwrap_or_else(std::sync::PoisonError::into_inner)
                        .push((posto, esito));
                }
            });
        let letti = std::mem::take(
            &mut *raccolti
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner),
        );
        match esito {
            Ok(()) => {}
            Err(rymembra_app::scadenza::Mancato::Scaduto) => nota!(
                "[insieme] file da servire: {} su {quanti} letti entro {} ms, gli altri \
                 irraggiungibili",
                letti.len(),
                scadenza.as_millis()
            ),
            Err(rymembra_app::scadenza::Mancato::Caduto { .. }) => nota!(
                "[insieme] file da servire: la lettura è caduta dopo {} su {quanti}, gli altri \
                 irraggiungibili",
                letti.len()
            ),
        }
        for (posto, esito) in letti {
            if let Some(casella) = esiti.get_mut(posto) {
                *casella = Some(esito);
            }
        }
    }
    esiti
        .into_iter()
        .map(|esito| esito.unwrap_or(Err(Mancanza::Irraggiungibile)))
        .collect()
}

/// Un [`BranoDiQuesto`] da una riga e dalla sua collocazione, o il perché
/// il suo file non si può servire.
fn brano_di_questo(
    riga: &TrackSummary,
    sorgente: &SchedaSorgente,
    stat: &dyn Fn(&Path) -> std::io::Result<std::fs::Metadata>,
) -> Result<BranoDiQuesto, Mancanza> {
    let scheda = scheda_da_riga(riga, Some(sorgente));
    let (file, riferimento) = match &sorgente.collocazione {
        Collocazione::File(percorso) => (Some(file_della_voce(percorso, None, stat)?), None),
        Collocazione::Segmento {
            immagine,
            inizio_cd,
            fine_cd,
        } => {
            let tratto = (ms_da_cd(*inizio_cd), fine_cd.map(ms_da_cd));
            (Some(file_della_voce(immagine, Some(tratto), stat)?), None)
        }
        Collocazione::Catalogo { fonte, url } => {
            (None, Some(super::flusso::riferimento_in_testo(*fonte, url)))
        }
    };
    Ok(BranoDiQuesto {
        track_id: riga.id,
        scheda,
        file,
        riferimento,
        copertina: riga.cover_art_hash.clone(),
    })
}

/// Il file di una voce, letto adesso dal disco. `NotFound` — il file o la sua
/// cartella non ci sono — è [`Mancanza::FileAssente`], e lo è anche un
/// percorso che non è un file; ogni altro errore è
/// [`Mancanza::Irraggiungibile`].
fn file_della_voce(
    percorso: &str,
    segmento: Option<(u64, Option<u64>)>,
    stat: &dyn Fn(&Path) -> std::io::Result<std::fs::Metadata>,
) -> Result<FileDellaVoce, Mancanza> {
    let percorso = PathBuf::from(percorso);
    let dati = stat(&percorso).map_err(|err| {
        if err.kind() == std::io::ErrorKind::NotFound {
            Mancanza::FileAssente
        } else {
            Mancanza::Irraggiungibile
        }
    })?;
    if !dati.is_file() {
        return Err(Mancanza::FileAssente);
    }
    let modificato_ms = dati
        .modified()
        .ok()
        .and_then(|quando| quando.duration_since(std::time::UNIX_EPOCH).ok())
        .and_then(|d| i64::try_from(d.as_millis()).ok())
        .unwrap_or(0);
    Ok(FileDellaVoce {
        estensione: estensione_di(&percorso),
        dimensione: dati.len(),
        modificato_ms,
        segmento,
        percorso,
    })
}

/// L'estensione di un file, in minuscolo: il suggerimento per il
/// riconoscitore del formato sull'altro PC.
fn estensione_di(percorso: &Path) -> Option<String> {
    percorso
        .extension()
        .and_then(|e| e.to_str())
        .map(str::to_ascii_lowercase)
}

/// Fotogrammi del CD (1/75 s) in millisecondi, arrotondati: il contrario di
/// `ospiti::tratto`, e il giro è esatto.
pub(super) fn ms_da_cd(cd: u32) -> u64 {
    u64::from(cd)
        .saturating_mul(2000)
        .saturating_add(75)
        .checked_div(150)
        .unwrap_or(0)
}
