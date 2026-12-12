//! Arricchisce una libreria vera, o dice soltanto cosa farebbe.
//!
//! È la via per provare un pezzo che tocca la rete senza aprire l'applicazione
//! e senza aspettare novanta secondi che il filo di sottofondo si svegli:
//!
//!     cargo run -q -p rymembra-app --example arricchisci -- <cartella dati> --prova
//!     cargo run -q -p rymembra-app --example arricchisci -- <cartella dati>
//!
//! La cartella dati è quella che contiene `rymembra.db` e `copertine/` — su
//! Windows `%APPDATA%\<identificatore>`; la riga `[avvio]` della console la
//! stampa a ogni apertura.
//!
//! # `--prova` prima, sempre
//!
//! Con `--prova` si decide e si stampa, e **non si scrive niente**: né le
//! righe, né le copertine. È il modo di guardare la taratura prima di affidarle
//! millequattrocento brani, e quel che conta guardare non sono gli applicati —
//! sono gli **astenuti**: se un disco che riconosceresti a occhio finisce lì,
//! la soglia è troppo stretta; se ce ne finisce dentro uno che non c'entra
//! niente, è troppo larga.
//!
//! # I file non si toccano, nemmeno senza `--prova`
//!
//! Dalla 2.3.1 l'arricchimento scrive in database e basta: questo esempio non
//! apre nessun mp3, e la sola cosa che finisce su disco sono le copertine nello
//! store di Rymembra. Conviene comunque lanciarlo con l'applicazione **chiusa** —
//! due processi che scrivono sullo stesso database vanno d'accordo perché sta
//! in WAL, ma decidere due volte le stesse righe è lavoro di rete buttato, e le
//! passate si contenderebbero la quota da una richiesta al secondo di
//! MusicBrainz.

#![allow(clippy::expect_used, clippy::unwrap_used, clippy::print_stdout)]

use std::path::PathBuf;

use rymembra_app::covers::CoverStore;
use rymembra_app::enrich::{self, DepositoSqlite, Gruppo};
use rymembra_domain::enrich::Verdetto;
use rymembra_meta::Fornitori;

/// L'orologio, come lo porta l'applicazione: `rymembra-app` non ne espone uno.
fn now_ms() -> i64 {
    i64::try_from(
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_millis())
            .unwrap_or(0),
    )
    .unwrap_or(0)
}

/// Quanti gruppi si guardano per volta.
///
/// Molti più dei dodici della passata automatica: quella deve potersi fermare
/// senza lasciare niente a metà, questa gira apposta e chi l'ha lanciata sa
/// aspettare.
const QUANTI: usize = 60;

