//! Le prove del ponte. Tre leggono `insieme.rs` come testo (le consegne a tre tempi, l'aggiunta
//! di un membro a coda piena, lo specchio): le funzioni che cercano devono restare nel padre.

use super::*;

use std::collections::HashMap;
use std::path::Path;

use crate::insieme::VociCreate;
use rymembra_app::library::TrackSummary;
use rymembra_app::playback::{Collocazione, SchedaSorgente};

use super::brani::{classifica, leggi_righe, ms_da_cd, righe_dei_uid, scheda_da_riga};
use super::regole::{Partenza, autoplay_per, coda_si_scrive_per};
use super::regole::{dissolvenza_per, punto_da_mostrare};

fn sessione_che_segue() -> Sessione {
    Sessione::nuova(
        Ruolo::Segue,
        CodaDiPrima {
            istantanea: QueueSnapshot::default(),
            curata: false,
            ms: 0,
            avviata: false,
        },
    )
}

/// Un motore finto, il cui salto costa `costo`: dopo quanti salti in avanti
/// la musica parte in tempo, cioè col salto finito prima dell'istante.
fn salti_per_agganciarsi(aperta_in_ms: u64, costo_ms: u64) -> Option<u32> {
    let mut sessione = sessione_che_segue();
    let aperta_in = std::time::Duration::from_millis(aperta_in_ms);
    let mut adesso = 1_000_000_000_u64;
    for tentativo in 1..=6 {
        let di_fila = sessione.salta_avanti(adesso, false);
        let anticipo = anticipo_del_salto(ANTICIPO_INTERNET_NS, aperta_in, di_fila);
        if anticipo >= costo_ms * 1_000_000 {
            return Some(tentativo);
        }
        // Tardi: il regolatore riapre, e la riapertura costa di nuovo.
        adesso += (costo_ms + aperta_in_ms) * 1_000_000;
    }
    None
}

#[test]
fn dopo_un_apertura_lunga_il_salto_in_avanti_non_gira_a_vuoto() {
    // Il banco, profilo del relay: la copia leggera si apre in 2 s, salta a
    // metà brano in 3,1 e poco in mezzo secondo.
    assert_eq!(salti_per_agganciarsi(2_000, 500), Some(1));
    assert_eq!(salti_per_agganciarsi(2_000, 2_000), Some(1));
    assert_eq!(salti_per_agganciarsi(2_000, 3_100), Some(2));
    // Un salto che costa più di quanto si sia mai misurato: ci si arriva lo
    // stesso, raddoppiando.
    assert_eq!(salti_per_agganciarsi(1_000, 5_000), Some(3));
}

#[test]
fn l_anticipo_del_salto_ha_un_tetto_e_un_pavimento() {
    let lunga = std::time::Duration::from_secs(60);
    assert_eq!(
        anticipo_del_salto(ANTICIPO_INTERNET_NS, lunga, 0),
        SALTO_MASSIMO_NS
    );
    assert_eq!(
        anticipo_del_salto(ANTICIPO_INTERNET_NS, lunga, 99),
        SALTO_MASSIMO_NS
    );
    let niente = std::time::Duration::ZERO;
    assert_eq!(
        anticipo_del_salto(ANTICIPO_INTERNET_NS, niente, 0),
        ANTICIPO_INTERNET_NS
    );
}

#[test]
fn i_salti_sono_di_fila_solo_se_vicini() {
    let mut sessione = sessione_che_segue();
    assert_eq!(sessione.salta_avanti(1_000, false), 0);
    assert_eq!(sessione.salta_avanti(1_000 + DI_FILA_NS, false), 1);
    assert_eq!(sessione.salta_avanti(1_000 + DI_FILA_NS + 5, false), 2);
    // Un brano dopo, più di trenta secondi dopo: si ricomincia.
    assert_eq!(sessione.salta_avanti(2_000 + 3 * DI_FILA_NS, false), 0);
    // Vicino, ma la voce suonava: i salti di prima sono andati a buon fine, e
    // questo — l'host è saltato altrove — riparte da zero.
    assert_eq!(sessione.salta_avanti(2_000 + 3 * DI_FILA_NS + 5, false), 1);
    assert_eq!(sessione.salta_avanti(2_000 + 3 * DI_FILA_NS + 10, true), 0);
}

#[test]
fn in_sessione_la_dissolvenza_e_zero_e_fuori_e_quella_scelta() {
    assert_eq!(dissolvenza_per(true, 8), 0);
    assert_eq!(dissolvenza_per(false, 8), 8000);
    assert_eq!(dissolvenza_per(false, 0), 0);
}

#[test]
fn in_sessione_niente_autoplay_e_la_coda_non_si_scrive() {
    assert!(!autoplay_per(true, true));
    assert!(autoplay_per(false, true));
    assert!(!autoplay_per(false, false));
    assert!(!coda_si_scrive_per(true), "la coda di sessione è sospesa");
    assert!(coda_si_scrive_per(false));
}

/// Le regole di sessione decidono quel che vale **adesso**, e non toccano
/// quel che è scritto: si legge la libreria prima e dopo averle applicate
/// e il contenuto di `settings` è identico, riga per riga.
#[test]
fn le_regole_di_sessione_non_scrivono_mai_nelle_impostazioni() {
    let libreria = rymembra_app::db::open_in_memory()
        .expect("database")
        .connection;
    rymembra_app::playback::save_crossfade(&libreria, 8).expect("dissolvenza");
    rymembra_app::playback::save_autoplay(&libreria, true).expect("autoplay");
    let coda = QueueSnapshot {
        tracks: vec![1, 2, 3],
        order: vec![0, 1, 2],
        order_pos: Some(1),
        shuffle: true,
        repeat: rymembra_domain::queue::RepeatMode::All,
        ..Default::default()
    };
    rymembra_app::playback::save_queue(&libreria, &coda).expect("coda");
    let fotografia = |c: &rusqlite::Connection| -> Vec<(String, String)> {
        let mut sql = c
            .prepare("SELECT key, value FROM settings ORDER BY key")
            .expect("query");
        sql.query_map([], |r| Ok((r.get(0)?, r.get(1)?)))
            .expect("righe")
            .collect::<Result<_, _>>()
            .expect("lettura")
    };
    let prima = fotografia(&libreria);

    // Quel che il lettore legge dalle impostazioni, e quel che la sessione
    // ne fa: la dissolvenza a zero, l'autoplay spento, la coda non scritta.
    let secondi = rymembra_app::playback::load_crossfade(&libreria).expect("letta");
    let voluto = rymembra_app::playback::load_autoplay(&libreria).expect("letto");
    assert_eq!(dissolvenza_per(true, secondi), 0);
    assert!(!autoplay_per(true, voluto));
    assert!(!coda_si_scrive_per(true));
    // La sessione mette da parte la coda in memoria, così com'è.
    let sessione = Sessione::nuova(
        Ruolo::Ospita,
        CodaDiPrima {
            istantanea: rymembra_app::playback::load_queue(&libreria).expect("coda letta"),
            curata: true,
            ms: 0,
            avviata: false,
        },
    );
    assert_eq!(sessione.prima.istantanea, coda);

    assert_eq!(
        fotografia(&libreria),
        prima,
        "le impostazioni sono cambiate"
    );
    // E all'uscita le regole tornano quelle scritte, senza rileggere niente.
    assert_eq!(dissolvenza_per(false, secondi), 8000);
    assert!(autoplay_per(false, voluto));
    // Una coda di maniglie, se mai arrivasse al disco, il nucleo la
    // rifiuterebbe: la seconda difesa dietro alla sospensione.
    let di_maniglie = QueueSnapshot {
        tracks: vec![-1, -2],
        order: vec![0, 1],
        order_pos: Some(0),
        shuffle: false,
        repeat: rymembra_domain::queue::RepeatMode::Off,
        ..Default::default()
    };
    assert!(rymembra_app::playback::save_queue(&libreria, &di_maniglie).is_err());
    assert_eq!(fotografia(&libreria), prima);
}

