//! L'arricchimento: dalla libreria alla rete e ritorno.
//!
//! `rymembra_domain::enrich` decide, `rymembra_meta` chiede, questo modulo esegue.
//!
//! # Tre fasi, e il confine fra loro è il lucchetto
//!
//! ```text
//! candidati()   ──►  legge un lotto di gruppi          (lucchetto preso)
//! decidi()      ──►  cerca, scarica, decide            (SENZA lucchetto)
//! applica()     ──►  copertine su disco                (SENZA lucchetto)
//! registra()    ──►  righe, provenienza, aggregati     (lucchetto preso)
//! ```
//!
//! La divisione non è organizzativa: è la ragione per cui l'applicazione
//! continua a rispondere mentre l'arricchimento gira. Una passata su una
//! libreria vera dura minuti — MusicBrainz concede una richiesta al secondo — e
//! tenere il lucchetto per tutta la sua durata vorrebbe dire niente riproduzione,
//! niente ricerca, niente scansione per tutto quel tempo. È la stessa disciplina
//! che [`crate::desiderati`] impone alla coda di scaricamento, con la stessa
//! garanzia strutturale: `rymembra-meta` non riceve mai una `rusqlite::Connection`,
//! quindi il codice che terrebbe il lucchetto durante una richiesta non si può
//! nemmeno scrivere.
//!
//! # Che cosa si scrive, e cosa no
//!
//! Si scrive **solo** su verdetto [`Verdetto::Applica`]. Un candidato plausibile
//! e non provato non lascia traccia: si annota la data del tentativo e si passa
//! oltre. È la scelta che rende accettabile una passata automatica su cui
//! nessuno guarda prima — la ragione per esteso sta in testa a
//! `rymembra_domain::enrich`.
//!
//! # Il file dell'utente non si tocca. Mai.
//!
//! Fino alla 2.3.0 questa era la sola scrittura automatica e non sorvegliata di
//! tutta Rymembra: ogni mezz'ora si aprivano i file di qualcun altro e se ne
//! riscrivevano i tag. Dalla 2.3.1 quel che si trova finisce **in database** —
//! nelle colonne di `tracks`, e annotato in `track_meta_arricchita` — mentre il
//! file resta byte per byte quello che era.
//!
//! Non è solo una promessa mantenuta: è ciò che fa cadere per intero il difetto
//! più insidioso che questo modulo si portava dietro. Scrivere i tag cambiava
//! la data di modifica sul disco, e bisognava ricordarsi di rileggerla e di
//! riscriverla in `tracks.date_modified` **nella stessa transazione**;
//! dimenticarlo faceva vedere alla scansione successiva ogni file arricchito
//! come «cambiato», glielo faceva rileggere per intero e riscrivere dai tag — a
//! ogni passata, per sempre. Oggi la data del file non cambia, quindi non c'è
//! niente da rileggere e niente da tenere in passo: `aggiorna_brano` **non**
//! scrive `date_modified` né `file_size`, e scriverli sarebbe il difetto, non
//! il rimedio.
//!
//! Quel che l'arricchimento mette sulla riga si toglie con [`dimentica`], che
//! rilegge i tag dal file — intatto, ed è tutto il punto — e ci rimette sopra
//! le correzioni a mano. La via di ritorno per i **file già riscritti dalle
//! versioni passate** («Riscrivi i tag nei file») è stata tolta nella 3.2: era
//! promessa per una sola versione nella 2.3.1, ed era l'ultimo posto in cui
//! Rymembra riscriveva i file dell'utente. Le fotografie restano in
//! `enrich_undo`, che nessuno legge e nessuno scrive più.

use std::path::Path;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Mutex, PoisonError};

use rusqlite::{Connection, OptionalExtension as _, Transaction};
use rymembra_domain::album::{
    AlbumMember, UNKNOWN_ALBUM, UNKNOWN_ARTIST, album_group_key, pick_canonical_artist,
};
use rymembra_domain::enrich::{
    Candidate, Fields, LocalAlbum, LocalTrack, Verdetto, album_distance, decide_album, plan_write,
    resolve_track,
};
use rymembra_domain::errors::{AppError, ErrorCode};
use rymembra_domain::keys::{TrackKey, TrackKeyInput};
use rymembra_domain::paths::file_stem;
use rymembra_meta::copertine::{Copertina, Sorgenti};
use rymembra_meta::deposito::{Deposito, Voce};
use rymembra_meta::{Fornitori, Pareri, Portata, Sigla};
use serde::{Deserialize, Serialize};

use crate::covers::{CoverSource, CoverStore, StoredCover};
use crate::library::{Toccati, db_error, now_ms, rebuild_aggregates, ricostruisci_aggregati};
// Solo le prove scrivono ancora tag in un file: quelli di partenza dei file
// finti. Vedi `tag_scrittura::scrivi_campi`.
#[cfg(test)]
use crate::tag_scrittura;

/// Quanti gruppi d'album si prendono per passata.
///
/// Dodici. Il numero non nasce dalla memoria — un gruppo pesa nulla — ma dal
/// **tempo**: ogni gruppo costa da due a quattro richieste a MusicBrainz, cioè
/// tre o quattro secondi, e i brani che restano fuori dall'abbinamento d'album
/// ne costano tre ciascuno. Dodici gruppi sono una passata da qualche minuto,
/// che è la durata giusta per qualcosa che gira ogni mezz'ora e deve potersi
/// fermare senza lasciare niente a metà.
pub const LOTTO: usize = 12;

/// La chiave di `settings` che accende iTunes come secondo parere.
///
/// Assente vale **spento**: vedi `rymembra_meta::Pareri`. Nessuna versione
/// prima della 3.2.1 l'ha mai scritta, quindi non c'è un «acceso dall'utente»
/// da rispettare: fino alla 3.2.0 iTunes era acceso per tutti con
/// l'arricchimento, senza un interruttore suo, e con l'aggiornamento si spegne
/// per tutti finché qualcuno non lo riaccende.
pub const CHIAVE_ITUNES: &str = "enrich.itunes";

/// La chiave di `settings` che accende Deezer come terzo parere. Assente vale
/// spento, come [`CHIAVE_ITUNES`] e per la stessa ragione.
pub const CHIAVE_DEEZER: &str = "enrich.deezer";

/// I pareri di iTunes e Deezer che l'utente ha acceso.
///
/// Solo `"1"` accende: un valore storto o assente lascia spento, cioè nessuna
/// richiesta a un servizio i cui termini non coprono quest'uso.
///
/// # Errori
///
/// `db.queryFailed` se `settings` non si legge.
pub fn pareri(connection: &Connection) -> Result<Pareri, AppError> {
    let acceso = |chiave| -> Result<bool, AppError> {
        Ok(crate::settings::read(connection, chiave)?.as_deref() == Some("1"))
    };
    Ok(Pareri {
        itunes: acceso(CHIAVE_ITUNES)?,
        deezer: acceso(CHIAVE_DEEZER)?,
    })
}

/// Ogni quanto si ritenta un brano rimasto incerto o andato in errore.
pub const RITENTA_INCERTI_MS: i64 = 7 * 24 * 60 * 60 * 1000;

/// Lo stato di un brano la cui domanda il servizio ha rifiutato.
///
/// `error`, che [`candidato_where`] ritenta insieme agli incerti, dopo
/// [`RITENTA_INCERTI_MS`]. Non `no-match`: nessuno ha detto «non c'è», e il
/// pannello conterebbe il brano fra quelli «senza corrispondenza» e lo
/// rimanderebbe di un mese per una domanda che nessuno ha guardato. Vedi
/// [`Decisione::rifiutati`].
const STATO_RIFIUTATO: &str = "error";

/// Ogni quanto si ritenta un brano che nessun catalogo ha riconosciuto.
///
/// Un mese, cioè molto più a lungo dell'incerto. L'asimmetria è voluta: un
/// «non c'è» è una proprietà del catalogo, che cambia lentamente, mentre un
/// «non ne sono sicuro» può risolversi al primo tag che l'utente corregge a
/// mano.
pub const RITENTA_NESSUNO_MS: i64 = 30 * 24 * 60 * 60 * 1000;

// ── quel che si legge dal database ──────────────────────────────────────────

/// Un brano da arricchire, con quel che serve a riscriverlo.
#[derive(Debug, Clone)]
pub struct BranoDaArricchire {
    /// Il brano nella forma che il dominio confronta.
    pub brano: LocalTrack,
    /// Dove sta il file.
    pub path: String,
    /// Ha già una corrispondenza applicata in passato.
    pub gia_arricchito: bool,
    /// L'utente ne ha dimenticato l'arricchimento (`undone`, vedi [`dimentica`]).
    ///
    /// Resta nel gruppo, perché il conteggio delle tracce serve all'abbinamento
    /// dell'album; ma non si interroga da solo e non riceve scritture. Il gruppo
    /// entra in coda intero appena **un** suo brano è candidato — un file nuovo
    /// nella stessa cartella — e senza questo segno la passata rimetteva sopra
    /// le righe dimenticate proprio quel che l'utente aveva disfatto.
    pub bloccato: bool,
    /// I tag di adesso, per i campi che la corrispondenza non copre.
    pub originali: TagOriginali,
}

/// Un gruppo d'album da arricchire.
///
/// Contiene **tutti** i brani del gruppo, non solo quelli che ne hanno bisogno:
/// l'abbinamento confronta il numero di tracce con quello della pubblicazione,
/// e un gruppo dimezzato non corrisponderebbe a niente.
#[derive(Debug, Clone)]
pub struct Gruppo {
    /// La chiave di raggruppamento.
    pub album_key: String,
    /// Il titolo dell'album, come `albums` lo ha già calcolato.
    pub titolo: String,
    /// L'interprete canonico, come `albums` lo ha già calcolato.
    pub artista: String,
    /// I brani, ordinati per disco e traccia.
    pub brani: Vec<BranoDaArricchire>,
}

/// I tag di un brano, come la riga li porta prima di una passata.
///
/// # Non è più una fotografia
///
/// Si chiamava così perché era quel che finiva in `enrich_undo` prima che
/// l'arricchimento riscrivesse il file: la copia da cui si tornava indietro.
/// Dalla 2.3.1 il file non lo tocca nessuno, e per tornare indietro basta
/// rileggerlo — quindi questi valori servono a due cose sole: riempire i campi
/// che la corrispondenza non copre quando si ricalcolano le chiavi, e
/// rileggere le fotografie che le versioni passate hanno lasciato in tabella.
///
/// # Perché non è `Fields`
///
/// `Fields` vive nel dominio, e il dominio non serializza niente da sé — è una
/// regola dichiarata nel suo `Cargo.toml`, perché una `derive` di `serde` là
/// costringerebbe le decisioni pure ad avere un'opinione su come vengono
/// trasmesse. Questa struttura ha la stessa forma e sa diventare JSON, perché è
/// questo crate a parlare col mondo.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct TagOriginali {
    /// Il titolo.
    pub title: Option<String>,
    /// L'interprete.
    pub artist: Option<String>,
    /// L'album.
    pub album: Option<String>,
    /// L'interprete dell'album.
    pub album_artist: Option<String>,
    /// L'anno.
    pub year: Option<i32>,
    /// Il genere.
    pub genre: Option<String>,
    /// Il numero di traccia.
    pub track_number: Option<u32>,
    /// Il numero di disco.
    pub disc_number: Option<u32>,
}

impl TagOriginali {
    /// La stessa fotografia nella forma che [`tag_scrittura`] sa scrivere.
    #[must_use]
    pub fn in_campi(&self) -> Fields {
        Fields {
            title: self.title.clone(),
            artist: self.artist.clone(),
            album: self.album.clone(),
            album_artist: self.album_artist.clone(),
            year: self.year,
            genre: self.genre.clone(),
            track_number: self.track_number,
            disc_number: self.disc_number,
            ..Fields::default()
        }
    }
}

// ── quel che si decide ──────────────────────────────────────────────────────

/// Una scrittura decisa e non ancora avvenuta.
#[derive(Debug, Clone)]
pub struct Scrittura {
    /// Quale riga.
    pub track_id: i64,
    /// Quale file.
    pub path: String,
    /// I campi da scrivere, già passati da `plan_write`.
    pub campi: Fields,
    /// La copertina da salvare nello store, se se n'è trovata una.
    ///
    /// Salvare, non incorporare: nel file non entra. Vedi la nota su
    /// `crate::tag_scrittura::scrivi_campi`.
    pub copertina: Option<Copertina>,
    /// Chi ha deciso: `mb-release`, `mb-recording`, `itunes`, `deezer`.
    pub fonte: &'static str,
    /// Quanto ci si credeva, da 0 a 1.
    pub confidenza: f64,
    /// I tag di adesso, per i campi che [`plan_write`] ha deciso di non toccare.
    pub originali: TagOriginali,
}

impl Scrittura {
    /// Non c'è niente da fare su questo brano.
    #[must_use]
    pub fn e_vuota(&self) -> bool {
        self.campi.e_vuoto() && self.copertina.is_none()
    }
}

/// Cosa si è deciso per un gruppo, prima che si scriva qualunque cosa.
#[derive(Debug, Default)]
pub struct Decisione {
    /// La chiave del gruppo.
    pub album_key: String,
    /// Le scritture decise.
    pub scritture: Vec<Scrittura>,
    /// I brani su cui ci si è astenuti, col verdetto da ricordare.
    pub astensioni: Vec<(i64, Verdetto)>,
    /// I brani la cui domanda il servizio ha rifiutato, con la sigla del
    /// rifiuto: la domanda del disco, che li rimanda tutti (vedi [`decidi`]),
    /// o quella del brano.
    ///
    /// Un rifiuto è della **domanda** e non del servizio (vedi
    /// [`Sigla::portata`]): non ferma la passata, e si ricorda. Non come un
    /// «non c'è», che nessuno ha detto, ma come un tentativo andato male
    /// ([`STATO_RIFIUTATO`]), da rifare fra una settimana. Senza ricordarlo il
    /// gruppo restava il più recente dei candidati, e lo si rifaceva per primo
    /// a ogni passata, per sempre.
    pub rifiutati: Vec<(i64, Sigla)>,
    /// Nessuna fonte ha risposto, per un guasto del servizio: la sigla del
    /// perché.
    ///
    /// Non si scrive niente **e non si ricorda niente**: marchiare come
    /// introvabili i brani incontrati mentre il portatile era staccato dal wifi
    /// vorrebbe dire non riprovarli per un mese.
    pub non_raggiungibile: Option<Sigla>,
}

// ── fase uno: leggere i candidati ───────────────────────────────────────────

/// La condizione che rende un brano candidato all'arricchimento.
///
/// Una costante e non una stringa ripetuta: la stessa clausola serve a scegliere
/// cosa fare e a contare cosa resta, e due copie divergerebbero sul giorno in
/// cui qualcuno ne aggiusta una sola — producendo un contatore che dice «zero da
/// fare» mentre la passata continua a trovare lavoro.
///
/// I due segnaposto sono le scadenze di ritentativo: `?1` per gli incerti, `?2`
/// per quelli che nessuno ha riconosciuto.
///
/// `error` ([`STATO_RIFIUTATO`]) è il brano la cui domanda il servizio ha
/// rifiutato, e si ritenta con gli incerti: lo scrive [`registra`] dalla 3.3.1
/// (vedi [`Decisione::rifiutati`]). Fra la 2.3.1 e la 3.3.0 non lo scriveva
/// nessuno — prima lo scriveva la scrittura dei tag sul file, che non c'è più
/// — e le righe di allora, che le librerie arricchite da quelle versioni hanno
/// ancora in tabella, si ritentano allo stesso modo.
///
/// Gli stati che non compaiono qui — `ok`, e `undone` scritto da [`dimentica`]
/// — sono **terminali**: il gruppo di condizioni sugli stati li esclude tutti.
/// Per `undone` è la sostanza dell'annullamento: riportare lo stato a `NULL`
/// farebbe riqualificare il brano come «mai provato», e la passata automatica
/// successiva riapplicherebbe — dalla cache, con la stessa confidenza — proprio
/// ciò che l'utente ha appena disfatto.
fn candidato_where() -> String {
    format!(
        // `t.path IS NOT NULL` per primo: l'arricchimento legge e riscrive i
        // tag di un file, e un brano di catalogo un file non ce l'ha. Senza
        // questa riga ci finirebbero dentro tutti, perché `source = 'catalogo'`
        // qui sotto è proprio una delle condizioni che li chiama in coda.
        //
        // Fuori il cloud: un brano del cloud si legge a pezzi, con un tetto,
        // e le passate di questo modulo aprono i file col disco
        // (`LocalFiles`). La sua rilettura la fa la scansione, che sa da dove
        // arrivano i byte. Vedi `nuvola::FUORI_DALLA_NUVOLA`.
        "t.path IS NOT NULL
         AND {fuori}
         AND t.mb_recording_id IS NULL
         AND (
           t.artist = '{UNKNOWN_ARTIST}' OR t.album = '{UNKNOWN_ALBUM}'
           OR t.cover_art_hash IS NULL
           OR t.source = 'catalogo'
         )
         AND (
           t.enrich_status IS NULL
           OR (t.enrich_status IN ('needs-review', '{rifiutato}')
               AND COALESCE(t.enrich_attempted_at, 0) < ?1)
           OR (t.enrich_status = 'no-match'
               AND COALESCE(t.enrich_attempted_at, 0) < ?2)
         )",
        fuori = crate::nuvola::FUORI_DALLA_NUVOLA,
        rifiutato = STATO_RIFIUTATO,
    )
}

