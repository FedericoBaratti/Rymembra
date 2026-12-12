//! La ricerca a gruppi del telefono, e i generi.
//!
//! La ricerca di sempre ([`super::search`]) dà una lista di brani in ordine di
//! rilevanza. Quella del telefono, come Spotify, mostra prima un «risultato
//! principale» e poi i gruppi: brani, artisti, album, playlist. Gli artisti e
//! gli album si cercano con i filtri di colonna di FTS5 — `{artist
//! album_artist} : (…)` — sulla stessa espressione della ricerca di sempre
//! ([`super::fts_query`]): una frase sola, tradotta in un posto solo.
//!
//! I generi sono quelli scritti nei tag, com'erano: niente elenco ufficiale,
//! niente generi «sopra» altri. La pagina di un genere ne mostra i brani.

use rusqlite::Connection;
use rymembra_domain::errors::AppError;
use rymembra_domain::keys::normalize_key;

use super::interrogazioni::{
    AlbumSummary, TrackSummary, album_from_row, colonne_album, dove, track_from_row,
};
use super::{COLONNE_BRANO, db_error, fts_query, search};
use crate::playlists::{self, PlaylistSummary};
use crate::specchio::Origine;

/// Quanti brani nel gruppo dei brani.
pub const BRANI_NEL_GRUPPO: i64 = 20;
/// Quanti artisti, album e playlist nei loro gruppi.
pub const ALTRI_NEL_GRUPPO: i64 = 10;
/// Quanti generi nei riquadri della ricerca.
pub const GENERI_MASSIMI: i64 = 48;

/// L'artista effettivo di una riga di `tracks` con l'alias `t.`: quello
/// dell'album se c'è, altrimenti quello del brano. È `ARTISTA_EFFETTIVO`, ma
/// qualificato: accanto c'è `tracks_fts`, che ha colonne con gli stessi nomi.
const ARTISTA_DI_T: &str = "TRIM(COALESCE(NULLIF(TRIM(t.album_artist), ''), t.artist))";

/// Un artista trovato.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ArtistaTrovato {
    /// Il nome come sta nei tag.
    pub nome: String,
    /// Quanti suoi brani rispondono alla ricerca.
    pub brani: i64,
    /// Una sua copertina, se ne ha.
    pub copertina: Option<String>,
}

/// Il risultato principale: la cosa che si stava cercando, con ogni
/// probabilità.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
#[serde(tag = "tipo", rename_all = "camelCase")]
pub enum Principale {
    /// Un artista, per nome.
    Artista {
        /// Il nome.
        nome: String,
    },
    /// Un album, per chiave.
    Album {
        /// La `album_key`.
        chiave: String,
    },
    /// Una playlist, per identificativo.
    Playlist {
        /// L'`id`.
        id: i64,
    },
    /// Un brano, per identificativo.
    Brano {
        /// L'`id`.
        id: i64,
    },
}

/// La ricerca, a gruppi.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RicercaRaggruppata {
    /// Il risultato principale, se c'è qualcosa.
    pub principale: Option<Principale>,
    /// I brani, per rilevanza.
    pub brani: Vec<TrackSummary>,
    /// Gli artisti il cui nome risponde, dal più presente.
    pub artisti: Vec<ArtistaTrovato>,
    /// Gli album il cui titolo risponde.
    pub album: Vec<AlbumSummary>,
    /// Le playlist il cui nome risponde.
    pub playlist: Vec<PlaylistSummary>,
}

/// Un genere della libreria.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Genere {
    /// Il nome com'è scritto nei tag, il più frequente fra le grafie che si
    /// somigliano.
    pub nome: String,
    /// Quanti brani.
    pub brani: i64,
    /// Una copertina di un suo disco, per il riquadro.
    pub copertina: Option<String>,
}

/// Cerca nella libreria, a gruppi.
///
/// # Errori
///
/// `db.queryFailed` se una lettura fallisce.
pub fn ricerca_raggruppata(
    connection: &Connection,
    origine: &Origine,
    frase: &str,
) -> Result<RicercaRaggruppata, AppError> {
    let espressione = fts_query(frase);
    if espressione.is_empty() {
        return Ok(RicercaRaggruppata {
            principale: None,
            brani: Vec::new(),
            artisti: Vec::new(),
            album: Vec::new(),
            playlist: Vec::new(),
        });
    }
    let brani = search(connection, origine, frase, 0, BRANI_NEL_GRUPPO)?;
    let artisti = artisti_trovati(connection, origine, &espressione)?;
    let album = album_trovati(connection, origine, &espressione)?;
    let playlist = playlist_trovate(connection, frase)?;
    let principale = principale(
        frase,
        &artisti.iter().map(|a| a.nome.as_str()).collect::<Vec<_>>(),
        &album
            .iter()
            .map(|a| (a.album_key.as_str(), a.title.as_str()))
            .collect::<Vec<_>>(),
        &playlist
            .iter()
            .map(|p| (p.id, p.name.as_str()))
            .collect::<Vec<_>>(),
        &brani
            .iter()
            .map(|b| (b.id, b.title.as_str()))
            .collect::<Vec<_>>(),
    );
    Ok(RicercaRaggruppata {
        principale,
        brani,
        artisti,
        album,
        playlist,
    })
}

