//! Le prove della revisione: una per ciascun difetto trovato, scritta **prima**
//! della correzione — e lì falliva — e verde dopo.
//!
//! Le prove di concetto del revisore stanno fuori dal repository; queste ne
//! rifanno gli attacchi dentro il crate, col capo grezzo di `prove_grezze`
//! dove serve parlare il protocollo a mano.

use std::net::{SocketAddr, TcpListener, TcpStream};
use std::time::{Duration, Instant};

use rymembra_domain::errors::ErrorCodeKind;

use crate::cornice::{Tipo, comprimi_al_livello, gonfia};
use crate::identita::ChiavePubblica;
use crate::messaggi::{Gettone, Messaggio, VERSIONE};
use crate::prove_grezze::{ATTESA, Grezzo, aspetta, chiudo, host, json_app, stato_di_prova, vera};
use crate::rete::IdConnessione;
use crate::servente::prove::{Cartella, byte_di_prova};
use crate::trasporto::{Byte32, Trasporto, Uso};
use crate::{Dove, Evento, Identita, Tempi};

/// Un capo grezzo che si collega a un host vero, con la chiave e l'uso dati.
fn grezzo_verso(indirizzo: SocketAddr, identita: Identita, uso: Uso) -> Grezzo {
    let presa = TcpStream::connect(indirizzo).expect("connessione");
    let (grezzo, saluto) = Grezzo::stringi_con(identita, presa, true, VERSIONE, uso);
    assert!(matches!(saluto, Some(Trasporto::Ciao { .. })), "{saluto:?}");
    grezzo
}

/// Apre una connessione di controllo vera e aspetta l'apertura.
fn aperta(
    membro: &crate::Rete,
    eventi: &std::sync::mpsc::Receiver<Evento>,
    a: SocketAddr,
) -> IdConnessione {
    let id = membro.collega(a);
    aspetta(eventi, ATTESA, |e| match e {
        Evento::Aperta { id: aperta, .. } if *aperta == id => Some(()),
        _ => None,
    })
    .expect("aperta");
    id
}

const DUE_MEGA: u64 = 2 * 1024 * 1024;

// ── 1. i tentativi d'associazione ──────────────────────────────────────────

#[test]
fn sull_host_c_e_una_sola_associazione_alla_volta() {
    // La prova A del revisore: dodici membri associano insieme, e l'host
    // mostrava dodici codici. Un intermediario poteva aprire N strette e
    // rivelare solo dove il codice coincideva. Una riga sola, e il codice
    // solo dopo «Mostra il codice» (02-14).
    let (host_rete, eventi_host, indirizzo) = host(Tempi::default());
    let mut membri = Vec::new();
    for _ in 0..6 {
        let (membro, eventi) = vera(Tempi::default());
        let id = aperta(&membro, &eventi, indirizzo);
        membri.push((membro, eventi, id));
    }
    for (membro, _, id) in &membri {
        membro.associa(*id).expect("da chi chiede parte");
    }
    let (mut righe, mut codici) = (0, 0);
    let fine = Instant::now() + Duration::from_secs(2);
    while let Ok(evento) = eventi_host.recv_timeout(fine.saturating_duration_since(Instant::now()))
    {
        match evento {
            Evento::AssociazioneChiesta { id } => {
                righe += 1;
                host_rete.accetta_associazione(id);
            }
            Evento::Codice { .. } => codici += 1,
            _ => {}
        }
    }
    assert_eq!(righe, 1, "una riga sola sull'host");
    assert_eq!(codici, 1, "un codice solo sullo schermo dell'host");
    // Gli altri sentono «occupato», e restano collegati: dalla revisione del
    // 26 ottobre non è più un `Chiudo` con `troppiTentativi`.
    let rimandati = membri
        .iter()
        .filter(|(_, eventi, id)| {
            aspetta(eventi, Duration::from_secs(1), |e| match e {
                Evento::AssociazioneRimandata { id: suo, codice } if suo == id => Some(Ok(*codice)),
                Evento::Chiusa { id: chiusa, codice } if chiusa == id => Some(Err(*codice)),
                _ => None,
            }) == Some(Ok(ErrorCodeKind::InsiemeAssociazioneOccupata))
        })
        .count();
    assert_eq!(rimandati, 5, "gli altri sono rimandati, non chiusi");
    for (_, eventi, id) in &membri {
        assert!(
            aspetta(eventi, Duration::from_millis(100), |e| match e {
                Evento::Chiusa { id: chiusa, .. } if chiusa == id => Some(()),
                _ => None,
            })
            .is_none(),
            "nessuna connessione chiusa"
        );
    }
}

#[test]
fn un_rifiuto_dell_host_prima_del_nonce_non_conta_sul_membro() {
    // Revisione «dusk»: l'host ha già dieci associazioni fallite nella
    // finestra, da altri PC, e risponde all'impegno con `troppiTentativi`
    // prima di mandare il suo nonce. Il membro contava quel rifiuto come un
    // suo tentativo fallito, e al terzo si fermava da solo per dieci minuti,
    // anche quando l'host si era già liberato. Come per `Occupato`: senza il
    // nonce di chi ospita non c'è un codice, e non c'è niente da contare.
    let (host_rete, eventi_host, indirizzo) = host(Tempi::default());
    for _ in 0..crate::codice::IN_TUTTO {
        let mut altro = grezzo_verso(
            indirizzo,
            Identita::nuova().expect("chiave"),
            Uso::Controllo,
        );
        impegno_verso(&mut altro, &host_rete.pubblica());
        // Chi ospita apre la riga: da qui il tentativo conta (02-14).
        host_rete.accetta_associazione(riga(&eventi_host).expect("la riga"));
        assert!(matches!(altro.leggi(ATTESA), Some(Trasporto::Nonce { .. })));
        altro.manda(&Trasporto::Rivela {
            nonce: Byte32([2; 32]),
        });
        assert_eq!(altro.leggi(ATTESA), chiudo("insieme.codiceRifiutato"));
        drop(altro);
        // La `Chiusa` sull'host parte dopo che il tentativo è contato: il
        // prossimo non trova l'host ancora «occupato» con questo.
        aspetta(&eventi_host, ATTESA, |e| match e {
            Evento::Chiusa { .. } => Some(()),
            _ => None,
        })
        .expect("chiusa sull'host");
    }
    let (membro, eventi) = vera(Tempi::default());
    for _ in 0..crate::codice::PER_CHIAVE {
        let id = aperta(&membro, &eventi, indirizzo);
        membro.associa(id).expect("da chi chiede parte");
        let chiusa = aspetta(&eventi, ATTESA, |e| match e {
            Evento::Chiusa { id: chiusa, codice } if *chiusa == id => Some(*codice),
            _ => None,
        });
        assert_eq!(chiusa, Some(Some(ErrorCodeKind::InsiemeTroppiTentativi)));
    }
    let id = aperta(&membro, &eventi, indirizzo);
    let esito = membro.associa(id).map_err(|e| e.code().kind().code());
    assert_eq!(esito, Ok(()), "il membro non si ferma da solo");
}

// ── 2. strette e posti ─────────────────────────────────────────────────────