/// La posizione vecchia sul brano nuovo, vista nella prova: dopo
/// «prossimo» il motore dice ancora 63 798 ms finché la voce nuova non
/// parte, e la finestra deve mostrare l'inizio — o il punto del salto.
#[test]
fn fino_alla_partenza_si_mostra_il_punto_promesso() {
    let promessa = Programmata {
        maniglia: Some(-7),
        etichetta: Some(7),
        posizione_us: 42_000_000,
        quando_ns: 1_000,
    };
    // La voce nuova è in coda e il motore suona ancora la vecchia: il
    // punto promesso, anche dopo l'istante (il primo campione è in ritardo).
    assert_eq!(
        punto_da_mostrare(Some(&promessa), Some(-7), Some(-6), 63_798, 500),
        Some(42_000)
    );
    assert_eq!(
        punto_da_mostrare(Some(&promessa), Some(-7), Some(-6), 63_798, 5_000),
        Some(42_000)
    );
    // Un salto nella stessa voce: il punto d'arrivo fino all'istante, poi
    // quello vero del motore — ma solo quando il motore c'è arrivato.
    assert_eq!(
        punto_da_mostrare(Some(&promessa), Some(-7), Some(-7), 63_798, 500),
        Some(42_000)
    );
    assert_eq!(
        punto_da_mostrare(Some(&promessa), Some(-7), Some(-7), 42_004, 5_000),
        None
    );
    // L'istante è passato ma il motore dice ancora il punto di prima (il
    // primo campione del salto non è ancora all'orecchio): il promesso,
    // non il vecchio — la barra non torna indietro.
    assert_eq!(
        punto_da_mostrare(Some(&promessa), Some(-7), Some(-7), 63_798, 400_000_000),
        Some(42_000)
    );
    // Arrivato, e andato avanti di 400 ms come il tempo: il motore.
    assert_eq!(
        punto_da_mostrare(Some(&promessa), Some(-7), Some(-7), 42_390, 400_001_000),
        None
    );
    // Scaduta, anche se il motore non c'è: la promessa non vale più, e la
    // barra dice quel che il motore dice — non resta ferma per sempre.
    assert_eq!(
        punto_da_mostrare(Some(&promessa), Some(-7), Some(-7), 81_394, 600_000_000_000),
        None
    );
    // Lo specchio di chi segue già sulla voce dopo, senza promessa: zero.
    assert_eq!(punto_da_mostrare(None, Some(-8), Some(-7), 5, 0), Some(0));
    // Una promessa di un'altra voce non conta; motore e coda d'accordo, il
    // motore.
    assert_eq!(
        punto_da_mostrare(Some(&promessa), Some(-9), Some(-9), 5, 0),
        None
    );
    assert_eq!(punto_da_mostrare(None, Some(-9), None, 5, 0), None);
}

/// Una riga di `tracks` per le prove delle voci da mandare: un file, o un
/// brano di catalogo se `percorso` è `None`.
fn riga_in_tabella(c: &rusqlite::Connection, id: i64, percorso: Option<&str>) {
    // Un file ha percorso, dimensione e data; un brano di catalogo ha
    // servizio, indirizzo, licenza e disponibilità, e niente del file: è
    // il `CHECK` della migrazione 26.
    let esito = match percorso {
        Some(percorso) => c.execute(
            "INSERT INTO tracks (id, path, track_key, title, artist, album, duration_ms,
                                     file_size, date_added, date_modified)
                 VALUES (?1, ?2, 'k' || ?1, 'T', 'A', 'B', 200000, 3, 0, 0)",
            rusqlite::params![id, percorso],
        ),
        None => c.execute(
            "INSERT INTO tracks (id, track_key, title, artist, album, duration_ms,
                                     date_added, source_service, fonte_url, licenza,
                                     disponibilita)
                 VALUES (?1, 'k' || ?1, 'T', 'A', 'B', 200000, 0, 'internet-archive',
                         'https://archive.org/download/gd77/t01.mp3', 'cc-by',
                         'scaricabile')",
            rusqlite::params![id],
        ),
    };
    esito.expect("riga");
}

/// Il disco delle prove: quello vero, con due eccezioni a nome. Un file
/// che si chiama `negato` risponde «permesso negato», uno che si chiama
/// `lento` fa aspettare due secondi. Conta le letture.
fn disco_finto(
    letture: std::sync::Arc<std::sync::atomic::AtomicUsize>,
) -> impl Fn(&Path) -> std::io::Result<std::fs::Metadata> + Send + 'static {
    move |percorso: &Path| {
        letture.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        let nome = percorso.file_name().and_then(|n| n.to_str()).unwrap_or("");
        if nome.starts_with("negato") {
            return Err(std::io::Error::from(std::io::ErrorKind::PermissionDenied));
        }
        if nome.starts_with("lento") {
            std::thread::sleep(std::time::Duration::from_secs(2));
        }
        std::fs::metadata(percorso)
    }
}

fn esiti_in_breve(esiti: &[Result<BranoDiQuesto, Mancanza>]) -> Vec<Result<i64, Mancanza>> {
    esiti
        .iter()
        .map(|esito| esito.as_ref().map(|brano| brano.track_id).map_err(|m| *m))
        .collect()
}

