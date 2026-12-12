//! La raccolta: le cartelle di playlist, le voci fissate in cima alla
//! libreria, e i contesti da cui si è ascoltato.
//!
//! Lo schema e le sue ragioni stanno in testa alla 044
//! (`db/schema/044_raccolta.sql`). Cartelle e voci fissate viaggiano con la
//! sincronia delle playlist ([`crate::sincronia`]); i contesti restano di
//! questa macchina.
//!
//! # Nascondere, non cancellare
//!
//! Una voce fissata che qui non porta a niente — la playlist non è ancora
//! arrivata, l'album sta su un dispositivo spento — si nasconde e resta
//! scritta. Lo stesso per i contesti. Cancellarla vorrebbe dire perderla per
//! sempre il giorno in cui un dispositivo resta spento durante una scansione.

use std::collections::BTreeMap;

use rusqlite::{Connection, OptionalExtension as _};
use rymembra_domain::errors::{AppError, ErrorCode};

use crate::library::{ARTISTA_EFFETTIVO, db_error, now_ms, transazione_di_scrittura};
use crate::playlists::{self, PlaylistSummary};
use crate::sincronia::TIPI_FISSABILI;

/// Quante voci si possono fissare in cima alla libreria: venti, come Spotify.
pub const MASSIMO_FISSATI: usize = 20;

/// Quanti contesti ascoltati si ricordano: duecento. La Home ne mostra otto, e
/// l'ordine «Recenti» della libreria guarda gli altri.
pub const MASSIMO_CONTESTI: usize = 200;

/// I tipi di contesto da cui può partire la musica.
pub const TIPI_DI_CONTESTO: [&str; 6] = [
    "album",
    "playlist",
    "artista",
    "preferiti",
    "cartella",
    "genere",
];

/// Quanto può essere lunga la chiave di un contesto o di una voce fissata.
const CHIAVE_MASSIMA: usize = 1_024;

/// Una cartella di playlist, come la mostra la libreria.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CartellaDiPlaylist {
    /// La chiave, che non cambia rinominandola.
    pub chiave: String,
    /// Il nome come si scrive.
    pub nome: String,
    /// Quante playlist ci stanno dentro.
    pub playlist: i64,
    /// Quando è stata creata o rinominata, ms.
    pub at_ms: i64,
}

/// Una voce fissata in cima alla libreria.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Fissato {
    /// `playlist`, `cartella_playlist`, `album`, `artista` o `preferiti`.
    pub tipo: String,
    /// La chiave stabile: vedi la 044.
    pub chiave: String,
    /// Quando è stata fissata, ms: la più recente sta più in alto.
    pub at_ms: i64,
}

/// Un contesto da cui è partita la musica.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Contesto {
    /// Uno di [`TIPI_DI_CONTESTO`].
    pub tipo: String,
    /// La chiave: la `album_key`, l'`id` della playlist, il nome dell'artista o
    /// del genere, il percorso della cartella, la stringa vuota per i
    /// preferiti.
    pub chiave: String,
    /// L'ultima volta, ms.
    pub ultimo_ms: i64,
    /// Il titolo da mostrare, quando lo si sa da qui: il nome dell'album o
    /// della playlist. Per gli altri lo sa la finestra.
    pub titolo: Option<String>,
    /// Chi lo firma: l'artista dell'album.
    pub sottotitolo: Option<String>,
    /// L'impronta della copertina, se c'è.
    pub copertina: Option<String>,
}

/// Quel che la libreria a lista unica deve sapere oltre ad album e artisti, che
/// la finestra legge già per conto suo.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Raccolta {
    /// Tutte le playlist.
    pub playlist: Vec<PlaylistSummary>,
    /// Le cartelle di playlist vive.
    pub cartelle: Vec<CartellaDiPlaylist>,
    /// Le voci fissate che qui portano a qualcosa, al più [`MASSIMO_FISSATI`].
    pub fissati: Vec<Fissato>,
    /// I contesti ascoltati, dal più recente: per l'ordine «Recenti».
    pub contesti: Vec<Contesto>,
    /// Quando è entrato in libreria il primo brano di ogni album, ms, per
    /// chiave d'album: l'ordine «Aggiunti di recente».
    pub album_aggiunti: BTreeMap<String, i64>,
    /// Lo stesso per gli artisti, per nome: quando è entrato il primo suo brano.
    pub artisti_aggiunti: BTreeMap<String, i64>,
}

/// La raccolta intera.
///
/// # Errori
///
/// `db.queryFailed` se una lettura fallisce.
pub fn raccolta(connection: &Connection) -> Result<Raccolta, AppError> {
    Ok(Raccolta {
        playlist: playlists::list(connection)?,
        cartelle: cartelle(connection)?,
        fissati: fissati(connection)?,
        contesti: contesti(connection, MASSIMO_CONTESTI)?,
        album_aggiunti: aggiunti(
            connection,
            "SELECT album_key, MIN(date_added) FROM tracks
              WHERE album_key IS NOT NULL GROUP BY album_key",
        )?,
        artisti_aggiunti: aggiunti(
            connection,
            &format!(
                "SELECT {ARTISTA_EFFETTIVO} AS nome, MIN(date_added) FROM tracks
                  WHERE {ARTISTA_EFFETTIVO} <> '' GROUP BY nome"
            ),
        )?,
    })
}

