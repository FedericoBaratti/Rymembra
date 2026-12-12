//! Quanta musica si tiene in memoria davanti al cursore, per i brani che
//! arrivano dalla rete e sono di chi ascolta.
//!
//! # Per chi vale
//!
//! Per i brani di un altro dispositivo di chi ascolta — le righe della libreria
//! unica, le voci di «Ascolta insieme» — e per le cartelle cloud. **Non** per i
//! cataloghi di solo ascolto: lì il tetto è quello di sempre, due finestre, e
//! lo fissa `rymembra_net::flusso::Politica::catalogo` senza passare di qui.
//!
//! # Che cosa si tiene, e dove
//!
//! Solo in memoria, e solo finché il brano serve: chiuso il brano — finito,
//! saltato, fermato — non ne resta niente. Nessun file: il cloud ha già la sua
//! cache su disco, con le sue regole, e questa non la sostituisce né la
//! duplica.
//!
//! # Le due manopole, e il tetto che non è una manopola
//!
//! Chi ascolta sceglie se il buffer si adatta alla rete (**automatico**, di
//! serie) e quanti secondi di musica tenere al più. Il tetto di memoria invece
//! non si sceglie: vince sempre, ed è più basso sul telefono.

use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};

use rymembra_app::playback::{TAMPONE_DI_SERIE_S, TAMPONE_MASSIMO_S, TAMPONE_MINIMO_S};
use rymembra_net::flusso::{Ampiezza, Politica};

use super::misure::Percorso;

/// Il tetto di memoria per un brano, sul computer.
///
/// Quarantotto megabyte: un minuto di un FLAC a 24 bit e 96 kHz, cinque di uno
/// da CD. Di brani in memoria ce ne sono al più due — quello che suona e
/// quello in canna, che finché non suona tiene solo la testa.
const TETTO_COMPUTER: u64 = 48 * 1024 * 1024;

/// Il tetto di memoria per un brano, sul telefono: un terzo. Android chiude
/// per prime le applicazioni che ne tengono tanta, e una musica che si ferma
/// perché il sistema ha chiuso il lettore è peggio di una con dieci secondi di
/// buffer in meno.
const TETTO_TELEFONO: u64 = 16 * 1024 * 1024;

/// La scelta di chi ascolta, tenuta in memoria: la legge chi apre un brano,
/// che non ha la libreria in mano e non deve aspettarla.
static AUTOMATICO: AtomicBool = AtomicBool::new(true);
static MASSIMO_S: AtomicU32 = AtomicU32::new(TAMPONE_DI_SERIE_S);

/// La scelta di chi ascolta.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Tampone {
    /// Il buffer si adatta alla rete.
    pub(crate) automatico: bool,
    /// Quanti secondi di musica tenere davanti, al più.
    pub(crate) massimo_s: u32,
}

impl Default for Tampone {
    fn default() -> Self {
        Self {
            automatico: true,
            massimo_s: TAMPONE_DI_SERIE_S,
        }
    }
}

/// La scelta di adesso.
pub(crate) fn di_adesso() -> Tampone {
    Tampone {
        automatico: AUTOMATICO.load(Ordering::Relaxed),
        massimo_s: MASSIMO_S.load(Ordering::Relaxed),
    }
}

/// Cambia la scelta: vale dal prossimo brano che si apre.
pub(crate) fn scegli(tampone: Tampone) {
    AUTOMATICO.store(tampone.automatico, Ordering::Relaxed);
    MASSIMO_S.store(
        tampone.massimo_s.clamp(TAMPONE_MINIMO_S, TAMPONE_MASSIMO_S),
        Ordering::Relaxed,
    );
}

/// Il tetto di memoria di questa piattaforma.
const fn tetto() -> u64 {
    if cfg!(target_os = "android") {
        TETTO_TELEFONO
    } else {
        TETTO_COMPUTER
    }
}