/// I casi del disco e della libreria, con file veri, nell'ordine chiesto e
/// coi doppioni: il file c'è, la riga non c'è più, il file non c'è più, il
/// disco risponde un altro errore.
#[test]
fn ogni_voce_dice_perche_non_si_puo_mandare() {
    let cartella = tempfile::tempdir().expect("cartella");
    let presente = cartella.path().join("presente.flac");
    std::fs::write(&presente, b"abc").expect("file");
    let sparito = cartella
        .path()
        .join("sottocartella-sparita")
        .join("sparito.flac");
    let negato = cartella.path().join("negato.flac");
    let c = rymembra_app::db::open_in_memory()
        .expect("database")
        .connection;
    riga_in_tabella(&c, 1, Some(&presente.to_string_lossy()));
    riga_in_tabella(&c, 2, Some(&sparito.to_string_lossy()));
    riga_in_tabella(&c, 4, Some(&negato.to_string_lossy()));

    let lette = leggi_righe(&c, &[2, 1, 3, 4, 1]).expect("lette");
    let letture = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let esiti = classifica(
        lette,
        std::time::Duration::from_secs(5),
        disco_finto(std::sync::Arc::clone(&letture)),
    );
    assert_eq!(
        esiti_in_breve(&esiti),
        [
            Err(Mancanza::FileAssente),
            Ok(1),
            Err(Mancanza::RigaSparita),
            Err(Mancanza::Irraggiungibile),
            Ok(1),
        ]
    );
    // Il brano presente porta il suo file com'è sul disco.
    let file = esiti
        .get(1)
        .and_then(|esito| esito.as_ref().ok())
        .and_then(|brano| brano.file.clone())
        .expect("file");
    assert_eq!(file.dimensione, 3);
    assert_eq!(file.estensione.as_deref(), Some("flac"));
    assert_eq!(letture.load(std::sync::atomic::Ordering::SeqCst), 4);
}

/// La scadenza del blocco taglia a metà: quel che è stato letto prima
/// resta, la voce su cui il disco è fermo e quelle dopo sono
/// irraggiungibili — riprovarle più tardi può bastare.
#[test]
fn la_scadenza_taglia_il_blocco_a_meta() {
    let cartella = tempfile::tempdir().expect("cartella");
    let mut riga = 0;
    let c = rymembra_app::db::open_in_memory()
        .expect("database")
        .connection;
    for nome in ["prima.flac", "lento.flac", "dopo.flac"] {
        let percorso = cartella.path().join(nome);
        std::fs::write(&percorso, b"abc").expect("file");
        riga += 1;
        riga_in_tabella(&c, riga, Some(&percorso.to_string_lossy()));
    }
    let lette = leggi_righe(&c, &[1, 2, 3]).expect("lette");
    let letture = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let inizio = std::time::Instant::now();
    let esiti = classifica(
        lette,
        std::time::Duration::from_millis(300),
        disco_finto(letture),
    );
    assert!(
        inizio.elapsed() < std::time::Duration::from_millis(1500),
        "la scadenza è del blocco, non della voce lenta"
    );
    assert_eq!(
        esiti_in_breve(&esiti),
        [
            Ok(1),
            Err(Mancanza::Irraggiungibile),
            Err(Mancanza::Irraggiungibile),
        ]
    );
}

/// Un brano di catalogo non tocca il disco, nemmeno quando il disco è
/// fermo: esce subito, col suo riferimento.
#[test]
fn un_brano_di_catalogo_non_tocca_il_disco() {
    let cartella = tempfile::tempdir().expect("cartella");
    let lento = cartella.path().join("lento.flac");
    std::fs::write(&lento, b"abc").expect("file");
    let c = rymembra_app::db::open_in_memory()
        .expect("database")
        .connection;
    riga_in_tabella(&c, 1, None);
    riga_in_tabella(&c, 2, Some(&lento.to_string_lossy()));
    let lette = leggi_righe(&c, &[1, 2]).expect("lette");
    let letture = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let esiti = classifica(
        lette,
        std::time::Duration::from_millis(100),
        disco_finto(std::sync::Arc::clone(&letture)),
    );
    let catalogo = esiti
        .first()
        .and_then(|esito| esito.as_ref().ok())
        .expect("il brano di catalogo");
    assert!(catalogo.file.is_none());
    assert_eq!(
        catalogo.riferimento.as_deref(),
        Some("internet-archive:https://archive.org/download/gd77/t01.mp3")
    );
    assert_eq!(
        esiti.get(1).cloned().map(|e| e.err()),
        Some(Some(Mancanza::Irraggiungibile))
    );
    assert_eq!(
        letture.load(std::sync::atomic::Ordering::SeqCst),
        1,
        "solo il file ha letto il disco"
    );
}

/// Il registro dice quali voci sono di questo PC: solo quelle che si
/// aprono da una riga della sua libreria, e nell'ordine chiesto.
#[test]
fn solo_le_voci_di_questo_pc_si_mandano() {
    let voce = |uid: u64, proprietario: Option<&str>, apertura: Apertura| Voce {
        uid,
        proprietario: proprietario.map(str::to_owned),
        scheda: SchedaVoce {
            titolo: String::new(),
            artista: String::new(),
            album: String::new(),
            durata_ms: 1,
            numero: None,
            anno: None,
            copertina: None,
            replaygain_db: None,
            picco: None,
        },
        apertura,
        da_contare: None,
    };
    let mut registro = ospiti::Registro::default();
    registro.registra(voce(1, None, Apertura::Libreria { track_id: 40 }));
    registro.registra(voce(
        2,
        Some("PC di Marco"),
        Apertura::Catalogo {
            riferimento: String::new(),
        },
    ));
    registro.registra(voce(
        3,
        None,
        Apertura::Catalogo {
            riferimento: String::new(),
        },
    ));
    assert_eq!(
        righe_dei_uid(&registro, &[2, 1, 99, UID_CALIBRAZIONE, 3, 1]),
        [
            (2, None),
            (1, Some(40)),
            (99, None),
            (UID_CALIBRAZIONE, None),
            (3, None),
            (1, Some(40)),
        ]
    );
}

/// La gara d'ingresso: la strada ha già creato le voci, ma il lettore non
/// ospita ancora. Le maniglie non entrano nella coda dell'utente: entrano i
/// brani chiesti, e le voci si dimenticano.
#[test]
fn le_maniglie_non_entrano_in_una_coda_che_non_e_di_sessione() {
    let righe = vec![10, 11];
    let voci = Some(VociCreate::allineate(vec![Some(-1), Some(-2)]));
    assert_eq!(
        brani_da_mettere(false, righe.clone(), voci.clone()),
        (vec![10, 11], vec![-1, -2])
    );
    assert_eq!(
        brani_da_mettere(true, righe.clone(), voci),
        (vec![-1, -2], vec![])
    );
    assert_eq!(
        brani_da_mettere(false, righe.clone(), None),
        (righe, vec![])
    );
    // Una riga che la libreria non ha più non lascia un buco fra le maniglie.
    let con_un_buco = Some(VociCreate::allineate(vec![Some(-1), None, Some(-3)]));
    assert_eq!(
        brani_da_mettere(true, vec![10, 11, 12], con_un_buco),
        (vec![-1, -3], vec![])
    );
}

