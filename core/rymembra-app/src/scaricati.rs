//! I download come Spotify: le raccolte che questo dispositivo tiene
//! scaricate, e i file che Rymembra ha scritto per loro.
//!
//! Lo schema e le sue ragioni stanno in testa alla 045
//! (`db/schema/045_scaricati.sql`). Qui le decisioni: quali brani scendono, e
//! quali file se ne vanno. Lo scaricamento vero è quello di «Scarica qui», nel
//! guscio: file veri nella cartella dei download, che la scansione mette in
//! libreria.
//!
//! # Quel che scende
//!
//! I brani delle raccolte accese che stanno **solo** su un altro dispositivo.
//! Un gruppo di copie (`tracks.copia_di`) che ha già una copia di qui non
//! scende; degli altri si chiede la copia che si suonerebbe
//! ([`copia_da_suonare`]), mai il pezzo di un'immagine CD, né un brano che è
//! già sceso per una raccolta.
//!
//! # Quel che se ne va
//!
//! Un file scritto per una raccolta si toglie ([`Destino::Togli`]) quando il
//! suo brano non sta più in nessuna raccolta accesa, e soltanto se:
//!
//! - il brano si può ancora ascoltare dall'altro dispositivo, cioè la sua riga
//!   specchio c'è e non è sparita. Altrimenti quel file può essere l'ultima
//!   copia del brano: resta, e si dimentica di averlo scritto
//!   ([`Destino::Dimentica`]), come uno sceso con «Scarica qui»;
//! - è ancora come Rymembra l'ha scritto: stessa dimensione, stessa data di
//!   modifica. Uno ritoccato, o sparito, si dimentica e non si tocca.
//!
//! Gli ascolti fatti qui non lo trattengono, come su Spotify: spento
//! «Scarica», quel che era sceso per la raccolta se ne va anche se lo si è
//! ascoltato. La prima versione lo teneva, perché togliendo la riga i suoi
//! ascolti finiscono fra le statistiche orfane (la 028), che durano novanta
//! giorni; l'utente ha scelto il comportamento di Spotify (4 dicembre 2026), e
//! un file che si vuole tenere lo si scarica con «Scarica qui».
//!
//! Il gruppo di un file si trova dal brano dell'altro da cui viene
//! (`dispositivo`, `id_remoto`), **mai** dalla riga del file in libreria:
//! prima che la scansione e il riconciliatore lo mettano nel suo gruppo, un
//! file appena sceso sembrerebbe di nessuna raccolta.

use std::collections::HashSet;

use rusqlite::{Connection, OptionalExtension as _};
use rymembra_domain::errors::{AppError, ErrorCode};
use serde::Serialize;

use crate::library::{RimozioneInAttesa, db_error};
use crate::specchio::scelta::{Scelta, copia_da_suonare, riga_remota};

/// I tipi di raccolta che si possono scaricare.
pub const TIPI_SCARICABILI: [&str; 3] = ["playlist", "album", "preferiti"];

/// Una raccolta con «Scarica» acceso.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RaccoltaScaricata {
    /// `playlist`, `album` o `preferiti`.
    pub tipo: String,
    /// La `playlist_key`, la `album_key`, o la stringa vuota per i preferiti.
    pub chiave: String,
}

/// Un file scritto per una raccolta, e com'era quando lo si è scritto.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FileScaricato {
    /// Dove sta, com'era quando lo si è scritto.
    pub percorso: String,
    /// Il dispositivo da cui è sceso.
    pub dispositivo: String,
    /// L'id del brano nella sua libreria.
    pub id_remoto: i64,
    /// La dimensione in byte appena scritto.
    pub dimensione: u64,
    /// La data di modifica appena scritto, in ms.
    pub modificato_ms: i64,
}

/// Che fare di un file scritto per una raccolta.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Destino {
    /// Serve ancora, o non si può togliere adesso: resta com'è.
    Tieni,
    /// Il file se ne va, e la sua riga in libreria con lui.
    Togli,
    /// Il file resta, ma non è più di Rymembra: non si toglierà mai.
    Dimentica,
}

fn tipo_ammesso(tipo: &str) -> Result<(), AppError> {
    if TIPI_SCARICABILI.contains(&tipo) {
        Ok(())
    } else {
        Err(AppError::new(ErrorCode::IpcPayloadInvalid {
            channel: "scaricati".to_owned(),
            detail: Some("un tipo di raccolta che non si scarica".to_owned()),
        }))
    }
}