/// Una mappa chiave → data da una lettura di due colonne.
fn aggiunti(connection: &Connection, sql: &str) -> Result<BTreeMap<String, i64>, AppError> {
    let guasto = |err: rusqlite::Error| db_error("date d'ingresso", &err);
    let mut statement = connection.prepare(sql).map_err(guasto)?;
    let righe = statement
        .query_map([], |row| {
            Ok((row.get::<_, String>(0)?, row.get::<_, i64>(1)?))
        })
        .map_err(guasto)?;
    righe.collect::<Result<_, _>>().map_err(guasto)
}

/// Le cartelle di playlist vive, in ordine di nome.
///
/// # Errori
///
/// `db.queryFailed` se la lettura fallisce.
pub fn cartelle(connection: &Connection) -> Result<Vec<CartellaDiPlaylist>, AppError> {
    let guasto = |err: rusqlite::Error| db_error("cartelle di playlist", &err);
    let mut statement = connection
        .prepare(
            "SELECT c.chiave, c.nome, c.at_ms,
                    (SELECT COUNT(*) FROM playlists p WHERE p.cartella = c.chiave)
               FROM playlist_cartelle c
              WHERE c.tolta = 0
              ORDER BY c.nome COLLATE NOCASE, c.chiave",
        )
        .map_err(guasto)?;
    let righe = statement
        .query_map([], |row| {
            Ok(CartellaDiPlaylist {
                chiave: row.get(0)?,
                nome: row.get(1)?,
                at_ms: row.get(2)?,
                playlist: row.get(3)?,
            })
        })
        .map_err(guasto)?;
    righe.collect::<Result<_, _>>().map_err(guasto)
}

/// Una cartella viva, per chiave.
fn cartella(connection: &Connection, chiave: &str) -> Result<Option<CartellaDiPlaylist>, AppError> {
    Ok(cartelle(connection)?
        .into_iter()
        .find(|cartella| cartella.chiave == chiave))
}

/// Il nome di una cartella, ripulito; o il rifiuto, con la stessa regola dei
/// nomi delle playlist.
fn nome_della_cartella(nome: &str) -> Result<&str, AppError> {
    let nome = nome.trim();
    if nome.is_empty() || nome.chars().count() > playlists::NOME_MASSIMO {
        return Err(AppError::new(ErrorCode::LibraryPlaylistNameInvalid {
            name: nome.to_owned(),
        }));
    }
    Ok(nome)
}

/// Crea una cartella di playlist con la chiave data.
///
/// La chiave la sceglie chi chiama, a caso: questo crate non ha una sorgente di
/// casualità, e la chiave non è un nome — due cartelle con lo stesso nome
/// sono due cartelle.
///
/// # Errori
///
/// `library.playlistNameInvalid` per un nome vuoto o troppo lungo;
/// `internal.unexpected` per una chiave che non sta fra 1 e 64 byte;
/// `db.queryFailed` se la scrittura fallisce.
pub fn crea_cartella(
    connection: &Connection,
    chiave: &str,
    nome: &str,
) -> Result<CartellaDiPlaylist, AppError> {
    let nome = nome_della_cartella(nome)?;
    if chiave.is_empty() || chiave.len() > 64 {
        return Err(AppError::new(ErrorCode::InternalUnexpected {
            detail: Some("una chiave di cartella fuori misura".to_owned()),
        }));
    }
    let adesso = now_ms();
    connection
        .execute(
            "INSERT INTO playlist_cartelle (chiave, nome, at_ms, tolta) VALUES (?1, ?2, ?3, 0)",
            rusqlite::params![chiave, nome, adesso],
        )
        .map_err(|err| db_error("creazione di una cartella di playlist", &err))?;
    Ok(CartellaDiPlaylist {
        chiave: chiave.to_owned(),
        nome: nome.to_owned(),
        playlist: 0,
        at_ms: adesso,
    })
}

/// Rinomina una cartella di playlist. La chiave resta.
///
/// # Errori
///
/// `library.playlistNameInvalid`; `library.playlistNotFound` se la cartella
/// non c'è (o è stata tolta); `db.queryFailed`.
pub fn rinomina_cartella(
    connection: &Connection,
    chiave: &str,
    nome: &str,
) -> Result<CartellaDiPlaylist, AppError> {
    let nome = nome_della_cartella(nome)?;
    let cambiate = connection
        .execute(
            "UPDATE playlist_cartelle SET nome = ?2, at_ms = ?3 WHERE chiave = ?1 AND tolta = 0",
            rusqlite::params![chiave, nome, now_ms()],
        )
        .map_err(|err| db_error("rinomino di una cartella di playlist", &err))?;
    if cambiate == 0 {
        return Err(AppError::new(ErrorCode::LibraryPlaylistNotFound {
            playlist_id: None,
        }));
    }
    cartella(connection, chiave)?
        .ok_or_else(|| AppError::new(ErrorCode::LibraryPlaylistNotFound { playlist_id: None }))
}