/// `suona` di chi ospita: l'indice si calcola sul **posto** del brano scelto
/// — la voce che ne è nata —, e un brano che non è diventato una voce non tocca
/// la coda. Gli id delle righe non entrano nel conto: vedi
/// `suona_da_una_riga_che_la_strada_ha_sostituito_con_la_copia_di_qui`.
#[test]
fn suona_ritrova_il_brano_scelto_fra_le_voci() {
    let ok = |esito: (Partenza, Vec<i64>)| (esito.0.ok(), esito.1);
    let voci = |al_posto: Vec<Option<i64>>| Some(VociCreate::allineate(al_posto));
    // La riga 11 non c'è più: le voci sono una di meno, e il brano scelto
    // — la riga 12 — è la seconda voce, non la terza.
    assert_eq!(
        ok(lista_da_suonare(
            true,
            vec![10, 11, 12],
            2,
            voci(vec![Some(-1), None, Some(-3)])
        )),
        (Some((vec![-1, -3], 1)), vec![])
    );
    // Lo stesso brano due volte: la stessa occorrenza, perché i posti sono due.
    assert_eq!(
        ok(lista_da_suonare(
            true,
            vec![10, 11, 10],
            2,
            voci(vec![Some(-1), Some(-2), Some(-3)])
        )),
        (Some((vec![-1, -2, -3], 2)), vec![])
    );
    assert_eq!(
        ok(lista_da_suonare(
            true,
            vec![10, 11, 10],
            0,
            voci(vec![Some(-1), Some(-2), Some(-3)])
        )),
        (Some((vec![-1, -2, -3], 0)), vec![])
    );
    // Il brano scelto non è diventato una voce: rifiuto, e le voci create
    // si dimenticano.
    let (esito, da_dimenticare) =
        lista_da_suonare(true, vec![10, 11], 1, voci(vec![Some(-1), None]));
    assert_eq!(
        esito.err().map(|e| e.code().kind()),
        Some(rymembra_domain::errors::ErrorCodeKind::LibraryTrackNotFound)
    );
    assert_eq!(da_dimenticare, vec![-1]);
    // Un posto fuori dalla lista non è un brano scelto.
    let (esito, da_dimenticare) = lista_da_suonare(true, vec![10], 5, voci(vec![Some(-1)]));
    assert!(esito.is_err());
    assert_eq!(da_dimenticare, vec![-1]);
    // Nessuna voce: rifiuto, non una coda vuota.
    let (esito, _) = lista_da_suonare(true, vec![10], 0, voci(vec![]));
    assert!(esito.is_err());
    let (esito, _) = lista_da_suonare(true, vec![10], 0, voci(vec![None]));
    assert!(esito.is_err());
    // Il lettore non ospita (la gara d'ingresso): le righe, e l'indice
    // chiesto.
    assert_eq!(
        ok(lista_da_suonare(
            false,
            vec![10, 11],
            1,
            voci(vec![Some(-1), None])
        )),
        (Some((vec![10, 11], 1)), vec![-1])
    );
    // Senza sessione non c'è nessuna voce, e non cambia niente.
    assert_eq!(
        ok(lista_da_suonare(false, vec![10, 11], 1, None)),
        (Some((vec![10, 11], 1)), vec![])
    );
}

/// La coda dell'utente messa da parte entrando non porta maniglie: quelle
/// di una gara d'ingresso tornerebbero all'uscita come voci sparite, e la
/// coda non si salverebbe più.
#[test]
fn la_coda_di_prima_si_ripulisce_dalle_maniglie() {
    let sporca = QueueSnapshot {
        tracks: vec![10, -3, 11, -4],
        order: vec![0, 1, 2, 3],
        order_pos: Some(2),
        shuffle: false,
        repeat: rymembra_domain::queue::RepeatMode::All,
        ..Default::default()
    };
    let pulita = ripulita(sporca);
    assert_eq!(pulita.tracks, vec![10, 11]);
    assert_eq!(
        Queue::restore(pulita.clone()).current(),
        Some(11),
        "il cursore resta sul brano dell'utente"
    );
    assert_eq!(pulita.repeat, rymembra_domain::queue::RepeatMode::All);
    // Una coda pulita resta com'è.
    let gia = QueueSnapshot {
        tracks: vec![1, 2],
        order: vec![1, 0],
        order_pos: Some(0),
        shuffle: true,
        repeat: rymembra_domain::queue::RepeatMode::Off,
        ..Default::default()
    };
    assert_eq!(ripulita(gia.clone()), gia);
}

/// I percorsi del ponte che aprono fuori dai lucchetti ricontrollano tutto
/// alla consegna. Le righe che lo fanno, cercate nel sorgente: senza una
/// di loro le prove delle regole passerebbero lo stesso.
#[test]
fn le_consegne_del_ponte_ricontrollano_quel_che_e_cambiato() {
    let ponte = include_str!("../insieme.rs");
    let ponte = ponte.split("\n#[cfg(test)]").next().unwrap_or(ponte);
    let corpo = |firma: &str| {
        let da = ponte.find(firma).expect(firma);
        let resto = &ponte[da..];
        &resto[..resto.find("\n}\n").unwrap_or(resto.len())]
    };
    let ingresso = corpo("pub fn entra_come_host(");
    assert!(ingresso.contains("lettore.motore.formato() != foto.formato"));
    assert!(ingresso.contains("istantanea: ripulita(foto.istantanea.clone())"));
    assert!(ingresso.contains("dimentica_voci(app, &maniglie);"));
    let riapri = corpo("fn riapri(");
    assert!(riapri.contains("registro.ancora_viva(maniglia, generazione)"));
    let apri = riapri
        .find("lettore.apri_fermo(brano, da_ms);")
        .expect("apri_fermo");
    let continua = riapri
        .find("riapertura::continua_l_ascolto(maniglia);")
        .expect("l'ascolto continua");
    assert!(apri < continua, "il segno dell'ascolto va dopo l'apertura");
    let esci = corpo("pub fn esci(");
    let se = esci.find("if uscito {").expect("solo se si era dentro");
    let segni = esci.find("azzera_i_segni(&stato);").expect("i segni");
    assert!(
        se < segni,
        "i segni dell'utente si toccano solo uscendo davvero"
    );
}