/// Accende «Scarica» su una raccolta. Accenderla due volte non cambia niente.
///
/// # Errori
///
/// - `ipc.payloadInvalid` per un tipo che non si scarica, una playlist
///   intelligente (la sua appartenenza non è salvata: la ricalcola ogni
///   dispositivo) o una chiave che non va col tipo;
/// - `library.playlistNotFound` per una playlist che non c'è;
/// - `db.queryFailed` se il database non risponde.
pub fn accendi(
    connection: &Connection,
    tipo: &str,
    chiave: &str,
    adesso_ms: i64,
) -> Result<(), AppError> {
    tipo_ammesso(tipo)?;
    let cosa = "accensione di un download";
    let chiave_storta = |detail: &str| {
        AppError::new(ErrorCode::IpcPayloadInvalid {
            channel: "scaricati".to_owned(),
            detail: Some(detail.to_owned()),
        })
    };
    match tipo {
        "playlist" => {
            let intelligente: Option<bool> = connection
                .query_row(
                    "SELECT is_smart FROM playlists WHERE playlist_key = ?1",
                    [chiave],
                    |r| r.get::<_, i64>(0).map(|v| v != 0),
                )
                .optional()
                .map_err(|err| db_error(cosa, &err))?;
            match intelligente {
                None => {
                    return Err(AppError::new(ErrorCode::LibraryPlaylistNotFound {
                        playlist_id: None,
                    }));
                }
                Some(true) => return Err(chiave_storta("una playlist intelligente")),
                Some(false) => {}
            }
        }
        "album" if chiave.is_empty() => return Err(chiave_storta("un album senza chiave")),
        "preferiti" if !chiave.is_empty() => {
            return Err(chiave_storta("i preferiti hanno la chiave vuota"));
        }
        _ => {}
    }
    connection
        .execute(
            "INSERT INTO raccolte_scaricate (tipo, chiave, at_ms) VALUES (?1, ?2, ?3)
             ON CONFLICT(tipo, chiave) DO NOTHING",
            rusqlite::params![tipo, chiave, adesso_ms],
        )
        .map_err(|err| db_error(cosa, &err))?;
    Ok(())
}

/// Spegne «Scarica» su una raccolta: `true` se era accesa. I suoi file se ne
/// vanno al prossimo [`destino`], non qui.
///
/// # Errori
///
/// `ipc.payloadInvalid` per un tipo che non si scarica, `db.queryFailed`.
pub fn spegni(connection: &Connection, tipo: &str, chiave: &str) -> Result<bool, AppError> {
    tipo_ammesso(tipo)?;
    togli(connection, tipo, chiave).map(|at| at.is_some())
}

/// Le raccolte accese, dalla più vecchia.
///
/// # Errori
///
/// `db.queryFailed`.
pub fn scaricate(connection: &Connection) -> Result<Vec<RaccoltaScaricata>, AppError> {
    let cosa = "raccolte scaricate";
    let mut statement = connection
        .prepare_cached("SELECT tipo, chiave FROM raccolte_scaricate ORDER BY at_ms, tipo, chiave")
        .map_err(|err| db_error(cosa, &err))?;
    let righe = statement
        .query_map([], |r| {
            Ok(RaccoltaScaricata {
                tipo: r.get(0)?,
                chiave: r.get(1)?,
            })
        })
        .map_err(|err| db_error(cosa, &err))?;
    righe
        .collect::<Result<Vec<_>, _>>()
        .map_err(|err| db_error(cosa, &err))
}

/// Una playlist rinominata cambia chiave: «Scarica» la segue, nella stessa
/// transazione del rinomina. Senza, i suoi file se ne andrebbero al giro dopo.
pub(crate) fn sposta(
    connection: &Connection,
    tipo: &str,
    da: &str,
    a: &str,
) -> Result<(), AppError> {
    if da == a {
        return Ok(());
    }
    if let Some(at) = togli(connection, tipo, da)? {
        rimetti(connection, tipo, a, at)?;
    }
    Ok(())
}