/// Gli artisti il cui nome risponde all'espressione.
fn artisti_trovati(
    connection: &Connection,
    origine: &Origine,
    espressione: &str,
) -> Result<Vec<ArtistaTrovato>, AppError> {
    let guasto = |err: rusqlite::Error| db_error("artisti della ricerca", &err);
    let sql = format!(
        "SELECT {ARTISTA_DI_T} AS nome, COUNT(*) AS brani, MIN(t.cover_art_hash)
           FROM tracks_fts JOIN tracks t ON t.id = tracks_fts.rowid
          WHERE tracks_fts MATCH ?1 AND {} AND {ARTISTA_DI_T} <> ''
          GROUP BY nome
          ORDER BY brani DESC, nome COLLATE NOCASE
          LIMIT ?2",
        dove(connection, origine, "t.")?
    );
    let mut statement = connection.prepare_cached(&sql).map_err(guasto)?;
    let righe = statement
        .query_map(
            rusqlite::params![
                format!("{{artist album_artist}} : ({espressione})"),
                ALTRI_NEL_GRUPPO
            ],
            |row| {
                Ok(ArtistaTrovato {
                    nome: row.get(0)?,
                    brani: row.get(1)?,
                    copertina: row.get(2)?,
                })
            },
        )
        .map_err(guasto)?;
    righe.collect::<Result<_, _>>().map_err(guasto)
}

/// Gli album il cui titolo risponde all'espressione.
fn album_trovati(
    connection: &Connection,
    origine: &Origine,
    espressione: &str,
) -> Result<Vec<AlbumSummary>, AppError> {
    let guasto = |err: rusqlite::Error| db_error("album della ricerca", &err);
    let sql = format!(
        "SELECT {} FROM albums a
           JOIN (SELECT t.album_key AS chiave, COUNT(*) AS quanti
                   FROM tracks_fts JOIN tracks t ON t.id = tracks_fts.rowid
                  WHERE tracks_fts MATCH ?1 AND {} AND t.album_key IS NOT NULL
                  GROUP BY t.album_key) trovati ON trovati.chiave = a.album_key
          ORDER BY trovati.quanti DESC, a.title COLLATE NOCASE
          LIMIT ?2",
        colonne_album(connection, origine)?,
        dove(connection, origine, "t.")?
    );
    let mut statement = connection.prepare_cached(&sql).map_err(guasto)?;
    let righe = statement
        .query_map(
            rusqlite::params![format!("{{album}} : ({espressione})"), ALTRI_NEL_GRUPPO],
            album_from_row,
        )
        .map_err(guasto)?;
    righe.collect::<Result<_, _>>().map_err(guasto)
}

/// Le parole di una frase, normalizzate come le chiavi: minuscole, senza
/// accenti.
fn parole(frase: &str) -> Vec<String> {
    frase
        .split_whitespace()
        .map(|parola| normalize_key(Some(parola)))
        .filter(|parola| !parola.is_empty())
        .collect()
}

/// Le playlist il cui nome contiene tutte le parole della frase.
///
/// In memoria e non con FTS5: le playlist sono poche e non stanno nell'indice.
fn playlist_trovate(
    connection: &Connection,
    frase: &str,
) -> Result<Vec<PlaylistSummary>, AppError> {
    let cercate = parole(frase);
    if cercate.is_empty() {
        return Ok(Vec::new());
    }
    Ok(playlists::list(connection)?
        .into_iter()
        .filter(|playlist| {
            let nome = normalize_key(Some(&playlist.name));
            cercate.iter().all(|parola| nome.contains(parola.as_str()))
        })
        .take(usize::try_from(ALTRI_NEL_GRUPPO).unwrap_or(usize::MAX))
        .collect())
}