#[test]
fn la_finestra_tiene_il_brano_che_suona_e_quel_che_viene_dopo() {
    let ordine: Vec<i64> = (1..=5000).collect();
    // Al centro: un decimo prima, il resto dopo.
    let (pezzo, posto) = finestra(&ordine, Some(2000), 1000);
    assert_eq!(pezzo.len(), 1000);
    assert_eq!(posto, Some(100));
    assert_eq!(pezzo.get(100).copied(), Some(2001));
    // In fondo: la finestra si appoggia alla fine e tiene tutto il tetto.
    let (pezzo, posto) = finestra(&ordine, Some(4990), 1000);
    assert_eq!(pezzo.len(), 1000);
    assert_eq!(pezzo.last().copied(), Some(5000));
    assert_eq!(posto.and_then(|p| pezzo.get(p).copied()), Some(4991));
    // In testa, e senza un corrente.
    let (pezzo, posto) = finestra(&ordine, Some(0), 1000);
    assert_eq!((pezzo.first().copied(), posto), (Some(1), Some(0)));
    let (pezzo, posto) = finestra(&ordine, None, 1000);
    assert_eq!((pezzo.len(), posto), (1000, None));
    // Sotto il tetto non si taglia niente.
    let corta = vec![7, 8, 9];
    assert_eq!(finestra(&corta, Some(2), 1000), (corta.clone(), Some(2)));
}

#[test]
fn un_tratto_di_cd_va_e_torna_in_millisecondi() {
    for cd in [0_u32, 1, 74, 75, 13_337] {
        let ms = ms_da_cd(cd);
        // Un fotogramma CD è 13,3 ms: l'arrotondamento resta sotto il mezzo.
        let esatto = f64::from(cd) * 1000.0 / 75.0;
        assert!((ms as f64 - esatto).abs() <= 0.5, "{cd} → {ms}");
    }
}

#[test]
fn la_scheda_di_una_riga_porta_il_livello_del_brano() {
    let riga = TrackSummary {
        id: 9,
        path: Some(r"C:\Musica\a.flac".to_owned()),
        title: "Titolo".to_owned(),
        artist: "Artista".to_owned(),
        album: "Album".to_owned(),
        album_key: Some("k".to_owned()),
        track_number: Some(4),
        disc_number: Some(1),
        duration_ms: 200_000,
        year: Some(1999),
        cover_art_hash: Some("ab12".to_owned()),
        play_count: 3,
        liked: true,
        rating: 5,
        fonte: None,
        fonte_pagina: None,
        licenza: None,
        album_artist: None,
        in_grazia: false,
        copia_qui: false,
    };
    let livello = SchedaSorgente {
        track_id: 9,
        collocazione: Collocazione::File(r"C:\Musica\a.flac".to_owned()),
        durata_ms: 200_000,
        replaygain_db: Some(-7.25),
        picco: Some(0.98),
    };
    let scheda = scheda_da_riga(&riga, Some(&livello));
    assert_eq!(scheda.titolo, "Titolo");
    assert_eq!(scheda.durata_ms, 200_000);
    assert_eq!(scheda.numero, Some(4));
    assert_eq!(scheda.anno, Some(1999));
    assert_eq!(scheda.copertina.as_deref(), Some("ab12"));
    assert!(
        scheda
            .replaygain_db
            .is_some_and(|db| (db + 7.25).abs() < 1e-3)
    );
    assert!(scheda_da_riga(&riga, None).replaygain_db.is_none());
}

/// Un'aggiunta di un membro a coda piena: la fascia rossa non va a chi
/// ospita, che non ha fatto niente (il «no» va al membro, vedi
/// `insieme::filo::ospita::esito_dell_aggiunta`), e le voci rimaste fuori escono
/// dal registro sotto lo stesso lucchetto che le ha lasciate fuori.
#[test]
fn l_aggiunta_di_un_membro_a_coda_piena_non_avvisa_chi_ospita() {
    let ponte = include_str!("../insieme.rs");
    let ponte = ponte.split("\n#[cfg(test)]").next().unwrap_or(ponte);
    let da = ponte
        .find("pub fn accoda_maniglie(")
        .expect("accoda_maniglie");
    let resto = &ponte[da..];
    let corpo = &resto[..resto.find("\n}\n").unwrap_or(resto.len())];
    assert!(
        !corpo.contains("entrano(app"),
        "l'avviso di coda piena andrebbe alla finestra di chi ospita"
    );
    assert!(
        corpo.contains("dimentica_voci(app"),
        "le voci rimaste fuori resterebbero nel registro"
    );
}

/// Chi segue: lo specchio sostituisce la coda a ogni stato dell'host, e
/// le voci che ne escono escono anche dal registro — dopo che la coda è
/// stata sostituita, così la coda non nomina mai una maniglia tolta.
#[test]
fn lo_specchio_toglie_dal_registro_le_voci_uscite() {
    let ponte = include_str!("../insieme.rs");
    let ponte = ponte.split("\n#[cfg(test)]").next().unwrap_or(ponte);
    let da = ponte.find("pub fn specchia(").expect("specchia");
    let resto = &ponte[da..];
    let corpo = &resto[..resto.find("\n}\n").unwrap_or(resto.len())];
    let sostituita = corpo
        .find("lettore.coda = Queue::restore(nuova);")
        .expect("la coda nuova");
    let dimenticate = corpo.find("dimentica_le_uscite(");
    assert!(
        dimenticate.is_some_and(|d| d > sostituita),
        "le voci uscite dallo specchio restano nel registro fino all'uscita"
    );
}

fn voce_finta(uid: u64) -> Voce {
    Voce {
        uid,
        proprietario: None,
        scheda: SchedaVoce {
            titolo: format!("voce {uid}"),
            artista: String::new(),
            album: String::new(),
            durata_ms: 1_000,
            numero: None,
            anno: None,
            copertina: None,
            replaygain_db: None,
            picco: None,
        },
        apertura: Apertura::Catalogo {
            riferimento: format!("catalogo:{uid}"),
        },
        da_contare: None,
    }
}

#[test]
fn due_stati_senza_voci_in_comune_lasciano_nel_registro_solo_la_seconda_coda() {
    let mut registro = ospiti::Registro::default();
    let prima: Vec<i64> = (1..=3)
        .map(|uid| registro.registra(voce_finta(uid)))
        .collect();
    // Il secondo stato arriva già registrato (lo specchio registra prima
    // di sostituire la coda); il motore ha ancora in mano la prima voce.
    let dopo: Vec<i64> = (4..=6)
        .map(|uid| registro.registra(voce_finta(uid)))
        .collect();
    let in_mano = prima.first().copied().into_iter().collect::<Vec<_>>();
    registro.togli(&uscite_dalla_coda(&prima, &dopo, &in_mano));
    assert_eq!(registro.quante(), dopo.len() + 1);
    assert!(
        prima
            .get(1..)
            .unwrap()
            .iter()
            .all(|m| registro.voce(*m).is_none())
    );
    // Una voce registrata e non ancora in coda (un'aggiunta in volo) non
    // è nella coda di prima: non si tocca.
    let in_volo = registro.registra(voce_finta(7));
    registro.togli(&uscite_dalla_coda(&dopo, &dopo, &[]));
    assert!(registro.voce(in_volo).is_some());
    // Mai una riga della libreria, mai la calibrazione, ognuna una volta.
    assert_eq!(
        uscite_dalla_coda(&[5, MANIGLIA_CALIBRAZIONE, -9, -9, -10], &[-10], &[]),
        vec![-9]
    );
}