/// Le righe specchio di un disco hanno preso un'altra chiave d'album — quella
/// della sua copia di qui, appena arrivata
/// (`specchio::archivio::riallinea_le_chiavi_d_album`) —: «Scarica» la segue,
/// nella stessa transazione. La chiave vecchia resta finché ha delle righe.
pub(crate) fn segui_le_chiavi_d_album(
    connection: &Connection,
    spostate: &std::collections::BTreeSet<(String, String)>,
) -> Result<(), AppError> {
    let cosa = "chiave d'album di un download";
    for (vecchia, nuova) in spostate {
        let aggiunte = connection
            .execute(
                "INSERT INTO raccolte_scaricate (tipo, chiave, at_ms)
                 SELECT 'album', ?2, at_ms FROM raccolte_scaricate
                  WHERE tipo = 'album' AND chiave = ?1
                 ON CONFLICT(tipo, chiave) DO NOTHING",
                rusqlite::params![vecchia, nuova],
            )
            .map_err(|err| db_error(cosa, &err))?;
        if aggiunte > 0 {
            connection
                .execute(
                    "DELETE FROM raccolte_scaricate
                      WHERE tipo = 'album' AND chiave = ?1
                        AND NOT EXISTS (SELECT 1 FROM tracks WHERE album_key = ?1)",
                    [vecchia],
                )
                .map_err(|err| db_error(cosa, &err))?;
        }
    }
    Ok(())
}

/// Toglie una raccolta, e dice da quando era accesa: per «Annulla» dopo la
/// cancellazione di una playlist.
pub(crate) fn togli(
    connection: &Connection,
    tipo: &str,
    chiave: &str,
) -> Result<Option<i64>, AppError> {
    connection
        .query_row(
            "DELETE FROM raccolte_scaricate WHERE tipo = ?1 AND chiave = ?2 RETURNING at_ms",
            rusqlite::params![tipo, chiave],
            |r| r.get(0),
        )
        .optional()
        .map_err(|err| db_error("download spento", &err))
}

/// Rimette una raccolta tolta con [`togli`], con la sua data.
pub(crate) fn rimetti(
    connection: &Connection,
    tipo: &str,
    chiave: &str,
    at_ms: i64,
) -> Result<(), AppError> {
    connection
        .execute(
            "INSERT INTO raccolte_scaricate (tipo, chiave, at_ms) VALUES (?1, ?2, ?3)
             ON CONFLICT(tipo, chiave) DO NOTHING",
            rusqlite::params![tipo, chiave, at_ms],
        )
        .map_err(|err| db_error("download rimesso", &err))?;
    Ok(())
}

/// Se c'è qualcosa da tenere in pari: una raccolta accesa, o un file scritto
/// per una raccolta. Chi non usa i download non paga altro.
///
/// # Errori
///
/// `db.queryFailed`.
pub fn c_e_qualcosa(connection: &Connection) -> Result<bool, AppError> {
    connection
        .query_row(
            "SELECT EXISTS (SELECT 1 FROM raccolte_scaricate)
                 OR EXISTS (SELECT 1 FROM file_scaricati)",
            [],
            |r| r.get(0),
        )
        .map_err(|err| db_error("download da tenere in pari", &err))
}

/// I gruppi di copie dei brani delle raccolte accese: il rappresentante di
/// ognuno (`COALESCE(copia_di, id)`). Una riga nascosta perché sparita (che ha
/// `copia_di` uguale al suo `id`) non conta.
///
/// # Errori
///
/// `db.queryFailed`.
pub fn gruppi_da_tenere(connection: &Connection) -> Result<HashSet<i64>, AppError> {
    let cosa = "brani delle raccolte scaricate";
    let mut statement = connection
        .prepare_cached(
            "WITH membri(id) AS (
                 SELECT pt.track_id
                   FROM raccolte_scaricate r
                   JOIN playlists p ON p.playlist_key = r.chiave AND p.is_smart = 0
                   JOIN playlist_tracks pt ON pt.playlist_id = p.id
                  WHERE r.tipo = 'playlist'
                 UNION
                 SELECT t.id
                   FROM raccolte_scaricate r JOIN tracks t ON t.album_key = r.chiave
                  WHERE r.tipo = 'album'
                 UNION
                 SELECT t.id FROM tracks t
                  WHERE t.liked = 1
                    AND EXISTS (SELECT 1 FROM raccolte_scaricate WHERE tipo = 'preferiti')
             )
             SELECT DISTINCT COALESCE(t.copia_di, t.id)
               FROM membri m JOIN tracks t ON t.id = m.id
              WHERE t.copia_di IS NULL OR t.copia_di <> t.id",
        )
        .map_err(|err| db_error(cosa, &err))?;
    let righe = statement
        .query_map([], |r| r.get(0))
        .map_err(|err| db_error(cosa, &err))?;
    righe
        .collect::<Result<HashSet<i64>, _>>()
        .map_err(|err| db_error(cosa, &err))
}