/// Quanti brani aspettano ancora di essere arricchiti.
///
/// # Errori
///
/// `db.queryFailed` se il database non risponde.
pub fn quanti_mancano(connection: &Connection, adesso: i64) -> Result<i64, AppError> {
    let sql = format!("SELECT COUNT(*) FROM tracks t WHERE {}", candidato_where());
    connection
        .query_row(
            &sql,
            rusqlite::params![
                adesso.saturating_sub(RITENTA_INCERTI_MS),
                adesso.saturating_sub(RITENTA_NESSUNO_MS),
            ],
            |row| row.get(0),
        )
        .map_err(|err| db_error("conteggio dei brani da arricchire", &err))
}

/// I prossimi gruppi d'album da arricchire.
///
/// I più recenti per primi: chi ha appena scaricato o importato qualcosa vuole
/// vedere quello sistemarsi, non un disco che ha in libreria da due anni.
///
/// # Errori
///
/// `db.queryFailed` se il database non risponde.
pub fn candidati(
    connection: &Connection,
    adesso: i64,
    quanti: usize,
) -> Result<Vec<Gruppo>, AppError> {
    let sql = format!(
        "SELECT t.album_key, MAX(t.date_added) AS recente
         FROM tracks t
         WHERE {} AND t.album_key IS NOT NULL AND t.album_key <> ''
         GROUP BY t.album_key
         ORDER BY recente DESC
         LIMIT ?3",
        candidato_where()
    );
    let chiavi: Vec<String> = {
        let mut statement = connection
            .prepare(&sql)
            .map_err(|err| db_error("elenco dei gruppi da arricchire", &err))?;
        let righe = statement
            .query_map(
                rusqlite::params![
                    adesso.saturating_sub(RITENTA_INCERTI_MS),
                    adesso.saturating_sub(RITENTA_NESSUNO_MS),
                    i64::try_from(quanti).unwrap_or(i64::MAX),
                ],
                |row| row.get::<_, String>(0),
            )
            .map_err(|err| db_error("elenco dei gruppi da arricchire", &err))?;
        righe
            .collect::<Result<Vec<_>, _>>()
            .map_err(|err| db_error("elenco dei gruppi da arricchire", &err))?
    };

    let mut gruppi = Vec::with_capacity(chiavi.len());
    for album_key in chiavi {
        if let Some(gruppo) = leggi_gruppo(connection, &album_key)? {
            gruppi.push(gruppo);
        }
    }
    Ok(gruppi)
}

/// Legge un gruppo per intero, brani compresi.
///
/// # Le righe specchio non sono del gruppo
///
/// [`candidato_where`] tiene fuori una riga specchio dai **candidati**, ma il
/// disco candidato si rilegge per `album_key`, e le righe specchio di un disco
/// che sta anche qui hanno proprio la chiave d'album di qui
/// (`specchio::archivio::riallinea_le_chiavi_d_album`: è come il disco è una
/// scheda sola in «Tutti»). Senza il filtro qui, titolo e artista di un altro
/// dispositivo entravano nel conto delle tracce che parte per MusicBrainz, o
/// nelle richieste per brano, e la riga veniva riscritta: il riconciliatore non
/// la rimette a posto, perché confronta l'impronta in arrivo con quella
/// memorizzata, che non è cambiata (S12-1; `specchio::invarianti`).
///
/// # Errori
///
/// `db.queryFailed` se il database non risponde.
pub fn leggi_gruppo(connection: &Connection, album_key: &str) -> Result<Option<Gruppo>, AppError> {
    let mut statement = connection
        .prepare(&format!(
            "SELECT id, path, title, artist, album, album_artist, duration_ms,
                    track_number, disc_number, year, genre, cover_art_hash,
                    mb_recording_id, enrich_status, mb_release_id, mb_release_group_id
             FROM tracks
             WHERE album_key = ?1 AND path IS NOT NULL AND {non_specchio}
             ORDER BY COALESCE(disc_number, 1), COALESCE(track_number, 0), id",
            non_specchio = crate::specchio::SQL_NON_SPECCHIO_SENZA_ALIAS,
        ))
        .map_err(|err| db_error("lettura di un gruppo da arricchire", &err))?;
    let righe = statement
        .query_map([album_key], |row| {
            let path: String = row.get(1)?;
            let title: String = row.get(2)?;
            let artist: String = row.get(3)?;
            let album: Option<String> = row.get(4)?;
            let album_artist: Option<String> = row.get(5)?;
            let duration_ms: i64 = row.get(6)?;
            let track_number: Option<i64> = row.get(7)?;
            let disc_number: Option<i64> = row.get(8)?;
            let year: Option<i64> = row.get(9)?;
            let genre: Option<String> = row.get(10)?;
            let cover: Option<String> = row.get(11)?;
            let mb: Option<String> = row.get(12)?;
            let stato: Option<String> = row.get(13)?;
            let mb_release: Option<String> = row.get(14)?;
            let mb_release_group: Option<String> = row.get(15)?;
            Ok(BranoDaArricchire {
                brano: LocalTrack {
                    id: row.get(0)?,
                    title: title.clone(),
                    artist: artist.clone(),
                    album: album.clone(),
                    album_artist: album_artist.clone(),
                    duration_ms: u64::try_from(duration_ms).ok().filter(|d| *d > 0),
                    track_number: track_number.and_then(|n| u32::try_from(n).ok()),
                    disc_number: disc_number.and_then(|n| u32::try_from(n).ok()),
                    year: year.and_then(|a| i32::try_from(a).ok()),
                    genre: genre.clone(),
                    file_stem: Some(file_stem(&path).to_owned()),
                    has_cover: cover.is_some(),
                    has_mb_recording_id: mb.is_some(),
                    has_mb_release_id: mb_release.is_some(),
                    has_mb_release_group_id: mb_release_group.is_some(),
                },
                path,
                gia_arricchito: stato.as_deref() == Some("ok"),
                bloccato: stato.as_deref() == Some("undone"),
                originali: TagOriginali {
                    title: Some(title),
                    artist: Some(artist),
                    album,
                    album_artist,
                    year: year.and_then(|a| i32::try_from(a).ok()),
                    genre,
                    track_number: track_number.and_then(|n| u32::try_from(n).ok()),
                    disc_number: disc_number.and_then(|n| u32::try_from(n).ok()),
                },
            })
        })
        .map_err(|err| db_error("lettura di un gruppo da arricchire", &err))?;
    let brani: Vec<BranoDaArricchire> = righe
        .collect::<Result<Vec<_>, _>>()
        .map_err(|err| db_error("lettura di un gruppo da arricchire", &err))?;
    if brani.is_empty() {
        return Ok(None);
    }

    // Titolo e interprete si prendono da `albums`, che `rebuild_aggregates` ha
    // già calcolato — il titolo più frequente e l'interprete canonico, quello
    // che perde il `feat.`. Ricalcolarli qui vorrebbe dire una seconda idea di
    // come si chiama un album, e la seconda idea diverge.
    let da_albums: Option<(String, String)> = connection
        .query_row(
            "SELECT title, artist FROM albums WHERE album_key = ?1",
            [album_key],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .ok();

    let (titolo, artista) = da_albums.unwrap_or_else(|| {
        // Nessuna riga in `albums`: succede fra una scansione e la ricostruzione
        // degli aggregati. Si ripiega sulle stesse funzioni del dominio che
        // `rebuild_aggregates` userebbe, invece di inventare un terzo criterio.
        let membri: Vec<AlbumMember> = brani
            .iter()
            .map(|b| AlbumMember {
                album_key: album_key.to_owned(),
                album: b.brano.album.clone().unwrap_or_default(),
                album_artist: b.brano.album_artist.clone(),
                artist: Some(b.brano.artist.clone()),
                ..AlbumMember::default()
            })
            .collect();
        let titolo = brani
            .first()
            .and_then(|b| b.brano.album.clone())
            .unwrap_or_else(|| UNKNOWN_ALBUM.to_owned());
        (titolo, pick_canonical_artist(&membri))
    });

    Ok(Some(Gruppo {
        album_key: album_key.to_owned(),
        titolo,
        artista,
        brani,
    }))
}

// ── fase due: decidere ──────────────────────────────────────────────────────

/// Il titolo dell'album è un segnaposto e non un titolo.
///
/// La stessa regola, in SQL, è [`album_con_nome_sql`]: tenerle una accanto
/// all'altra è il modo di non farle divergere.
fn album_senza_nome(titolo: &str) -> bool {
    let rifilato = titolo.trim();
    rifilato.is_empty() || rifilato == UNKNOWN_ALBUM
}

/// [`album_senza_nome`] in SQL e rovesciata: vera quando `colonna` porta un
/// titolo d'album vero, cioè quando i brani con la stessa `album_key` sono un
/// disco.
///
/// Non basta guardare il vuoto: la scansione non scrive mai un album vuoto, ma
/// il segnaposto [`UNKNOWN_ALBUM`], e la chiave d'album è titolo più cartella —
/// quindi tutti i singoli senza tag di una cartella hanno la stessa chiave
/// senza essere un album. Una colonna `NULL` dà `NULL`, cioè falso.
///
/// Il segnaposto entra come letterale e non come parametro, come già in
/// `candidato_where`: è una costante del dominio senza apici, e così chi la
/// usa non deve rinumerare i suoi parametri.
pub(crate) fn album_con_nome_sql(colonna: &str) -> String {
    format!("TRIM({colonna}) NOT IN ('', '{UNKNOWN_ALBUM}')")
}

/// Decide cosa fare di un gruppo. **Parla con la rete, non col database.**
///
/// # L'ordine dei due percorsi
///
/// Prima si prova ad abbinare l'album intero: dodici prove che si confermano a
/// vicenda, due o tre richieste in tutto. Solo quel che resta fuori — perché il
/// gruppo non ha un titolo d'album, perché è un singolo, perché la
/// pubblicazione non si è trovata — passa dal percorso per brano, che costa tre
/// richieste a testa e porta una prova sola.
///
/// La differenza si vede su una libreria vera: un disco di dodici tracce costa
/// tre richieste invece di trentasei, e le sue corrispondenze sono più solide
/// perché nessuna delle dodici è stata decisa da sola.
#[must_use]
pub fn decidi(fornitori: &Fornitori, gruppo: &Gruppo) -> Decisione {
    let mut decisione = Decisione {
        album_key: gruppo.album_key.clone(),
        ..Decisione::default()
    };

    if !album_senza_nome(&gruppo.titolo) && gruppo.brani.len() > 1 {
        match per_album(fornitori, gruppo) {
            Ok(Some(scritture)) => {
                decisione.scritture = scritture;
                return decisione;
            }
            Ok(None) => {}
            // La domanda dell'album rifiutata rimanda il gruppo intero, e non
            // scende al percorso per brano. Con la sola MusicBrainz un brano
            // sciolto non arriva mai ad «applica» (vedi `rymembra_meta::Pareri`):
            // scendere voleva dire una richiesta per brano per segnarli tutti
            // «da rivedere» o «non c'è» — un mese, e nel conto «senza
            // corrispondenza» — per un disco che nessuno ha guardato, e senza
            // che il rifiuto arrivasse al diario. Rimandati come rifiutati, si
            // riprovano fra una settimana e la passata lo dice.
            Err(sigla) if sigla.portata() == Portata::Domanda => {
                decisione.rifiutati = gruppo
                    .brani
                    .iter()
                    .filter(|brano| !brano.gia_arricchito && !brano.bloccato)
                    .map(|brano| (brano.brano.id, sigla))
                    .collect();
                return decisione;
            }
            Err(sigla) => {
                // MusicBrainz non risponde: senza di lui il percorso per brano
                // può al massimo raccogliere due pareri su tre, e nessuno dei
                // due porta gli identificativi. Si smette e si riprova dopo.
                decisione.non_raggiungibile = Some(sigla);
                return decisione;
            }
        }
    }

    for brano in &gruppo.brani {
        if brano.gia_arricchito || brano.bloccato {
            continue;
        }
        match per_brano(fornitori, brano) {
            Esito::Applicato(scrittura) => decisione.scritture.push(*scrittura),
            Esito::Astenuto(verdetto) => {
                decisione.astensioni.push((brano.brano.id, verdetto));
            }
            // Si ricorda e si va al brano dopo: vedi `Decisione::rifiutati`.
            Esito::Rifiutato(sigla) => decisione.rifiutati.push((brano.brano.id, sigla)),
            Esito::NonRaggiungibile(sigla) => {
                decisione.non_raggiungibile = Some(sigla);
                return decisione;
            }
        }
    }
    decisione
}

/// Prova ad abbinare l'album intero.
///
/// `Ok(None)` significa «ho chiesto e non l'ho trovato»: si scende al percorso
/// per brano. `Err` significa «non ho potuto chiedere», o «mi hanno rifiutato
/// la domanda»: quale dei due, lo dice [`Sigla::portata`], e in nessuno dei due
/// casi si scende — vedi [`decidi`].
fn per_album(fornitori: &Fornitori, gruppo: &Gruppo) -> Result<Option<Vec<Scrittura>>, Sigla> {
    let locali: Vec<LocalTrack> = gruppo.brani.iter().map(|b| b.brano.clone()).collect();
    let pubblicazioni = fornitori.pubblicazioni(&gruppo.titolo, &gruppo.artista, locali.len())?;

    let locale = LocalAlbum {
        title: &gruppo.titolo,
        artist: &gruppo.artista,
        tracks: &locali,
    };
    let mut migliore: Option<(usize, rymembra_domain::enrich::AlbumMatch)> = None;
    for (indice, remota) in pubblicazioni.iter().enumerate() {
        let abbinamento = album_distance(&locale, remota);
        let sostituisci = migliore
            .as_ref()
            .is_none_or(|(_, attuale)| abbinamento.distance < attuale.distance);
        if sostituisci {
            migliore = Some((indice, abbinamento));
        }
    }
    let Some((indice, abbinamento)) = migliore else {
        return Ok(None);
    };
    if decide_album(&abbinamento) != Verdetto::Applica {
        return Ok(None);
    }
    let Some(remota) = pubblicazioni.get(indice) else {
        return Ok(None);
    };

    // Una copertina per tutto il disco, non una per brano: è la stessa immagine
    // — lo store la salverebbe comunque una volta sola — ma sono undici
    // richieste in meno, e su un cancello da quattro al secondo si sentono.
    let mancano_copertine = gruppo
        .brani
        .iter()
        .any(|b| !b.bloccato && !b.brano.has_cover);
    let copertina = mancano_copertine
        .then(|| {
            let pubblicazioni_id: Vec<String> = remota.mb_release_id.iter().cloned().collect();
            fornitori.copertina(&Sorgenti {
                url_diretto: None,
                mb_release_group_id: remota.mb_release_group_id.as_deref(),
                mb_release_ids: &pubblicazioni_id,
            })
        })
        .flatten();

    let confidenza = (1.0 - abbinamento.distance).clamp(0.0, 1.0);
    let mut scritture = Vec::new();
    for (posizione, brano) in gruppo.brani.iter().enumerate() {
        // Abbinato con gli altri, perché il conteggio serve, ma non riscritto:
        // vedi [`BranoDaArricchire::bloccato`].
        if brano.bloccato {
            continue;
        }
        let Some(Some(indice_traccia)) = abbinamento.assignment.get(posizione) else {
            continue;
        };
        let Some(traccia) = remota.tracks.get(*indice_traccia) else {
            continue;
        };
        // La sostituzione dei campi già scritti è **per traccia**, non per
        // disco: dentro un album che corrisponde può esserci una traccia il cui
        // titolo concorda appena, e su quella si riempiono i buchi senza
        // riscrivere quel che c'è.
        let titolo_forte = rymembra_domain::enrich::similarity(&brano.brano.title, &traccia.title)
            >= rymembra_domain::enrich::TITOLO_FORTE;

        let trovati = Fields {
            title: Some(traccia.title.clone()),
            artist: traccia.artist.clone(),
            album: Some(remota.title.clone()),
            album_artist: Some(remota.artist.clone()).filter(|a| !a.is_empty()),
            year: remota.year,
            genre: None,
            track_number: traccia.track_number,
            disc_number: traccia.disc_number,
            mb_recording_id: traccia.mb_recording_id.clone(),
            mb_release_id: remota.mb_release_id.clone(),
            mb_release_group_id: remota.mb_release_group_id.clone(),
        };
        let campi = plan_write(&brano.brano, &trovati, titolo_forte);
        let sua_copertina = (!brano.brano.has_cover)
            .then(|| copertina.clone())
            .flatten();
        let scrittura = Scrittura {
            track_id: brano.brano.id,
            path: brano.path.clone(),
            campi,
            copertina: sua_copertina,
            fonte: "mb-release",
            confidenza,
            originali: brano.originali.clone(),
        };
        if !scrittura.e_vuota() {
            scritture.push(scrittura);
        }
    }
    Ok(Some(scritture))
}

/// Cosa è successo interrogando le fonti per un singolo brano.
enum Esito {
    /// C'è una corrispondenza provata.
    Applicato(Box<Scrittura>),
    /// C'è o non c'è, ma non si scrive.
    Astenuto(Verdetto),
    /// Nessuna fonte ha risposto, perché la domanda è stata rifiutata.
    Rifiutato(Sigla),
    /// Nessuna fonte ha risposto, per un guasto del servizio.
    NonRaggiungibile(Sigla),
}

/// Risolve un singolo brano contro tutte e tre le fonti.
fn per_brano(fornitori: &Fornitori, brano: &BranoDaArricchire) -> Esito {
    let esito = fornitori.candidati(&brano.brano.title, &brano.brano.artist);
    if let Some(sigla) = esito.tutte_giu {
        return match sigla.portata() {
            Portata::Servizio => Esito::NonRaggiungibile(sigla),
            Portata::Domanda => Esito::Rifiutato(sigla),
        };
    }
    let Some(abbinamento) = resolve_track(&brano.brano, &esito.candidati) else {
        return Esito::Astenuto(Verdetto::Nessuno);
    };
    if abbinamento.verdict != Verdetto::Applica {
        return Esito::Astenuto(abbinamento.verdict);
    }
    let Some(vincitore) = esito.candidati.get(abbinamento.best) else {
        return Esito::Astenuto(Verdetto::Nessuno);
    };

    let copertina = (!brano.brano.has_cover)
        .then(|| {
            let pubblicazioni: Vec<String> = vincitore.mb_release_id.iter().cloned().collect();
            fornitori.copertina(&Sorgenti {
                url_diretto: vincitore.cover_url.as_deref(),
                mb_release_group_id: vincitore.mb_release_group_id.as_deref(),
                mb_release_ids: &pubblicazioni,
            })
        })
        .flatten();

    let trovati = campi_da_candidato(vincitore);
    let campi = plan_write(&brano.brano, &trovati, true);
    let scrittura = Scrittura {
        track_id: brano.brano.id,
        path: brano.path.clone(),
        campi,
        copertina,
        fonte: fonte_di(vincitore),
        confidenza: abbinamento.score,
        originali: brano.originali.clone(),
    };
    // Anche quando non c'è niente da cambiare si restituisce un'applicazione, e
    // non un'astensione: vuol dire che il brano era già a posto, e registrarlo
    // come «riuscito» è ciò che impedisce di richiederlo a ogni passata per
    // sempre. `applica` lo segnerà come non applicato, perché i campi sono
    // vuoti, e non nascerà nessuna annotazione da dimenticare.
    Esito::Applicato(Box::new(scrittura))
}

/// I campi che un candidato per brano propone.
fn campi_da_candidato(candidato: &Candidate) -> Fields {
    Fields {
        title: Some(candidato.title.clone()),
        artist: Some(candidato.artist.clone()).filter(|a| !a.is_empty()),
        album: candidato.album.clone(),
        // L'interprete dell'album è quello del brano: è la stessa scelta di
        // `scrivi_tag`, con la stessa ragione — è la chiave con cui un album si
        // raggruppa in una sola uscita, e lasciarla vuota lo spezza in libreria.
        album_artist: Some(candidato.artist.clone()).filter(|a| !a.is_empty()),
        year: candidato.year,
        genre: candidato.genre.clone(),
        track_number: None,
        disc_number: None,
        mb_recording_id: candidato.mb_recording_id.clone(),
        mb_release_id: candidato.mb_release_id.clone(),
        mb_release_group_id: candidato.mb_release_group_id.clone(),
    }
}

/// Il nome della fonte, per `tracks.enrich_source`.
fn fonte_di(candidato: &Candidate) -> &'static str {
    match candidato.fonte {
        Some(rymembra_domain::enrich::FonteMeta::MusicBrainz) => "mb-recording",
        Some(rymembra_domain::enrich::FonteMeta::Itunes) => "itunes",
        Some(rymembra_domain::enrich::FonteMeta::Deezer) => "deezer",
        None => "ignota",
    }
}