#[test]
fn nella_coda_di_sessione_entra_solo_quel_che_sta_sotto_il_tetto() {
    assert_eq!(quante_entrano(true, MASSIMO_VOCI, 1), 0, "piena");
    assert_eq!(quante_entrano(true, 990, 15), 10, "un album a metà");
    assert_eq!(quante_entrano(true, 0, 3), 3);
    assert_eq!(quante_entrano(false, 5_000, 3), 3, "fuori sessione tutti");
    // Un'aggiunta intera di un membro entra sempre in una coda vuota.
    let aggiunta = rymembra_insieme::messaggi::MASSIMO_AGGIUNTE;
    assert_eq!(quante_entrano(true, 0, aggiunta), aggiunta);
}

/// Una libreria di prova: due righe di qui (1, 2), una riga specchio senza copia
/// di qui (3) e un disco che c'è due volte, con la riga del PC come
/// rappresentante (10) e la copia di qui dietro di lei (11).
fn libreria_con_righe_di_un_altro_dispositivo() -> rusqlite::Connection {
    let libreria = rymembra_app::db::open_in_memory()
        .expect("database")
        .connection;
    let chiave = "ab".repeat(32);
    for (id, percorso, copia_di) in [
        (1, "C:/Musica/a.flac".to_owned(), None),
        (
            2,
            "nuvola://onedrive-abcdefgh/Musica/b.flac".to_owned(),
            None,
        ),
        (3, format!("lontano://{chiave}/77"), None),
        (10, format!("lontano://{chiave}/80"), None),
        (11, "C:/Musica/disco/uno.mp3".to_owned(), Some(10)),
    ] {
        libreria
            .execute(
                "INSERT INTO tracks (id, path, track_key, title, artist, album, file_size,
                                     date_added, date_modified, copia_di)
                 VALUES (?1, ?2, ?3, 'T', 'A', 'B', 1, 1, 1, ?4)",
                rusqlite::params![id, percorso, format!("k{id}"), copia_di],
            )
            .expect("brano");
    }
    for (id, remoto) in [(3, 77), (10, 80)] {
        libreria
            .execute(
                "INSERT INTO lontano_brani (track_id, dispositivo, id_remoto, estensione, versione)
                 VALUES (?1, ?2, ?3, 'flac', 'v1')",
                rusqlite::params![id, chiave, remoto],
            )
            .expect("riga specchio");
    }
    libreria
}

#[test]
fn una_riga_della_libreria_unica_senza_copia_di_qui_si_chiede_al_suo_dispositivo() {
    // §4.7: chi ospita non apre da sé una riga di un altro dispositivo. Una
    // riga specchio ha un id positivo, e il cancello delle maniglie non la
    // vedrebbe: la si riconosce dallo schema del percorso. Senza una copia di
    // qui (S11-7) non è più un rifiuto: è una riga da chiedere a chi la ha,
    // col suo id là.
    use super::brani::le_righe_di_qui;
    let libreria = libreria_con_righe_di_un_altro_dispositivo();
    let chiave = "ab".repeat(32);
    let (di_qui, lontane) = le_righe_di_qui(&libreria, &[1, 2]).expect("le righe di qui");
    assert!(di_qui.is_empty() && lontane.is_empty());
    for ids in [&[3][..], &[1, 3][..], &[2, 1, 3][..], &[10, 3][..]] {
        let (_, lontane) = le_righe_di_qui(&libreria, ids).expect("una riga lontana");
        assert_eq!(
            lontane,
            HashMap::from([(3, (chiave.clone(), 77))]),
            "{ids:?}: la riga di A senza copia, col suo id là"
        );
    }
    // Un id che non c'è non è una riga lontana.
    let (di_qui, lontane) = le_righe_di_qui(&libreria, &[99]).expect("un brano che non c'è");
    assert!(di_qui.is_empty() && lontane.is_empty());
}

/// S11-7: la libreria unica mostra un disco che c'è anche qui come **una** voce,
/// e il suo rappresentante può essere la riga del PC. Ospitare con quella riga
/// in coda non è «ascoltare un brano di un altro dispositivo»: la sessione usa
/// la copia di qui. Prima rifiutava tutta la coda, e la frase diceva di
/// scaricare quel che c'era già.
#[test]
fn ospitare_con_un_rappresentante_remoto_usa_la_copia_di_qui() {
    use super::brani::le_righe_di_qui;
    let libreria = libreria_con_righe_di_un_altro_dispositivo();
    let (di_qui, lontane) = le_righe_di_qui(&libreria, &[1, 10, 2]).expect("la copia di qui c'è");
    assert!(
        lontane.is_empty(),
        "una riga con la copia di qui non si chiede a nessuno"
    );
    assert_eq!(
        di_qui.get(&10),
        Some(&11),
        "il rappresentante remoto non è stato sostituito dalla copia di qui"
    );
    assert_eq!(di_qui.len(), 1, "le righe di qui restano com'erano");
}