/// Le righe specchio da scaricare per le raccolte accese: una per gruppo che
/// qui non ha una copia, e che non è già sceso per una raccolta. Vedi il `//!`.
///
/// # Errori
///
/// `db.queryFailed`.
pub fn righe_mancanti(connection: &Connection) -> Result<Vec<i64>, AppError> {
    let cosa = "brani da scaricare per le raccolte";
    let mut gruppi: Vec<i64> = gruppi_da_tenere(connection)?.into_iter().collect();
    gruppi.sort_unstable();
    let mut c_e_di_qui = connection
        .prepare_cached(
            "SELECT EXISTS (SELECT 1 FROM tracks t
                             WHERE (t.id = ?1 OR t.copia_di = ?1) AND t.path IS NOT NULL
                               AND NOT EXISTS (SELECT 1 FROM lontano_brani l
                                                WHERE l.track_id = t.id))",
        )
        .map_err(|err| db_error(cosa, &err))?;
    let mut gia_sceso = connection
        .prepare_cached(
            "SELECT EXISTS (SELECT 1 FROM file_scaricati
                             WHERE dispositivo = ?1 AND id_remoto = ?2)",
        )
        .map_err(|err| db_error(cosa, &err))?;
    let mut righe = Vec::new();
    for gruppo in gruppi {
        let di_qui: bool = c_e_di_qui
            .query_row([gruppo], |r| r.get(0))
            .map_err(|err| db_error(cosa, &err))?;
        if di_qui {
            continue;
        }
        let Scelta::Suona(riga) = copia_da_suonare(connection, gruppo, &|_| true)? else {
            continue;
        };
        let Some(remota) = riga_remota(connection, riga)? else {
            continue;
        };
        if remota.inizio_cd.is_some() {
            continue;
        }
        let sceso: bool = gia_sceso
            .query_row(
                rusqlite::params![remota.dispositivo, remota.id_remoto],
                |r| r.get(0),
            )
            .map_err(|err| db_error(cosa, &err))?;
        if !sceso {
            righe.push(riga);
        }
    }
    Ok(righe)
}

/// Ricorda un file appena scritto per una raccolta.
///
/// # Errori
///
/// `db.queryFailed`.
pub fn registra(
    connection: &Connection,
    file: &FileScaricato,
    adesso_ms: i64,
) -> Result<(), AppError> {
    connection
        .execute(
            "INSERT INTO file_scaricati
                    (percorso, dispositivo, id_remoto, dimensione, modificato_ms, at_ms)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)
             ON CONFLICT(percorso) DO UPDATE SET
                 dispositivo = excluded.dispositivo, id_remoto = excluded.id_remoto,
                 dimensione = excluded.dimensione, modificato_ms = excluded.modificato_ms,
                 at_ms = excluded.at_ms",
            rusqlite::params![
                file.percorso,
                file.dispositivo,
                file.id_remoto,
                i64::try_from(file.dimensione).unwrap_or(i64::MAX),
                file.modificato_ms,
                adesso_ms
            ],
        )
        .map_err(|err| db_error("file scaricato", &err))?;
    Ok(())
}

/// I file scritti per le raccolte.
///
/// # Errori
///
/// `db.queryFailed`.
pub fn file_scaricati(connection: &Connection) -> Result<Vec<FileScaricato>, AppError> {
    let cosa = "file scaricati";
    let mut statement = connection
        .prepare_cached(
            "SELECT percorso, dispositivo, id_remoto, dimensione, modificato_ms
               FROM file_scaricati ORDER BY percorso",
        )
        .map_err(|err| db_error(cosa, &err))?;
    let righe = statement
        .query_map([], |r| {
            Ok(FileScaricato {
                percorso: r.get(0)?,
                dispositivo: r.get(1)?,
                id_remoto: r.get(2)?,
                dimensione: u64::try_from(r.get::<_, i64>(3)?).unwrap_or(0),
                modificato_ms: r.get(4)?,
            })
        })
        .map_err(|err| db_error(cosa, &err))?;
    righe
        .collect::<Result<Vec<_>, _>>()
        .map_err(|err| db_error(cosa, &err))
}