#[test]
fn le_connessioni_mute_non_rubano_le_strette() {
    // La prova B del revisore: connessioni che non dicono niente tenevano le
    // quattro strette per cinque secondi, e nessun membro onesto entrava.
    let (_host, _eventi, indirizzo) = host(Tempi::default());
    let mut mute: Vec<TcpStream> = (0..6)
        .map(|_| TcpStream::connect(indirizzo).expect("muta"))
        .collect();
    std::thread::sleep(Duration::from_millis(100));
    let (membro, eventi) = vera(Tempi::default());
    let id = membro.collega(indirizzo);
    let esito = aspetta(&eventi, ATTESA, |e| match e {
        Evento::Aperta { id: a, .. } if *a == id => Some(Ok(())),
        Evento::Chiusa { id: c, codice } if *c == id => Some(Err(*codice)),
        _ => None,
    });
    assert_eq!(esito, Some(Ok(())), "l'onesto entra");
    // E una muta si butta presto: il primo messaggio della stretta ha un
    // secondo, non cinque.
    let muta = mute.first_mut().expect("una");
    muta.set_read_timeout(Some(Duration::from_secs(4)))
        .expect("scadenza");
    let inizio = Instant::now();
    let mut buffer = [0_u8; 8];
    let _ = std::io::Read::read(muta, &mut buffer);
    assert!(
        inizio.elapsed() < Duration::from_secs(2),
        "chiusa dopo {:?}",
        inizio.elapsed()
    );
}

#[test]
fn chi_tace_dopo_il_primo_messaggio_non_tiene_il_posto_della_stretta() {
    // Il seguito della prova B (revisione «dusk»): connessioni che mandano il
    // primo messaggio della stretta — trentadue byte a caso sono una chiave
    // effimera — e poi tacciono. Tenevano il loro posto fra le strette per i
    // cinque secondi della stretta, aspettando un terzo messaggio che non
    // arriva: due bastavano per i due posti di un indirizzo, e da due
    // indirizzi quattro per tutti. Chi bussava dopo aspettava un posto per un
    // secondo e se ne andava con `insieme.irraggiungibile`. Qui da un
    // indirizzo solo, quello del membro: una `TcpStream` non sa scegliere
    // l'indirizzo d'origine.
    let (_host, _eventi, indirizzo) = host(Tempi::default());
    let _zitte: Vec<TcpStream> = (0..2)
        .map(|_| {
            let mut presa = TcpStream::connect(indirizzo).expect("connessione");
            let mut effimera = [0_u8; 32];
            getrandom::fill(&mut effimera).expect("a caso");
            let mut primo = vec![0x00, 0x20];
            primo.extend_from_slice(&effimera);
            std::io::Write::write_all(&mut presa, &primo).expect("primo messaggio");
            presa
        })
        .collect();
    std::thread::sleep(Duration::from_millis(200));
    let (membro, eventi) = vera(Tempi::default());
    let id = membro.collega(indirizzo);
    let esito = aspetta(&eventi, Duration::from_secs(2), |e| match e {
        Evento::Aperta { id: a, .. } if *a == id => Some(Ok(())),
        Evento::Chiusa { id: c, codice } if *c == id => Some(Err(*codice)),
        _ => None,
    });
    assert_eq!(esito, Some(Ok(())), "l'onesto entra");
}

#[test]
fn una_chiave_non_fidata_apre_solo_connessioni_di_controllo() {
    // Il rifiuto arriva al posto del saluto: chi bussa lo sa subito.
    let (_host, _eventi, indirizzo) = host(Tempi::default());
    for uso in [Uso::Lettura, Uso::Servizio] {
        let presa = TcpStream::connect(indirizzo).expect("connessione");
        let (_grezzo, saluto) = Grezzo::stringi_con(
            Identita::nuova().expect("chiave"),
            presa,
            true,
            VERSIONE,
            uso,
        );
        assert_eq!(saluto, chiudo("insieme.nonAssociato"), "{uso:?}");
    }
}

#[test]
fn al_piu_otto_estranei_in_tutto() {
    let (_host, _eventi, indirizzo) = host(Tempi::default());
    let mut dentro: Vec<Grezzo> = (0..8)
        .map(|_| {
            grezzo_verso(
                indirizzo,
                Identita::nuova().expect("chiave"),
                Uso::Controllo,
            )
        })
        .collect();
    let presa = TcpStream::connect(indirizzo).expect("connessione");
    let (_nono, saluto) = Grezzo::stringi_con(
        Identita::nuova().expect("chiave"),
        presa,
        true,
        VERSIONE,
        Uso::Controllo,
    );
    assert_eq!(
        saluto,
        chiudo("insieme.irraggiungibile"),
        "il nono estraneo non entra"
    );
    for grezzo in &mut dentro {
        assert_eq!(
            grezzo.leggi(Duration::from_millis(100)),
            None,
            "i primi otto restano"
        );
    }
}

// ── 3. un gettone non si ruba ──────────────────────────────────────────────

#[test]
fn inoltra_non_ruba_il_gettone_di_un_file_dell_host() {
    let (host_rete, _eventi, indirizzo) = host(Tempi::default());
    let (membro, _eventi_membro) = vera(Tempi::default());
    let cartella = Cartella::nuova("revisione-gettone");
    let contenuto = byte_di_prova(1_000);
    let gettone = Gettone([3; 16]);
    host_rete.servi(gettone, cartella.file("dell-host.flac", &contenuto));
    // Un membro che annuncia come suo il gettone di un brano dell'host.
    let ladro = Identita::nuova().expect("chiave").pubblica();
    let _ = host_rete.inoltra(gettone, ladro);
    host_rete.pari(vec![membro.pubblica(), ladro], Vec::new());
    ammetti(&host_rete, &[membro.pubblica()]);
    let (byte, _) = membro
        .lettore(Dove::Lan(indirizzo), host_rete.pubblica())
        .pezzo(&gettone, 0, 1_000, None)
        .expect("il file dell'host, non i byte del ladro");
    assert_eq!(byte, contenuto);
}

#[test]
fn chi_ospita_manda_la_copia_leggera_a_chi_la_chiede_e_il_file_agli_altri() {
    let (host_rete, _eventi, indirizzo) = host(Tempi::default());
    let (membro, _eventi_membro) = vera(Tempi::default());
    let cartella = Cartella::nuova("revisione-copia");
    let contenuto = byte_di_prova(1_000);
    let copia = vec![9_u8; 300];
    let (con_copia, senza) = (Gettone([4; 16]), Gettone([5; 16]));
    let mut file = cartella.file("con-copia.flac", &contenuto);
    file.brano = Some(7);
    host_rete.servi(con_copia, file);
    host_rete.servi(senza, cartella.file("senza.flac", &contenuto));
    let per_il_copiatore = copia.clone();
    host_rete.fornisci_copie(std::sync::Arc::new(
        move |file: &crate::FileServito, da, quanti| {
            // Solo i file con la loro riga: un brano che non si copia.
            file.brano?;
            let da = usize::try_from(da).ok()?.min(per_il_copiatore.len());
            let fine = da
                .saturating_add(usize::try_from(quanti).ok()?)
                .min(per_il_copiatore.len());
            Some((per_il_copiatore[da..fine].to_vec(), 300))
        },
    ));
    host_rete.pari(vec![membro.pubblica()], Vec::new());
    ammetti(&host_rete, &[membro.pubblica()]);
    let lettore = membro.lettore(Dove::Lan(indirizzo), host_rete.pubblica());
    let mai = || false;

    let letta = lettore
        .pezzo_scelto(&con_copia, 100, 1_000, true, &mai)
        .expect("la copia");
    assert_eq!(letta, (vec![9_u8; 200], 300, true));
    // Chi non la chiede ha il file, anche se la copia c'è.
    let letta = lettore
        .pezzo_scelto(&con_copia, 0, 1_000, false, &mai)
        .expect("il file");
    assert_eq!(letta, (contenuto.clone(), 1_000, false));
    // Chiesta, ma il copiatore non la dà: il file, e lo si dice.
    let letta = lettore
        .pezzo_scelto(&senza, 0, 1_000, true, &mai)
        .expect("il file al posto della copia");
    assert_eq!(letta, (contenuto, 1_000, false));
}