/// Il risultato principale, da quel che i gruppi hanno trovato.
///
/// Nell'ordine: un nome uguale alla frase — artista, album, playlist, brano —;
/// poi l'artista il cui nome comincia con la frase; poi il primo brano; e se
/// di brani non ce ne sono, il primo artista, album o playlist. Uguale e
/// «comincia» si guardano sui nomi normalizzati: maiuscole e accenti non
/// contano.
#[must_use]
pub fn principale(
    frase: &str,
    artisti: &[&str],
    album: &[(&str, &str)],
    playlist: &[(i64, &str)],
    brani: &[(i64, &str)],
) -> Option<Principale> {
    let cercata = normalize_key(Some(frase.trim()));
    if cercata.is_empty() {
        return None;
    }
    let uguale = |nome: &str| normalize_key(Some(nome)) == cercata;
    if let Some(nome) = artisti.iter().find(|nome| uguale(nome)) {
        return Some(Principale::Artista {
            nome: (*nome).to_owned(),
        });
    }
    if let Some((chiave, _)) = album.iter().find(|(_, titolo)| uguale(titolo)) {
        return Some(Principale::Album {
            chiave: (*chiave).to_owned(),
        });
    }
    if let Some((id, _)) = playlist.iter().find(|(_, nome)| uguale(nome)) {
        return Some(Principale::Playlist { id: *id });
    }
    if let Some((id, _)) = brani.iter().find(|(_, titolo)| uguale(titolo)) {
        return Some(Principale::Brano { id: *id });
    }
    if let Some(nome) = artisti
        .iter()
        .find(|nome| normalize_key(Some(nome)).starts_with(&cercata))
    {
        return Some(Principale::Artista {
            nome: (*nome).to_owned(),
        });
    }
    if let Some((id, _)) = brani.first() {
        return Some(Principale::Brano { id: *id });
    }
    artisti
        .first()
        .map(|nome| Principale::Artista {
            nome: (*nome).to_owned(),
        })
        .or_else(|| {
            album.first().map(|(chiave, _)| Principale::Album {
                chiave: (*chiave).to_owned(),
            })
        })
        .or_else(|| {
            playlist
                .first()
                .map(|(id, _)| Principale::Playlist { id: *id })
        })
}

/// I generi della libreria, dal più presente.
///
/// Le grafie che si somigliano — «Rock» e «rock», «Hip-Hop» e «hip hop» — sono
/// un genere solo, col nome della grafia più frequente.
///
/// # Errori
///
/// `db.queryFailed` se la lettura fallisce.
pub fn generi(connection: &Connection, origine: &Origine) -> Result<Vec<Genere>, AppError> {
    let guasto = |err: rusqlite::Error| db_error("generi della libreria", &err);
    let sql = format!(
        "SELECT TRIM(t.genre) AS nome, COUNT(*) AS brani, MAX(t.cover_art_hash)
           FROM tracks t
          WHERE TRIM(COALESCE(t.genre, '')) <> '' AND {}
          GROUP BY nome",
        dove(connection, origine, "t.")?
    );
    let mut statement = connection.prepare_cached(&sql).map_err(guasto)?;
    let righe: Vec<(String, i64, Option<String>)> = statement
        .query_map([], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)))
        .map_err(guasto)?
        .collect::<Result<_, _>>()
        .map_err(guasto)?;
    Ok(accorpa_i_generi(righe))
}

/// Mette insieme le grafie dello stesso genere: vedi [`generi`].
fn accorpa_i_generi(righe: Vec<(String, i64, Option<String>)>) -> Vec<Genere> {
    // Per chiave normalizzata: il totale, e la grafia più frequente con la sua
    // copertina.
    let mut gruppi: std::collections::BTreeMap<String, (i64, String, i64, Option<String>)> =
        std::collections::BTreeMap::new();
    for (nome, brani, copertina) in righe {
        let chiave = normalize_key(Some(&nome));
        if chiave.is_empty() {
            continue;
        }
        let gruppo = gruppi
            .entry(chiave)
            .or_insert_with(|| (0, nome.clone(), 0, None));
        gruppo.0 += brani;
        if brani > gruppo.2 || (brani == gruppo.2 && nome < gruppo.1) {
            gruppo.1 = nome;
            gruppo.2 = brani;
        }
        if gruppo.3.is_none() {
            gruppo.3 = copertina;
        }
    }
    let mut generi: Vec<Genere> = gruppi
        .into_values()
        .map(|(brani, nome, _, copertina)| Genere {
            nome,
            brani,
            copertina,
        })
        .collect();
    generi.sort_by(|a, b| b.brani.cmp(&a.brani).then_with(|| a.nome.cmp(&b.nome)));
    generi.truncate(usize::try_from(GENERI_MASSIMI).unwrap_or(usize::MAX));
    generi
}