// ── fase tre: mettere a terra quel che si è deciso ──────────────────────────

/// Cosa è successo applicando una decisione.
///
/// Il nome parla ancora di file perché questa è la fase che tocca il disco, ma
/// dalla 2.3.1 l'unica cosa che ci finisce sopra è **una copertina nello store
/// di Rymembra**: i file dell'utente non si aprono nemmeno. Vedi la nota in testa
/// al modulo.
#[derive(Debug)]
pub struct EsitoFile {
    /// Quale riga.
    pub track_id: i64,
    /// La copertina salvata nello store.
    pub copertina: Option<StoredCover>,
    /// La provenienza della copertina, per `cover_art.source`.
    pub copertina_da: Option<&'static str>,
    /// C'era davvero qualcosa da applicare.
    ///
    /// Falso quando la corrispondenza c'era ma non cambiava niente: il brano era
    /// già a posto. Serve a non annotare in `track_meta_arricchita` un brano su
    /// cui l'arricchimento non ha deciso nulla — «dimentica l'arricchimento» lo
    /// riporterebbe indietro da un'ipotesi mai applicata, e il pannello
    /// prometterebbe più brani da dimenticare di quanti ce ne siano.
    pub applicato: bool,
}

/// Salva le copertine trovate. **Non tocca il database, e non tocca i file.**
///
/// # Perché resta una fase a sé, ora che non scrive più tag
///
/// Perché è l'unica parte del lavoro che fa I/O su disco, e va fatta **senza il
/// lucchetto della libreria**: ricodificare e scrivere una copertina costa
/// millisecondi per brano, e farlo dentro la transazione vorrebbe dire tenere
/// ferma la riproduzione per tutta la durata. La divisione delle fasi è quella
/// di sempre; è la fase tre a essere diventata molto più piccola.
///
/// Restituisce un esito per ogni scrittura, e i guasti a parte: un'immagine
/// illeggibile non butta via titolo e anno del brano a cui apparteneva.
#[must_use]
pub fn applica(covers: &CoverStore, scritture: &[Scrittura]) -> (Vec<EsitoFile>, Vec<AppError>) {
    let mut esiti = Vec::with_capacity(scritture.len());
    let mut guasti = Vec::new();

    for scrittura in scritture {
        let (copertina, copertina_da) = match scrittura.copertina.as_ref() {
            Some(trovata) => {
                let fonte = match trovata.provenienza {
                    rymembra_meta::copertine::Provenienza::Fornitore => CoverSource::Provider,
                    rymembra_meta::copertine::Provenienza::CoverArtArchive => {
                        CoverSource::CoverArtArchive
                    }
                };
                match covers.store(&trovata.byte, fonte) {
                    Ok(salvata) => (Some(salvata), Some(fonte.as_str())),
                    Err(err) => {
                        // Un'immagine illeggibile non butta via il resto: si
                        // perde la copertina, si tengono titolo e anno.
                        guasti.push(err);
                        (None, None)
                    }
                }
            }
            None => (None, None),
        };

        esiti.push(EsitoFile {
            track_id: scrittura.track_id,
            copertina,
            copertina_da,
            applicato: !scrittura.e_vuota(),
        });
    }

    (esiti, guasti)
}

// ── fase quattro: registrare ────────────────────────────────────────────────

/// Quanto ha prodotto una passata su un gruppo.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Registrati {
    /// Brani con i campi riscritti.
    pub applicati: usize,
    /// Brani su cui ci si è astenuti.
    pub astenuti: usize,
    /// Brani la cui domanda è stata rifiutata, rimandati di una settimana:
    /// vedi [`Decisione::rifiutati`].
    pub rifiutati: usize,
    /// Copertine nuove salvate.
    pub copertine: usize,
}

/// Scrive nel database quel che le fasi precedenti hanno deciso e fatto.
///
/// # Errori
///
/// `db.queryFailed` se il database non risponde.
pub fn registra(
    tx: &Transaction<'_>,
    decisione: &Decisione,
    scritture: &[Scrittura],
    esiti: &[EsitoFile],
    adesso: i64,
) -> Result<Registrati, AppError> {
    let mut conto = Registrati::default();

    for esito in esiti {
        let Some(scrittura) = scritture.iter().find(|s| s.track_id == esito.track_id) else {
            continue;
        };
        // Una riga specchio non si riscrive mai, nemmeno se una scrittura per
        // lei è arrivata fin qui (un gruppo letto prima di un giro che ha
        // riallineato le chiavi d'album): è la copia di quel che dice il
        // proprietario, e il riconciliatore non la rimetterebbe a posto.
        if e_una_riga_specchio(tx, scrittura.track_id)? {
            continue;
        }
        // Una riga che l'utente ha dimenticato nel frattempo non si tocca, e
        // si salta **tutto** il blocco, non solo l'`UPDATE`: annotarla
        // lascerebbe un'annotazione orfana che «Dimentica» conterebbe, e
        // `riapplica_sopra_i_tag` le scriverebbe la chiave calcolata dai valori
        // del catalogo sopra i valori del file. `decidi` non le prepara
        // scritture (vedi [`BranoDaArricchire::bloccato`]); questa è la guardia
        // per lo stato letto **dentro** la transazione che scrive.
        if dimenticato(tx, scrittura.track_id)? {
            continue;
        }
        // Solo per i brani su cui si è deciso davvero qualcosa: annotare un
        // brano già a posto lo farebbe contare fra quelli «da dimenticare»,
        // prometterebbe un ritorno che non ha niente da riportare indietro, e
        // gonfierebbe il numero che il pannello mostra sul pulsante.
        if esito.applicato {
            // Prima di `aggiorna_brano`, e non è indifferente: l'annotazione
            // fotografa quel che la riga dice **adesso** sotto i campi che
            // stanno per essere coperti, cioè quel che dice il file.
            registra_arricchimento(
                tx,
                scrittura,
                esito.copertina.as_ref().map(|c| c.hash.as_str()),
                adesso,
            )?;
        }
        if let Some(copertina) = esito.copertina.as_ref() {
            registra_copertina(tx, copertina, esito.copertina_da, adesso)?;
            if !copertina.already_present {
                conto.copertine = conto.copertine.saturating_add(1);
            }
        }
        let chiave_dei_tag = aggiorna_brano(tx, scrittura, esito, adesso)?;
        // E subito dopo si rimette sopra quel che l'utente aveva corretto a
        // mano. `plan_write` non sa delle correzioni: propone il valore del
        // catalogo anche su un campo corretto a mano, come su ogni altro, e
        // `aggiorna_brano` lo scrive sulla riga e ricalcola `track_key` e
        // `album_key` da valori che della correzione non sanno niente. È questa
        // riga, `incerti::riapplica_sopra_i_tag`, a rimettere sopra i campi
        // corretti e l'identità che ne viene: senza, il brano appena arricchito
        // perderebbe la correzione e tornerebbe ad avere l'identità che aveva
        // quando si chiamava «Artista sconosciuto». Gli aggregati li rifà
        // [`ricostruisci`], a fine passata.
        crate::incerti::riapplica_sopra_i_tag(tx, scrittura.track_id, &chiave_dei_tag)?;
        conto.applicati = conto.applicati.saturating_add(1);
    }

    for (track_id, verdetto) in &decisione.astensioni {
        if e_una_riga_specchio(tx, *track_id)? {
            continue;
        }
        segna_astensione(tx, *track_id, *verdetto, adesso)?;
        conto.astenuti = conto.astenuti.saturating_add(1);
    }

    // Con le stesse guardie di un'astensione — non una riga specchio, non un
    // brano già identificato, non uno dimenticato — e per la stessa ragione:
    // è un tentativo da ricordare, non una scrittura.
    for (track_id, _) in &decisione.rifiutati {
        if e_una_riga_specchio(tx, *track_id)? {
            continue;
        }
        segna_tentativo(tx, *track_id, STATO_RIFIUTATO, adesso)?;
        conto.rifiutati = conto.rifiutati.saturating_add(1);
    }

    // Un brano arricchito può cambiare album e chiavi: i doppioni e i dischi di
    // chi sta anche su un altro dispositivo si rifanno al giro dopo (S2-5).
    if conto.applicati > 0 {
        crate::specchio::archivio::doppioni_da_rifare(tx)?;
    }

    Ok(conto)
}

/// La riga è una riga specchio, la copia di un brano di un altro dispositivo?
fn e_una_riga_specchio(tx: &Transaction<'_>, track_id: i64) -> Result<bool, AppError> {
    tx.prepare_cached(&format!(
        "SELECT 1 FROM tracks WHERE id = ?1 AND {}",
        crate::specchio::SQL_SPECCHIO_SENZA_ALIAS
    ))
    .and_then(|mut statement| statement.exists([track_id]))
    .map_err(|err| db_error("riga specchio da arricchire", &err))
}

/// La riga è stata riportata ai tag del file da [`dimentica`]?
fn dimenticato(tx: &Transaction<'_>, track_id: i64) -> Result<bool, AppError> {
    tx.prepare_cached("SELECT 1 FROM tracks WHERE id = ?1 AND enrich_status = 'undone'")
        .and_then(|mut statement| statement.exists([track_id]))
        .map_err(|err| db_error("stato di un brano da arricchire", &err))
}

/// I campi che l'arricchimento ha messo sulla riga, nella forma che va in JSON.
///
/// # Perché non è `Fields`
///
/// La stessa ragione di [`TagOriginali`], e vale la pena non farla dimenticare:
/// `Fields` vive nel dominio, e il dominio non serializza niente da sé. Questa
/// ha la stessa forma e sa diventare JSON, perché è questo crate a parlare col
/// database.
///
/// Gli `Option` vuoti non si scrivono: la riga di `track_meta_arricchita` dice
/// **cosa** viene dall'arricchimento, e un campo assente vuol dire «questo no».
/// Serializzarli come `null` renderebbe indistinguibile «non l'ho scritto io»
/// da «l'ho scritto vuoto», che è la distinzione per cui l'annotazione esiste.
///
/// # Quel che c'era sotto, e la copertina
///
/// Fino alla 2.4 l'annotazione diceva soltanto **cosa** veniva dal catalogo, e
/// non bastava. Il modo in cui non bastava si vedeva: un programma qualunque che
/// toccasse il file — un calcolatore di ReplayGain, un lettore che ci scrive il
/// conteggio degli ascolti — ne cambiava la data, la scansione lo rileggeva, e
/// `library::update_track` rimetteva sulla riga i tag del file. «Album
/// sconosciuto» tornava, la copertina spariva, e l'arricchimento non ci ripassava
/// più, perché il brano per lui era già fatto.
///
/// Per rimettere sopra lo strato di mezzo serve una risposta sola per ogni
/// campo: **il file dice ancora quel che diceva quando l'arricchimento l'ha
/// coperto?** Se sì, la corrispondenza vale ancora e si rimette; se no, il file è
/// stato ritaggato, e la parola più recente è la sua. Per poter rispondere, dalla
/// 3.0 l'annotazione porta anche [`Sotto`] — il valore del file sotto ogni campo
/// coperto — e [`Self::copertina`], che prima non si scriveva da nessuna parte.
/// Chi le legge è `incerti::arricchimento_sopra_i_tag`.
///
/// Tutto nello stesso JSON, e senza una migrazione: le annotazioni scritte prima
/// si leggono uguali, con le due parti nuove assenti — e assente vuol dire «non
/// si sa», che ha una regola sua.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct CampiArricchiti {
    /// Il titolo.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// L'interprete.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub artist: Option<String>,
    /// L'album.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub album: Option<String>,
    /// L'interprete dell'album.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub album_artist: Option<String>,
    /// L'anno.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub year: Option<i32>,
    /// Il genere.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub genre: Option<String>,
    /// Il numero di traccia.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub track_number: Option<u32>,
    /// Il numero di disco.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub disc_number: Option<u32>,
    /// L'identificativo MusicBrainz della registrazione.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mb_recording_id: Option<String>,
    /// L'identificativo MusicBrainz della pubblicazione.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mb_release_id: Option<String>,
    /// L'identificativo MusicBrainz del gruppo di pubblicazione.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mb_release_group_id: Option<String>,
    /// L'impronta della copertina che l'arricchimento ha messo sulla riga.
    ///
    /// Sotto non serve dire niente: l'arricchimento una copertina la cerca solo
    /// per i brani che non ne hanno — vedi `per_album` e `per_brano` — quindi
    /// sotto questa c'è sempre «il file non ne porta una».
    ///
    /// `None` anche sulle annotazioni scritte fino alla 2.4, che la copertina non
    /// la ricordavano: lì vuol dire «non si sa».
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub copertina: Option<String>,
    /// Quel che il file diceva sotto ciascuno dei campi qui sopra.
    #[serde(default, skip_serializing_if = "Sotto::e_vuoto")]
    pub sotto: Sotto,
}