/// Toglie una cartella di playlist: le sue playlist tornano alla radice, e la
/// cartella resta come lapide perché la sincronia porti la cancellazione.
///
/// Le playlist si toccano (`updated_at`), perché anche il loro ritorno alla
/// radice viaggi; la voce fissata della cartella si sfissa.
///
/// # Errori
///
/// `db.queryFailed` se una scrittura fallisce. Una cartella che non c'è non è
/// un guasto: non c'è niente da togliere.
pub fn cancella_cartella(connection: &mut Connection, chiave: &str) -> Result<(), AppError> {
    let guasto = |err: rusqlite::Error| db_error("cancellazione di una cartella di playlist", &err);
    let tx = transazione_di_scrittura(connection).map_err(guasto)?;
    let adesso = now_ms();
    tx.execute(
        "UPDATE playlist_cartelle SET tolta = 1, at_ms = ?2 WHERE chiave = ?1 AND tolta = 0",
        rusqlite::params![chiave, adesso],
    )
    .map_err(guasto)?;
    tx.execute(
        "UPDATE playlists SET cartella = NULL, updated_at = max(updated_at, ?2) WHERE cartella = ?1",
        rusqlite::params![chiave, adesso],
    )
    .map_err(guasto)?;
    scrivi_fissato(&tx, "cartella_playlist", chiave, false, adesso)?;
    tx.commit().map_err(guasto)
}

/// Mette una playlist in una cartella, o alla radice con `None`.
///
/// # Errori
///
/// `library.playlistNotFound` se la playlist o la cartella non ci sono;
/// `db.queryFailed`.
pub fn sposta_playlist(
    connection: &Connection,
    id: i64,
    destinazione: Option<&str>,
) -> Result<PlaylistSummary, AppError> {
    if let Some(chiave) = destinazione
        && cartella(connection, chiave)?.is_none()
    {
        return Err(AppError::new(ErrorCode::LibraryPlaylistNotFound {
            playlist_id: None,
        }));
    }
    let cambiate = connection
        .execute(
            "UPDATE playlists SET cartella = ?2, updated_at = ?3 WHERE id = ?1",
            rusqlite::params![id, destinazione, now_ms()],
        )
        .map_err(|err| db_error("spostamento di una playlist", &err))?;
    if cambiate == 0 {
        return Err(AppError::new(ErrorCode::LibraryPlaylistNotFound {
            playlist_id: Some(id),
        }));
    }
    playlists::uno(connection, id)
}

/// Il tipo e la chiave di una voce da fissare, se sono accettabili.
fn voce_fissabile<'a>(tipo: &'a str, chiave: &'a str) -> Result<(&'a str, &'a str), AppError> {
    if !TIPI_FISSABILI.contains(&tipo) || chiave.len() > CHIAVE_MASSIMA {
        return Err(AppError::new(ErrorCode::InternalUnexpected {
            detail: Some("una voce che non si può fissare".to_owned()),
        }));
    }
    // «Brani preferiti» è uno solo: la sua chiave è vuota, chiunque la mandi.
    Ok((tipo, if tipo == "preferiti" { "" } else { chiave }))
}

/// Scrive lo stato di una voce fissata, con la data.
fn scrivi_fissato(
    connection: &Connection,
    tipo: &str,
    chiave: &str,
    fissato: bool,
    at_ms: i64,
) -> Result<(), AppError> {
    connection
        .execute(
            "INSERT INTO raccolta_fissati (tipo, chiave, fissato, at_ms) VALUES (?1, ?2, ?3, ?4)
             ON CONFLICT(tipo, chiave) DO UPDATE SET fissato = excluded.fissato, at_ms = excluded.at_ms",
            rusqlite::params![tipo, chiave, i64::from(fissato), at_ms],
        )
        .map(|_| ())
        .map_err(|err| db_error("voce fissata", &err))
}

/// Fissa una voce in cima alla libreria.
///
/// Già fissata, non cambia niente: né la data né il posto. Il tetto conta le
/// voci fissate **che si vedono**: una voce che porta a una playlist cancellata
/// altrove, la cui lapide non è ancora arrivata, non toglie un posto.
///
/// # Errori
///
/// `library.tooManyPins` se le voci fissate visibili sono già
/// [`MASSIMO_FISSATI`]; `internal.unexpected` per un tipo che non si fissa;
/// `db.queryFailed`.
pub fn fissa(connection: &mut Connection, tipo: &str, chiave: &str) -> Result<(), AppError> {
    let (tipo, chiave) = voce_fissabile(tipo, chiave)?;
    let guasto = |err: rusqlite::Error| db_error("voce da fissare", &err);
    let tx = transazione_di_scrittura(connection).map_err(guasto)?;
    let gia: bool = tx
        .query_row(
            "SELECT EXISTS (SELECT 1 FROM raccolta_fissati
                             WHERE tipo = ?1 AND chiave = ?2 AND fissato = 1)",
            rusqlite::params![tipo, chiave],
            |row| row.get(0),
        )
        .map_err(guasto)?;
    if gia {
        return Ok(());
    }
    if fissati(&tx)?.len() >= MASSIMO_FISSATI {
        return Err(AppError::new(ErrorCode::LibraryTooManyPins {
            massimo: u32::try_from(MASSIMO_FISSATI).unwrap_or(u32::MAX),
        }));
    }
    scrivi_fissato(&tx, tipo, chiave, true, now_ms())?;
    tx.commit().map_err(guasto)
}