/// S11-7, il caso che la correzione doveva sistemare davvero: B ospita e parte da
/// una riga di A (10) che ha anche una copia di qui (11). La strada sostituisce la
/// riga scelta con la copia, quindi la voce **apre** 11 mentre il brano scelto è 10:
/// la partenza non deve rifiutarsi con `library.trackNotFound`.
///
/// La prova di prima dava a «la riga dietro ogni voce» gli stessi id delle righe
/// chieste, e passava per quel solo motivo: qui le voci le crea la strada vera
/// (`righe_da_aprire` sul database, `registra_le_voci` nel registro), e l'indice
/// di partenza esce dal posto, non da un confronto di id.
#[test]
fn suona_da_una_riga_che_la_strada_ha_sostituito_con_la_copia_di_qui() {
    use super::brani::{registra_le_voci, righe_da_aprire};
    let libreria = libreria_con_righe_di_un_altro_dispositivo();
    // La riga scelta è 10, di A; la copia di qui è 11. Una riga di qui (1) prima o
    // dopo, e la stessa riga di A due volte.
    for (chieste, scelta, atteso_da) in [
        (vec![10, 1], 0, 0),
        (vec![1, 10], 1, 1),
        (vec![10, 1, 10], 2, 2),
        (vec![10, 1, 10], 0, 0),
    ] {
        let aperture = righe_da_aprire(&libreria, &chieste).expect("la copia di qui c'è");
        assert!(aperture.altrove.is_empty());
        let da_aprire = aperture.qui;
        let aperte: Vec<Option<i64>> = da_aprire
            .iter()
            .map(|voce| voce.as_ref().map(|(riga, _)| *riga))
            .collect();
        assert!(
            aperte.contains(&Some(11)) && !aperte.contains(&Some(10)),
            "{chieste:?}: la voce non apre la copia di qui al posto della riga di A: {aperte:?}"
        );
        let mut registro = ospiti::Registro::default();
        let voci = VociCreate::allineate(registra_le_voci(&mut registro, da_aprire));
        let maniglie = voci.maniglie();
        let (esito, da_dimenticare) = lista_da_suonare(true, chieste.clone(), scelta, Some(voci));
        assert_eq!(
            esito.ok(),
            Some((maniglie.clone(), atteso_da)),
            "{chieste:?} da {scelta}: il brano scelto non è ritrovato fra le voci"
        );
        assert!(da_dimenticare.is_empty());
        // E la voce a quel posto apre davvero la copia di qui, se la scelta era A.
        let apre = maniglie
            .get(atteso_da)
            .and_then(|maniglia| registro.voce(*maniglia))
            .and_then(|voce| voce.apertura_di_libreria());
        let riga_chiesta = chieste.get(scelta).copied().unwrap_or_default();
        assert_eq!(
            apre,
            Some(if riga_chiesta == 10 { 11 } else { riga_chiesta })
        );
    }
    // Una riga solo di A, senza copia di qui, non diventa una voce di qui: resta
    // al suo posto, da chiedere ad A col suo id là. A non è collegato col QR, e
    // la sua chiave di «Ascolta insieme» non si sa.
    let aperture = righe_da_aprire(&libreria, &[3, 1]).expect("una riga lontana senza copia");
    assert_eq!(
        aperture
            .qui
            .iter()
            .map(|voce| voce.as_ref().map(|(riga, _)| *riga))
            .collect::<Vec<_>>(),
        vec![None, Some(1)]
    );
    assert_eq!(
        aperture.altrove,
        vec![super::brani::Altrove {
            posto: 0,
            dispositivo: "ab".repeat(32),
            chiave_insieme: None,
            riga: 77,
        }]
    );
}

/// La riga di un dispositivo collegato col QR porta la sua chiave di «Ascolta
/// insieme»: è quella con cui chi ospita lo ritrova fra i membri. Revocato,
/// non la porta più, e la riga non si chiede a nessuno.
#[test]
fn la_riga_di_un_dispositivo_collegato_porta_la_sua_chiave_di_ascolta_insieme() {
    use super::brani::righe_da_aprire;
    let libreria = libreria_con_righe_di_un_altro_dispositivo();
    let telefono = "ab".repeat(32);
    let insieme = "cd".repeat(32);
    collega(&libreria, &telefono, &insieme);
    let aperture = righe_da_aprire(&libreria, &[1, 3, 3]).expect("righe");
    let chiavi: Vec<(usize, Option<&str>, i64)> = aperture
        .altrove
        .iter()
        .map(|a| (a.posto, a.chiave_insieme.as_deref(), a.riga))
        .collect();
    assert_eq!(
        chiavi,
        vec![
            (1, Some(insieme.as_str()), 77),
            (2, Some(insieme.as_str()), 77)
        ]
    );
    rymembra_app::dispositivi::revoca(&libreria, &telefono).expect("revoca");
    let aperture = righe_da_aprire(&libreria, &[3]).expect("righe");
    assert_eq!(
        aperture.altrove.first().map(|a| a.chiave_insieme.clone()),
        Some(None)
    );
}

/// L'indice di un «suona» è il posto che la strada dice: non dipende dagli id,
/// quindi non dalla mappatura che la strada fa di loro (la prova che c'era prima
/// ne indovinava una).
#[test]
fn il_posto_fra_le_maniglie_non_guarda_gli_id() {
    let voci = VociCreate::allineate(vec![None, Some(-7), None, Some(-8), Some(-9)]);
    assert_eq!(voci.maniglie(), vec![-7, -8, -9]);
    assert_eq!(
        voci.posto_fra_le_maniglie(0),
        None,
        "la riga non è diventata una voce"
    );
    assert_eq!(voci.posto_fra_le_maniglie(1), Some(0));
    assert_eq!(voci.posto_fra_le_maniglie(2), None);
    assert_eq!(voci.posto_fra_le_maniglie(3), Some(1));
    assert_eq!(voci.posto_fra_le_maniglie(4), Some(2));
    assert_eq!(voci.posto_fra_le_maniglie(5), None, "fuori dalla lista");
    assert_eq!(
        VociCreate::allineate(Vec::new()).posto_fra_le_maniglie(0),
        None
    );
}

/// Collega alla libreria di prova il dispositivo `chiave`, con la sua chiave
/// di «Ascolta insieme», come fa il QR.
fn collega(libreria: &rusqlite::Connection, chiave: &str, insieme: &str) {
    rymembra_app::dispositivi::associa(
        libreria,
        rymembra_app::dispositivi::Nuovo {
            chiave,
            nome: "PC",
            piattaforma: "windows",
            dispositivo: "pc",
            chiave_insieme: Some(insieme),
            indirizzi: &[],
        },
        1,
    )
    .expect("dispositivo collegato");
}

fn scheda_di_prova(titolo: &str) -> SchedaVoce {
    SchedaVoce {
        titolo: titolo.to_owned(),
        artista: String::new(),
        album: String::new(),
        durata_ms: 1_000,
        numero: None,
        anno: None,
        copertina: None,
        replaygain_db: None,
        picco: None,
    }
}

/// Il telefono segue A (chiave del collegamento `ab…`, di «Ascolta insieme»
/// `cd…`) e sceglie righe della sua libreria unica: quelle di A senza copia
/// sul telefono vanno ad A per il loro id là, quelle con la copia entrano con
/// la copia, quelle di un terzo dispositivo restano fuori.
#[test]
fn chi_segue_riconosce_i_brani_di_chi_ospita_fra_le_righe_della_libreria_unica() {
    use super::brani::{Smistata, smista};
    let libreria = libreria_con_righe_di_un_altro_dispositivo();
    let terzo = "ef".repeat(32);
    libreria
        .execute(
            "INSERT INTO tracks (id, path, track_key, title, artist, album, file_size,
                                 date_added, date_modified)
             VALUES (4, ?1, 'k4', 'T', 'A', 'B', 1, 1, 1)",
            [format!("lontano://{terzo}/90")],
        )
        .expect("brano di un terzo");
    libreria
        .execute(
            "INSERT INTO lontano_brani (track_id, dispositivo, id_remoto, estensione, versione)
             VALUES (4, ?1, 90, 'flac', 'v1')",
            [&terzo],
        )
        .expect("riga specchio di un terzo");
    let a = "ab".repeat(32);
    let host = "cd".repeat(32);
    collega(&libreria, &a, &host);
    assert_eq!(
        smista(&libreria, &[1, 3, 10, 4, 2], Some(&host)).expect("smistate"),
        vec![
            Smistata::Qui(1),
            Smistata::DiChiOspita(77),
            Smistata::Qui(11),
            Smistata::Altrui,
            Smistata::Qui(2),
        ]
    );
    assert_eq!(
        smista(&libreria, &[3], Some(&host.to_ascii_uppercase())).expect("smistate"),
        vec![Smistata::DiChiOspita(77)],
        "la chiave in maiuscolo è la stessa"
    );
    // Chi ospita è un altro, o non lo si sa: A è un terzo dispositivo.
    for altro in [Some(terzo.as_str()), None] {
        assert_eq!(
            smista(&libreria, &[3, 1], altro).expect("smistate"),
            vec![Smistata::Altrui, Smistata::Qui(1)]
        );
    }
    // A revocato non è più lui.
    rymembra_app::dispositivi::revoca(&libreria, &a).expect("revoca");
    assert_eq!(
        smista(&libreria, &[3], Some(&host)).expect("smistate"),
        vec![Smistata::Altrui]
    );
}