impl From<&Fields> for CampiArricchiti {
    fn from(campi: &Fields) -> Self {
        Self {
            title: campi.title.clone(),
            artist: campi.artist.clone(),
            album: campi.album.clone(),
            album_artist: campi.album_artist.clone(),
            year: campi.year,
            genre: campi.genre.clone(),
            track_number: campi.track_number,
            disc_number: campi.disc_number,
            mb_recording_id: campi.mb_recording_id.clone(),
            mb_release_id: campi.mb_release_id.clone(),
            mb_release_group_id: campi.mb_release_group_id.clone(),
            copertina: None,
            sotto: Sotto::default(),
        }
    }
}

impl CampiArricchiti {
    /// Non resta niente da annotare: né un campo, né una copertina.
    ///
    /// È il momento in cui la riga di `track_meta_arricchita` va tolta invece che
    /// riscritta: un'annotazione vuota prometterebbe al pannello un brano «da
    /// dimenticare» su cui l'arricchimento non ha più niente.
    #[must_use]
    pub fn e_vuota(&self) -> bool {
        self.title.is_none()
            && self.artist.is_none()
            && self.album.is_none()
            && self.album_artist.is_none()
            && self.year.is_none()
            && self.genre.is_none()
            && self.track_number.is_none()
            && self.disc_number.is_none()
            && self.mb_recording_id.is_none()
            && self.mb_release_id.is_none()
            && self.mb_release_group_id.is_none()
            && self.copertina.is_none()
    }

    /// Questa passata, posata sopra l'annotazione di quella prima.
    ///
    /// # Perché fondere, e non sostituire
    ///
    /// Fino alla 2.4 l'annotazione nuova sostituiva la vecchia per intero, e non
    /// si vedeva: serviva a dire «da dove viene», e i campi della passata prima
    /// restavano comunque sulla riga. Adesso l'annotazione serve anche a
    /// **rimetterli**, dopo che una scansione ha riletto il file — e un album
    /// scritto dalla prima passata e dimenticato dalla seconda, che su quel brano
    /// ha deciso soltanto il titolo, tornerebbe «Album sconosciuto» al primo
    /// programma che tocca il file.
    ///
    /// Quindi: i campi di questa passata vincono, quelli della passata prima che
    /// questa non ha toccato restano, e lo stesso vale per la copertina.
    ///
    /// # Quel che c'era sotto
    ///
    /// Per un campo che la passata prima **non** aveva coperto, sotto c'è quel che
    /// la riga dice adesso — cioè il file, `file`. Per uno che aveva già coperto
    /// no: adesso la riga dice il valore del catalogo, e il file sta sotto quello.
    /// Si tiene allora quel che la passata prima aveva scritto, compreso il suo
    /// «non si sa» se era un'annotazione della 2.4.
    fn sopra(mut self, prima: Option<&Self>, file: &TagDelFile, copertina: Option<&str>) -> Self {
        macro_rules! fondi {
            ($campo:ident) => {
                match prima {
                    Some(prima) if prima.$campo.is_some() => {
                        if self.$campo.is_none() {
                            self.$campo = prima.$campo.clone();
                        }
                        self.sotto.$campo = prima.sotto.$campo.clone();
                    }
                    _ => {
                        if self.$campo.is_some() {
                            self.sotto.$campo = Some(file.$campo.clone());
                        }
                    }
                }
            };
        }
        fondi!(title);
        fondi!(artist);
        fondi!(album);
        fondi!(album_artist);
        fondi!(year);
        fondi!(genre);
        fondi!(track_number);
        fondi!(disc_number);
        fondi!(mb_recording_id);
        fondi!(mb_release_id);
        fondi!(mb_release_group_id);
        self.copertina = copertina
            .map(str::to_owned)
            .or_else(|| prima.and_then(|p| p.copertina.clone()));
        self
    }
}

/// Quel che il file diceva sotto i campi che l'arricchimento ha coperto.
///
/// Un campo per ogni campo di [`CampiArricchiti`], e tre stati per ciascuno — è
/// la ragione dell'`Option` dentro l'`Option`:
///
/// * **assente** (`None`, e nel JSON la chiave non c'è): non si sa. È il caso di
///   ogni annotazione scritta fino alla 2.4, e di un campo coperto da una di
///   quelle e ricoperto dopo;
/// * **`null`** (`Some(None)`): il file quel campo non l'aveva, o aveva soltanto
///   il ripiego — il titolo preso dal nome del file, «Artista sconosciuto»,
///   «Album sconosciuto». È di gran lunga il caso più frequente, perché
///   l'arricchimento riempie soprattutto dei buchi;
/// * **un valore** (`Some(Some(v))`): il file diceva `v`, e il catalogo l'ha
///   sostituito — un titolo tutto minuscolo, un anno sbagliato.
///
/// «Non si sa» e «non c'era» non si possono fondere in uno: il primo va trattato
/// con prudenza, il secondo è una risposta esatta.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Sotto {
    /// Sotto il titolo.
    #[serde(
        default,
        deserialize_with = "presente",
        skip_serializing_if = "Option::is_none"
    )]
    pub title: Option<Option<String>>,
    /// Sotto l'interprete.
    #[serde(
        default,
        deserialize_with = "presente",
        skip_serializing_if = "Option::is_none"
    )]
    pub artist: Option<Option<String>>,
    /// Sotto l'album.
    #[serde(
        default,
        deserialize_with = "presente",
        skip_serializing_if = "Option::is_none"
    )]
    pub album: Option<Option<String>>,
    /// Sotto l'interprete dell'album.
    #[serde(
        default,
        deserialize_with = "presente",
        skip_serializing_if = "Option::is_none"
    )]
    pub album_artist: Option<Option<String>>,
    /// Sotto l'anno.
    #[serde(
        default,
        deserialize_with = "presente",
        skip_serializing_if = "Option::is_none"
    )]
    pub year: Option<Option<i32>>,
    /// Sotto il genere.
    #[serde(
        default,
        deserialize_with = "presente",
        skip_serializing_if = "Option::is_none"
    )]
    pub genre: Option<Option<String>>,
    /// Sotto il numero di traccia.
    #[serde(
        default,
        deserialize_with = "presente",
        skip_serializing_if = "Option::is_none"
    )]
    pub track_number: Option<Option<u32>>,
    /// Sotto il numero di disco.
    #[serde(
        default,
        deserialize_with = "presente",
        skip_serializing_if = "Option::is_none"
    )]
    pub disc_number: Option<Option<u32>>,
    /// Sotto l'identificativo MusicBrainz della registrazione.
    #[serde(
        default,
        deserialize_with = "presente",
        skip_serializing_if = "Option::is_none"
    )]
    pub mb_recording_id: Option<Option<String>>,
    /// Sotto l'identificativo MusicBrainz della pubblicazione.
    #[serde(
        default,
        deserialize_with = "presente",
        skip_serializing_if = "Option::is_none"
    )]
    pub mb_release_id: Option<Option<String>>,
    /// Sotto l'identificativo MusicBrainz del gruppo di pubblicazione.
    #[serde(
        default,
        deserialize_with = "presente",
        skip_serializing_if = "Option::is_none"
    )]
    pub mb_release_group_id: Option<Option<String>>,
}

impl Sotto {
    /// Non si sa niente di nessun campo: è quel che si legge da un'annotazione
    /// della 2.4, e quel che non vale la pena scrivere.
    #[must_use]
    pub fn e_vuoto(&self) -> bool {
        self.title.is_none()
            && self.artist.is_none()
            && self.album.is_none()
            && self.album_artist.is_none()
            && self.year.is_none()
            && self.genre.is_none()
            && self.track_number.is_none()
            && self.disc_number.is_none()
            && self.mb_recording_id.is_none()
            && self.mb_release_id.is_none()
            && self.mb_release_group_id.is_none()
    }
}

/// Legge un campo di [`Sotto`] tenendo `null` distinto da «assente».
///
/// Serde da solo li tratterebbe allo stesso modo: su un `Option` una chiave
/// `null` e una chiave che non c'è diventano entrambe `None`. La chiave che non
/// c'è la copre già `#[serde(default)]`; questa funzione, che serde chiama solo
/// quando la chiave c'è, avvolge in un `Some` anche il `null`.
fn presente<'de, D, T>(deserializer: D) -> Result<Option<Option<T>>, D::Error>
where
    D: serde::Deserializer<'de>,
    T: Deserialize<'de>,
{
    Option::<T>::deserialize(deserializer).map(Some)
}

/// Quel che un file dice di un brano, nella forma in cui lo si confronta con [`Sotto`].
///
/// # I ripieghi tornano assenze
///
/// La riga porta il titolo preso dal nome del file quando il tag non c'è, e
/// «Artista sconosciuto», «Album sconosciuto»: sono i ripieghi di
/// `library::read_track`. Per il confronto valgono tutti come **assenza**, e per
/// il titolo non è un dettaglio. Il ripiego dipende dal nome del file, e un file
/// senza titolo che viene rinominato o spostato dentro di sé non è cambiato: se il
/// confronto guardasse il ripiego, spostare un brano arricchito gli toglierebbe il
/// titolo che il catalogo gli aveva trovato.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct TagDelFile {
    /// Il titolo, senza il ripiego dal nome del file.
    pub(crate) title: Option<String>,
    /// L'interprete, senza «Artista sconosciuto».
    pub(crate) artist: Option<String>,
    /// L'album, senza «Album sconosciuto».
    pub(crate) album: Option<String>,
    /// L'interprete dell'album.
    pub(crate) album_artist: Option<String>,
    /// L'anno.
    pub(crate) year: Option<i32>,
    /// Il genere.
    pub(crate) genre: Option<String>,
    /// Il numero di traccia.
    pub(crate) track_number: Option<u32>,
    /// Il numero di disco.
    pub(crate) disc_number: Option<u32>,
    /// L'identificativo MusicBrainz della registrazione.
    pub(crate) mb_recording_id: Option<String>,
    /// L'identificativo MusicBrainz della pubblicazione.
    pub(crate) mb_release_id: Option<String>,
    /// L'identificativo MusicBrainz del gruppo di pubblicazione.
    pub(crate) mb_release_group_id: Option<String>,
}

impl TagDelFile {
    /// Dalla riga che la scansione ha appena letto dal file, ripieghi compresi.
    pub(crate) fn della_riga_letta(riga: &crate::library::TrackRow) -> Self {
        Self {
            title: senza_ripiego_del_titolo(&riga.title, &riga.path),
            artist: senza_ripiego(&riga.artist, UNKNOWN_ARTIST),
            album: senza_ripiego(&riga.album, UNKNOWN_ALBUM),
            album_artist: riga.album_artist.clone(),
            year: riga.year.and_then(|anno| i32::try_from(anno).ok()),
            genre: riga.genre.clone(),
            track_number: riga.track_number.and_then(|n| u32::try_from(n).ok()),
            disc_number: riga.disc_number.and_then(|n| u32::try_from(n).ok()),
            mb_recording_id: riga.mb_recording_id.clone(),
            mb_release_id: riga.mb_release_id.clone(),
            mb_release_group_id: riga.mb_release_group_id.clone(),
        }
    }
}

/// Il titolo come lo dice il tag: `None` quando la riga porta il ripiego dal nome
/// del file.
///
/// Un tag che dice esattamente la radice del nome si confonde col ripiego, ed è
/// giusto così: per chi guarda la libreria sono la stessa cosa.
fn senza_ripiego_del_titolo(titolo: &str, percorso: &str) -> Option<String> {
    (titolo != file_stem(percorso)).then(|| titolo.to_owned())
}

/// Un valore come lo dice il tag: `None` quando è il ripiego della scansione.
fn senza_ripiego(valore: &str, ripiego: &str) -> Option<String> {
    (valore != ripiego).then(|| valore.to_owned())
}

/// L'annotazione di un brano, se ce n'è una che si legga.
///
/// Un JSON illeggibile — scritto da una versione futura, o rovinato — vale
/// «nessuna annotazione» e non un errore: è la stessa regola di
/// `incerti::riapplica`, e per la stessa ragione. Chi scrive dopo la riscrive
/// intera.
///
/// # Errori
///
/// `db.queryFailed` se il database non risponde.
pub(crate) fn annotazione(
    connection: &Connection,
    track_id: i64,
) -> Result<Option<CampiArricchiti>, AppError> {
    let mut statement = connection
        .prepare_cached("SELECT campi FROM track_meta_arricchita WHERE track_id = ?1")
        .map_err(|err| db_error("lettura di un'annotazione di arricchimento", &err))?;
    match statement.query_row([track_id], |row| row.get::<_, String>(0)) {
        Ok(json) => Ok(serde_json::from_str(&json).ok()),
        Err(rusqlite::Error::QueryReturnedNoRows) => Ok(None),
        Err(err) => Err(db_error("lettura di un'annotazione di arricchimento", &err)),
    }
}

/// Quel che la riga dice adesso, nella forma di [`TagDelFile`].
///
/// Si legge dentro la transazione che sta per coprirla, e non da
/// [`Scrittura::originali`]: quelli sono stati letti minuti prima, prima della
/// rete, e in mezzo una scansione può aver riletto il file.
fn tag_della_riga(tx: &Transaction<'_>, track_id: i64) -> Result<TagDelFile, AppError> {
    type Riga = (
        String,
        String,
        String,
        String,
        Option<String>,
        Option<i64>,
        Option<String>,
        Option<i64>,
        Option<i64>,
        (Option<String>, Option<String>, Option<String>),
    );
    let letta: Option<Riga> = tx
        .prepare_cached(
            "SELECT COALESCE(path, fonte_url, ''), title, artist, album, album_artist, year,
                    genre, track_number, disc_number, mb_recording_id, mb_release_id,
                    mb_release_group_id
               FROM tracks WHERE id = ?1",
        )
        .and_then(|mut statement| {
            statement
                .query_row([track_id], |row| {
                    Ok((
                        row.get(0)?,
                        row.get(1)?,
                        row.get(2)?,
                        row.get(3)?,
                        row.get(4)?,
                        row.get(5)?,
                        row.get(6)?,
                        row.get(7)?,
                        row.get(8)?,
                        (row.get(9)?, row.get(10)?, row.get(11)?),
                    ))
                })
                .optional()
        })
        .map_err(|err| db_error("lettura di un brano da arricchire", &err))?;
    let Some((percorso, titolo, artista, album, album_artist, anno, genere, traccia, disco, mb)) =
        letta
    else {
        // La riga non c'è più: l'`UPDATE` che segue non troverà niente, e
        // quel che si annota qui non lo leggerà nessuno.
        return Ok(TagDelFile::default());
    };
    Ok(TagDelFile {
        title: senza_ripiego_del_titolo(&titolo, &percorso),
        artist: senza_ripiego(&artista, UNKNOWN_ARTIST),
        album: senza_ripiego(&album, UNKNOWN_ALBUM),
        album_artist,
        year: anno.and_then(|a| i32::try_from(a).ok()),
        genre: genere,
        track_number: traccia.and_then(|n| u32::try_from(n).ok()),
        disc_number: disco.and_then(|n| u32::try_from(n).ok()),
        mb_recording_id: mb.0,
        mb_release_id: mb.1,
        mb_release_group_id: mb.2,
    })
}

/// Annota che questi campi della riga vengono dall'arricchimento.
///
/// # `ON CONFLICT DO UPDATE`, e non `INSERT OR IGNORE`
///
/// È il contrario di quel che faceva la fotografia dei tag in `enrich_undo`, e
/// il contrario è giusto perché le due righe dicono due cose opposte. Quella
/// diceva «com'era il file **prima** che Rymembra ci mettesse le mani», e andava
/// scritta una volta sola: sovrascriverla avrebbe riportato il file a una
/// versione che l'utente non aveva mai visto, cioè a quella scritta da noi il
/// giro prima. Questa dice «cosa c'è **adesso** sulla riga che venga da un
/// catalogo», e la verità è sempre l'ultima passata: una decisione più recente,
/// da una fonte più sicura, sostituisce quella di prima — campo per campo, però,
/// e non per intero: vedi [`CampiArricchiti::sopra`].
///
/// Nessun percorso in tabella, per la stessa ragione: l'annotazione descrive la
/// riga, non un file, e la riga la si ritrova per `track_id` anche dopo che il
/// suo file è stato spostato.
///
/// Va chiamata **prima** di `aggiorna_brano`: quel che c'era sotto lo si legge
/// dalla riga, e dopo la riga dice già il catalogo.
fn registra_arricchimento(
    tx: &Transaction<'_>,
    scrittura: &Scrittura,
    copertina: Option<&str>,
    adesso: i64,
) -> Result<(), AppError> {
    let prima = annotazione(tx, scrittura.track_id)?;
    let file = tag_della_riga(tx, scrittura.track_id)?;
    let fusa = CampiArricchiti::from(&scrittura.campi).sopra(prima.as_ref(), &file, copertina);
    let campi = serde_json::to_string(&fusa).map_err(|err| {
        AppError::new(ErrorCode::InternalUnexpected {
            detail: Some("serializzazione dei campi arricchiti".to_owned()),
        })
        .with_cause(err.to_string())
    })?;
    tx.prepare_cached(
        "INSERT INTO track_meta_arricchita (track_id, campi, fonte, confidenza, set_at)
         VALUES (?1, ?2, ?3, ?4, ?5)
         ON CONFLICT(track_id) DO UPDATE SET
           campi = excluded.campi,
           fonte = excluded.fonte,
           confidenza = excluded.confidenza,
           set_at = excluded.set_at",
    )
    .and_then(|mut statement| {
        statement.execute(rusqlite::params![
            scrittura.track_id,
            campi,
            scrittura.fonte,
            scrittura.confidenza,
            adesso
        ])
    })
    .map(|_| ())
    .map_err(|err| db_error("annotazione dei metadati arricchiti", &err))
}