fn main() {
    let mut args = std::env::args().skip(1);
    let Some(dati) = args.next().map(PathBuf::from) else {
        eprintln!("uso: arricchisci <cartella dati> [--prova]");
        std::process::exit(2);
    };
    let prova = args.any(|a| a == "--prova");

    let aperto = rymembra_app::db::open(&dati.join("rymembra.db")).expect("apertura del database");
    let mut connection = aperto.connection;
    let covers = CoverStore::open(dati.join("copertine")).expect("store delle copertine");

    let adesso = now_ms();
    let mancano = enrich::quanti_mancano(&connection, adesso).expect("conteggio");
    let gruppi = enrich::candidati(&connection, adesso, QUANTI).expect("candidati");
    println!(
        "{} brani da arricchire, {} gruppi in questo lotto{}\n",
        mancano,
        gruppi.len(),
        if prova {
            " — a vuoto, non si scrive"
        } else {
            ""
        }
    );

    let deposito = DepositoSqlite::apri(&dati.join("rymembra.db"), adesso).expect("deposito");
    let fornitori = Fornitori::nuovo(Box::new(deposito));
    // Le stesse fonti dell'applicazione: iTunes e Deezer solo se accesi in
    // Impostazioni › Metadati (vedi `rymembra_meta::Pareri`).
    fornitori.usa_pareri(enrich::pareri(&connection).expect("interruttori dei metadati"));

    let mut applicati = 0usize;
    let mut astenuti = 0usize;
    let mut nessuno = 0usize;
    let mut rifiutati = 0usize;

    for gruppo in &gruppi {
        let decisione = enrich::decidi(&fornitori, gruppo);
        // Il perché, e non «rete assente» per tutto: un `403` e un DNS che non
        // risponde si curano in due posti diversi. Una domanda rifiutata invece
        // non ferma niente: la mostra `stampa`, e si va avanti come nella
        // passata dell'applicazione.
        if let Some(sigla) = decisione.non_raggiungibile {
            println!("— nessuna fonte ha risposto ({sigla}), mi fermo qui —");
            break;
        }
        stampa(gruppo, &decisione);

        applicati = applicati.saturating_add(decisione.scritture.len());
        astenuti = astenuti.saturating_add(decisione.astensioni.len());
        rifiutati = rifiutati.saturating_add(decisione.rifiutati.len());
        nessuno = nessuno.saturating_add(
            decisione
                .astensioni
                .iter()
                .filter(|(_, verdetto)| *verdetto == Verdetto::Nessuno)
                .count(),
        );

        if prova {
            continue;
        }

        let (esiti, guasti) = enrich::applica(&covers, &decisione.scritture);
        for guasto in &guasti {
            println!("   ! copertina non salvata: {guasto}");
        }
        let tx = connection.transaction().expect("transazione");
        enrich::registra(&tx, &decisione, &decisione.scritture, &esiti, now_ms())
            .expect("registrazione");
        tx.commit().expect("commit");
    }

    if !prova && applicati > 0 {
        // La stessa ragione del filo: l'arricchimento scrive
        // `mb_release_group_id`, ed è l'identificativo con cui i gruppi d'album
        // si fondono. Senza, i dischi appena riconosciuti come uno solo
        // resterebbero in due schede.
        let tx = connection.transaction().expect("transazione");
        enrich::ricostruisci(&tx).expect("ricostruzione");
        tx.commit().expect("commit");
    }

    println!(
        "\napplicati {applicati} · astenuti {astenuti} (di cui {nessuno} senza corrispondenza) \
         · domande rifiutate {rifiutati}"
    );
    if prova {
        println!("niente è stato scritto: rilancia senza --prova per applicare");
    }
}

/// Cosa si è deciso su un gruppo, in una forma che si legge di fila.
fn stampa(gruppo: &Gruppo, decisione: &enrich::Decisione) {
    println!("{} — {}", gruppo.artista, gruppo.titolo);
    for scrittura in &decisione.scritture {
        let campi = &scrittura.campi;
        // Solo i campi che cambierebbero davvero: stampare gli `None` farebbe
        // scorrere quattro righe di niente per ogni brano già a posto.
        let mut pezzi: Vec<String> = Vec::new();
        if let Some(titolo) = &campi.title {
            pezzi.push(format!("titolo «{titolo}»"));
        }
        if let Some(artista) = &campi.artist {
            pezzi.push(format!("interprete «{artista}»"));
        }
        if let Some(album) = &campi.album {
            pezzi.push(format!("album «{album}»"));
        }
        if let Some(anno) = campi.year {
            pezzi.push(format!("anno {anno}"));
        }
        if let Some(genere) = &campi.genre {
            pezzi.push(format!("genere «{genere}»"));
        }
        if scrittura.copertina.is_some() {
            pezzi.push("+ copertina".to_owned());
        }
        println!(
            "   ✓ {} [{} {:.2}] {}",
            scrittura.track_id,
            scrittura.fonte,
            scrittura.confidenza,
            if pezzi.is_empty() {
                "già a posto".to_owned()
            } else {
                pezzi.join(", ")
            }
        );
    }
    for (track_id, verdetto) in &decisione.astensioni {
        println!("   · {track_id} {}", verdetto.as_str());
    }
    for (track_id, sigla) in &decisione.rifiutati {
        println!("   ✗ {track_id} domanda rifiutata ({sigla})");
    }
}