/// Che fare di `file`, che sul disco è `nel_disco` (dimensione e data di
/// modifica, `None` se non c'è più). `tenere` viene da [`gruppi_da_tenere`].
/// Le regole sono quelle del `//!`.
///
/// # Errori
///
/// `db.queryFailed`.
pub fn destino(
    connection: &Connection,
    tenere: &HashSet<i64>,
    file: &FileScaricato,
    nel_disco: Option<(u64, i64)>,
) -> Result<Destino, AppError> {
    let cosa = "destino di un file scaricato";
    match nel_disco {
        None => return Ok(Destino::Dimentica),
        Some(com_e) if com_e != (file.dimensione, file.modificato_ms) => {
            return Ok(Destino::Dimentica);
        }
        Some(_) => {}
    }
    let sorgente: Option<(i64, bool)> = connection
        .query_row(
            "SELECT COALESCE(t.copia_di, t.id), l.sparito_ms IS NOT NULL
               FROM lontano_brani l JOIN tracks t ON t.id = l.track_id
              WHERE l.dispositivo = ?1 AND l.id_remoto = ?2",
            rusqlite::params![file.dispositivo, file.id_remoto],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .optional()
        .map_err(|err| db_error(cosa, &err))?;
    let gruppo = match sorgente {
        Some((gruppo, false)) => gruppo,
        // Il brano non si ascolta più da nessun'altra parte: questo file può
        // essere la sua ultima copia.
        None | Some((_, true)) => return Ok(Destino::Dimentica),
    };
    if tenere.contains(&gruppo) {
        return Ok(Destino::Tieni);
    }
    Ok(Destino::Togli)
}

/// Dimentica dei file: restano dove sono, e non sono più di Rymembra. Quanti.
///
/// # Errori
///
/// `db.queryFailed`.
pub fn dimentica(connection: &Connection, percorsi: &[String]) -> Result<usize, AppError> {
    let mut statement = connection
        .prepare_cached("DELETE FROM file_scaricati WHERE percorso = ?1")
        .map_err(|err| db_error("file scaricato dimenticato", &err))?;
    let mut tolti = 0;
    for percorso in percorsi {
        tolti += statement
            .execute([percorso])
            .map_err(|err| db_error("file scaricato dimenticato", &err))?;
    }
    Ok(tolti)
}

/// «Scarica qui» su un brano già sceso per una raccolta: chi l'ha chiesto lo
/// vuole tenere, e il file non è più di Rymembra.
///
/// # Errori
///
/// `db.queryFailed`.
pub fn dimentica_il_brano(
    connection: &Connection,
    dispositivo: &str,
    id_remoto: i64,
) -> Result<usize, AppError> {
    connection
        .execute(
            "DELETE FROM file_scaricati WHERE dispositivo = ?1 AND id_remoto = ?2",
            rusqlite::params![dispositivo, id_remoto],
        )
        .map_err(|err| db_error("brano scaricato tenuto", &err))
}

/// Le righe della libreria di questi file, per toglierle con
/// [`crate::library::applica_rimozioni`]: le voci di playlist passano alla
/// riga specchio, il resto va fra le statistiche orfane.
///
/// # Errori
///
/// `db.queryFailed`.
pub fn righe_dei_file(
    connection: &Connection,
    percorsi: &[String],
) -> Result<Vec<RimozioneInAttesa>, AppError> {
    let cosa = "righe dei file scaricati";
    let mut statement = connection
        .prepare_cached("SELECT id FROM tracks WHERE path = ?1")
        .map_err(|err| db_error(cosa, &err))?;
    let mut righe = Vec::new();
    for percorso in percorsi {
        let id: Option<i64> = statement
            .query_row([percorso], |r| r.get(0))
            .optional()
            .map_err(|err| db_error(cosa, &err))?;
        if let Some(id) = id {
            righe.push(RimozioneInAttesa {
                id,
                path: percorso.clone(),
            });
        }
    }
    Ok(righe)
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::indexing_slicing)]
mod prove {
    use super::*;
    use crate::specchio::comuni::{ADESSO, chiave, giro, id_specchio, libreria, locale, riga};

    /// Un PC con tre brani, e i doppioni rifatti.
    fn con_tre_brani() -> Connection {
        let c = libreria();
        giro(&c, &chiave('a'), &[riga(1), riga(2), riga(3)], ADESSO);
        c
    }