/// Registra una copertina nello schema, se non c'era già.
fn registra_copertina(
    tx: &Transaction<'_>,
    copertina: &StoredCover,
    provenienza: Option<&str>,
    adesso: i64,
) -> Result<(), AppError> {
    tx.prepare_cached(
        "INSERT OR IGNORE INTO cover_art
           (hash, mime_type, width, height, byte_size, source, created_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
    )
    .and_then(|mut statement| {
        statement.execute(rusqlite::params![
            copertina.hash,
            copertina.mime_type,
            copertina.width,
            copertina.height,
            i64::try_from(copertina.byte_size).unwrap_or(0),
            provenienza.unwrap_or("provider"),
            adesso,
        ])
    })
    .map(|_| ())
    .map_err(|err| db_error("registrazione di una copertina arricchita", &err))
}

/// Riscrive la riga con quel che l'arricchimento ha deciso.
///
/// # `date_modified` e `file_size` non compaiono, ed è il cuore del pacchetto
///
/// Fin qui li scriveva, e **doveva**: i tag li aveva appena riscritti lui, la
/// data sul disco era cambiata, e non riportarla in tabella avrebbe fatto
/// rileggere per intero ogni file arricchito alla scansione successiva. Ora il
/// file non lo tocca nessuno: la riga porta già la data e la dimensione vere, e
/// riscriverle sarebbe nel migliore dei casi inutile e nel peggiore sbagliato —
/// una misura presa mentre un altro programma sta salvando quel file
/// dichiarerebbe «visto, è questo» un contenuto che nessuno ha letto, e la
/// scansione dopo lo salterebbe.
fn aggiorna_brano(
    tx: &Transaction<'_>,
    scrittura: &Scrittura,
    esito: &EsitoFile,
    adesso: i64,
) -> Result<String, AppError> {
    // Le chiavi si ricalcolano dai valori **finali**, non da quelli trovati:
    // `plan_write` può aver deciso di non scrivere un campo, e una chiave
    // derivata da un titolo che sul file non c'è non ritroverebbe mai il brano.
    let titolo = scrittura
        .campi
        .title
        .clone()
        .or_else(|| scrittura.originali.title.clone())
        .unwrap_or_default();
    let artista = scrittura
        .campi
        .artist
        .clone()
        .or_else(|| scrittura.originali.artist.clone())
        .unwrap_or_default();
    let album = scrittura
        .campi
        .album
        .clone()
        .or_else(|| scrittura.originali.album.clone())
        .unwrap_or_else(|| UNKNOWN_ALBUM.to_owned());

    let track_key = TrackKey::compute(TrackKeyInput {
        artist: Some(&artista),
        title: Some(&titolo),
        album: Some(&album),
    })
    .into_string();
    let album_key = album_group_key(&album, &scrittura.path);

    tx.prepare_cached(
        "UPDATE tracks SET
           title = COALESCE(?2, title),
           artist = COALESCE(?3, artist),
           album = COALESCE(?4, album),
           album_artist = COALESCE(?5, album_artist),
           year = COALESCE(?6, year),
           genre = COALESCE(?7, genre),
           track_number = COALESCE(?8, track_number),
           disc_number = COALESCE(?9, disc_number),
           mb_recording_id = COALESCE(?10, mb_recording_id),
           mb_release_id = COALESCE(?11, mb_release_id),
           mb_release_group_id = COALESCE(?12, mb_release_group_id),
           cover_art_hash = COALESCE(?13, cover_art_hash),
           -- Non su un brano corretto: vedi `incerti::riapplica_sopra_i_tag`.
           track_key = CASE WHEN EXISTS
                         (SELECT 1 FROM track_overrides WHERE track_id = ?1)
                       THEN track_key ELSE ?14 END,
           album_key = ?15,
           enrich_status = 'ok',
           enrich_attempted_at = ?16,
           enrich_source = ?17,
           enrich_confidence = ?18
         WHERE id = ?1",
    )
    .and_then(|mut statement| {
        statement.execute(rusqlite::params![
            scrittura.track_id,
            scrittura.campi.title,
            scrittura.campi.artist,
            scrittura.campi.album,
            scrittura.campi.album_artist,
            scrittura.campi.year,
            scrittura.campi.genre,
            scrittura.campi.track_number,
            scrittura.campi.disc_number,
            scrittura.campi.mb_recording_id,
            scrittura.campi.mb_release_id,
            scrittura.campi.mb_release_group_id,
            esito.copertina.as_ref().map(|c| c.hash.as_str()),
            track_key,
            album_key,
            adesso,
            scrittura.fonte,
            scrittura.confidenza,
        ])
    })
    .map(|_| track_key)
    .map_err(|err| db_error("aggiornamento di un brano arricchito", &err))
}

/// Ricorda che si è provato e non si è applicato niente.
///
/// `AND mb_recording_id IS NULL`: un brano già identificato non si declassa. Se
/// porta un identificativo MusicBrainz — perché lo aveva nei tag, o perché una
/// passata precedente lo ha applicato — una ricerca che oggi non lo ritrova non
/// è una ragione per marchiarlo come sconosciuto.
///
/// E non sopra `undone`: `needs-review` o `no-match` lo rimetterebbero fra i
/// candidati allo scadere dell'attesa, e la passata dopo riapplicherebbe quel
/// che l'utente ha dimenticato. Vedi [`candidato_where`].
fn segna_astensione(
    tx: &Transaction<'_>,
    track_id: i64,
    verdetto: Verdetto,
    adesso: i64,
) -> Result<(), AppError> {
    segna_tentativo(tx, track_id, verdetto.as_str(), adesso)
}

/// Ricorda un tentativo senza scrittura: lo `stato`, e quando.
///
/// Il corpo di [`segna_astensione`], con le sue due guardie, e la stessa riga
/// per un brano la cui domanda è stata rifiutata ([`STATO_RIFIUTATO`]): un
/// tentativo andato male non declassa un brano identificato, e non riapre uno
/// dimenticato, più di quanto lo faccia un'astensione.
fn segna_tentativo(
    tx: &Transaction<'_>,
    track_id: i64,
    stato: &str,
    adesso: i64,
) -> Result<(), AppError> {
    tx.prepare_cached(
        "UPDATE tracks SET enrich_status = ?2, enrich_attempted_at = ?3
         WHERE id = ?1 AND mb_recording_id IS NULL
           AND COALESCE(enrich_status, '') <> 'undone'",
    )
    .and_then(|mut statement| statement.execute(rusqlite::params![track_id, stato, adesso]))
    .map(|_| ())
    .map_err(|err| db_error("annotazione di un tentativo", &err))
}

/// Ricostruisce gli aggregati dopo una passata.
///
/// Va chiamata, e non è un dettaglio di igiene: l'arricchimento scrive
/// `mb_release_group_id` su brani che prima non l'avevano, e sono esattamente
/// gli identificativi con cui [`rymembra_domain::album::build_album_groups`]
/// **fonde** i gruppi. Senza la ricostruzione, un disco che l'arricchimento ha
/// appena dimostrato essere uno solo resterebbe spezzato nelle due schede in cui
/// era prima.
///
/// # Errori
///
/// `db.queryFailed` se il database non risponde.
pub fn ricostruisci(tx: &Transaction<'_>) -> Result<(), AppError> {
    rebuild_aggregates(tx).map(|_| ())
}

// ── dimenticare l'arricchimento ─────────────────────────────────────────────

/// Quanti brani un ritorno indietro ha riportato, e quanti no.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Annullati {
    /// Brani riportati a quel che dice il loro file.
    pub riportati: usize,
    /// Brani che non si sono potuti riportare.
    pub falliti: usize,
}

/// Dimentica l'arricchimento e rimette ogni riga sui tag del suo file.
///
/// # Perché basta rileggere il file
///
/// Perché il file non l'ha toccato nessuno, ed è tutto il punto della 2.3.1.
/// Fino alla 2.3.0 disfare voleva dire **riscrivere** migliaia di file dai tag
/// fotografati in `enrich_undo` prima di toccarli — un'operazione lunga,
/// rischiosa (un file bloccato, una chiavetta staccata a metà) e con una
/// fotografia da mantenere per sempre, perché senza di quella non si tornava
/// indietro. Adesso la fotografia è il file stesso: si rilegge, e per
/// costruzione dice esattamente quel che diceva prima della passata.
///
/// # L'ordine, e perché la correzione a mano viene per ultima
///
/// Per ogni brano: si cancella l'annotazione, si riscrive la riga dai tag
/// grezzi, e **poi** [`crate::incerti::riapplica`] rimette sopra quel che
/// l'utente aveva corretto. Dimenticare l'arricchimento non è dimenticare le
/// correzioni a mano: quelle stanno in un'altra tabella proprio perché questo
/// gesto non possa portarle via — vedi il commento della migrazione 019.
///
/// La copertina resta. Non sta nel file, sta nello store di Rymembra, e toglierla
/// vorrebbe dire rendere grigio in griglia un disco che l'utente vede
/// illustrato da mesi: è l'unica cosa che l'arricchimento aggiunge senza
/// sostituire niente, e dimenticarla non riporterebbe indietro nessun dato.
///
/// La rilettura dei file avviene **fuori** dalla transazione, come in ogni
/// altra passata di questo modulo: aprire migliaia di file tenendo il lucchetto
/// della libreria vorrebbe dire un'applicazione ferma per tutto quel tempo. Chi
/// tiene quel lucchetto usa le tre metà — [`da_dimenticare`],
/// [`rileggi_i_file`], [`registra_dimenticati`] — e lo lascia per quella di
/// mezzo: vedi [`DaDimenticare`].
///
/// # Errori
///
/// `db.queryFailed` se il database non risponde. Un file che non si rilegge —
/// una radice di rete staccata, un disco esterno spento — **non** fa fallire
/// il gesto: si conta fra i `falliti`, la sua annotazione **resta** dov'è, e
/// riprovare quando quel disco c'è porta a termine il lavoro. Cancellarla
/// lascerebbe la riga arricchita senza più niente che dica da dove viene.
pub fn dimentica(connection: &mut Connection) -> Result<Annullati, AppError> {
    let da_fare = da_dimenticare(connection)?;
    let riletti = rileggi_i_file(da_fare);
    registra_dimenticati(connection, riletti)
}

/// I brani arricchiti da riportare ai tag del loro file, letti dal database.
///
/// La prima delle tre metà di [`dimentica`], separate perché fra la prima e
/// l'ultima si apre un file per ogni brano arricchito, e su una radice di rete che dorme ogni apertura può costare
/// secondi. Con il lucchetto della libreria in mano voleva dire scansione,
/// backup e play fermi per tutto quel tempo, e la finestra che dopo quattro
/// secondi rinunciava a ogni comando con `db.locked`.
#[derive(Debug)]
pub struct DaDimenticare {
    righe: Vec<(i64, String)>,
    /// I brani d'immagine CD arricchiti, e quelli del cloud: questi non si
    /// rileggono qui. Vedi [`rileggi_i_file`].
    d_immagine: Vec<i64>,
}

/// I tag riletti dai file, da registrare nel database.
#[derive(Debug)]
pub struct Riletti {
    righe: Vec<(i64, String, Fields)>,
    /// I brani d'immagine, passati così come sono: li ricostruirà la scansione.
    d_immagine: Vec<i64>,
    falliti: usize,
}

/// Legge i brani da riportare. Vedi [`DaDimenticare`].
///
/// # Errori
///
/// `db.queryFailed` se il database non risponde.
pub fn da_dimenticare(connection: &Connection) -> Result<DaDimenticare, AppError> {
    let tutte: Vec<(i64, String, bool)> = {
        let mut statement = connection
            .prepare(&format!(
                // Un brano del cloud va con quelli d'immagine: non si apre da
                // qui (si aprirebbe col disco), lo rilegge la scansione.
                //
                // Una riga specchio non c'è: `FUORI_DALLA_NUVOLA` la tiene
                // fuori da «ha un file qui», e `NOT` la metterebbe fra quelle
                // d'immagine, che `registra_dimenticati` non aggiorna — un
                // «fallito» per sempre. Non si arricchisce (vedi
                // [`leggi_gruppo`]), e se una build di prima ne ha lasciata
                // un'annotazione, questa non la riporta da nessun file.
                "SELECT m.track_id, t.path, t.immagine IS NOT NULL OR NOT ({fuori})
                 FROM track_meta_arricchita m
                 JOIN tracks t ON t.id = m.track_id
                 WHERE t.path IS NOT NULL AND {non_specchio}
                 ORDER BY m.set_at DESC",
                fuori = crate::nuvola::FUORI_DALLA_NUVOLA,
                non_specchio = crate::specchio::SQL_NON_SPECCHIO,
            ))
            .map_err(|err| db_error("elenco dei brani arricchiti", &err))?;
        let righe = statement
            .query_map([], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)))
            .map_err(|err| db_error("elenco dei brani arricchiti", &err))?;
        righe
            .collect::<Result<Vec<_>, _>>()
            .map_err(|err| db_error("elenco dei brani arricchiti", &err))?
    };
    let mut da_fare = DaDimenticare {
        righe: Vec::new(),
        d_immagine: Vec::new(),
    };
    for (track_id, percorso, d_immagine) in tutte {
        if d_immagine {
            da_fare.d_immagine.push(track_id);
        } else {
            da_fare.righe.push((track_id, percorso));
        }
    }
    Ok(da_fare)
}

/// Rilegge i tag dei file. **Non tocca il database**: vedi [`DaDimenticare`].
/// Un file che non si rilegge si conta e si prosegue.
///
/// # I brani d'immagine non si rileggono qui
///
/// Un brano d'immagine CD non ha un file suo: il suo percorso è
/// `…\Album.cue|03`, e l'audio sta nell'immagine di tutto il disco. Rileggere
/// i tag dell'immagine darebbe a ogni brano quelli del disco intero — lo stesso
/// titolo a tutti, nessun numero di traccia — e il titolo vero sta nel `.cue`,
/// che si legge solo insieme all'immagine, nella lettura d'immagine della
/// scansione. Quella lettura qui non si rifà: i brani d'immagine passano oltre
/// così come sono, e [`registra_dimenticati`] li segna da rileggere alla
/// prossima scansione, che li ricostruisce dal foglio.
///
/// Lo stesso per un brano del cloud: qui i file si aprono col disco, e il suo
/// percorso `nuvola://…` il disco non lo conosce. La scansione sì.
#[must_use]
pub fn rileggi_i_file(da_fare: DaDimenticare) -> Riletti {
    let mut riletti = Riletti {
        righe: Vec::new(),
        d_immagine: da_fare.d_immagine,
        falliti: 0,
    };
    for (track_id, percorso) in da_fare.righe {
        let Ok(tags) = crate::metadata::read_tags(&crate::files::LocalFiles, &percorso) else {
            riletti.falliti = riletti.falliti.saturating_add(1);
            continue;
        };
        riletti.righe.push((
            track_id,
            percorso,
            Fields {
                title: tags.title,
                artist: tags.artist,
                album: tags.album,
                album_artist: tags.album_artist,
                year: tags.year,
                genre: tags.genre,
                track_number: tags.track_number,
                disc_number: tags.disc_number,
                mb_recording_id: tags.mb_recording_id,
                mb_release_id: tags.mb_release_id,
                mb_release_group_id: tags.mb_release_group_id,
            },
        ));
    }
    riletti
}