#[test]
fn le_righe_smistate_tornano_in_fila_e_i_soli_brani_altrui_dicono_perche() {
    use super::brani::{DaAggiungere, Smistata, ricomponi};
    let brano = |track_id| BranoDiQuesto {
        track_id,
        scheda: scheda_di_prova("mio"),
        file: None,
        riferimento: Some("catalogo:1".to_owned()),
        copertina: None,
    };
    let schede = HashMap::from([(3, scheda_di_prova("di A"))]);
    let fila = ricomponi(
        &[1, 3, 4, 10, 5],
        &[
            Smistata::Qui(1),
            Smistata::DiChiOspita(77),
            Smistata::Altrui,
            Smistata::Qui(11),
            Smistata::Qui(5),
        ],
        vec![Ok(brano(1)), Ok(brano(11)), Err(Mancanza::FileAssente)],
        &schede,
    )
    .expect("in fila");
    let letta: Vec<(i64, Option<i64>, Option<i64>)> = fila
        .iter()
        .map(|(chiesta, brano)| match brano {
            DaAggiungere::Mio(b) => (*chiesta, Some(b.track_id), None),
            DaAggiungere::DiChiOspita { riga, .. } => (*chiesta, None, Some(*riga)),
        })
        .collect();
    // Accanto a ciascuno la riga chiesta: è quella che dice se è il cliccato.
    assert_eq!(
        letta,
        vec![
            (1, Some(1), None),
            (3, None, Some(77)),
            (10, Some(11), None)
        ]
    );
    // Solo brani di un terzo dispositivo: la frase giusta, non «brano non trovato».
    let errore =
        ricomponi(&[4], &[Smistata::Altrui], Vec::new(), &HashMap::new()).expect_err("solo altrui");
    assert_eq!(
        errore.code().kind(),
        rymembra_domain::errors::ErrorCodeKind::InsiemeBraniAltrui
    );
    // Un file che non c'è più resta un brano non trovato: ci pensa chi chiama.
    assert!(
        ricomponi(
            &[1],
            &[Smistata::Qui(1)],
            vec![Err(Mancanza::FileAssente)],
            &HashMap::new()
        )
        .expect("niente di altrui")
        .is_empty()
    );
}

/// Chi ospita apre per un membro solo i brani che il collegamento gli
/// condivide (un file di una cartella sorvegliata), e solo se il membro è un
/// dispositivo collegato col QR e non revocato.
#[test]
fn chi_ospita_apre_per_un_membro_solo_i_brani_che_gli_condivide() {
    use super::brani::righe_per_un_membro;
    let libreria = libreria_con_righe_di_un_altro_dispositivo();
    rymembra_app::settings::write_json(
        &libreria,
        rymembra_app::settings::CHIAVE_CARTELLE,
        &vec!["C:/Musica"],
    )
    .expect("cartelle sorvegliate");
    let telefono = "ab".repeat(32);
    let insieme = "cd".repeat(32);
    let codice =
        |esito: Result<_, AppError>| esito.map(|_: Vec<_>| ()).map_err(|e| e.code().kind());
    assert_eq!(
        codice(righe_per_un_membro(&libreria, &[1], &insieme)),
        Err(rymembra_domain::errors::ErrorCodeKind::InsiemeBraniAltrui),
        "un membro che non è collegato non chiede i brani di qui"
    );
    collega(&libreria, &telefono, &insieme);
    let aperte: Vec<Option<i64>> =
        righe_per_un_membro(&libreria, &[1, 2, 3, 11, -5, 999, 0], &insieme)
            .expect("collegato")
            .iter()
            .map(|riga| riga.as_ref().map(|(riga, _)| *riga))
            .collect();
    // Il file di qui sì; il cloud, la riga di un altro, una maniglia, una riga
    // che non c'è no.
    assert_eq!(
        aperte,
        vec![Some(1), None, None, Some(11), None, None, None]
    );
    rymembra_app::dispositivi::revoca(&libreria, &telefono).expect("revoca");
    assert_eq!(
        codice(righe_per_un_membro(&libreria, &[1], &insieme)),
        Err(rymembra_domain::errors::ErrorCodeKind::InsiemeBraniAltrui),
        "revocato"
    );
}

/// La stessa porta, vista da chi segue: a chi ospita si offrono solo i brani che
/// il collegamento gli condivide, e solo se è un dispositivo collegato col QR e
/// non revocato. A un altro la risposta è vuota — chi ospita aspetta una
/// risposta —, mai un errore.
#[test]
fn chi_segue_offre_a_chi_ospita_solo_i_brani_che_gli_condivide() {
    use super::brani::righe_da_offrire;
    let libreria = libreria_con_righe_di_un_altro_dispositivo();
    rymembra_app::settings::write_json(
        &libreria,
        rymembra_app::settings::CHIAVE_CARTELLE,
        &vec!["C:/Musica"],
    )
    .expect("cartelle sorvegliate");
    let pc = "ab".repeat(32);
    let insieme = "cd".repeat(32);
    let chieste = [11, 2, 3, 1, -5, 999, 0];
    assert_eq!(
        righe_da_offrire(&libreria, &chieste, &insieme).expect("non collegato"),
        Vec::new(),
        "a chi non è collegato non si offre niente"
    );
    collega(&libreria, &pc, &insieme);
    // Il file di qui sì, col suo posto; il cloud, la riga di un altro, una
    // maniglia, una riga che non c'è no.
    assert_eq!(
        righe_da_offrire(&libreria, &chieste, &insieme.to_ascii_uppercase()).expect("collegato"),
        vec![(0, 11), (3, 1)]
    );
    rymembra_app::dispositivi::revoca(&libreria, &pc).expect("revoca");
    assert_eq!(
        righe_da_offrire(&libreria, &chieste, &insieme).expect("revocato"),
        Vec::new()
    );
}