/// Sfissa una voce. Resta scritta come «sfissata», perché la sincronia lo
/// porti agli altri dispositivi.
///
/// # Errori
///
/// `internal.unexpected` per un tipo che non si fissa; `db.queryFailed`.
pub fn sfissa(connection: &Connection, tipo: &str, chiave: &str) -> Result<(), AppError> {
    let (tipo, chiave) = voce_fissabile(tipo, chiave)?;
    scrivi_fissato(connection, tipo, chiave, false, now_ms())
}

/// Le voci fissate che qui portano a qualcosa, dalla più recente, al più
/// [`MASSIMO_FISSATI`].
///
/// Dopo una sincronia possono essere più di venti — due dispositivi che ne
/// hanno fissate quindici ciascuno — e allora si mostrano le venti più recenti,
/// senza errori: le altre restano scritte.
///
/// # Errori
///
/// `db.queryFailed` se la lettura fallisce.
pub fn fissati(connection: &Connection) -> Result<Vec<Fissato>, AppError> {
    let guasto = |err: rusqlite::Error| db_error("voci fissate", &err);
    let mut statement = connection
        .prepare(
            "SELECT f.tipo, f.chiave, f.at_ms FROM raccolta_fissati f
              WHERE f.fissato = 1
                AND (f.tipo = 'preferiti'
                     OR (f.tipo = 'playlist'
                         AND EXISTS (SELECT 1 FROM playlists p WHERE p.playlist_key = f.chiave))
                     OR (f.tipo = 'cartella_playlist'
                         AND EXISTS (SELECT 1 FROM playlist_cartelle c
                                      WHERE c.chiave = f.chiave AND c.tolta = 0))
                     OR (f.tipo = 'album'
                         AND EXISTS (SELECT 1 FROM albums a WHERE a.album_key = f.chiave))
                     OR (f.tipo = 'artista'
                         AND EXISTS (SELECT 1 FROM artists r WHERE r.name = f.chiave)))
              ORDER BY f.at_ms DESC, f.tipo, f.chiave
              LIMIT ?1",
        )
        .map_err(guasto)?;
    let righe = statement
        .query_map(
            [i64::try_from(MASSIMO_FISSATI).unwrap_or(i64::MAX)],
            |row| {
                Ok(Fissato {
                    tipo: row.get(0)?,
                    chiave: row.get(1)?,
                    at_ms: row.get(2)?,
                })
            },
        )
        .map_err(guasto)?;
    righe.collect::<Result<_, _>>().map_err(guasto)
}

/// Sfissa la playlist con questa chiave, se era fissata, e dice da quando lo
/// era: serve a [`playlists::ripristina`] per rimetterla.
pub(crate) fn sfissa_la_playlist(
    connection: &Connection,
    chiave: &str,
    adesso: i64,
) -> Result<Option<i64>, AppError> {
    let era: Option<i64> = connection
        .query_row(
            "SELECT at_ms FROM raccolta_fissati
              WHERE tipo = 'playlist' AND chiave = ?1 AND fissato = 1",
            [chiave],
            |row| row.get(0),
        )
        .optional()
        .map_err(|err| db_error("voce fissata di una playlist", &err))?;
    if era.is_some() {
        scrivi_fissato(connection, "playlist", chiave, false, adesso)?;
    }
    Ok(era)
}

/// Rifissa una playlist rimessa al suo posto. La data è adesso: lo «sfissa»
/// della cancellazione può essere già partito verso gli altri dispositivi, e
/// solo una data più nuova lo batte.
pub(crate) fn rifissa_la_playlist(
    connection: &Connection,
    chiave: &str,
    adesso: i64,
) -> Result<(), AppError> {
    scrivi_fissato(connection, "playlist", chiave, true, adesso)
}

/// Porta la voce fissata di una playlist dalla chiave di prima a quella nuova,
/// quando la si rinomina: la chiave **è** il nome normalizzato.
///
/// Sulla chiave di prima resta uno «sfissa», e sulla nuova un «fissa», con la
/// stessa data: sugli altri dispositivi la rinomina arriva come una lapide e
/// una playlist nuova, e la voce fissata la segue.
pub(crate) fn sposta_il_fissato(
    connection: &Connection,
    da: &str,
    a: &str,
    adesso: i64,
) -> Result<(), AppError> {
    if da == a || sfissa_la_playlist(connection, da, adesso)?.is_none() {
        return Ok(());
    }
    scrivi_fissato(connection, "playlist", a, true, adesso)
}