/// Registra nel database quel che [`rileggi_i_file`] ha riletto.
///
/// # Il brano che nel frattempo ha cambiato file
///
/// Fra la lettura e questa scrittura il lucchetto era libero, e una scansione
/// può aver spostato la riga su un altro percorso — un file rinominato, una
/// cartella riordinata. I tag riletti sono quelli del file di **prima**, e
/// scriverli sopra quello di adesso sarebbe un brano che prende il titolo di un
/// altro. Si salta, contato fra i `falliti`: l'annotazione resta, e il gesto
/// ripetuto lo riporta dal file giusto. Una riga che non c'è più non ha niente
/// da riportare, e non si conta.
///
/// # I brani d'immagine: da rileggere alla prossima scansione
///
/// Per un brano d'immagine non c'è niente di riletto da scrivere (vedi
/// [`rileggi_i_file`]). Si toglie l'annotazione, si chiude lo stato come per
/// gli altri, e si mette `date_modified = -1` — la stessa sentinella di
/// «Rileggi tutti i tag», `library::rileggi_tutti_i_tag` — così la prossima
/// scansione vede la riga cambiata e la riscrive dal `.cue`. Senza più
/// l'annotazione, quella rilettura non rimette sopra l'arricchimento. Fino ad
/// allora la riga mostra quel che mostrava: il ritorno si vede alla scansione,
/// non subito. Si contano fra i `riportati`, perché il gesto per loro è
/// compiuto e ripeterlo non cambierebbe niente; fra i `falliti` va solo una
/// riga che nel frattempo non è più un brano d'immagine, che il gesto ripetuto
/// riporta dal suo file.
///
/// # Errori
///
/// `db.queryFailed` se il database non risponde.
pub fn registra_dimenticati(
    connection: &mut Connection,
    riletti: Riletti,
) -> Result<Annullati, AppError> {
    let Riletti {
        righe,
        d_immagine,
        falliti,
    } = riletti;
    let mut conto = Annullati {
        falliti,
        ..Annullati::default()
    };

    let tx = crate::library::transazione_di_scrittura(connection)
        .map_err(|err| db_error("apertura della transazione di ritorno", &err))?;
    let mut toccati = Toccati::nessuno();
    let ids: Vec<i64> = righe.iter().map(|(id, _, _)| *id).collect();
    toccati.segna_brani(&tx, &ids)?;
    for (track_id, percorso, grezzi) in &righe {
        let adesso: Option<String> = tx
            .prepare_cached("SELECT path FROM tracks WHERE id = ?1")
            .and_then(|mut statement| statement.query_row([track_id], |row| row.get(0)).optional())
            .map_err(|err| db_error("percorso di un brano da riportare", &err))?;
        match adesso {
            None => continue,
            Some(adesso) if adesso != *percorso => {
                conto.falliti = conto.falliti.saturating_add(1);
                continue;
            }
            Some(_) => {}
        }
        rimetti_i_tag_del_file(&tx, *track_id, percorso, grezzi)?;
        conto.riportati = conto.riportati.saturating_add(1);
    }
    for track_id in &d_immagine {
        // `AND immagine IS NOT NULL`: la riga è ancora un brano d'immagine. Se
        // nel frattempo una scansione l'ha fatta tornare un file intero, la
        // sentinella da sola non basterebbe — l'annotazione resta, e il gesto
        // ripetuto la riporta dal file come le altre.
        let segnate = tx
            .prepare_cached(
                "UPDATE tracks SET
                   date_modified = -1,
                   enrich_status = 'undone', enrich_source = NULL, enrich_confidence = NULL
                 WHERE id = ?1
                   AND (immagine IS NOT NULL
                        OR (path >= 'nuvola://' AND path < 'nuvola:/0'))",
            )
            .and_then(|mut statement| statement.execute([track_id]))
            .map_err(|err| db_error("rilettura chiesta per un brano d'immagine", &err))?;
        if segnate == 0 {
            let c_e: bool = tx
                .prepare_cached("SELECT EXISTS (SELECT 1 FROM tracks WHERE id = ?1)")
                .and_then(|mut statement| statement.query_row([track_id], |row| row.get(0)))
                .map_err(|err| db_error("rilettura chiesta per un brano d'immagine", &err))?;
            if c_e {
                conto.falliti = conto.falliti.saturating_add(1);
            }
            continue;
        }
        tx.prepare_cached("DELETE FROM track_meta_arricchita WHERE track_id = ?1")
            .and_then(|mut statement| statement.execute([track_id]))
            .map_err(|err| db_error("cancellazione di un'annotazione di arricchimento", &err))?;
        conto.riportati = conto.riportati.saturating_add(1);
    }
    toccati.segna_brani(&tx, &ids)?;
    // Un brano riportato ai tag del file può cambiare disco: i doppioni e le chiavi
    // d'album si rifanno al giro dopo (S2-5).
    if conto.riportati > 0 {
        crate::specchio::archivio::doppioni_da_rifare(&tx)?;
    }
    ricostruisci_aggregati(&tx, &toccati)?;
    tx.commit()
        .map_err(|err| db_error("chiusura della transazione di ritorno", &err))?;

    Ok(conto)
}

/// Riporta una riga ai tag grezzi del suo file, e toglie l'annotazione.
///
/// I ripieghi sono **gli stessi di `library::read_track`**, e devono esserlo:
/// il titolo che diventa la radice del nome del file, «Artista sconosciuto»,
/// «Album sconosciuto». Sceglierne altri qui vorrebbe dire che dimenticare
/// l'arricchimento lascia una riga diversa da quella che una riscansione dello
/// stesso file produrrebbe un minuto dopo — e la differenza si vedrebbe come un
/// brano che cambia nome da solo.
///
/// `date_modified` e `file_size` non si toccano: il file non è cambiato né
/// quando l'arricchimento ha deciso, né adesso.
fn rimetti_i_tag_del_file(
    tx: &Transaction<'_>,
    track_id: i64,
    percorso: &str,
    grezzi: &Fields,
) -> Result<(), AppError> {
    let titolo = grezzi
        .title
        .clone()
        .unwrap_or_else(|| file_stem(percorso).to_owned());
    let artista = grezzi
        .artist
        .clone()
        .unwrap_or_else(|| UNKNOWN_ARTIST.to_owned());
    let album = grezzi
        .album
        .clone()
        .unwrap_or_else(|| UNKNOWN_ALBUM.to_owned());
    let track_key = TrackKey::compute(TrackKeyInput {
        artist: Some(&artista),
        title: Some(&titolo),
        album: Some(&album),
    })
    .into_string();
    let album_key = album_group_key(&album, percorso);

    tx.prepare_cached(
        "UPDATE tracks SET
           title = ?2, artist = ?3, album = ?4, album_artist = ?5,
           year = ?6, genre = ?7, track_number = ?8, disc_number = ?9,
           mb_recording_id = ?10, mb_release_id = ?11, mb_release_group_id = ?12,
           -- Non su un brano corretto: vedi `incerti::riapplica_sopra_i_tag`.
           track_key = CASE WHEN EXISTS
                         (SELECT 1 FROM track_overrides WHERE track_id = ?1)
                       THEN track_key ELSE ?13 END,
           album_key = ?14,
           enrich_status = 'undone', enrich_source = NULL, enrich_confidence = NULL
         WHERE id = ?1",
    )
    .and_then(|mut statement| {
        statement.execute(rusqlite::params![
            track_id,
            titolo,
            artista,
            album,
            grezzi.album_artist,
            grezzi.year,
            grezzi.genre,
            grezzi.track_number,
            grezzi.disc_number,
            grezzi.mb_recording_id,
            grezzi.mb_release_id,
            grezzi.mb_release_group_id,
            track_key,
            album_key,
        ])
    })
    .map_err(|err| db_error("ritorno di un brano ai tag del file", &err))?;

    // E subito dopo la parola dell'utente, che resta l'ultima: vedi il `//!` di
    // [`crate::incerti`] per l'ordine di risoluzione per intero.
    crate::incerti::riapplica_sopra_i_tag(tx, track_id, &track_key)?;

    tx.prepare_cached("DELETE FROM track_meta_arricchita WHERE track_id = ?1")
        .and_then(|mut statement| statement.execute([track_id]))
        .map(|_| ())
        .map_err(|err| db_error("cancellazione di un'annotazione di arricchimento", &err))
}

// ── il deposito su SQLite ───────────────────────────────────────────────────

/// La memoria delle risposte dei servizi, in `enrich_cache`.
///
/// # Perché una connessione tutta sua
///
/// Perché è l'unica parte dell'arricchimento che scrive **mentre** si parla con
/// la rete, cioè proprio nella fase in cui il lucchetto della libreria non si ha.
/// Una seconda connessione allo stesso file è sicura — il database sta in WAL,
/// e `busy_timeout` copre la contesa fra due scrittori — e in cambio la cache
/// non partecipa a nessuna transazione della libreria. È giusto che sia così:
/// perdere una riga di cache è perdere una richiesta HTTP, non un dato.
pub struct DepositoSqlite {
    connessione: Mutex<Connection>,
    /// Quante scritture dall'apertura, per potare ogni [`POTA_OGNI`].
    scritture: AtomicU32,
}

/// Quanti byte di risposte il deposito tiene al massimo.
///
/// Trentadue MiB. Il deposito sta nello **stesso file** della libreria, e senza
/// un tetto «Riempi la libreria» su ventimila brani ci lasciava centinaia di MB
/// di risposte di LRCLIB (ogni ricerca porta tutti i testi trovati) per una
/// settimana — che SQLite non restituisce al disco, e che le copie di sicurezza
/// prima di una migrazione si portano dietro. Le voci «non c'è» non pesano: il
/// loro corpo è `NULL`.
pub const TETTO_DEPOSITO_BYTE: i64 = 32 * 1024 * 1024;

/// Ogni quante scritture si pota il deposito.
///
/// La potatura costa una somma sulla tabella: farla a ogni scrittura vorrebbe
/// dire pagarla per ogni risposta, farla solo all'apertura (come fino alla
/// 3.2.0) vuol dire che con l'app aperta per settimane il deposito cresce senza
/// fine.
const POTA_OGNI: u32 = 64;

/// Quante voci si tolgono per giro, quando si è sopra il tetto.
const SFRATTO_PER_GIRO: i64 = 64;

/// Toglie dal deposito quel che è scaduto, e poi le voci che scadono prima
/// finché i byte non stanno sotto [`TETTO_DEPOSITO_BYTE`].
///
/// Le voci che scadono prima sono le più vecchie della loro specie (una
/// ricerca vive una settimana, una pubblicazione un mese): sono quelle che
/// sarebbero sparite comunque per prime. Sforzo minimo, come ogni scrittura del
/// deposito: un guasto si inghiotte.
fn pota(connessione: &Connection, adesso: i64) {
    let _ = connessione.execute("DELETE FROM enrich_cache WHERE expires_at < ?1", [adesso]);
    // Un tetto ai giri: un deposito che non scende (un `DELETE` che non riesce)
    // non deve tenere il filo qui per sempre.
    for _ in 0..1024 {
        let byte: i64 = connessione
            .query_row(
                "SELECT COALESCE(SUM(LENGTH(body)), 0) FROM enrich_cache",
                [],
                |riga| riga.get(0),
            )
            .unwrap_or(0);
        if byte <= TETTO_DEPOSITO_BYTE {
            return;
        }
        let tolte = connessione
            .execute(
                "DELETE FROM enrich_cache WHERE (service, key) IN (
                     SELECT service, key FROM enrich_cache
                      WHERE body IS NOT NULL
                      ORDER BY expires_at LIMIT ?1)",
                [SFRATTO_PER_GIRO],
            )
            .unwrap_or(0);
        if tolte == 0 {
            return;
        }
    }
}

impl std::fmt::Debug for DepositoSqlite {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("DepositoSqlite").finish_non_exhaustive()
    }
}

impl DepositoSqlite {
    /// Apre il deposito sullo stesso file della libreria.
    ///
    /// Butta via quel che è scaduto e quel che passa il tetto, una volta per
    /// apertura e poi ogni [`POTA_OGNI`] scritture: vedi [`pota`].
    ///
    /// # Errori
    ///
    /// `db.openFailed` se il file non si apre.
    pub fn apri(percorso: &Path, adesso: i64) -> Result<Self, AppError> {
        // Dal percorso lungo, come la connessione principale in `db::open`: una
        // cartella dati profonda sfonda i 260 caratteri di `MAX_PATH`, e allora
        // la principale si apre e questa no — con un «il database non si
        // apre» che nomina lo stesso file che l'altra ha appena aperto.
        let connessione =
            Connection::open(crate::files::percorso_lungo(percorso)).map_err(|err| {
                AppError::new(ErrorCode::DbOpenFailed {
                    path: Some(percorso.display().to_string()),
                })
                .with_cause(err.to_string())
            })?;
        // Solo quel che non sta nel file: `journal_mode` è salvato lì e le
        // migrazioni le ha già applicate la connessione principale. Questa non
        // deve toccare lo schema — se lo facesse, due connessioni migrerebbero
        // lo stesso database insieme.
        crate::db::prepara_connessione_secondaria(&connessione);
        pota(&connessione, adesso);
        Ok(Self {
            connessione: Mutex::new(connessione),
            scritture: AtomicU32::new(0),
        })
    }
}

impl Deposito for DepositoSqlite {
    fn leggi(&self, servizio: &str, chiave: &str) -> Option<Voce> {
        let connessione = self
            .connessione
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        let letta: Option<Option<Vec<u8>>> = connessione
            .query_row(
                "SELECT body FROM enrich_cache
                 WHERE service = ?1 AND key = ?2 AND expires_at > ?3",
                rusqlite::params![servizio, chiave, now_ms()],
                |row| row.get(0),
            )
            .ok();
        // Il `NULL` nella colonna **è** l'informazione: significa «il servizio
        // ha risposto che non ce l'ha». Collassarlo su `None` farebbe
        // richiedere per sempre le stesse cose che non esistono.
        letta.map(|corpo| corpo.map_or(Voce::Niente, Voce::Corpo))
    }

    fn scrivi(&self, servizio: &str, chiave: &str, voce: &Voce, vive_ms: i64) {
        let connessione = self
            .connessione
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        let corpo: Option<&[u8]> = match voce {
            Voce::Corpo(byte) => Some(byte),
            Voce::Niente => None,
        };
        // Un guasto qui si inghiotte: perdere una riga di cache costa una
        // richiesta HTTP alla passata dopo, mentre propagarlo farebbe fallire
        // una ricerca che è già andata bene.
        let _ = connessione.execute(
            "INSERT INTO enrich_cache (service, key, body, expires_at)
             VALUES (?1, ?2, ?3, ?4)
             ON CONFLICT(service, key) DO UPDATE SET
               body = excluded.body, expires_at = excluded.expires_at",
            rusqlite::params![servizio, chiave, corpo, now_ms().saturating_add(vive_ms)],
        );
        let fatte = self
            .scritture
            .fetch_add(1, Ordering::Relaxed)
            .wrapping_add(1);
        if fatte.is_multiple_of(POTA_OGNI) {
            pota(&connessione, now_ms());
        }
    }
}

#[cfg(test)]
mod prove {
    use super::*;

    /// Un mp3 minimo ma vero, che lofty sa aprire e riscrivere.
    ///
    /// Tre fotogrammi MPEG-1 Layer III e non uno, per la ragione già scritta in
    /// `tag_scrittura`: chi legge un mp3 conferma il primo fotogramma trovando
    /// il sincronismo di quello dopo, e con un fotogramma solo il file viene
    /// rifiutato come «invalid frame».
    fn scrivi_mp3(percorso: &Path) {
        const FOTOGRAMMA: usize = 417;
        let mut dati = Vec::with_capacity(FOTOGRAMMA * 3);
        for _ in 0..3 {
            dati.extend_from_slice(&[0xFF, 0xFB, 0x90, 0x00]);
            dati.resize(dati.len() + FOTOGRAMMA - 4, 0);
        }
        std::fs::write(percorso, &dati).expect("scrittura del file di prova");
    }