    fn rifai_i_doppioni(c: &Connection) {
        crate::specchio::archivio::ricalcola_doppioni(c).unwrap();
    }

    fn file(c: &Connection, numero: i64, percorso: &str) -> FileScaricato {
        let _ = c;
        FileScaricato {
            percorso: percorso.to_owned(),
            dispositivo: chiave('a'),
            id_remoto: numero,
            dimensione: 1000,
            modificato_ms: 7,
        }
    }

    #[test]
    fn accendere_e_spegnere_una_raccolta() {
        let c = con_tre_brani();
        crate::specchio::comuni::playlist_con(&c, "viaggi", &[id_specchio(&c, 'a', 1)]);
        accendi(&c, "playlist", "viaggi", 5).unwrap();
        accendi(&c, "playlist", "viaggi", 9).unwrap();
        accendi(&c, "preferiti", "", 6).unwrap();
        assert_eq!(
            scaricate(&c).unwrap(),
            vec![
                RaccoltaScaricata {
                    tipo: "playlist".into(),
                    chiave: "viaggi".into()
                },
                RaccoltaScaricata {
                    tipo: "preferiti".into(),
                    chiave: String::new()
                },
            ],
            "la seconda accensione non cambia la data"
        );
        assert!(spegni(&c, "playlist", "viaggi").unwrap());
        assert!(!spegni(&c, "playlist", "viaggi").unwrap());
        // Quel che non si scarica.
        assert!(accendi(&c, "artista", "x", 1).is_err());
        assert!(accendi(&c, "playlist", "non-c-e", 1).is_err());
        assert!(accendi(&c, "preferiti", "x", 1).is_err());
        assert!(accendi(&c, "album", "", 1).is_err());
        c.execute(
            "INSERT INTO playlists (playlist_key, name, created_at, updated_at, is_smart, rules)
             VALUES ('furba', 'furba', 1, 1, 1, '{}')",
            [],
        )
        .unwrap();
        assert!(accendi(&c, "playlist", "furba", 1).is_err());
    }

    #[test]
    fn scendono_i_brani_che_stanno_solo_sull_altro() {
        let c = con_tre_brani();
        let (uno, due, tre) = (
            id_specchio(&c, 'a', 1),
            id_specchio(&c, 'a', 2),
            id_specchio(&c, 'a', 3),
        );
        crate::specchio::comuni::playlist_con(&c, "viaggi", &[uno, due]);
        assert!(righe_mancanti(&c).unwrap().is_empty(), "niente di acceso");
        accendi(&c, "playlist", "viaggi", 5).unwrap();
        assert_eq!(righe_mancanti(&c).unwrap(), vec![uno, due]);
        // Il due ha una copia di qui: non scende.
        locale(&c, 900, 2);
        rifai_i_doppioni(&c);
        assert_eq!(righe_mancanti(&c).unwrap(), vec![uno]);
        // L'uno è già sceso per una raccolta: non si richiede.
        registra(&c, &file(&c, 1, "/musica/giu/1.mp3"), 5).unwrap();
        assert!(righe_mancanti(&c).unwrap().is_empty());
        // Il tre non è in nessuna raccolta.
        assert!(!righe_mancanti(&c).unwrap().contains(&tre));
    }

    #[test]
    fn i_preferiti_valgono_col_cuore_su_qualunque_copia() {
        let c = con_tre_brani();
        let uno = id_specchio(&c, 'a', 1);
        accendi(&c, "preferiti", "", 5).unwrap();
        assert!(righe_mancanti(&c).unwrap().is_empty(), "nessun preferito");
        // Il cuore sulla riga specchio.
        c.execute("UPDATE tracks SET liked = 1 WHERE id = ?1", [uno])
            .unwrap();
        assert_eq!(righe_mancanti(&c).unwrap(), vec![uno]);
        // Il cuore sulla sola copia di qui: il gruppo è da tenere, e non scende niente.
        c.execute("UPDATE tracks SET liked = 0 WHERE id = ?1", [uno])
            .unwrap();
        locale(&c, 900, 1);
        c.execute("UPDATE tracks SET liked = 1 WHERE id = 900", [])
            .unwrap();
        rifai_i_doppioni(&c);
        let gruppo: i64 = c
            .query_row(
                "SELECT COALESCE(copia_di, id) FROM tracks WHERE id = ?1",
                [uno],
                |r| r.get(0),
            )
            .unwrap();
        assert!(gruppi_da_tenere(&c).unwrap().contains(&gruppo));
        assert!(righe_mancanti(&c).unwrap().is_empty());
    }