/// Ricorda che la musica è partita da questo contesto, adesso.
///
/// Se ne tengono [`MASSIMO_CONTESTI`]: i più vecchi se ne vanno.
///
/// # Errori
///
/// `internal.unexpected` per un tipo che non è un contesto; `db.queryFailed`.
pub fn ricorda_contesto(connection: &Connection, tipo: &str, chiave: &str) -> Result<(), AppError> {
    if !TIPI_DI_CONTESTO.contains(&tipo) || chiave.len() > CHIAVE_MASSIMA {
        return Err(AppError::new(ErrorCode::InternalUnexpected {
            detail: Some("un contesto che non lo è".to_owned()),
        }));
    }
    let chiave = if tipo == "preferiti" { "" } else { chiave };
    let guasto = |err: rusqlite::Error| db_error("contesto ascoltato", &err);
    connection
        .execute(
            "INSERT INTO contesti_ascoltati (tipo, chiave, ultimo_ms) VALUES (?1, ?2, ?3)
             ON CONFLICT(tipo, chiave) DO UPDATE SET ultimo_ms = excluded.ultimo_ms",
            rusqlite::params![tipo, chiave, now_ms()],
        )
        .map_err(guasto)?;
    connection
        .execute(
            "DELETE FROM contesti_ascoltati
              WHERE (tipo, chiave) IN (SELECT tipo, chiave FROM contesti_ascoltati
                                        ORDER BY ultimo_ms DESC LIMIT -1 OFFSET ?1)",
            [i64::try_from(MASSIMO_CONTESTI).unwrap_or(i64::MAX)],
        )
        .map_err(guasto)?;
    Ok(())
}

/// Il contesto della coda, col suo nome: «Prossimi da: Kind of Blue».
///
/// `None` per un tipo che non è un contesto, o per un disco, una playlist, una
/// cartella che qui non c'è: senza nome la coda non dice da dove viene, ed è
/// meglio di un nome sbagliato. Per artista e genere il nome è la chiave; per
/// «Brani preferiti» è vuoto, e la finestra lo traduce.
///
/// # Errori
///
/// `db.queryFailed` se la lettura fallisce.
pub fn contesto_della_coda(
    connection: &Connection,
    tipo: &str,
    chiave: &str,
) -> Result<Option<crate::playback::ContestoCoda>, AppError> {
    if !TIPI_DI_CONTESTO.contains(&tipo) || chiave.len() > CHIAVE_MASSIMA {
        return Ok(None);
    }
    let guasto = |err: rusqlite::Error| db_error("contesto della coda", &err);
    let leggi = |sql: &str| {
        connection
            .query_row(sql, [chiave], |row| row.get::<_, String>(0))
            .optional()
            .map_err(guasto)
    };
    let nome = match tipo {
        "album" => leggi("SELECT title FROM albums WHERE album_key = ?1")?,
        "playlist" => leggi("SELECT name FROM playlists WHERE CAST(id AS TEXT) = ?1")?,
        "cartella" => leggi("SELECT nome FROM playlist_cartelle WHERE chiave = ?1 AND tolta = 0")?,
        "preferiti" => Some(String::new()),
        _ => Some(chiave.to_owned()),
    };
    Ok(nome.and_then(|nome| {
        crate::playback::ContestoCoda {
            tipo: tipo.to_owned(),
            chiave: if tipo == "preferiti" {
                String::new()
            } else {
                chiave.to_owned()
            },
            nome,
        }
        .ripulito()
    }))
}

/// Il contesto di una radio: il brano da cui parte, col suo titolo.
///
/// # Errori
///
/// `db.queryFailed` se la lettura fallisce.
pub fn contesto_della_radio(
    connection: &Connection,
    seme: i64,
) -> Result<Option<crate::playback::ContestoCoda>, AppError> {
    let titolo = connection
        .query_row("SELECT title FROM tracks WHERE id = ?1", [seme], |row| {
            row.get::<_, Option<String>>(0)
        })
        .optional()
        .map_err(|err| db_error("contesto della radio", &err))?;
    Ok(titolo
        .map(|titolo| crate::playback::ContestoCoda {
            tipo: "radio".to_owned(),
            chiave: seme.to_string(),
            nome: titolo.unwrap_or_default(),
        })
        .and_then(crate::playback::ContestoCoda::ripulito))
}