    /// Una libreria con un brano vero su disco.
    fn libreria() -> (tempfile::TempDir, Connection, std::path::PathBuf) {
        let cartella = tempfile::tempdir().expect("cartella temporanea");
        let percorso = cartella.path().join("brano.mp3");
        scrivi_mp3(&percorso);
        // Un titolo, così la rilettura ha qualcosa da confermare.
        tag_scrittura::scrivi_campi(
            &percorso,
            &Fields {
                title: Some("Titolo vecchio".to_owned()),
                artist: Some(UNKNOWN_ARTIST.to_owned()),
                ..Fields::default()
            },
        )
        .expect("tag di partenza");

        let aperto = crate::db::open(&cartella.path().join("rymembra.db")).expect("database");
        aperto
            .connection
            .execute(
                "INSERT INTO tracks (id, path, track_key, title, artist, album, album_key,
                                     duration_ms, file_size, date_added, date_modified)
                 VALUES (1, ?1, 'k', 'Titolo vecchio', ?2, ?3, 'gruppo', 180000, 100, 0, 0)",
                rusqlite::params![
                    percorso.display().to_string(),
                    UNKNOWN_ARTIST,
                    UNKNOWN_ALBUM
                ],
            )
            .expect("inserimento del brano");
        (cartella, aperto.connection, percorso)
    }

    fn scrittura(percorso: &Path, campi: Fields) -> Scrittura {
        Scrittura {
            track_id: 1,
            path: percorso.display().to_string(),
            campi,
            copertina: None,
            fonte: "mb-release",
            confidenza: 0.95,
            originali: TagOriginali {
                title: Some("Titolo vecchio".to_owned()),
                artist: Some(UNKNOWN_ARTIST.to_owned()),
                album: Some(UNKNOWN_ALBUM.to_owned()),
                ..TagOriginali::default()
            },
        }
    }

    /// Esegue le due fasi finali su una decisione già presa.
    fn passa(connection: &mut Connection, cartella: &Path, scritture: &[Scrittura]) -> Registrati {
        let covers = CoverStore::open(cartella.join("copertine")).expect("store");
        let (esiti, guasti) = applica(&covers, scritture);
        assert!(guasti.is_empty(), "guasti sulle copertine: {guasti:?}");
        let decisione = Decisione {
            album_key: "gruppo".to_owned(),
            ..Decisione::default()
        };
        let tx = connection.transaction().expect("transazione");
        let conto = registra(&tx, &decisione, scritture, &esiti, 1_000).expect("registrazione");
        tx.commit().expect("commit");
        conto
    }

    /// I byte del file e la sua data di modifica, per confrontarli con quelli di dopo.
    ///
    /// Tutt'e due e non uno solo: i byte da soli non accorgerebbero di una
    /// riscrittura che rimette lo stesso contenuto — e sarebbe comunque una
    /// riscrittura, con la data di modifica cambiata e la scansione successiva
    /// che rilegge tutto — mentre la data da sola non accorgerebbe di una
    /// scrittura su un orologio a bassa risoluzione.
    fn impronta(percorso: &Path) -> (Vec<u8>, std::time::SystemTime) {
        let byte = std::fs::read(percorso).expect("lettura del file");
        let quando = std::fs::metadata(percorso)
            .expect("metadati")
            .modified()
            .expect("data di modifica");
        (byte, quando)
    }

    #[test]
    fn un_brano_dimenticato_non_si_riarricchisce() {
        // «Dimentica l'arricchimento» scrive `undone`, e la selezione lo tratta
        // come terminale. Ma un gruppo entra intero: se un fratello nuovo lo
        // porta in coda, una scrittura per la riga dimenticata non deve
        // rimettere sopra quel che l'utente aveva disfatto — né annotarla, né
        // ricalcolarle la chiave dai valori del catalogo.
        let (cartella, mut connection, percorso) = libreria();
        connection
            .execute(
                "UPDATE tracks SET enrich_status = 'undone' WHERE id = 1",
                [],
            )
            .expect("dimenticato");
        let scritture = vec![scrittura(
            &percorso,
            Fields {
                title: Some("Titolo nuovo".to_owned()),
                mb_recording_id: Some("rec-1".to_owned()),
                ..Fields::default()
            },
        )];
        let conto = passa(&mut connection, cartella.path(), &scritture);
        assert_eq!(conto.applicati, 0);

        let (stato, titolo, chiave, mb): (Option<String>, String, String, Option<String>) =
            connection
                .query_row(
                    "SELECT enrich_status, title, track_key, mb_recording_id FROM tracks WHERE id = 1",
                    [],
                    |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?)),
                )
                .expect("rilettura");
        assert_eq!(stato.as_deref(), Some("undone"));
        assert_eq!(titolo, "Titolo vecchio");
        assert_eq!(chiave, "k", "la chiave resta quella dei valori della riga");
        assert_eq!(mb, None);
        let annotazioni: i64 = connection
            .query_row("SELECT COUNT(*) FROM track_meta_arricchita", [], |row| {
                row.get(0)
            })
            .expect("conteggio");
        assert_eq!(
            annotazioni, 0,
            "un'annotazione orfana «Dimentica» la conterebbe"
        );
    }

    #[test]
    fn un_astensione_non_riapre_un_brano_dimenticato() {
        // `needs-review` sopra `undone` farebbe tornare il brano candidato da
        // solo dopo una settimana.
        let (_cartella, mut connection, _percorso) = libreria();
        connection
            .execute(
                "UPDATE tracks SET enrich_status = 'undone' WHERE id = 1",
                [],
            )
            .expect("dimenticato");
        let tx = connection.transaction().expect("transazione");
        segna_astensione(&tx, 1, Verdetto::DaRivedere, 1_000).expect("astensione");
        segna_astensione(&tx, 1, Verdetto::Nessuno, 1_000).expect("astensione");
        tx.commit().expect("commit");
        let stato: Option<String> = connection
            .query_row("SELECT enrich_status FROM tracks WHERE id = 1", [], |row| {
                row.get(0)
            })
            .expect("rilettura");
        assert_eq!(stato.as_deref(), Some("undone"));
    }

    #[test]
    fn un_gruppo_di_brani_dimenticati_non_si_chiede_a_nessuno() {
        // Il percorso per brano saltava solo i brani `ok`: sui dimenticati
        // chiedeva di nuovo alle tre fonti. Con le fonti spente, chiedere
        // vuol dire tornare «non raggiungibile»; non chiedere, una decisione
        // vuota.
        let (_cartella, connection, percorso) = libreria();
        connection
            .execute(
                "INSERT INTO tracks (id, path, track_key, title, artist, album, album_key,
                                     duration_ms, file_size, date_added, date_modified,
                                     enrich_status)
                 VALUES (2, ?1, 'k2', 'Altro', ?2, ?3, 'gruppo', 180000, 100, 0, 0, 'undone')",
                rusqlite::params![
                    format!("{}.due.mp3", percorso.display()),
                    UNKNOWN_ARTIST,
                    UNKNOWN_ALBUM
                ],
            )
            .expect("secondo brano");
        connection
            .execute(
                "UPDATE tracks SET enrich_status = 'undone' WHERE id = 1",
                [],
            )
            .expect("dimenticato");
        let gruppo = leggi_gruppo(&connection, "gruppo")
            .expect("lettura")
            .expect("il gruppo c'è");

        let fornitori = Fornitori::nuovo(Box::new(rymembra_meta::Senza));
        for _ in 0..5 {
            fornitori.musicbrainz.guasto();
            fornitori.itunes.guasto();
            fornitori.deezer.guasto();
        }
        let decisione = decidi(&fornitori, &gruppo);
        assert!(
            decisione.non_raggiungibile.is_none(),
            "nessuna fonte doveva essere interrogata"
        );
        assert!(decisione.scritture.is_empty());
        assert!(decisione.astensioni.is_empty());
    }

    #[test]
    fn il_deposito_ha_un_tetto() {
        // Mille risposte da 64 KiB: 64 MiB nello stesso file della libreria,
        // che fino alla 3.2.0 restavano lì una settimana.
        let cartella = tempfile::tempdir().expect("cartella temporanea");
        let percorso = cartella.path().join("rymembra.db");
        let aperto = crate::db::open(&percorso).expect("database");
        let deposito = DepositoSqlite::apri(&percorso, now_ms()).expect("deposito");
        let corpo = vec![b'x'; 64 * 1024];
        for n in 0..1000 {
            deposito.scrivi(
                "lrclib-ricerca",
                &format!("brano {n}"),
                &Voce::Corpo(corpo.clone()),
                7 * 24 * 60 * 60 * 1000,
            );
        }
        let byte: i64 = aperto
            .connection
            .query_row(
                "SELECT COALESCE(SUM(LENGTH(body)), 0) FROM enrich_cache",
                [],
                |r| r.get(0),
            )
            .expect("somma");
        assert!(
            byte <= TETTO_DEPOSITO_BYTE + 64 * 1024 * i64::from(POTA_OGNI),
            "{byte} byte nel deposito"
        );
        // E le ultime ci sono ancora: si tolgono quelle che scadono prima.
        assert!(deposito.leggi("lrclib-ricerca", "brano 999").is_some());
    }

    #[test]
    fn itunes_e_deezer_sono_spenti_finche_nessuno_li_accende() {
        let cartella = tempfile::tempdir().expect("cartella temporanea");
        let aperto = crate::db::open(&cartella.path().join("rymembra.db")).expect("database");
        let c = &aperto.connection;
        assert_eq!(pareri(c), Ok(Pareri::default()));
        crate::settings::write(c, CHIAVE_ITUNES, "1").expect("scrittura");
        crate::settings::write(c, CHIAVE_DEEZER, "si").expect("scrittura");
        assert_eq!(
            pareri(c),
            Ok(Pareri {
                itunes: true,
                deezer: false
            })
        );
    }

    #[test]
    fn la_passata_non_tocca_il_file() {
        // **La prova di questo pacchetto**, e la sola che valga da sola: una
        // passata che applica titolo, interprete, genere e identificativo non
        // deve lasciare sul file dell'utente né un byte diverso né un minuto
        // diverso. Commentando la riga che toglie `tag_scrittura::scrivi_campi`
        // da `applica`, questa prova fallisce su tutt'e due gli assert.
        let (cartella, mut connection, percorso) = libreria();
        let prima = impronta(&percorso);

        let scritture = vec![scrittura(
            &percorso,
            Fields {
                title: Some("Titolo nuovo".to_owned()),
                artist: Some("Interprete nuovo".to_owned()),
                genre: Some("Pop".to_owned()),
                mb_recording_id: Some("rec-1".to_owned()),
                ..Fields::default()
            },
        )];
        let conto = passa(&mut connection, cartella.path(), &scritture);
        assert_eq!(conto.applicati, 1);

        assert_eq!(
            prima,
            impronta(&percorso),
            "il file dell'utente è cambiato: byte o data di modifica"
        );
        // E i tag sul disco dicono ancora quel che dicevano: non è che siano
        // stati riscritti uguali, non sono stati riscritti.
        let letti =
            crate::metadata::read_tags(&crate::files::LocalFiles, &percorso.display().to_string())
                .expect("rilettura");
        assert_eq!(letti.title.as_deref(), Some("Titolo vecchio"));
        assert_eq!(letti.genre, None);
        assert_eq!(letti.mb_recording_id, None);

        // La riga invece è arricchita davvero, ed è il punto: il dato c'è,
        // semplicemente non sta dentro il file.
        let (titolo, genere, stato, data, dimensione): (
            String,
            Option<String>,
            Option<String>,
            i64,
            i64,
        ) = connection
            .query_row(
                "SELECT title, genre, enrich_status, date_modified, file_size
                 FROM tracks WHERE id = 1",
                [],
                |row| {
                    Ok((
                        row.get(0)?,
                        row.get(1)?,
                        row.get(2)?,
                        row.get(3)?,
                        row.get(4)?,
                    ))
                },
            )
            .expect("lettura della riga");
        assert_eq!(titolo, "Titolo nuovo");
        assert_eq!(genere.as_deref(), Some("Pop"));
        assert_eq!(stato.as_deref(), Some("ok"));
        // E `date_modified` e `file_size` restano quelli che erano — 0 e 100,
        // come li ha messi il fixture. Riscriverli farebbe rileggere il file
        // alla scansione dopo, che è il difetto che il pacchetto chiude.
        assert_eq!(data, 0, "la data del file non è cambiata: non si riscrive");
        assert_eq!(dimensione, 100, "e nemmeno la dimensione");

        // …e quel che si è applicato è annotato, con la sua fonte.
        let (campi, fonte, confidenza): (String, Option<String>, Option<f64>) = connection
            .query_row(
                "SELECT campi, fonte, confidenza FROM track_meta_arricchita WHERE track_id = 1",
                [],
                |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
            )
            .expect("l'annotazione c'è");
        let arricchiti: CampiArricchiti = serde_json::from_str(&campi).expect("json");
        assert_eq!(arricchiti.title.as_deref(), Some("Titolo nuovo"));
        assert_eq!(arricchiti.album, None, "l'album non lo ha deciso nessuno");
        assert_eq!(fonte.as_deref(), Some("mb-release"));
        assert!(confidenza.is_some_and(|c| c > 0.9));
    }

    #[test]
    fn un_brano_gia_a_posto_non_si_annota() {
        // Corrispondenza trovata, niente da cambiare. Il brano risulta fatto —
        // altrimenti lo si richiederebbe a ogni passata per sempre — ma non
        // nasce nessuna annotazione: non c'è niente da dimenticare, e contarlo
        // gonfierebbe il numero che il pannello scrive sul pulsante.
        let (cartella, mut connection, percorso) = libreria();
        let prima = impronta(&percorso);

        let scritture = vec![scrittura(&percorso, Fields::default())];
        let conto = passa(&mut connection, cartella.path(), &scritture);

        assert_eq!(conto.applicati, 1);
        let annotazioni: i64 = connection
            .query_row("SELECT COUNT(*) FROM track_meta_arricchita", [], |row| {
                row.get(0)
            })
            .expect("conteggio");
        assert_eq!(annotazioni, 0, "non si è deciso niente da dimenticare");
        assert_eq!(prima, impronta(&percorso), "e il file men che meno");

        let stato: Option<String> = connection
            .query_row("SELECT enrich_status FROM tracks WHERE id = 1", [], |row| {
                row.get(0)
            })
            .expect("lettura");
        assert_eq!(stato.as_deref(), Some("ok"));
    }

    #[test]
    fn l_arricchimento_non_scavalca_una_correzione_manuale() {
        // `plan_write` non sa delle correzioni, e su un campo corretto a mano
        // propone il valore del catalogo come su ogni altro. Qui la scrittura
        // porta solo l'anno, ma `aggiorna_brano` ricalcola comunque `track_key`
        // e `album_key` dai tag **del file**, che della correzione non sanno
        // niente: senza `incerti::riapplica_sopra_i_tag` il brano appena
        // arricchito tornerebbe ad avere l'identità che aveva quando si
        // chiamava «Artista sconosciuto», e la sincronizzazione lo cercherebbe
        // con quel nome su ogni altro dispositivo.
        let (cartella, mut connection, percorso) = libreria();
        crate::incerti::correggi(
            &mut connection,
            1,
            &crate::provenienza::Correzioni {
                titolo: Some("Comfortably Numb".to_owned()),
                artista: Some("Pink Floyd".to_owned()),
                ..crate::provenienza::Correzioni::default()
            },
        )
        .expect("correzione");
        let corretta: String = connection
            .query_row("SELECT track_key FROM tracks WHERE id = 1", [], |row| {
                row.get(0)
            })
            .expect("chiave corretta");

        // L'arricchimento scrive quel che il manuale non copre: l'anno.
        let scritture = vec![scrittura(
            &percorso,
            Fields {
                year: Some(1979),
                ..Fields::default()
            },
        )];
        passa(&mut connection, cartella.path(), &scritture);

        let (titolo, artista, chiave, anno): (String, String, String, Option<i64>) = connection
            .query_row(
                "SELECT title, artist, track_key, year FROM tracks WHERE id = 1",
                [],
                |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?)),
            )
            .expect("riga");
        assert_eq!(titolo, "Comfortably Numb");
        assert_eq!(artista, "Pink Floyd");
        assert_eq!(chiave, corretta, "l'identità non torna ai tag del file");
        // …e l'arricchimento fa comunque il suo lavoro su quel che nessuno aveva
        // deciso a mano: la riapplicazione è l'ultima parola, non un divieto.
        assert_eq!(anno, Some(1979));
    }

    #[test]
    fn l_annotazione_dice_l_ultima_passata() {
        // Il contrario esatto della fotografia che stava in `enrich_undo`, e
        // il contrario è giusto: quella diceva «com'era prima», e sovrascriverla
        // avrebbe riportato il file a una versione mai vista; questa dice «da
        // dove viene quel che c'è adesso», e la verità è l'ultima passata.
        let (cartella, mut connection, percorso) = libreria();
        passa(
            &mut connection,
            cartella.path(),
            &[scrittura(
                &percorso,
                Fields {
                    title: Some("Primo".to_owned()),
                    ..Fields::default()
                },
            )],
        );
        let mut seconda = scrittura(
            &percorso,
            Fields {
                title: Some("Secondo".to_owned()),
                ..Fields::default()
            },
        );
        seconda.fonte = "itunes";
        seconda.confidenza = 0.72;
        passa(&mut connection, cartella.path(), &[seconda]);

        let (quante, campi, fonte): (i64, String, Option<String>) = connection
            .query_row(
                "SELECT (SELECT COUNT(*) FROM track_meta_arricchita), campi, fonte
                 FROM track_meta_arricchita WHERE track_id = 1",
                [],
                |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
            )
            .expect("l'annotazione c'è");
        assert_eq!(quante, 1, "una riga per brano, non una per passata");
        let arricchiti: CampiArricchiti = serde_json::from_str(&campi).expect("json");
        assert_eq!(arricchiti.title.as_deref(), Some("Secondo"));
        assert_eq!(fonte.as_deref(), Some("itunes"));
    }

    #[test]
    fn l_annotazione_ricorda_cosa_c_era_sotto_e_la_passata_prima() {
        // Due passate su campi diversi: la seconda non fa dimenticare l'album
        // della prima — che una scansione dovrà poter rimettere — e per ogni
        // campo resta scritto cosa diceva il file quando è stato coperto.
        let (cartella, mut connection, percorso) = libreria();
        passa(
            &mut connection,
            cartella.path(),
            &[scrittura(
                &percorso,
                Fields {
                    artist: Some("Pink Floyd".to_owned()),
                    album: Some("The Wall".to_owned()),
                    ..Fields::default()
                },
            )],
        );
        passa(
            &mut connection,
            cartella.path(),
            &[scrittura(
                &percorso,
                Fields {
                    title: Some("Hey You".to_owned()),
                    ..Fields::default()
                },
            )],
        );

        let arricchiti = annotazione(&connection, 1)
            .expect("lettura")
            .expect("l'annotazione c'è");
        assert_eq!(arricchiti.title.as_deref(), Some("Hey You"));
        assert_eq!(
            arricchiti.album.as_deref(),
            Some("The Wall"),
            "l'album della passata prima resta annotato"
        );
        assert_eq!(arricchiti.artist.as_deref(), Some("Pink Floyd"));
        // Sotto interprete e album c'erano soltanto i ripieghi: per il
        // confronto, niente.
        assert_eq!(arricchiti.sotto.artist, Some(None));
        assert_eq!(arricchiti.sotto.album, Some(None));
        // Sotto il titolo, quello del file: la riga lo diceva ancora quando la
        // seconda passata l'ha coperto.
        assert_eq!(
            arricchiti.sotto.title,
            Some(Some("Titolo vecchio".to_owned()))
        );
        assert_eq!(arricchiti.sotto.year, None, "l'anno nessuno l'ha coperto");
    }

    #[test]
    fn un_annotazione_della_2_4_si_legge_ancora() {
        // Senza `sotto` e senza `copertina`: vuol dire «non si sa», non «non
        // c'era». E `null` resta distinto da «assente».
        let vecchia: CampiArricchiti =
            serde_json::from_str(r#"{"album":"The Wall"}"#).expect("json della 2.4");
        assert_eq!(vecchia.album.as_deref(), Some("The Wall"));
        assert!(vecchia.sotto.e_vuoto());
        assert_eq!(vecchia.copertina, None);

        let nuova: CampiArricchiti =
            serde_json::from_str(r#"{"album":"The Wall","sotto":{"album":null,"title":"x"}}"#)
                .expect("json della 3.0");
        assert_eq!(nuova.sotto.album, Some(None));
        assert_eq!(nuova.sotto.title, Some(Some("x".to_owned())));
        assert_eq!(nuova.sotto.artist, None);
        // E all'andata e ritorno il `null` sopravvive.
        let di_nuovo: CampiArricchiti =
            serde_json::from_str(&serde_json::to_string(&nuova).expect("json")).expect("json");
        assert_eq!(di_nuovo, nuova);
    }

    #[test]
    #[expect(
        clippy::integer_division,
        reason = "`i64::MAX / 2` è solo un «adesso» lontanissimo che non trabocca \
                  quando ci si somma una scadenza: il resto non esiste"
    )]
    fn dimenticare_riporta_la_riga_ai_tag_del_file() {
        let (cartella, mut connection, percorso) = libreria();
        passa(
            &mut connection,
            cartella.path(),
            &[scrittura(
                &percorso,
                Fields {
                    title: Some("Titolo nuovo".to_owned()),
                    artist: Some("Interprete nuovo".to_owned()),
                    genre: Some("Pop".to_owned()),
                    mb_recording_id: Some("rec-1".to_owned()),
                    ..Fields::default()
                },
            )],
        );
        let prima = impronta(&percorso);

        let conto = dimentica(&mut connection).expect("dimenticato");
        assert_eq!(conto.riportati, 1);
        assert_eq!(conto.falliti, 0);

        // Non serve nessuna fotografia: la fotografia è il file, che è lì.
        let (titolo, artista, genere, mb, stato): (
            String,
            String,
            Option<String>,
            Option<String>,
            Option<String>,
        ) = connection
            .query_row(
                "SELECT title, artist, genre, mb_recording_id, enrich_status
                 FROM tracks WHERE id = 1",
                [],
                |row| {
                    Ok((
                        row.get(0)?,
                        row.get(1)?,
                        row.get(2)?,
                        row.get(3)?,
                        row.get(4)?,
                    ))
                },
            )
            .expect("lettura");
        assert_eq!(titolo, "Titolo vecchio");
        assert_eq!(artista, UNKNOWN_ARTIST);
        // Il genere non c'era nel file: dimenticarlo vuol dire toglierlo. È il
        // campo su cui un ritorno distratto lascerebbe indietro proprio quel
        // che l'arricchimento aveva **aggiunto**.
        assert_eq!(genere, None);
        assert_eq!(mb, None);
        // Uno stato terminale, non un ritorno a «mai provato»: con la riga
        // azzerata la passata automatica successiva rimetterebbe — dalla cache,
        // con la stessa confidenza — proprio quel che è appena stato disfatto.
        assert_eq!(stato.as_deref(), Some("undone"));
        assert_eq!(
            quanti_mancano(&connection, i64::MAX / 2).expect("conteggio"),
            0,
            "un brano dimenticato non torna candidato"
        );

        let rimaste: i64 = connection
            .query_row("SELECT COUNT(*) FROM track_meta_arricchita", [], |row| {
                row.get(0)
            })
            .expect("conteggio");
        assert_eq!(rimaste, 0);
        // E nemmeno dimenticare tocca il file: né prima né adesso.
        assert_eq!(prima, impronta(&percorso));
    }

    /// Un brano d'immagine arricchito, la cui immagine **non esiste**: se
    /// qualcuno provasse a rileggerla o a riscriverla, fallirebbe e si
    /// vedrebbe nel conto.
    fn libreria_d_immagine() -> Connection {
        let connection = crate::db::open_in_memory()
            .expect("database in memoria")
            .connection;
        connection
            .execute_batch(
                "INSERT INTO tracks (id, path, track_key, title, artist, album, album_key,
                                     duration_ms, file_size, date_added, date_modified,
                                     enrich_status, immagine, inizio_cd, fine_cd)
                 VALUES (1, 'Z:/non/esiste/Album.cue|03', 'k', 'Titolo arricchito',
                         'Interprete', 'Disco', 'gruppo', 180000, 100, 0, 1234, 'ok',
                         'Z:/non/esiste/Album.flac', 30000, 45000);
                 INSERT INTO track_meta_arricchita (track_id, campi, fonte, confidenza, set_at)
                 VALUES (1, '{}', 'mb-release', 0.95, 0);",
            )
            .expect("brano d'immagine arricchito");
        connection
    }

    #[test]
    fn dimenticare_un_brano_d_immagine_lo_lascia_alla_scansione() {
        // Rileggere l'immagine darebbe a ogni brano i tag del disco intero:
        // non la si apre — l'immagine qui non c'è, e il conto lo direbbe — e
        // la riga aspetta la scansione, che la rifà dal `.cue`.
        let mut connection = libreria_d_immagine();
        let conto = dimentica(&mut connection).expect("dimenticato");
        assert_eq!(
            conto,
            Annullati {
                riportati: 1,
                falliti: 0
            }
        );
        let (titolo, data, stato): (String, i64, Option<String>) = connection
            .query_row(
                "SELECT title, date_modified, enrich_status FROM tracks WHERE id = 1",
                [],
                |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
            )
            .expect("lettura");
        assert_eq!(data, -1, "la sentinella di «Rileggi tutti i tag»");
        assert_eq!(stato.as_deref(), Some("undone"));
        assert_eq!(titolo, "Titolo arricchito", "il resto lo rifà la scansione");
        let rimaste: i64 = connection
            .query_row("SELECT COUNT(*) FROM track_meta_arricchita", [], |row| {
                row.get(0)
            })
            .expect("conteggio");
        assert_eq!(rimaste, 0, "senza annotazione la rilettura non la rimette");
    }

    #[test]
    fn dimenticare_non_cancella_le_correzioni_manuali() {
        // È la ragione per cui `track_meta_arricchita` è una tabella sua e non
        // una colonna dentro `track_overrides`: fuse, questa cancellazione
        // porterebbe via anche la parola dell'utente.
        let (cartella, mut connection, percorso) = libreria();
        crate::incerti::correggi(
            &mut connection,
            1,
            &crate::provenienza::Correzioni {
                titolo: Some("Comfortably Numb".to_owned()),
                artista: Some("Pink Floyd".to_owned()),
                ..crate::provenienza::Correzioni::default()
            },
        )
        .expect("correzione");
        let corretta: String = connection
            .query_row("SELECT track_key FROM tracks WHERE id = 1", [], |row| {
                row.get(0)
            })
            .expect("chiave corretta");

        passa(
            &mut connection,
            cartella.path(),
            &[scrittura(
                &percorso,
                Fields {
                    year: Some(1979),
                    ..Fields::default()
                },
            )],
        );
        dimentica(&mut connection).expect("dimenticato");

        let (titolo, artista, chiave, anno): (String, String, String, Option<i64>) = connection
            .query_row(
                "SELECT title, artist, track_key, year FROM tracks WHERE id = 1",
                [],
                |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?)),
            )
            .expect("riga");
        assert_eq!(titolo, "Comfortably Numb");
        assert_eq!(artista, "Pink Floyd");
        assert_eq!(chiave, corretta);
        // …e quel che veniva davvero dall'arricchimento se n'è andato.
        assert_eq!(anno, None);
        let salvate: i64 = connection
            .query_row("SELECT COUNT(*) FROM track_overrides", [], |row| row.get(0))
            .expect("conteggio");
        assert_eq!(salvate, 1, "la correzione è ancora salvata dov'era");
    }

    #[test]
    fn un_brano_gia_identificato_non_si_declassa() {
        // Porta un identificativo MusicBrainz — dai tag, o da una passata
        // precedente. Una ricerca che oggi non lo ritrova non è una ragione per
        // marchiarlo come sconosciuto.
        let (_cartella, mut connection, _percorso) = libreria();
        connection
            .execute(
                "UPDATE tracks SET mb_recording_id = 'rec-1' WHERE id = 1",
                [],
            )
            .expect("identificativo");

        let tx = connection.transaction().expect("transazione");
        segna_astensione(&tx, 1, Verdetto::Nessuno, 500).expect("astensione");
        tx.commit().expect("commit");

        let stato: Option<String> = connection
            .query_row("SELECT enrich_status FROM tracks WHERE id = 1", [], |row| {
                row.get(0)
            })
            .expect("lettura");
        assert_eq!(stato, None);
    }

    #[test]
    fn un_astensione_si_ricorda_col_suo_verdetto() {
        let (_cartella, mut connection, _percorso) = libreria();
        let tx = connection.transaction().expect("transazione");
        segna_astensione(&tx, 1, Verdetto::DaRivedere, 500).expect("astensione");
        tx.commit().expect("commit");

        let (stato, quando): (Option<String>, Option<i64>) = connection
            .query_row(
                "SELECT enrich_status, enrich_attempted_at FROM tracks WHERE id = 1",
                [],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .expect("lettura");
        assert_eq!(stato.as_deref(), Some("needs-review"));
        assert_eq!(quando, Some(500));
    }

    #[test]
    fn i_candidati_scadono_secondo_il_loro_verdetto() {
        // Un «non c'è» si ritenta dopo un mese, un «non ne sono sicuro» dopo
        // una settimana: l'asimmetria è quel che impedisce di richiedere ogni
        // giorno le stesse cose che nessun catalogo ha.
        let (_cartella, connection, _percorso) = libreria();
        let adesso = 100 * 24 * 60 * 60 * 1000_i64;

        connection
            .execute(
                "UPDATE tracks SET enrich_status = 'no-match', enrich_attempted_at = ?1",
                [adesso.saturating_sub(RITENTA_INCERTI_MS + 1000)],
            )
            .expect("stato");
        assert_eq!(
            quanti_mancano(&connection, adesso).expect("conteggio"),
            0,
            "una settimana non basta per un «non c'è»"
        );

        connection
            .execute(
                "UPDATE tracks SET enrich_attempted_at = ?1",
                [adesso.saturating_sub(RITENTA_NESSUNO_MS + 1000)],
            )
            .expect("stato");
        assert_eq!(
            quanti_mancano(&connection, adesso).expect("conteggio"),
            1,
            "dopo un mese si riprova"
        );
    }

    /// Un disco che MusicBrainz respinge sempre non tiene ferma la libreria.
    ///
    /// Era il difetto: i gruppi vanno dal più recente, e un gruppo la cui
    /// domanda tornava con un `400` non lasciava traccia — quindi tornava primo
    /// alla passata dopo, e a quella dopo ancora. Registrato il rifiuto, il
    /// primo candidato è il gruppo dopo; il respinto torna dopo una settimana,
    /// come un incerto, e non dopo un mese come un «non c'è».
    #[test]
    fn un_gruppo_respinto_lascia_il_posto_al_gruppo_dopo() {
        let (cartella, mut connection, _percorso) = libreria();
        connection
            .execute("UPDATE tracks SET date_added = 2000 WHERE id = 1", [])
            .expect("il respinto è il più recente");
        connection
            .execute(
                "INSERT INTO tracks (id, path, track_key, title, artist, album, album_key,
                                     duration_ms, file_size, date_added, date_modified)
                 VALUES (2, ?1, 'k2', 'Altro', ?2, ?3, 'dopo', 180000, 100, 1000, 0)",
                rusqlite::params![
                    cartella.path().join("altro.mp3").display().to_string(),
                    UNKNOWN_ARTIST,
                    UNKNOWN_ALBUM
                ],
            )
            .expect("il gruppo dopo");
        let adesso = 100 * 24 * 60 * 60 * 1000_i64;
        let primo = |connection: &Connection, quando: i64| -> Option<String> {
            candidati(connection, quando, LOTTO)
                .expect("candidati")
                .first()
                .map(|g| g.album_key.clone())
        };
        assert_eq!(primo(&connection, adesso).as_deref(), Some("gruppo"));

        let rifiuto = Sigla::di(&AppError::new(ErrorCode::NetHttp {
            status: 400,
            url: None,
        }));
        let decisione = Decisione {
            album_key: "gruppo".to_owned(),
            rifiutati: vec![(1, rifiuto)],
            ..Decisione::default()
        };
        let tx = connection.transaction().expect("transazione");
        let conto = registra(&tx, &decisione, &[], &[], adesso).expect("registrazione");
        tx.commit().expect("commit");
        assert_eq!(conto.rifiutati, 1);
        assert_eq!(conto.astenuti, 0, "un rifiuto non è un'astensione");

        let stato: Option<String> = connection
            .query_row("SELECT enrich_status FROM tracks WHERE id = 1", [], |row| {
                row.get(0)
            })
            .expect("lettura");
        assert_eq!(stato.as_deref(), Some(STATO_RIFIUTATO));
        assert_eq!(
            primo(&connection, adesso).as_deref(),
            Some("dopo"),
            "il respinto non torna primo alla passata dopo"
        );
        assert_eq!(
            candidati(
                &connection,
                adesso.saturating_add(RITENTA_INCERTI_MS + 1),
                LOTTO
            )
            .expect("candidati")
            .len(),
            2,
            "dopo una settimana il respinto si riprova"
        );
    }

    #[test]
    fn un_brano_gia_arricchito_non_e_piu_candidato() {
        let (_cartella, connection, _percorso) = libreria();
        assert_eq!(quanti_mancano(&connection, 1_000).expect("conteggio"), 1);
        connection
            .execute("UPDATE tracks SET enrich_status = 'ok'", [])
            .expect("stato");
        assert_eq!(quanti_mancano(&connection, 1_000).expect("conteggio"), 0);
    }

    #[test]
    fn un_gruppo_si_legge_intero_anche_se_solo_un_brano_ne_ha_bisogno() {
        // L'abbinamento confronta il numero di tracce con quello della
        // pubblicazione: un gruppo dimezzato non corrisponderebbe a niente.
        let (cartella, connection, _percorso) = libreria();
        let secondo = cartella.path().join("secondo.mp3");
        scrivi_mp3(&secondo);
        connection
            .execute(
                "INSERT INTO tracks (id, path, track_key, title, artist, album, album_key,
                                     duration_ms, file_size, date_added, date_modified,
                                     cover_art_hash, enrich_status)
                 VALUES (2, ?1, 'k2', 'Secondo', 'Artista', 'Album', 'gruppo',
                         200000, 100, 0, 0, NULL, 'ok')",
                [secondo.display().to_string()],
            )
            .expect("secondo brano");

        let gruppo = leggi_gruppo(&connection, "gruppo")
            .expect("lettura")
            .expect("il gruppo c'è");
        assert_eq!(gruppo.brani.len(), 2);
        assert!(
            gruppo.brani.iter().any(|b| b.gia_arricchito),
            "chi è già a posto si riconosce, ma resta nel gruppo"
        );
    }

    #[test]
    fn il_deposito_ricorda_anche_i_no() {
        // È la voce che vale di più: senza, un «non c'è» si richiederebbe per
        // sempre, e sono proprio i brani che nessuno riconosce a essere tanti.
        let cartella = tempfile::tempdir().expect("cartella");
        let percorso = cartella.path().join("rymembra.db");
        let _aperto = crate::db::open(&percorso).expect("database");
        let deposito = DepositoSqlite::apri(&percorso, 0).expect("deposito");

        assert_eq!(deposito.leggi("mb", "mai-chiesto"), None);

        deposito.scrivi("mb", "c-e", &Voce::Corpo(b"{}".to_vec()), 60_000);
        deposito.scrivi("mb", "non-c-e", &Voce::Niente, 60_000);

        assert_eq!(
            deposito.leggi("mb", "c-e"),
            Some(Voce::Corpo(b"{}".to_vec()))
        );
        assert_eq!(deposito.leggi("mb", "non-c-e"), Some(Voce::Niente));
    }

    #[test]
    fn una_voce_scaduta_vale_come_mai_chiesta() {
        let cartella = tempfile::tempdir().expect("cartella");
        let percorso = cartella.path().join("rymembra.db");
        let _aperto = crate::db::open(&percorso).expect("database");
        let deposito = DepositoSqlite::apri(&percorso, 0).expect("deposito");
        // Scadenza già passata: `vive_ms` negativo la mette nel passato.
        deposito.scrivi("mb", "vecchia", &Voce::Corpo(b"{}".to_vec()), -60_000);
        assert_eq!(deposito.leggi("mb", "vecchia"), None);
    }
}