/// Le grafie della libreria che valgono il genere `nome`: «Rock» trova anche
/// «rock» e « ROCK ». La normalizzazione sta in Rust, non in SQL.
fn grafie_del_genere(connection: &Connection, nome: &str) -> Result<Vec<String>, AppError> {
    let cercato = normalize_key(Some(nome));
    if cercato.is_empty() {
        return Ok(Vec::new());
    }
    let guasto = |err: rusqlite::Error| db_error("grafie di un genere", &err);
    let mut statement = connection
        .prepare_cached(
            "SELECT DISTINCT TRIM(genre) FROM tracks WHERE TRIM(COALESCE(genre, '')) <> ''",
        )
        .map_err(guasto)?;
    let tutte = statement
        .query_map([], |row| row.get::<_, String>(0))
        .map_err(guasto)?
        .collect::<Result<Vec<_>, _>>()
        .map_err(guasto)?;
    Ok(tutte
        .into_iter()
        .filter(|grafia| normalize_key(Some(grafia)) == cercato)
        .collect())
}

/// Da dove e in che ordine leggono i brani di un genere, con le grafie in
/// `?1`…`?n`: la stessa clausola per le pagine e per gli identificativi, così
/// «Riproduci» suona l'ordine che si vede.
fn da_genere(
    connection: &Connection,
    origine: &Origine,
    grafie: usize,
) -> Result<String, AppError> {
    let segnaposti = (1..=grafie)
        .map(|indice| format!("?{indice}"))
        .collect::<Vec<_>>()
        .join(", ");
    Ok(format!(
        "FROM tracks t
          WHERE {} AND TRIM(t.genre) IN ({segnaposti})
          ORDER BY t.ordine_artista, t.ordine_album, t.disc_number, t.track_number, t.id",
        dove(connection, origine, "t.")?
    ))
}

/// Una pagina dei brani di un genere, per artista, album e numero.
///
/// # Errori
///
/// `db.queryFailed` se la lettura fallisce.
pub fn brani_del_genere(
    connection: &Connection,
    origine: &Origine,
    nome: &str,
    offset: i64,
    limit: i64,
) -> Result<Vec<TrackSummary>, AppError> {
    let grafie = grafie_del_genere(connection, nome)?;
    if grafie.is_empty() {
        return Ok(Vec::new());
    }
    let guasto = |err: rusqlite::Error| db_error("brani di un genere", &err);
    let sql = format!(
        "SELECT {COLONNE_BRANO} {} LIMIT {limit} OFFSET {offset}",
        da_genere(connection, origine, grafie.len())?,
        limit = limit.max(0),
        offset = offset.max(0),
    );
    let mut statement = connection.prepare(&sql).map_err(guasto)?;
    let righe = statement
        .query_map(rusqlite::params_from_iter(grafie.iter()), track_from_row)
        .map_err(guasto)?;
    righe.collect::<Result<_, _>>().map_err(guasto)
}

/// Gli identificativi di tutti i brani di un genere, nell'ordine delle pagine
/// di [`brani_del_genere`].
///
/// # Errori
///
/// `db.queryFailed` se la lettura fallisce.
pub fn id_del_genere(
    connection: &Connection,
    origine: &Origine,
    nome: &str,
) -> Result<Vec<i64>, AppError> {
    let grafie = grafie_del_genere(connection, nome)?;
    if grafie.is_empty() {
        return Ok(Vec::new());
    }
    let guasto = |err: rusqlite::Error| db_error("identificativi di un genere", &err);
    let sql = format!(
        "SELECT t.id {}",
        da_genere(connection, origine, grafie.len())?
    );
    let mut statement = connection.prepare(&sql).map_err(guasto)?;
    let righe = statement
        .query_map(rusqlite::params_from_iter(grafie.iter()), |row| row.get(0))
        .map_err(guasto)?;
    righe.collect::<Result<_, _>>().map_err(guasto)
}

#[cfg(test)]
mod prove {
    use super::*;