/// I contesti ascoltati, dal più recente, al più `quanti`: solo quelli che qui
/// portano ancora a qualcosa.
///
/// # Errori
///
/// `db.queryFailed` se la lettura fallisce.
pub fn contesti(connection: &Connection, quanti: usize) -> Result<Vec<Contesto>, AppError> {
    let guasto = |err: rusqlite::Error| db_error("contesti ascoltati", &err);
    let mut statement = connection
        .prepare(
            "SELECT c.tipo, c.chiave, c.ultimo_ms,
                    CASE c.tipo WHEN 'album' THEN a.title WHEN 'playlist' THEN p.name END,
                    CASE c.tipo WHEN 'album' THEN a.artist END,
                    CASE c.tipo WHEN 'album' THEN a.cover_art_hash
                                WHEN 'playlist' THEN p.cover_art_hash
                                WHEN 'artista' THEN r.image_hash END
               FROM contesti_ascoltati c
               LEFT JOIN albums a    ON c.tipo = 'album'    AND a.album_key = c.chiave
               LEFT JOIN playlists p ON c.tipo = 'playlist' AND CAST(p.id AS TEXT) = c.chiave
               LEFT JOIN artists r   ON c.tipo = 'artista'  AND r.name = c.chiave
              WHERE (c.tipo = 'album' AND a.album_key IS NOT NULL)
                 OR (c.tipo = 'playlist' AND p.id IS NOT NULL)
                 OR (c.tipo = 'artista' AND r.name IS NOT NULL)
                 OR c.tipo IN ('preferiti', 'cartella', 'genere')
              ORDER BY c.ultimo_ms DESC
              LIMIT ?1",
        )
        .map_err(guasto)?;
    let righe = statement
        .query_map([i64::try_from(quanti).unwrap_or(i64::MAX)], |row| {
            Ok(Contesto {
                tipo: row.get(0)?,
                chiave: row.get(1)?,
                ultimo_ms: row.get(2)?,
                titolo: row.get(3)?,
                sottotitolo: row.get(4)?,
                copertina: row.get(5)?,
            })
        })
        .map_err(guasto)?;
    righe.collect::<Result<_, _>>().map_err(guasto)
}

/// I tipi di contesto che diventano scorciatoie dell'icona del telefono.
const TIPI_DELLE_SCORCIATOIE: [&str; 2] = ["playlist", "artista"];

/// I contesti delle scorciatoie dell'icona del telefono: l'ultima playlist e
/// l'ultimo artista ascoltati, dal più recente. Solo quelli che qui portano
/// ancora a qualcosa, come in [`contesti`]: una playlist cancellata non torna.
///
/// # Errori
///
/// `db.queryFailed` se la lettura fallisce.
pub fn per_le_scorciatoie(connection: &Connection) -> Result<Vec<Contesto>, AppError> {
    let mut scelti: Vec<Contesto> = Vec::with_capacity(TIPI_DELLE_SCORCIATOIE.len());
    for contesto in contesti(connection, MASSIMO_CONTESTI)? {
        if TIPI_DELLE_SCORCIATOIE.contains(&contesto.tipo.as_str())
            && !scelti.iter().any(|scelto| scelto.tipo == contesto.tipo)
        {
            scelti.push(contesto);
            if scelti.len() == TIPI_DELLE_SCORCIATOIE.len() {
                break;
            }
        }
    }
    Ok(scelti)
}

#[cfg(test)]
mod prove {
    use super::*;

    #[test]
    fn le_scorciatoie_sono_l_ultima_playlist_e_l_ultimo_artista() {
        let c = libreria();
        assert!(per_le_scorciatoie(&c).expect("vuote").is_empty());
        c.execute_batch(
            "INSERT INTO contesti_ascoltati (tipo, chiave, ultimo_ms) VALUES
                 ('playlist', '1', 10), ('artista', 'K', 20), ('album', 'k|a', 30),
                 ('playlist', '2', 40), ('preferiti', '', 50), ('artista', 'Nessuno', 60);",
        )
        .expect("contesti");
        let scelte: Vec<(String, String, Option<String>)> = per_le_scorciatoie(&c)
            .expect("scorciatoie")
            .into_iter()
            .map(|voce| (voce.tipo, voce.chiave, voce.titolo))
            .collect();
        // L'artista più recente non è più nella libreria: vale quello di prima.
        assert_eq!(
            scelte,
            [
                (
                    "playlist".to_owned(),
                    "2".to_owned(),
                    Some("Sera".to_owned())
                ),
                ("artista".to_owned(), "K".to_owned(), None),
            ]
        );
        // Una playlist cancellata lascia il posto a quella di prima.
        c.execute("DELETE FROM playlists WHERE id = 2", [])
            .expect("cancella");
        let prima = per_le_scorciatoie(&c).expect("di nuovo");
        let playlist = prima.iter().find(|voce| voce.tipo == "playlist");
        assert_eq!(playlist.map(|voce| voce.chiave.as_str()), Some("1"));
        // Sempre dal più recente: l'artista adesso viene prima.
        assert_eq!(
            prima.first().map(|voce| voce.tipo.as_str()),
            Some("artista")
        );
    }

    fn libreria() -> Connection {
        let connection = crate::db::open_in_memory().expect("database").connection;
        connection
            .execute_batch(
                "INSERT INTO playlists (id, playlist_key, name, created_at, updated_at)
                 VALUES (1, 'estate', 'Estate', 1, 1), (2, 'sera', 'Sera', 1, 1);
                 INSERT INTO albums (album_key, title, artist) VALUES ('k|a', 'A', 'K');
                 INSERT INTO artists (name) VALUES ('K');",
            )
            .expect("dati");
        connection
    }

    fn chiavi(fissati: &[Fissato]) -> Vec<String> {
        fissati
            .iter()
            .map(|voce| format!("{}:{}", voce.tipo, voce.chiave))
            .collect()
    }