/// La politica con cui si legge un brano di `percorso`, lungo `durata_ms`.
///
/// # Quante richieste insieme, e quanto grandi
///
/// - **Un altro dispositivo**: due insieme, da un mebibyte. I byte si usano
///   mentre arrivano (`Nodo::leggi_a_tratti`), quindi una lettura grande non
///   fa aspettare il primo suono; e con due in volo la seconda è già partita
///   quando la prima finisce, e il tubo non resta vuoto per un giro di andata
///   e ritorno a ogni lettura. Chi serve ne regge otto per dispositivo, e
///   rilegge la libreria e riapre il file una volta a lettura: quattro volte
///   meno che a blocchi da un quarto di mebibyte.
///
///   Un mebibyte **finché la linea lo porta in un secondo**, cioè da circa
///   8 Mbit/s in su. Su una linea più lenta ogni richiesta chiede un secondo
///   di linea, e mai meno di 64 KiB (`Ampiezza::alla_linea`). La connessione verso l'altro dispositivo è una
///   sola, e porta anche il brano dopo, i salti e il catalogo: col relay
///   pubblico a mezzo megabit, due richieste da un mebibyte erano mezzo minuto
///   di coda davanti a ognuno di loro.
/// - **«Ascolta insieme»**: una. Le connessioni di lettura verso chi ospita
///   sono due in tutto — una per il brano che suona, una per quello in canna —
///   e più di una richiesta resterebbe in fila sulla stessa. Qui un blocco
///   arriva **tutto insieme**, non a tratti: per questo sono più piccoli, e il
///   primo è un ottavo di mebibyte e non meno. Con la metà, misurato su una
///   linea da 120 ms e 8 Mbit/s, un FLAC da CD partiva 60 ms prima e restava
///   a secco per 56 ms aspettando il secondo blocco: il primo non conteneva
///   abbastanza musica per coprire il viaggio dell'altro.
/// - **Il cloud**: due, da un mebibyte, coi byte usati mentre arrivano. Sono
///   richieste a un servizio con i suoi limiti di frequenza: poche, e grandi —
///   un FLAC da CD ne fa una ogni sette secondi. `in_fila` vale per i servizi
///   che servono una lettura alla volta (un WebDAV che ignora `Range`): lì due
///   insieme si metterebbero in coda l'una dietro l'altra, e una fuori ordine
///   farebbe ripartire il file dall'inizio.
///
/// La prima richiesta dopo l'apertura e dopo ogni salto è più piccola, un
/// quarto di mebibyte come è sempre stata: è tutto quel che un brano aperto
/// **in canna** scarica finché non suona, e se il decodificatore riparte
/// altrove — succede, mentre cerca un punto — è quella che si lascia a metà.
pub(super) fn politica(percorso: Percorso, durata_ms: u64, in_fila: bool) -> Politica {
    let Tampone {
        automatico,
        massimo_s,
    } = di_adesso();
    // Solo verso un altro dispositivo i blocchi si stringono alla linea. In
    // «Ascolta insieme» un blocco arriva tutto insieme, e la linea non si
    // misura; al cloud servono richieste poche e grandi.
    let (in_volo, primo_blocco, blocco, alla_linea) = match percorso {
        Percorso::Dispositivo => (2, 256 * 1024, 1024 * 1024, true),
        Percorso::Insieme => (1, 128 * 1024, 256 * 1024, false),
        Percorso::Nuvola if in_fila => (1, 256 * 1024, 1024 * 1024, false),
        Percorso::Nuvola => (2, 256 * 1024, 1024 * 1024, false),
        // I cataloghi non passano di qui: chi lo chiedesse per sbaglio riceve
        // la politica stretta, mai una più larga.
        Percorso::Catalogo => return Politica::catalogo(),
    };
    Politica::ampia(Ampiezza {
        in_volo,
        automatico,
        massimo_s,
        tetto_byte: tetto(),
        durata_ms,
        primo_blocco,
        blocco,
        alla_linea,
    })
}

#[cfg(test)]
mod prove {
    use super::*;

    #[test]
    fn un_catalogo_resta_stretto_qualunque_cosa_si_scelga() {
        assert_eq!(
            politica(Percorso::Catalogo, 240_000, false),
            Politica::catalogo()
        );
    }

    #[test]
    fn i_brani_propri_hanno_una_politica_ampia() {
        for percorso in [Percorso::Dispositivo, Percorso::Insieme, Percorso::Nuvola] {
            assert_ne!(
                politica(percorso, 240_000, false),
                Politica::catalogo(),
                "{percorso:?}"
            );
        }
        assert_ne!(
            politica(Percorso::Nuvola, 240_000, true),
            politica(Percorso::Nuvola, 240_000, false),
            "un servizio che serve in fila riceve una richiesta alla volta"
        );
    }
}