    #[test]
    fn il_principale_preferisce_un_nome_uguale_poi_l_artista_che_comincia_poi_il_brano() {
        let artisti = ["Queens of the Stone Age", "Queen"];
        let album = [("k|a", "Queen II")];
        let brani = [(7, "Killer Queen")];
        assert_eq!(
            principale("queen", &artisti, &album, &[], &brani),
            Some(Principale::Artista {
                nome: "Queen".to_owned()
            })
        );
        assert_eq!(
            principale("Quèen II", &artisti, &album, &[], &brani),
            Some(Principale::Album {
                chiave: "k|a".to_owned()
            })
        );
        assert_eq!(
            principale("quee", &artisti, &album, &[], &brani),
            Some(Principale::Artista {
                nome: "Queens of the Stone Age".to_owned()
            })
        );
        assert_eq!(
            principale("killer", &[], &[], &[], &brani),
            Some(Principale::Brano { id: 7 })
        );
        assert_eq!(
            principale("estate", &[], &[], &[(3, "Estate")], &brani),
            Some(Principale::Playlist { id: 3 })
        );
        assert_eq!(principale("  ", &artisti, &album, &[], &brani), None);
        assert_eq!(principale("niente", &[], &[], &[], &[]), None);
    }

    #[test]
    fn le_grafie_dello_stesso_genere_si_accorpano() {
        let generi = accorpa_i_generi(vec![
            ("Rock".to_owned(), 10, Some("a".to_owned())),
            ("rock".to_owned(), 3, None),
            ("Jazz".to_owned(), 5, None),
        ]);
        assert_eq!(
            generi
                .iter()
                .map(|g| (g.nome.as_str(), g.brani))
                .collect::<Vec<_>>(),
            [("Rock", 13), ("Jazz", 5)]
        );
        assert_eq!(generi[0].copertina.as_deref(), Some("a"));
    }

    fn libreria() -> Connection {
        let mut connection = crate::db::open_in_memory().expect("database").connection;
        connection
            .execute_batch(
                "INSERT INTO tracks (id, path, track_key, title, artist, album, album_key, genre,
                                     file_size, date_added, date_modified)
                 VALUES (1, 'a.flac', 'a', 'Bohemian Rhapsody', 'Queen', 'A Night at the Opera', 'q|a', 'Rock', 0, 0, 0),
                        (2, 'b.flac', 'b', 'Under Pressure', 'Queen', 'Hot Space', 'q|h', 'rock', 0, 0, 0),
                        (3, 'c.flac', 'c', 'So What', 'Miles Davis', 'Kind of Blue', 'm|k', 'Jazz', 0, 0, 0);
                 INSERT INTO playlists (id, playlist_key, name, created_at, updated_at)
                 VALUES (1, 'queen live', 'Queen live', 1, 1);",
            )
            .expect("brani");
        let tx = connection.transaction().expect("transazione");
        crate::library::rebuild_aggregates(&tx).expect("aggregati");
        tx.commit().expect("commit");
        crate::library::riempi_le_chiavi_d_ordine(&connection).expect("chiavi d'ordine");
        connection
    }

    #[test]
    fn la_ricerca_a_gruppi_trova_artisti_album_e_playlist() {
        let c = libreria();
        let trovato = ricerca_raggruppata(&c, &Origine::Tutti, "queen").expect("ricerca");
        assert_eq!(
            trovato.principale,
            Some(Principale::Artista {
                nome: "Queen".to_owned()
            })
        );
        assert_eq!(trovato.artisti.len(), 1);
        assert_eq!(trovato.artisti[0].brani, 2);
        assert_eq!(trovato.brani.len(), 2);
        // Il titolo di nessun album contiene «queen».
        assert!(trovato.album.is_empty());
        assert_eq!(trovato.playlist.len(), 1);
        let blu = ricerca_raggruppata(&c, &Origine::Tutti, "blue").expect("ricerca");
        assert_eq!(blu.album.len(), 1);
        assert_eq!(blu.album[0].album_key, "m|k");
        assert!(blu.artisti.is_empty());
    }

    #[test]
    fn i_generi_e_la_loro_pagina() {
        let c = libreria();
        let elenco = generi(&c, &Origine::Tutti).expect("generi");
        assert_eq!(elenco[0].nome, "Rock");
        assert_eq!(elenco[0].brani, 2);
        let rock = brani_del_genere(&c, &Origine::Tutti, "ROCK", 0, 50).expect("brani");
        let ids: Vec<i64> = rock.iter().map(|b| b.id).collect();
        assert_eq!(ids.len(), 2);
        assert_eq!(id_del_genere(&c, &Origine::Tutti, "rock").expect("id"), ids);
        let seconda = brani_del_genere(&c, &Origine::Tutti, "rock", 1, 50).expect("pagina");
        assert_eq!(seconda.iter().map(|b| b.id).collect::<Vec<_>>(), ids[1..]);
        assert!(
            brani_del_genere(&c, &Origine::Tutti, "Pop", 0, 50)
                .expect("brani")
                .is_empty()
        );
    }
}