    #[test]
    fn i_preferiti_nascono_fissati_e_le_voci_nuove_vanno_in_cima() {
        let mut c = libreria();
        assert_eq!(chiavi(&fissati(&c).expect("fissati")), ["preferiti:"]);
        fissa(&mut c, "playlist", "estate").expect("fissa");
        assert_eq!(
            chiavi(&fissati(&c).expect("fissati")),
            ["playlist:estate", "preferiti:"]
        );
        // Fissare due volte non cambia niente.
        fissa(&mut c, "playlist", "estate").expect("di nuovo");
        assert_eq!(fissati(&c).expect("fissati").len(), 2);
        sfissa(&c, "preferiti", "qualunque").expect("sfissa");
        assert_eq!(chiavi(&fissati(&c).expect("fissati")), ["playlist:estate"]);
    }

    #[test]
    fn oltre_venti_voci_fissate_si_rifiuta_ma_le_invisibili_non_contano() {
        let mut c = libreria();
        // Diciannove fissate che qui non portano a niente: non contano.
        for indice in 0..19 {
            fissa(&mut c, "playlist", &format!("altrove {indice}")).expect("fissa");
        }
        assert_eq!(fissati(&c).expect("fissati").len(), 1);
        for indice in 0..19 {
            c.execute(
                "INSERT INTO playlists (playlist_key, name, created_at, updated_at)
                 VALUES (?1, ?1, 1, 1)",
                [format!("altrove {indice}")],
            )
            .expect("playlist arrivata");
        }
        // Adesso si vedono: venti con i preferiti.
        assert_eq!(fissati(&c).expect("fissati").len(), MASSIMO_FISSATI);
        let rifiuto = fissa(&mut c, "album", "k|a").expect_err("troppe");
        assert!(matches!(
            rifiuto.code(),
            ErrorCode::LibraryTooManyPins { massimo: 20 }
        ));
    }