// ── 4. la coda d'uscita ────────────────────────────────────────────────────

/// Un capo grezzo fidato con una connessione di lettura, e un file da
/// `mega` mebibyte servito sotto un gettone.
fn lettore_grezzo(mega: usize) -> (crate::Rete, Grezzo, Gettone, crate::FileServito, Cartella) {
    let (host_rete, _eventi, indirizzo) = host(Tempi::default());
    let cartella = Cartella::nuova("revisione-coda");
    let file = cartella.file("grande.flac", &byte_di_prova(mega * 1024 * 1024));
    let gettone = Gettone([4; 16]);
    host_rete.servi(gettone, file.clone());
    let identita = Identita::nuova().expect("chiave");
    host_rete.pari(vec![identita.pubblica()], Vec::new());
    ammetti(&host_rete, &[identita.pubblica()]);
    let grezzo = grezzo_verso(indirizzo, identita, Uso::Lettura);
    (host_rete, grezzo, gettone, file, cartella)
}

/// Le risposte a `quante` letture: quanti `Pezzo` e quanti rifiuti con quel
/// codice.
fn conta_risposte(grezzo: &mut Grezzo, quante: usize, rifiuto: &str) -> (usize, usize) {
    let (mut pezzi, mut rifiuti) = (0, 0);
    for _ in 0..quante {
        match grezzo.leggi(Duration::from_secs(60)) {
            Some(Trasporto::Pezzo { .. }) => pezzi += 1,
            Some(Trasporto::LetturaRifiutata { codice, .. }) if codice == rifiuto => rifiuti += 1,
            altro => panic!("risposta inattesa: {altro:?}"),
        }
    }
    (pezzi, rifiuti)
}

#[test]
fn chi_non_legge_le_risposte_non_fa_accumulare_piu_di_otto_mega() {
    // Dodici letture da due mega chieste senza leggere le risposte: prima
    // l'host le preparava tutte, ventiquattro mega in coda (fino a 512 MiB con
    // la coda piena). Il file poi cambia: le letture servite dopo il cambio
    // lo dicono, e sono quelle che la contropressione ha fatto aspettare.
    let (_host, mut grezzo, gettone, file, _cartella) = lettore_grezzo(24);
    for i in 0..12_u32 {
        grezzo.manda(&Trasporto::Leggi {
            lettura: i,
            gettone,
            da: u64::from(i) * DUE_MEGA,
            quanti: DUE_MEGA,
            leggera: false,
        });
    }
    std::thread::sleep(Duration::from_millis(500));
    std::fs::write(&file.percorso, byte_di_prova(24 * 1024 * 1024 - 1)).expect("riscrittura");
    let (pezzi, cambiati) = conta_risposte(&mut grezzo, 12, "insieme.fileCambiato");
    assert!(
        pezzi <= 6,
        "{pezzi} letture preparate prima di poterle mandare"
    );
    assert_eq!(pezzi + cambiati, 12);
}

#[test]
fn al_piu_due_connessioni_di_lettura_e_una_di_servizio_per_chiave() {
    let (host_rete, _eventi, indirizzo) = host(Tempi::default());
    let identita = Identita::nuova().expect("chiave");
    let testo = identita.in_testo();
    host_rete.pari(vec![identita.pubblica()], Vec::new());
    let stessa = || Identita::da_testo(&testo).expect("la stessa chiave");
    let mut prima = grezzo_verso(indirizzo, identita, Uso::Lettura);
    let _seconda = grezzo_verso(indirizzo, stessa(), Uso::Lettura);
    let _terza = grezzo_verso(indirizzo, stessa(), Uso::Lettura);
    assert_eq!(
        prima.leggi(Duration::from_secs(2)),
        Some(Trasporto::Chiudo { codice: None }),
        "la più vecchia lascia il posto"
    );
    let mut servizio = grezzo_verso(indirizzo, stessa(), Uso::Servizio);
    let _altro = grezzo_verso(indirizzo, stessa(), Uso::Servizio);
    assert_eq!(
        servizio.leggi(Duration::from_secs(2)),
        Some(Trasporto::Chiudo { codice: None })
    );
}

#[test]
fn una_terza_connessione_di_lettura_manda_via_quella_ferma_e_non_quella_che_lavora() {
    // Prima andava via la più vecchia per apertura, anche se stava mandando
    // i byte del brano che suona mentre l'altra era lì senza far niente.
    let (host_rete, _eventi, indirizzo) = host(Tempi::default());
    let cartella = Cartella::nuova("revisione-vivaio");
    let gettone = Gettone([10; 16]);
    host_rete.servi(
        gettone,
        cartella.file("grande.flac", &byte_di_prova(24 * 1024 * 1024)),
    );
    let identita = Identita::nuova().expect("chiave");
    let testo = identita.in_testo();
    host_rete.pari(vec![identita.pubblica()], Vec::new());
    ammetti(&host_rete, &[identita.pubblica()]);
    let stessa = || Identita::da_testo(&testo).expect("la stessa chiave");
    // La più vecchia lavora: dodici letture da due mega, le risposte non
    // ancora lette — chi legge sull'host aspetta posto in coda.
    let mut al_lavoro = grezzo_verso(indirizzo, identita, Uso::Lettura);
    for i in 0..12_u32 {
        al_lavoro.manda(&Trasporto::Leggi {
            lettura: i,
            gettone,
            da: u64::from(i) * DUE_MEGA,
            quanti: DUE_MEGA,
            leggera: false,
        });
    }
    std::thread::sleep(Duration::from_millis(300));
    let mut ferma = grezzo_verso(indirizzo, stessa(), Uso::Lettura);
    let _terza = grezzo_verso(indirizzo, stessa(), Uso::Lettura);
    assert_eq!(
        ferma.leggi(Duration::from_secs(2)),
        Some(Trasporto::Chiudo { codice: None }),
        "va via quella ferma"
    );
    let (pezzi, _) = conta_risposte(&mut al_lavoro, 12, "nessun rifiuto");
    assert_eq!(pezzi, 12, "quella al lavoro finisce il suo lavoro");
}

// ── 5. il JSON di un estraneo ──────────────────────────────────────────────