    #[test]
    fn un_album_si_scarica_dalla_sua_chiave_e_mai_i_pezzi_di_un_immagine() {
        let c = libreria();
        let mut con_cd = riga(3);
        con_cd.segmento = Some(crate::library::condivisa::Segmento {
            inizio_cd: 750,
            fine_cd: Some(900),
        });
        giro(&c, &chiave('a'), &[riga(1), con_cd], ADESSO);
        let chiave_album: String = c
            .query_row(
                "SELECT album_key FROM tracks WHERE id = ?1",
                [id_specchio(&c, 'a', 1)],
                |r| r.get(0),
            )
            .unwrap();
        accendi(&c, "album", &chiave_album, 5).unwrap();
        assert_eq!(righe_mancanti(&c).unwrap(), vec![id_specchio(&c, 'a', 1)]);
    }

    #[test]
    fn un_album_scaricato_segue_la_chiave_quando_arriva_la_copia_di_qui() {
        let c = con_tre_brani();
        let chiave_di = |id: i64| -> String {
            c.query_row("SELECT album_key FROM tracks WHERE id = ?1", [id], |r| {
                r.get(0)
            })
            .unwrap()
        };
        let (uno, due, tre) = (
            id_specchio(&c, 'a', 1),
            id_specchio(&c, 'a', 2),
            id_specchio(&c, 'a', 3),
        );
        let chiave_remota = chiave_di(uno);
        accendi(&c, "album", &chiave_remota, 5).unwrap();
        // Il primo brano scende, e la scansione lo scrive con la sua chiave d'album.
        locale(&c, 900, 1);
        c.execute(
            "UPDATE tracks SET path = '/musica/giu/1.mp3', album_key = 'chiave-di-qui' WHERE id = 900",
            [],
        )
        .unwrap();
        rifai_i_doppioni(&c);
        assert_eq!(
            chiave_di(uno),
            "chiave-di-qui",
            "le righe specchio prendono quella di qui"
        );
        assert_eq!(
            scaricate(&c).unwrap(),
            vec![RaccoltaScaricata {
                tipo: "album".into(),
                chiave: "chiave-di-qui".into()
            }],
            "«Scarica» segue la chiave, e la vecchia senza righe se ne va"
        );
        // Il file sceso serve ancora, e scendono gli altri due.
        let tenere = gruppi_da_tenere(&c).unwrap();
        let sceso = file(&c, 1, "/musica/giu/1.mp3");
        assert_eq!(
            destino(&c, &tenere, &sceso, Some((1000, 7))).unwrap(),
            Destino::Tieni
        );
        assert_eq!(righe_mancanti(&c).unwrap(), vec![due, tre]);
    }

    #[test]
    fn un_file_si_toglie_solo_se_non_serve_piu_e_l_altro_lo_ha_ancora() {
        let c = con_tre_brani();
        let uno = id_specchio(&c, 'a', 1);
        crate::specchio::comuni::playlist_con(&c, "viaggi", &[uno]);
        crate::specchio::comuni::playlist_con(&c, "corsa", &[uno]);
        accendi(&c, "playlist", "viaggi", 5).unwrap();
        accendi(&c, "playlist", "corsa", 5).unwrap();
        let sceso = file(&c, 1, "/musica/giu/1.mp3");
        let com_e = Some((1000, 7));
        // Appena sceso, prima della scansione: serve.
        let tenere = gruppi_da_tenere(&c).unwrap();
        assert_eq!(destino(&c, &tenere, &sceso, com_e).unwrap(), Destino::Tieni);
        // Entrato in libreria, raggruppato: serve ancora.
        locale(&c, 900, 1);
        c.execute(
            "UPDATE tracks SET path = '/musica/giu/1.mp3' WHERE id = 900",
            [],
        )
        .unwrap();
        rifai_i_doppioni(&c);
        let tenere = gruppi_da_tenere(&c).unwrap();
        assert_eq!(destino(&c, &tenere, &sceso, com_e).unwrap(), Destino::Tieni);
        // Spenta una delle due: serve ancora per l'altra.
        spegni(&c, "playlist", "viaggi").unwrap();
        let tenere = gruppi_da_tenere(&c).unwrap();
        assert_eq!(destino(&c, &tenere, &sceso, com_e).unwrap(), Destino::Tieni);
        // Spenta anche l'altra: si toglie.
        spegni(&c, "playlist", "corsa").unwrap();
        let tenere = gruppi_da_tenere(&c).unwrap();
        assert_eq!(destino(&c, &tenere, &sceso, com_e).unwrap(), Destino::Togli);
        // Ma non se è stato toccato, o non c'è più: si dimentica.
        assert_eq!(
            destino(&c, &tenere, &sceso, Some((1001, 7))).unwrap(),
            Destino::Dimentica
        );
        assert_eq!(
            destino(&c, &tenere, &sceso, Some((1000, 8))).unwrap(),
            Destino::Dimentica
        );
        assert_eq!(
            destino(&c, &tenere, &sceso, None).unwrap(),
            Destino::Dimentica
        );
        // Anche se è stato ascoltato qui: come su Spotify.
        c.execute("UPDATE tracks SET play_count = 1 WHERE id = 900", [])
            .unwrap();
        assert_eq!(destino(&c, &tenere, &sceso, com_e).unwrap(), Destino::Togli);
    }