    #[test]
    fn il_contesto_della_coda_ha_il_suo_nome() {
        let c = libreria();
        let nome = |tipo: &str, chiave: &str| {
            contesto_della_coda(&c, tipo, chiave)
                .expect("letto")
                .map(|contesto| contesto.nome)
        };
        assert_eq!(nome("album", "k|a").as_deref(), Some("A"));
        assert_eq!(nome("playlist", "2").as_deref(), Some("Sera"));
        assert_eq!(nome("artista", "K").as_deref(), Some("K"));
        assert_eq!(nome("preferiti", "x").as_deref(), Some(""));
        // Quel che qui non c'è non ha nome, e un tipo sconosciuto non è un contesto.
        assert_eq!(nome("album", "nessuno"), None);
        assert_eq!(nome("podcast", "x"), None);
        c.execute(
            "INSERT INTO tracks (id, path, track_key, title, artist, album, file_size,
                                 date_added, date_modified)
             VALUES (7, 'p.flac', 'p', 'So What', 'K', 'A', 0, 0, 0)",
            [],
        )
        .expect("brano");
        let radio = contesto_della_radio(&c, 7).expect("letto");
        assert_eq!(
            radio.map(|r| (r.tipo, r.nome)),
            Some(("radio".to_owned(), "So What".to_owned()))
        );
        assert_eq!(contesto_della_radio(&c, 8).expect("letto"), None);
    }

    #[test]
    fn togliere_una_cartella_riporta_le_playlist_alla_radice() {
        let mut c = libreria();
        crea_cartella(&c, "k1", "  Viaggi ").expect("cartella");
        let spostata = sposta_playlist(&c, 1, Some("k1")).expect("sposta");
        assert_eq!(spostata.cartella.as_deref(), Some("k1"));
        fissa(&mut c, "cartella_playlist", "k1").expect("fissa");
        assert_eq!(cartelle(&c).expect("cartelle")[0].playlist, 1);
        assert_eq!(cartelle(&c).expect("cartelle")[0].nome, "Viaggi");

        cancella_cartella(&mut c, "k1").expect("via");
        assert!(cartelle(&c).expect("cartelle").is_empty());
        let estate = playlists::uno(&c, 1).expect("la playlist resta");
        assert_eq!(estate.cartella, None);
        assert!(estate.updated_at > 1, "il ritorno alla radice viaggia");
        assert_eq!(chiavi(&fissati(&c).expect("fissati")), ["preferiti:"]);
        // La lapide resta, per la sincronia.
        let tolta: i64 = c
            .query_row(
                "SELECT tolta FROM playlist_cartelle WHERE chiave = 'k1'",
                [],
                |r| r.get(0),
            )
            .expect("lapide");
        assert_eq!(tolta, 1);
        // E in una cartella tolta non si sposta niente.
        assert!(sposta_playlist(&c, 2, Some("k1")).is_err());
    }

    #[test]
    fn i_contesti_si_ricordano_e_i_piu_vecchi_se_ne_vanno() {
        let c = libreria();
        ricorda_contesto(&c, "album", "k|a").expect("album");
        ricorda_contesto(&c, "playlist", "1").expect("playlist");
        ricorda_contesto(&c, "playlist", "99").expect("una playlist che non c'è");
        ricorda_contesto(&c, "preferiti", "x").expect("preferiti");
        assert!(ricorda_contesto(&c, "podcast", "x").is_err());
        let letti = contesti(&c, 10).expect("contesti");
        let mut tipi: Vec<_> = letti.iter().map(|c| c.tipo.as_str()).collect();
        tipi.sort_unstable();
        // La playlist 99 non porta a niente: non si mostra.
        assert_eq!(tipi, ["album", "playlist", "preferiti"]);
        let album = letti.iter().find(|c| c.tipo == "album").expect("album");
        assert_eq!(album.titolo.as_deref(), Some("A"));
        assert_eq!(album.sottotitolo.as_deref(), Some("K"));

        for indice in 0..MASSIMO_CONTESTI + 5 {
            ricorda_contesto(&c, "genere", &format!("g{indice}")).expect("genere");
        }
        let quanti: i64 = c
            .query_row("SELECT COUNT(*) FROM contesti_ascoltati", [], |r| r.get(0))
            .expect("conto");
        assert_eq!(quanti, i64::try_from(MASSIMO_CONTESTI).expect("sta"));
    }

    fn con_brani(c: &Connection) {
        c.execute_batch(
            "INSERT INTO tracks (id, path, track_key, title, artist, album, file_size,
                                 date_added, date_modified)
             VALUES (1, 'a.flac', 'a', 'a', 'K', 'A', 0, 0, 0),
                    (2, 'b.flac', 'b', 'b', 'K', 'A', 0, 0, 0);
             INSERT INTO playlist_tracks (playlist_id, track_id, position)
             VALUES (1, 1, 0), (1, 2, 1), (1, 1, 2), (2, 2, 0);",
        )
        .expect("brani");
    }

    #[test]
    fn una_playlist_fissata_cancellata_e_rimessa_torna_fissata() {
        let mut c = libreria();
        fissa(&mut c, "playlist", "estate").expect("fissa");
        let cancellata = playlists::cancella(&mut c, 1).expect("cancellata");
        assert_eq!(chiavi(&fissati(&c).expect("fissati")), ["preferiti:"]);
        // Una nuova con lo stesso nome non nasce fissata.
        let stato: i64 = c
            .query_row(
                "SELECT fissato FROM raccolta_fissati WHERE tipo = 'playlist' AND chiave = 'estate'",
                [],
                |r| r.get(0),
            )
            .expect("lo sfissa resta");
        assert_eq!(stato, 0);
        playlists::ripristina(&mut c, &cancellata).expect("rimessa");
        assert_eq!(
            chiavi(&fissati(&c).expect("fissati")),
            ["playlist:estate", "preferiti:"]
        );
    }

    #[test]
    fn rinominare_una_playlist_fissata_sposta_il_fissato() {
        let mut c = libreria();
        fissa(&mut c, "playlist", "estate").expect("fissa");
        let rinominata = playlists::rename(&c, 1, "Estate 2026").expect("rinominata");
        assert_eq!(
            chiavi(&fissati(&c).expect("fissati")),
            [
                format!("playlist:{}", rinominata.key),
                "preferiti:".to_owned()
            ]
        );
    }

    #[test]
    fn rimessa_dopo_che_la_sua_cartella_e_stata_tolta_torna_alla_radice() {
        let mut c = libreria();
        crea_cartella(&c, "k1", "Viaggi").expect("cartella");
        sposta_playlist(&c, 1, Some("k1")).expect("sposta");
        let cancellata = playlists::cancella(&mut c, 1).expect("cancellata");
        cancella_cartella(&mut c, "k1").expect("via la cartella");
        let rimessa = playlists::ripristina(&mut c, &cancellata).expect("rimessa");
        assert_eq!(rimessa.cartella, None);
    }

    #[test]
    fn salvato_in_vede_e_toglie_il_brano_ovunque_nella_playlist() {
        let mut c = libreria();
        con_brani(&c);
        assert_eq!(playlists::con_il_brano(&c, 1).expect("playlist"), [1]);
        assert_eq!(playlists::con_il_brano(&c, 2).expect("playlist"), [1, 2]);
        let dopo = playlists::togli_il_brano(&mut c, 1, 1).expect("tolto");
        assert_eq!(dopo.tracks, 1);
        assert!(playlists::con_il_brano(&c, 1).expect("playlist").is_empty());
        // Un brano che non c'è non è un guasto.
        playlists::togli_il_brano(&mut c, 2, 1).expect("niente da togliere");
    }

    #[test]
    fn la_descrizione_si_taglia_e_vuota_si_toglie() {
        let c = libreria();
        let lunga = "x".repeat(playlists::DESCRIZIONE_MASSIMA + 10);
        let descritta = playlists::descrivi(&c, 1, Some(&lunga)).expect("descritta");
        assert_eq!(
            descritta.description.map(|d| d.chars().count()),
            Some(playlists::DESCRIZIONE_MASSIMA)
        );
        let tolta = playlists::descrivi(&c, 1, Some("   ")).expect("tolta");
        assert_eq!(tolta.description, None);
        assert!(playlists::descrivi(&c, 99, None).is_err());
    }
}