#[test]
fn un_json_grande_da_un_estraneo_chiude_prima_di_leggerlo() {
    let (host_rete, _eventi, indirizzo) = host(Tempi::default());
    let grande = format!(r#"{{"tipo":"dalFuturo","x":"{}"}}"#, "a".repeat(64 * 1024));
    let mut estraneo = grezzo_verso(
        indirizzo,
        Identita::nuova().expect("chiave"),
        Uso::Controllo,
    );
    estraneo
        .cifratore
        .aggiungi(Tipo::Json, grande.as_bytes())
        .expect("cifra");
    estraneo
        .cifratore
        .manda(&mut estraneo.presa)
        .expect("scrive");
    assert_eq!(
        estraneo.leggi(Duration::from_secs(2)),
        chiudo("insieme.protocollo")
    );
    // Da un fidato lo stesso messaggio è solo un tipo sconosciuto.
    let fidato = Identita::nuova().expect("chiave");
    host_rete.pari(vec![fidato.pubblica()], Vec::new());
    let mut fidato = grezzo_verso(indirizzo, fidato, Uso::Controllo);
    fidato
        .cifratore
        .aggiungi(Tipo::Json, grande.as_bytes())
        .expect("cifra");
    fidato.cifratore.manda(&mut fidato.presa).expect("scrive");
    assert_eq!(fidato.leggi(Duration::from_millis(500)), None);
}

#[test]
fn chi_diventa_fidato_mentre_l_host_aspetta_puo_mandare_subito_un_messaggio_grande() {
    // I tetti si fissavano prima dell'attesa: il primo messaggio dopo
    // l'associazione — lo `Stato`, fino a centinaia di kibibyte — trovava ancora i quattro
    // dell'estraneo, e la connessione si chiudeva con `insieme.protocollo`.
    let (host_rete, eventi, indirizzo) = host(Tempi::default());
    let identita = Identita::nuova().expect("chiave");
    let sua = identita.pubblica();
    let mut grezzo = grezzo_verso(indirizzo, identita, Uso::Controllo);
    aspetta(&eventi, ATTESA, |e| match e {
        Evento::Aperta { .. } => Some(()),
        _ => None,
    })
    .expect("aperta");
    // Il filo che legge è già fermo ad aspettare, da estraneo.
    std::thread::sleep(Duration::from_millis(200));
    host_rete.pari(vec![sua], Vec::new());
    let grande = format!(r#"{{"tipo":"dalFuturo","x":"{}"}}"#, "a".repeat(64 * 1024));
    grezzo
        .cifratore
        .aggiungi(Tipo::Json, grande.as_bytes())
        .expect("cifra");
    grezzo.cifratore.manda(&mut grezzo.presa).expect("scrive");
    assert_eq!(
        grezzo.leggi(Duration::from_millis(500)),
        None,
        "da fidato è un tipo sconosciuto, non un protocollo violato"
    );
}

#[test]
fn un_gesto_di_una_versione_piu_nuova_arriva_al_desktop_e_non_chiude() {
    // Un `Azione` nuova faceva fallire la lettura di tutto il messaggio: la
    // connessione si chiudeva con `insieme.protocollo` invece di lasciare al
    // desktop la risposta («gesto non disponibile»).
    let (host_rete, eventi, indirizzo) = host(Tempi::default());
    let identita = Identita::nuova().expect("chiave");
    host_rete.pari(vec![identita.pubblica()], Vec::new());
    let mut grezzo = grezzo_verso(indirizzo, identita, Uso::Controllo);
    grezzo
        .cifratore
        .aggiungi(
            Tipo::Json,
            br#"{"tipo":"app","messaggio":{"tipo":"comando","id":7,"azione":{"tipo":"dalFuturo","x":1}}}"#,
        )
        .expect("cifra");
    grezzo.cifratore.manda(&mut grezzo.presa).expect("scrive");
    let gesto = aspetta(&eventi, ATTESA, |e| match e {
        Evento::Ricevuto {
            messaggio: Messaggio::Comando { id, azione },
            ..
        } => Some((*id, azione.clone())),
        _ => None,
    });
    assert_eq!(gesto, Some((7, crate::messaggi::Azione::Sconosciuta)));
    assert_eq!(
        grezzo.leggi(Duration::from_millis(300)),
        None,
        "la connessione resta"
    );
}

// ── la compressione ────────────────────────────────────────────────────────

/// Un host vero e un capo grezzo fidato collegato per il controllo, con
/// l'id della connessione dalla parte dell'host.
fn host_e_grezzo_fidato() -> (crate::Rete, Grezzo, IdConnessione) {
    let (host_rete, eventi, indirizzo) = host(Tempi::default());
    let identita = Identita::nuova().expect("chiave");
    host_rete.pari(vec![identita.pubblica()], Vec::new());
    let grezzo = grezzo_verso(indirizzo, identita, Uso::Controllo);
    let id = aspetta(&eventi, ATTESA, |e| match e {
        Evento::Aperta { id, .. } => Some(*id),
        _ => None,
    })
    .expect("aperta");
    (host_rete, grezzo, id)
}

#[test]
fn lo_stato_grande_viaggia_compresso_e_i_messaggi_piccoli_no() {
    let (host_rete, mut grezzo, id) = host_e_grezzo_fidato();
    // Un esito: pochi byte, in chiaro, uguali a prima.
    let esito = Messaggio::Esito {
        id: 7,
        codice: None,
    };
    host_rete.manda(id, &esito).expect("parte");
    assert_eq!(
        grezzo.leggi_grezzo(ATTESA),
        Some((Tipo::Json, json_app(&esito)))
    );
    // Lo stato di mille voci: compresso sul filo, e torna uguale.
    let stato = stato_di_prova(971, 1);
    let json = json_app(&stato);
    host_rete.manda(id, &stato).expect("parte");
    let Some((Tipo::JsonCompresso, compresso)) = grezzo.leggi_grezzo(ATTESA) else {
        panic!("lo stato doveva viaggiare compresso");
    };
    eprintln!(
        "stato di 971 voci sul filo: {} byte compressi per {} di JSON",
        compresso.len(),
        json.len()
    );
    assert!(compresso.len() * 3 < json.len(), "{}", compresso.len());
    assert!(
        gonfia(&compresso, crate::cornice::MASSIMO_MESSAGGIO).expect("si decomprime") == json,
        "e torna uguale"
    );
}

#[test]
fn un_messaggio_compresso_da_un_estraneo_chiude_col_protocollo() {
    // Anche piccolo, e anche se decompresso starebbe nel suo tetto: da un
    // estraneo i compressi non si accettano.
    let (_host, _eventi, indirizzo) = host(Tempi::default());
    let mut estraneo = grezzo_verso(
        indirizzo,
        Identita::nuova().expect("chiave"),
        Uso::Controllo,
    );
    let battito = comprimi_al_livello(&[b' '; 9000], 1).expect("si comprime");
    estraneo.manda_grezzo(Tipo::JsonCompresso, &battito);
    assert_eq!(
        estraneo.leggi(Duration::from_secs(2)),
        chiudo("insieme.protocollo")
    );
}

#[test]
fn una_bomba_compressa_da_un_fidato_chiude_col_protocollo() {
    let (_host, mut fidato, _id) = host_e_grezzo_fidato();
    // Sedici mebibyte di spazi in qualche kibibyte: sotto il tetto del filo,
    // sedici volte quello di un JSON.
    let mut spazi = vec![b' '; 16 * crate::cornice::MASSIMO_MESSAGGIO];
    if let Some(primo) = spazi.first_mut() {
        *primo = b'{';
    }
    let bomba = comprimi_al_livello(&spazi, 9).expect("si comprime");
    drop(spazi);
    assert!(bomba.len() < 64 * 1024, "{}", bomba.len());
    fidato.manda_grezzo(Tipo::JsonCompresso, &bomba);
    assert_eq!(
        fidato.leggi(Duration::from_secs(5)),
        chiudo("insieme.protocollo")
    );
}

// ── la coda d'entrata ──────────────────────────────────────────────────────

#[test]
fn un_fidato_che_manda_di_fila_non_riempie_la_memoria_del_desktop() {
    // Reperto 02-15: ogni messaggio valido di un fidato diventava un evento,
    // letto alla velocità della rete e messo su un canale senza tetto; il
    // desktop li tratta uno alla volta, e può restare fermo secondi dentro
    // un'apertura del lettore. La coda d'uscita aveva il suo tetto, quella
    // d'entrata no.
    let (host_rete, eventi, indirizzo) = host(Tempi::default());
    let identita = Identita::nuova().expect("chiave");
    host_rete.pari(vec![identita.pubblica()], Vec::new());
    let mut grezzo = grezzo_verso(indirizzo, identita, Uso::Controllo);
    aspetta(&eventi, ATTESA, |e| match e {
        Evento::Aperta { .. } => Some(()),
        _ => None,
    })
    .expect("aperta");
    let oltre = 64;
    let chiedi = json_app(&Messaggio::Chiedi);
    for _ in 0..crate::collegamento::CODA_ENTRATA + oltre {
        grezzo.manda_grezzo(Tipo::Json, &chiedi);
    }
    // Il desktop è fermo: gli eventi arrivati restano in mano sua.
    let mut in_mano = Vec::new();
    let fine = Instant::now() + Duration::from_secs(1);
    while let Ok(evento) = eventi.recv_timeout(fine.saturating_duration_since(Instant::now())) {
        in_mano.push(evento);
    }
    let fermi = in_mano
        .iter()
        .filter(|e| matches!(e, Evento::Ricevuto { .. }))
        .count();
    assert_eq!(
        fermi,
        crate::collegamento::CODA_ENTRATA,
        "al più tanti messaggi aspettano il desktop"
    );
    // Il desktop li tratta e li lascia andare: gli altri arrivano, nessuno
    // perso, e la connessione resta aperta.
    drop(in_mano);
    let mut dopo = 0;
    while dopo < oltre {
        match eventi.recv_timeout(ATTESA) {
            Ok(Evento::Ricevuto { .. }) => dopo += 1,
            Ok(Evento::Chiusa { codice, .. }) => panic!("chiusa: {codice:?}"),
            Ok(_) => {}
            Err(_) => break,
        }
    }
    assert_eq!(dopo, oltre, "gli altri aspettavano nel TCP, non sono persi");
}

#[test]
fn chi_esce_dai_fidati_mentre_aspetta_un_posto_non_consegna_niente() {
    // Un messaggio controllato da fidato può aspettare il desktop quanto il
    // desktop resta fermo: se intanto la chiave esce dai fidati («Dimentica»
    // dal collegamento), quando il posto si libera non deve arrivare come se
    // niente fosse. Una chiave tolta torna estranea dal messaggio dopo.
    let (host_rete, eventi, indirizzo) = host(Tempi::default());
    let identita = Identita::nuova().expect("chiave");
    host_rete.pari(vec![identita.pubblica()], Vec::new());
    let mut grezzo = grezzo_verso(indirizzo, identita, Uso::Controllo);
    let id = aspetta(&eventi, ATTESA, |e| match e {
        Evento::Aperta { id, .. } => Some(*id),
        _ => None,
    })
    .expect("aperta");
    let chiedi = json_app(&Messaggio::Chiedi);
    for _ in 0..=crate::collegamento::CODA_ENTRATA {
        grezzo.manda_grezzo(Tipo::Json, &chiedi);
    }
    let in_mano: Vec<Evento> = (0..crate::collegamento::CODA_ENTRATA)
        .map(|_| eventi.recv_timeout(ATTESA).expect("ricevuto"))
        .collect();
    assert!(in_mano.iter().all(|e| matches!(e, Evento::Ricevuto { .. })));
    // L'ultimo è già controllato, e aspetta un posto.
    std::thread::sleep(Duration::from_millis(200));
    host_rete.pari(Vec::new(), Vec::new());
    drop(in_mano);
    let dopo = aspetta(&eventi, ATTESA, |e| match e {
        Evento::Ricevuto { .. } => Some(Err(())),
        Evento::Chiusa { id: chiusa, codice } if *chiusa == id => Some(Ok(*codice)),
        _ => None,
    });
    assert_eq!(
        dopo,
        Some(Ok(Some(ErrorCodeKind::InsiemeNonAssociato))),
        "niente messaggio, e la connessione si chiude"
    );
    assert_eq!(grezzo.leggi(ATTESA), chiudo("insieme.nonAssociato"));
}

#[test]
fn degli_stati_in_coda_parte_solo_l_ultimo() {
    // Il grezzo non legge: chi scrive sull'host resta fermo sui primi
    // comandi, grandi e incomprimibili, e dietro di loro si mettono in coda
    // tre stati e un esito. Parte solo il terzo stato, e l'esito dopo di lui.
    let (host_rete, mut grezzo, id) = host_e_grezzo_fidato();
    let a_caso = |seme: usize| {
        (0..8)
            .map(|k| {
                blake3::hash(format!("{seme}-{k}").as_bytes())
                    .to_hex()
                    .to_string()
            })
            .collect::<String>()
    };
    let Messaggio::Stato(stato) = stato_di_prova(200, 0) else {
        panic!("uno stato");
    };
    let voci = stato
        .coda
        .into_iter()
        .enumerate()
        .map(|(i, mut voce)| {
            voce.titolo = a_caso(i * 3);
            voce.artista = a_caso(i * 3 + 1);
            voce.album = a_caso(i * 3 + 2);
            voce
        })
        .collect();
    let riempitivo = Messaggio::Comando {
        id: 0,
        azione: crate::messaggi::Azione::Aggiungi {
            voci,
            dove: crate::messaggi::Dove::InFondo,
            suona: false,
        },
    };
    const RIEMPITIVI: usize = 12;
    for _ in 0..RIEMPITIVI {
        host_rete.manda(id, &riempitivo).expect("parte");
    }
    for versione in 1..=3 {
        host_rete
            .manda(id, &stato_di_prova(50, versione))
            .expect("parte");
    }
    host_rete
        .manda(
            id,
            &Messaggio::Esito {
                id: 9,
                codice: None,
            },
        )
        .expect("parte");
    let mut arrivati = Vec::new();
    loop {
        match grezzo.leggi(Duration::from_secs(10)) {
            Some(Trasporto::App {
                messaggio: Messaggio::Comando { .. },
            }) => arrivati.push("comando".to_owned()),
            Some(Trasporto::App {
                messaggio: Messaggio::Stato(stato),
            }) => arrivati.push(format!("stato {}", stato.versione)),
            Some(Trasporto::App {
                messaggio: Messaggio::Esito { .. },
            }) => {
                arrivati.push("esito".to_owned());
                break;
            }
            altro => panic!("inatteso: {altro:?} dopo {arrivati:?}"),
        }
    }
    let dopo: Vec<&str> = arrivati
        .iter()
        .skip(RIEMPITIVI)
        .map(String::as_str)
        .collect();
    assert_eq!(dopo, ["stato 3", "esito"], "{arrivati:?}");
}

// ── 6. la scoperta ─────────────────────────────────────────────────────────

#[test]
fn la_scoperta_non_ripete_lo_stesso_host_nello_stesso_giro() {
    let (_host, _eventi, indirizzo) = host(Tempi::default());
    let (membro, eventi) = vera(Tempi::default());
    membro.cerca(&[indirizzo, indirizzo, indirizzo]);
    let mut trovati = 0;
    let fine = Instant::now() + Duration::from_millis(800);
    while let Ok(evento) = eventi.recv_timeout(fine.saturating_duration_since(Instant::now())) {
        if matches!(evento, Evento::Trovato { .. }) {
            trovati += 1;
        }
    }
    assert_eq!(trovati, 1);
}

// ── 7. la revoca e i dati già in coda ──────────────────────────────────────

#[test]
fn la_revoca_ferma_anche_i_dati_gia_in_coda() {
    let (host_rete, mut grezzo, gettone, _file, _cartella) = lettore_grezzo(16);
    for i in 0..8_u32 {
        grezzo.manda(&Trasporto::Leggi {
            lettura: i,
            gettone,
            da: u64::from(i) * DUE_MEGA,
            quanti: DUE_MEGA,
            leggera: false,
        });
    }
    std::thread::sleep(Duration::from_millis(500));
    host_rete.revoca(&gettone);
    let (pezzi, scaduti) = conta_risposte(&mut grezzo, 8, "insieme.gettoneScaduto");
    assert!(
        pezzi <= 2,
        "{pezzi} letture consegnate dopo la revoca (solo quella già sul filo può)"
    );
    assert_eq!(pezzi + scaduti, 8);
}

// ── 8. i ruoli dell'associazione ───────────────────────────────────────────

#[test]
fn chi_ospita_non_chiede_l_associazione() {
    let (host_rete, eventi_host, indirizzo) = host(Tempi::default());
    let (membro, eventi) = vera(Tempi::default());
    aperta(&membro, &eventi, indirizzo);
    let dall_host = aspetta(&eventi_host, ATTESA, |e| match e {
        Evento::Aperta { id, .. } => Some(*id),
        _ => None,
    })
    .expect("aperta sull'host");
    assert!(host_rete.associa(dall_host).is_err());
}

#[test]
fn un_impegno_da_chi_ospita_chiude_la_connessione() {
    let ascolto = TcpListener::bind((std::net::Ipv4Addr::LOCALHOST, 0)).expect("ascolto");
    let indirizzo = ascolto.local_addr().expect("indirizzo");
    let (membro, _eventi) = vera(Tempi::default());
    let _id = membro.collega(indirizzo);
    let (presa, _) = ascolto.accept().expect("accetta");
    let (mut grezzo, _) = Grezzo::stringi(presa, false, VERSIONE, Uso::Controllo);
    grezzo.manda(&Trasporto::Impegno {
        impegno: Byte32([1; 32]),
    });
    assert_eq!(
        grezzo.leggi(Duration::from_secs(2)),
        chiudo("insieme.protocollo")
    );
}

// ── 9. chi può leggere ─────────────────────────────────────────────────────

#[test]
fn un_fidato_che_non_e_nella_sessione_non_legge() {
    let (host_rete, _eventi, indirizzo) = host(Tempi::default());
    let (membro, _eventi_membro) = vera(Tempi::default());
    let cartella = Cartella::nuova("revisione-ammessi");
    let gettone = Gettone([5; 16]);
    host_rete.servi(gettone, cartella.file("a.flac", &byte_di_prova(100)));
    host_rete.pari(vec![membro.pubblica()], Vec::new());
    let err = membro
        .lettore(Dove::Lan(indirizzo), host_rete.pubblica())
        .pezzo(&gettone, 0, 10, None)
        .expect_err("fidato ma fuori dalla sessione");
    assert_eq!(err.code().kind().code(), "insieme.gettoneScaduto");
}

// ── 10. le stampe di prova ─────────────────────────────────────────────────

#[test]
fn le_stampe_di_prova_non_mostrano_nomi_indirizzi_titoli_e_codici() {
    let aperta = Evento::Aperta {
        id: IdConnessione(1),
        pari: ChiavePubblica([7; 32]),
        nome: "PC di Anna".to_owned(),
        ospita: true,
        in_entrata: false,
        dove: Dove::Lan("192.168.1.20:47811".parse().expect("indirizzo")),
    };
    let stampa = format!("{aperta:?}");
    assert!(
        !stampa.contains("Anna") && !stampa.contains("192.168"),
        "{stampa}"
    );
    let codice = Evento::Codice {
        id: IdConnessione(1),
        codice: "4821".to_owned(),
    };
    assert!(!format!("{codice:?}").contains("4821"));
    let trovato = Evento::Trovato {
        indirizzo: "10.0.0.7:47811".parse().expect("indirizzo"),
        impronta: ChiavePubblica([7; 32]).impronta(),
    };
    assert!(!format!("{trovato:?}").contains("10.0.0.7"));
    let stato: Messaggio = serde_json::from_str(
        r#"{"tipo":"stato","versione":1,"persone":[{"membro":0,"nome":"Marco"}],
            "coda":[{"uid":1,"di":0,"titolo":"Titolo segreto","artista":"Interprete segreto",
            "album":"Album segreto","durataMs":1,"numero":null,"anno":null,"copertina":null,
            "sorgente":{"tipo":"catalogo","riferimento":"catalogo:segreto"},
            "replaygainDb":null,"picco":null,
            "copia":{"unc":"\\\\nas\\segreta\\a.flac","dimensione":1,"modificatoMs":1,
            "improntaRapida":"ab","chiaveContenuto":null}}],
            "corrente":1,"inPausa":false,"ripeti":"no"}"#,
    )
    .expect("uno stato");
    let stampa = format!("{stato:?}");
    for segreto in ["Marco", "segret"] {
        assert!(!stampa.contains(segreto), "{segreto} in {stampa}");
    }
}

/// Le chiavi ammesse a leggere. Prima della correzione non c'era: chi era
/// fidato leggeva.
fn ammetti(rete: &crate::Rete, chiavi: &[ChiavePubblica]) {
    rete.ammessi(chiavi.to_vec());
}

// ── le prove che prima non compilavano ─────────────────────────────────────

#[test]
fn un_estraneo_che_non_si_associa_non_resta_per_sempre_e_un_fidato_si() {
    let tempi = Tempi {
        vita_estraneo: Duration::from_millis(400),
        ..Tempi::default()
    };
    let (host_rete, _eventi, indirizzo) = host(tempi);
    let fidato = Identita::nuova().expect("chiave");
    host_rete.pari(vec![fidato.pubblica()], Vec::new());
    let mut estraneo = grezzo_verso(
        indirizzo,
        Identita::nuova().expect("chiave"),
        Uso::Controllo,
    );
    let mut amico = grezzo_verso(indirizzo, fidato, Uso::Controllo);
    // Tutti e due battono; solo il battito, niente associazione.
    let inizio = Instant::now();
    let mut chiuso = None;
    while inizio.elapsed() < Duration::from_secs(2) && chiuso.is_none() {
        estraneo.manda(&Trasporto::Battito);
        amico.manda(&Trasporto::Battito);
        chiuso = estraneo.leggi(Duration::from_millis(100));
    }
    // Col suo perché, dalla revisione del 26 ottobre: prima arrivava senza, e
    // non si distingueva da un host che smette di ospitare.
    assert_eq!(chiuso, chiudo("insieme.estraneoScaduto"));
    assert!(inizio.elapsed() < Duration::from_secs(2));
    amico.manda(&Trasporto::Battito);
    assert_eq!(
        amico.leggi(Duration::from_millis(300)),
        None,
        "il fidato resta"
    );
}

#[test]
fn collega_atteso_chiude_se_la_chiave_non_ha_l_impronta_annunciata() {
    let (host_rete, _eventi, indirizzo) = host(Tempi::default());
    let (membro, eventi) = vera(Tempi::default());
    let giusta = membro.collega_atteso(Dove::Lan(indirizzo), host_rete.pubblica().impronta());
    let esito = aspetta(&eventi, ATTESA, |e| match e {
        Evento::Aperta { id, .. } if *id == giusta => Some(Ok(())),
        Evento::Chiusa { id, codice } if *id == giusta => Some(Err(*codice)),
        _ => None,
    });
    assert_eq!(esito, Some(Ok(())));
    // Una risposta alla scoperta falsa: l'impronta di un altro.
    let altra = Identita::nuova().expect("chiave").pubblica().impronta();
    let sbagliata = membro.collega_atteso(Dove::Lan(indirizzo), altra);
    let esito = aspetta(&eventi, ATTESA, |e| match e {
        Evento::Aperta { id, .. } if *id == sbagliata => Some(Ok(())),
        Evento::Chiusa { id, codice } if *id == sbagliata => Some(Err(*codice)),
        _ => None,
    });
    assert_eq!(
        esito,
        Some(Err(Some(ErrorCodeKind::InsiemeIrraggiungibile)))
    );
}

#[test]
fn gli_ammessi_leggono_e_chi_esce_dalla_sessione_smette() {
    let (host_rete, _eventi, indirizzo) = host(Tempi::default());
    let (membro, _eventi_membro) = vera(Tempi::default());
    let cartella = Cartella::nuova("revisione-ammessi-si");
    let contenuto = byte_di_prova(100);
    let gettone = Gettone([6; 16]);
    host_rete.servi(gettone, cartella.file("a.flac", &contenuto));
    host_rete.pari(vec![membro.pubblica()], Vec::new());
    host_rete.ammessi(vec![membro.pubblica()]);
    let lettore = membro.lettore(Dove::Lan(indirizzo), host_rete.pubblica());
    let (byte, _) = lettore.pezzo(&gettone, 0, 100, None).expect("ammesso");
    assert_eq!(byte, contenuto);
    host_rete.ammessi(Vec::new());
    let err = lettore
        .pezzo(&gettone, 0, 100, None)
        .expect_err("uscito dalla sessione");
    assert_eq!(err.code().kind().code(), "insieme.gettoneScaduto");
}

#[test]
fn offri_riapre_la_connessione_di_servizio_dopo_una_caduta() {
    // Revisione «dusk»: la riapertura da sola della connessione di servizio
    // (fase 2, `Rete::offri`) non aveva prove, e i suoi guasti non lasciano
    // traccia sul membro. Anna serve un brano suo; l'host lo legge per sé.
    let (host_rete, _eventi_host, indirizzo) = host(Tempi::default());
    let identita = Identita::nuova().expect("chiave");
    let testo = identita.in_testo();
    let (anna, eventi_anna) = crate::Rete::avvia_con(
        crate::Impostazioni {
            identita,
            nome: "anna".to_owned(),
            lega: std::net::IpAddr::V4(std::net::Ipv4Addr::LOCALHOST),
            porta: 0,
            adesso_ns: crate::prove_grezze::adesso_ns,
        },
        Tempi::default(),
    )
    .expect("parte");
    let con_la_chiave_di_anna = || Identita::da_testo(&testo).expect("la stessa chiave");
    host_rete.pari(vec![anna.pubblica()], Vec::new());
    anna.pari(vec![host_rete.pubblica()], Vec::new());
    let cartella = Cartella::nuova("revisione-offri");
    let contenuto = byte_di_prova(100);
    let gettone = Gettone([11; 16]);
    anna.servi(gettone, cartella.file("di-anna.flac", &contenuto));
    assert!(host_rete.inoltra(gettone, anna.pubblica()));
    // La lettura dell'host passa dalla connessione di servizio di Anna: si
    // riprova finché c'è, entro `entro`.
    let legge_entro = |entro: Duration| {
        let fine = Instant::now() + entro;
        loop {
            match host_rete.lettore_locale().pezzo(&gettone, 0, 100, None) {
                Ok((byte, _)) => return byte == contenuto,
                Err(_) if Instant::now() < fine => std::thread::sleep(Duration::from_millis(20)),
                Err(_) => return false,
            }
        }
    };
    let controllo = aperta(&anna, &eventi_anna, indirizzo);
    anna.offri(Dove::Lan(indirizzo), host_rete.pubblica());
    assert!(legge_entro(ATTESA), "la prima connessione di servizio");

    // Un'altra connessione di servizio con la chiave di Anna manda via
    // quella vera (una per chiave). Il filo di `offri` se ne accorge, e dopo
    // un secondo si ricollega: è la sua a mandare via l'intrusa.
    let mut intrusa = grezzo_verso(indirizzo, con_la_chiave_di_anna(), Uso::Servizio);
    assert_eq!(
        intrusa.leggi(ATTESA),
        Some(Trasporto::Chiudo { codice: None }),
        "offri si è ricollegata da sola"
    );
    drop(intrusa);
    assert!(legge_entro(ATTESA), "l'host legge di nuovo");

    // Senza il controllo il filo esce, e non si ricollega più.
    anna.chiudi(controllo, None);
    let mut seconda = grezzo_verso(indirizzo, con_la_chiave_di_anna(), Uso::Servizio);
    assert_eq!(
        seconda.leggi(Duration::from_secs(3)),
        None,
        "senza la connessione di controllo, offri non si ricollega"
    );
    drop(seconda);

    // Col controllo di nuovo aperto, una nuova `offri` riparte: il filo di
    // prima, uscendo, ha tolto la sua offerta.
    aperta(&anna, &eventi_anna, indirizzo);
    anna.offri(Dove::Lan(indirizzo), host_rete.pubblica());
    assert!(legge_entro(ATTESA), "una nuova offri riapre la connessione");
}

#[test]
fn inoltra_dice_se_il_gettone_era_libero() {
    let (host_rete, _eventi, _indirizzo) = host(Tempi::default());
    let cartella = Cartella::nuova("revisione-inoltra");
    let (mio, suo) = (Gettone([7; 16]), Gettone([8; 16]));
    host_rete.servi(mio, cartella.file("a.flac", &byte_di_prova(10)));
    let (anna, bruno) = (
        Identita::nuova().expect("chiave").pubblica(),
        Identita::nuova().expect("chiave").pubblica(),
    );
    assert!(
        !host_rete.inoltra(mio, anna),
        "il gettone di un file dell'host"
    );
    assert!(host_rete.inoltra(suo, anna));
    assert!(host_rete.inoltra(suo, anna), "lo stesso, di nuovo");
    assert!(
        !host_rete.inoltra(suo, bruno),
        "il gettone di un altro membro"
    );
}

// ── 11. il sì di chi ospita (02-14, R26-2, R26-3) ──────────────────────────

/// La richiesta d'associazione sull'host, cioè la riga che aspetta «Mostra
/// il codice»: l'id della sua connessione.
fn riga(eventi_host: &std::sync::mpsc::Receiver<Evento>) -> Option<IdConnessione> {
    aspetta(eventi_host, Duration::from_secs(2), |e| match e {
        Evento::AssociazioneChiesta { id } => Some(*id),
        _ => None,
    })
}

/// Un impegno qualunque, da un capo grezzo verso `host`.
fn impegno_verso(grezzo: &mut Grezzo, host: &ChiavePubblica) {
    let sua = grezzo.identita.pubblica();
    grezzo.manda(&Trasporto::Impegno {
        impegno: Byte32(crate::codice::impegno(&[1; 32], &sua, host)),
    });
}

#[test]
fn un_impegno_senza_il_si_di_chi_ospita_non_manda_il_nonce_e_non_conta() {
    // 02-14: chi ospita mandava il nonce appena arrivava l'impegno di chiunque
    // fosse collegato, e al codice il dialogo si apriva da solo davanti a lui.
    // Adesso il nonce parte solo dal clic su «Mostra il codice».
    let (host_rete, eventi_host, indirizzo) = host(Tempi::default());
    let mut primo = grezzo_verso(
        indirizzo,
        Identita::nuova().expect("chiave"),
        Uso::Controllo,
    );
    impegno_verso(&mut primo, &host_rete.pubblica());
    let sua = riga(&eventi_host).expect("la riga sull'host");
    assert!(
        !matches!(
            primo.leggi(Duration::from_millis(500)),
            Some(Trasporto::Nonce { .. })
        ),
        "il nonce è partito senza il sì di chi ospita"
    );
    host_rete.accetta_associazione(sua);
    assert!(
        matches!(primo.leggi(ATTESA), Some(Trasporto::Nonce { .. })),
        "dal clic in poi, come sempre"
    );
    drop(primo);
    aspetta(&eventi_host, ATTESA, |e| match e {
        Evento::Chiusa { id, .. } if *id == sua => Some(()),
        _ => None,
    })
    .expect("chiusa sull'host");

    // Il no alla riga: si chiude prima del nonce, con «nessuna risposta, o la
    // risposta è stata no», e quella chiave non fa comparire altre righe.
    let chiave = Identita::nuova().expect("chiave");
    let testo = chiave.in_testo();
    let mut secondo = grezzo_verso(indirizzo, chiave, Uso::Controllo);
    impegno_verso(&mut secondo, &host_rete.pubblica());
    let sua = riga(&eventi_host).expect("la seconda riga");
    host_rete.conferma_codice(sua, false);
    assert_eq!(secondo.leggi(ATTESA), chiudo("insieme.rifiutato"));
    drop(secondo);
    let mut di_nuovo = grezzo_verso(
        indirizzo,
        Identita::da_testo(&testo).expect("la stessa chiave"),
        Uso::Controllo,
    );
    impegno_verso(&mut di_nuovo, &host_rete.pubblica());
    assert_eq!(di_nuovo.leggi(ATTESA), chiudo("insieme.rifiutato"));
    assert!(
        riga(&eventi_host).is_none(),
        "dopo un no, la stessa chiave non fa comparire altre righe"
    );
}

#[test]
fn dieci_impegni_abbandonati_di_un_estraneo_non_bloccano_un_associazione_vera() {
    // Reperto R26-2: quattro chiavi estranee mandano l'impegno e chiudono,
    // dieci volte, in meno di un secondo e senza che sull'host compaia
    // niente. Il conto partiva dall'impegno, e per dieci minuti ogni PC vero
    // che premeva «Associa» leggeva «troppi tentativi».
    let (host_rete, eventi_host, indirizzo) = host(Tempi::default());
    let chiavi: Vec<_> = (0..4)
        .map(|_| Identita::nuova().expect("chiave").in_testo())
        .collect();
    for n in 0..crate::codice::IN_TUTTO {
        let identita = Identita::da_testo(&chiavi[n % chiavi.len()]).expect("la stessa chiave");
        let mut estraneo = grezzo_verso(indirizzo, identita, Uso::Controllo);
        impegno_verso(&mut estraneo, &host_rete.pubblica());
        let sua = riga(&eventi_host).expect("la riga");
        drop(estraneo);
        aspetta(&eventi_host, ATTESA, |e| match e {
            Evento::Chiusa { id, .. } if *id == sua => Some(()),
            _ => None,
        })
        .expect("chiusa sull'host");
    }
    let (membro, eventi) = vera(Tempi::default());
    let id = aperta(&membro, &eventi, indirizzo);
    membro.associa(id).expect("da chi chiede parte");
    let sua = riga(&eventi_host).expect("la riga del PC vero");
    host_rete.accetta_associazione(sua);
    let esito = aspetta(&eventi, ATTESA, |e| match e {
        Evento::Codice { id: suo, .. } if *suo == id => Some(Ok(())),
        Evento::Chiusa { id: suo, codice } if *suo == id => Some(Err(codice.map(|k| k.code()))),
        _ => None,
    });
    assert_eq!(esito, Some(Ok(())), "il codice arriva");
    assert!(
        aspetta(&eventi_host, ATTESA, |e| match e {
            Evento::Codice { id, .. } if *id == sua => Some(()),
            _ => None,
        })
        .is_some(),
        "anche sull'host"
    );
}

#[test]
fn annullare_mentre_si_aspetta_il_nonce_chiude_subito_e_non_conta() {
    // Reperto R26-3: chi ha chiesto preme «Annulla» prima del nonce — un host
    // che non lo manda, o adesso uno dove nessuno ha ancora premuto «Mostra
    // il codice». Non succedeva niente fino alla scadenza di due minuti.
    let ascolto = TcpListener::bind((std::net::Ipv4Addr::LOCALHOST, 0)).expect("ascolto");
    let indirizzo = ascolto.local_addr().expect("indirizzo");
    let (membro, eventi) = vera(Tempi::default());
    for giro in 0..=crate::codice::PER_CHIAVE {
        let id = membro.collega(indirizzo);
        let (presa, _) = ascolto.accept().expect("accetta");
        let (mut host_grezzo, _) = Grezzo::stringi(presa, false, VERSIONE, Uso::Controllo);
        aspetta(&eventi, ATTESA, |e| match e {
            Evento::Aperta { id: aperta, .. } if *aperta == id => Some(()),
            _ => None,
        })
        .expect("aperta");
        membro
            .associa(id)
            .unwrap_or_else(|e| panic!("al giro {giro}: {}", e.code().kind().code()));
        assert!(matches!(
            host_grezzo.leggi(ATTESA),
            Some(Trasporto::Impegno { .. })
        ));
        membro.conferma_codice(id, false);
        let chiusa = aspetta(&eventi, Duration::from_secs(1), |e| match e {
            Evento::Chiusa { id: chiusa, codice } if *chiusa == id => Some(*codice),
            _ => None,
        });
        assert!(
            chiusa.is_some(),
            "al giro {giro} l'annullo non ha chiuso entro un secondo"
        );
    }
}
