//! Quel che le build di prova scrivono in più nel diario.
//!
//! # Perché
//!
//! Il diario di un APK di prova ha detto molto — l'analisi che girava a
//! batteria, l'uscita che faceva su e giù — ma non due cose che servivano: chi
//! scaldava il telefono, minuto per minuto, e perché il collegamento con il PC
//! perdeva la strada diretta dopo diciassette secondi e restava sul relay. Il
//! diario di rilascio non le dice apposta: è fatto per essere spedito da
//! chiunque, e quel che costa e quel che rivela va pesato riga per riga. Una
//! build di prova la fa girare chi sviluppa, ed è lì che servono.
//!
//! Questo modulo esiste solo con `debug_assertions` (`lib.rs` lo dichiara
//! così): in rilascio non c'è, e niente di quel che fa arriva a chi ascolta.
//!
//! # Cosa aggiunge
//!
//! - **Il battito di salute** ([`battito`]): una riga `[salute]` al minuto —
//!   processore del processo e dei fili più affamati, memoria, batteria,
//!   temperatura e stato termico del telefono, schermo, Doze, rete, se la
//!   musica suona, e da dove passa il collegamento con ogni dispositivo.
//! - **Gli eventi del collegamento** ([`collegamento`]): quel che iroh dice di
//!   connessioni, strade, hole punching e relay, nelle righe `[iroh]`.
//!
//! # Cosa non ci finisce
//!
//! Le stesse regole del diario: nessun titolo, nessun percorso, nessun nome.
//! In più, qui, gli indirizzi pubblici e le chiavi dei dispositivi diventano
//! un'etichetta che vale solo per questa sessione (`#3f2a`): due righe che
//! parlano dello stesso indirizzo si riconoscono, l'indirizzo no. Gli
//! indirizzi di casa — `192.168.…`, `10.…`, `fe80::…` — restano scritti: fuori
//! da casa non dicono niente, e dentro sono proprio la risposta che si cerca
//! (quale scheda di rete del PC il telefono stava usando).

mod battito;
mod collegamento;

pub(crate) use battito::avvia as avvia_il_battito;
pub(crate) use collegamento::installa as ascolta_il_collegamento;