    #[test]
    fn un_file_il_cui_brano_l_altro_non_ha_piu_non_si_toglie() {
        let c = con_tre_brani();
        let sceso = file(&c, 1, "/musica/giu/1.mp3");
        let tenere = HashSet::new();
        c.execute(
            "UPDATE lontano_brani SET sparito_ms = 1 WHERE dispositivo = ?1 AND id_remoto = 1",
            [chiave('a')],
        )
        .unwrap();
        assert_eq!(
            destino(&c, &tenere, &sceso, Some((1000, 7))).unwrap(),
            Destino::Dimentica,
            "la riga specchio sparita"
        );
        let di_nessuno = FileScaricato {
            id_remoto: 99,
            ..sceso
        };
        assert_eq!(
            destino(&c, &tenere, &di_nessuno, Some((1000, 7))).unwrap(),
            Destino::Dimentica,
            "nessuna riga specchio"
        );
    }

    #[test]
    fn registrare_dimenticare_e_trovare_le_righe() {
        let c = con_tre_brani();
        let sceso = file(&c, 1, "/musica/giu/1.mp3");
        registra(&c, &sceso, 5).unwrap();
        registra(&c, &file(&c, 2, "/musica/giu/2.mp3"), 5).unwrap();
        assert_eq!(file_scaricati(&c).unwrap().len(), 2);
        assert!(c_e_qualcosa(&c).unwrap());
        assert_eq!(dimentica_il_brano(&c, &chiave('a'), 2).unwrap(), 1);
        assert_eq!(file_scaricati(&c).unwrap(), vec![sceso.clone()]);
        locale(&c, 900, 1);
        c.execute(
            "UPDATE tracks SET path = '/musica/giu/1.mp3' WHERE id = 900",
            [],
        )
        .unwrap();
        let righe = righe_dei_file(&c, &[sceso.percorso.clone(), "/non/c/e".into()]).unwrap();
        assert_eq!(righe.len(), 1);
        assert_eq!(righe[0].id, 900);
        assert_eq!(dimentica(&c, &[sceso.percorso]).unwrap(), 1);
        assert!(!c_e_qualcosa(&c).unwrap());
    }

    #[test]
    fn una_playlist_rinominata_resta_scaricata_e_una_cancellata_torna_con_annulla() {
        let mut c = con_tre_brani();
        let id = crate::specchio::comuni::playlist_con(&c, "viaggi", &[id_specchio(&c, 'a', 1)]);
        accendi(&c, "playlist", "viaggi", 5).unwrap();
        crate::playlists::rename(&c, id, "Vacanze").unwrap();
        let chiave_nuova: String = c
            .query_row(
                "SELECT playlist_key FROM playlists WHERE id = ?1",
                [id],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(
            scaricate(&c).unwrap(),
            vec![RaccoltaScaricata {
                tipo: "playlist".into(),
                chiave: chiave_nuova.clone()
            }]
        );
        let cancellata = crate::playlists::cancella(&mut c, id).unwrap();
        assert!(
            scaricate(&c).unwrap().is_empty(),
            "una nuova con lo stesso nome non nasce scaricata"
        );
        crate::playlists::ripristina(&mut c, &cancellata).unwrap();
        assert_eq!(scaricate(&c).unwrap().len(), 1, "«Annulla» la rimette");
    }
}
