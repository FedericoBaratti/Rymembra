//! Gli eventi del collegamento nel diario: le righe `[iroh]`. Vedi `sonda`.
//!
//! # Cosa si ascolta
//!
//! iroh racconta da sé i momenti che contano sotto il bersaglio
//! `iroh::_events`, a livello `DEBUG`: una connessione che si apre e si chiude
//! (`conn::connecting`, `conn::connected`, `conn::closed`), una strada aperta,
//! scelta, cambiata di stato o abbandonata col suo perché (`path::open`,
//! `path::selected`, `path::set_status`, `path::abandoned`), un tentativo di
//! hole punching con i candidati delle due parti (`qnt::init`), il relay di
//! casa (`relay::home_changed`, `relay::connected`), un cambio di rete
//! (`link_change`) e gli indirizzi diretti di questo nodo (`direct_addrs`). Sono
//! poche righe — una manciata per connessione, qualcuna per minuto mentre si
//! prova a bucare il NAT —, e sono la risposta a «perché il diretto da 7 ms è
//! durato diciassette secondi?».
//!
//! Di iroh, del suo relay, di `noq` (il QUIC sotto) e dei loro aiutanti si
//! ascoltano in più gli avvisi e gli errori. Il resto — i `trace!` per ogni
//! datagramma, il `debug!` di tauri e di tokio — non si guarda nemmeno: il
//! ricevitore risponde «mai» la prima volta che un punto del codice chiede, e
//! `tracing` non glielo chiede più.
//!
//! # Gli avvisi che si ripetono
//!
//! Quattro avvisi di iroh e un suo evento erano metà delle righe del diario
//! del telefono fra il 1° e il 3 dicembre, più di un terzo dei byte, e non
//! dicevano niente dopo la prima volta:
//!
//! - `IPv4 address detected by QAD varies by destination` (e `IPv6`): i relay
//!   vedono questo nodo da indirizzi pubblici diversi, cioè un NAT simmetrico,
//!   quello dei dati mobili. Torna a ogni rapporto di rete, più volte al
//!   minuto: da solo era un quarto del diario;
//! - `conn::incoming` dalla porta 7842 e l'avviso che la segue, `Ignoring
//!   connection: accepting failed: … authentication failed`: circa 340 in un
//!   giorno fra PC e telefono, **tutte** dalla porta 7842, quella con cui i
//!   relay dicono a un nodo il suo indirizzo pubblico (QAD). Con ogni
//!   probabilità è traffico delle sonde di iroh, non qualcuno che prova a
//!   entrare;
//! - `Failed to publish to pkarr`: senza rete l'indirizzo non si pubblica, e
//!   iroh riprova;
//! - `socket closed` di `netwatch`: dopo un cambio di rete in cui Android non
//!   ha lasciato rifare il collegamento UDP, centinaia al minuto.
//!
//! Di ognuno si scrive la prima volta dopo l'avvio o dopo un cambio di rete
//! (`link_change`), e poi al più una volta l'ora; le volte in mezzo si
//! contano, e il conto si scrive al cambio di rete dopo o quando torna la
//! riga ([`Ripetitivi`]). Il resto degli avvisi resta riga per riga: un avviso
//! nuovo, o raro come `failed to rebind` e il relay che rallenta, si legge
//! tutto. Una connessione in arrivo da un'altra porta si scrive sempre.
//!
//! # Perché un ricevitore scritto a mano
//!
//! Perché `tracing-subscriber` nell'albero lo porta solo `loom`, per le prove:
//! aggiungerlo vorrebbe dire pacchetti nuovi per una build di prova. Quel che
//! serve qui è un filtro su bersaglio e livello e una riga per evento, senza
//! contesto degli span: il ricevitore li ignora.

use std::collections::HashMap;
use std::collections::hash_map::RandomState;
use std::fmt::Write as _;
use std::hash::BuildHasher as _;
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};
use std::sync::{Mutex, PoisonError};
use std::time::{Duration, Instant};

use tracing::field::{Field, Visit};
use tracing::level_filters::LevelFilter;
use tracing::span::{Attributes, Id, Record};
use tracing::subscriber::Interest;
use tracing::{Event, Level, Metadata, Subscriber};

use crate::nota;

/// Il bersaglio sotto cui iroh racconta i suoi eventi.
const EVENTI: &str = "iroh::_events";

/// I crate del collegamento, di cui si ascoltano avvisi ed errori.
const DEL_COLLEGAMENTO: &[&str] = &[
    "iroh",
    "iroh_relay",
    "noq",
    "noq_proto",
    "netwatch",
    "portmapper",
];

/// I campi che sono la chiave di un dispositivo, accorciata o intera:
/// diventano un'etichetta.
const CHIAVI: &[&str] = &["remote", "remote_id", "endpoint_id", "node_id"];

/// Quanti caratteri di un campo, al più: un elenco di candidati può essere
/// lungo, e una riga del diario si legge in diagonale.
const VALORE_MASSIMO: usize = 240;

/// L'evento di un cambio di rete: chiude le finestre di [`Ripetitivi`].
const CAMBIO_DI_RETE: &str = "iroh::_events::link_change";

/// La porta con cui i relay dicono a un nodo il suo indirizzo pubblico (QAD):
/// `iroh_relay::defaults::DEFAULT_RELAY_QUIC_PORT`, che qui non si importa per
/// un numero.
const PORTA_QAD_DEI_RELAY: &str = ":7842)";

/// Ogni quanto, al più, si riscrive un avviso ripetitivo se la rete non cambia.
const FINESTRA_DEI_RIPETITIVI: Duration = Duration::from_secs(60 * 60);

/// Installa il ricevitore per tutto il processo. Va chiamata una volta, a
/// diario aperto: gli eventi di prima non si raccontano a nessuno.
pub(crate) fn installa() {
    if tracing::subscriber::set_global_default(AlDiario::nuovo()).is_err() {
        nota!("[iroh] gli eventi del collegamento non vanno nel diario: c'è già un ricevitore");
    }
}

/// Il ricevitore. `sale` fa le etichette degli indirizzi pubblici e delle
/// chiavi: casuale a ogni avvio, così un'etichetta vale per questa sessione e
/// basta.
struct AlDiario {
    sale: RandomState,
    /// Gli avvisi che si ripetono: vedi «Gli avvisi che si ripetono».
    ripetitivi: Mutex<Ripetitivi>,
}

impl AlDiario {
    fn nuovo() -> Self {
        Self {
            sale: RandomState::new(),
            ripetitivi: Mutex::new(Ripetitivi::default()),
        }
    }

    fn etichetta(&self, testo: &str) -> String {
        format!("#{:04x}", self.sale.hash_one(testo) & 0xffff)
    }

    /// Un campo com'è sicuro scriverlo: vedi «Cosa non ci finisce» in `sonda`.
    fn ripulito(&self, nome: &str, valore: &str) -> String {
        let corto: String = valore.chars().take(VALORE_MASSIMO).collect();
        if CHIAVI.contains(&nome) {
            return self.etichetta(&corto);
        }
        senza_indirizzi(&corto, |pubblico| self.etichetta(pubblico))
    }

    fn riga(&self, metadati: &Metadata<'_>, campi: Campi) -> String {
        let mut riga = metadati
            .target()
            .strip_prefix("iroh::_events::")
            .map_or_else(
                || format!("{} {}", metadati.level(), metadati.target()),
                str::to_owned,
            );
        if let Some(messaggio) = campi.messaggio {
            riga.push(' ');
            riga.push_str(&self.ripulito("message", &messaggio));
        }
        for (nome, valore) in campi.altri {
            let _ = write!(riga, " {nome}={}", self.ripulito(nome, &valore));
        }
        riga
    }
}

impl Subscriber for AlDiario {
    fn register_callsite(&self, metadati: &'static Metadata<'static>) -> Interest {
        if da_scrivere(metadati) {
            Interest::always()
        } else {
            Interest::never()
        }
    }

    fn enabled(&self, metadati: &Metadata<'_>) -> bool {
        da_scrivere(metadati)
    }

    fn max_level_hint(&self) -> Option<LevelFilter> {
        Some(LevelFilter::DEBUG)
    }

    // Gli span non si seguono: una riga per evento, senza contesto.
    fn new_span(&self, _: &Attributes<'_>) -> Id {
        Id::from_u64(1)
    }

    fn record(&self, _: &Id, _: &Record<'_>) {}

    fn record_follows_from(&self, _: &Id, _: &Id) {}

    fn event(&self, evento: &Event<'_>) {
        let mut campi = Campi::default();
        evento.record(&mut campi);
        let bersaglio = evento.metadata().target();
        let (scrivi, racconti) = {
            let mut ripetitivi = self
                .ripetitivi
                .lock()
                .unwrap_or_else(PoisonError::into_inner);
            if bersaglio == CAMBIO_DI_RETE {
                (true, ripetitivi.cambio_di_rete())
            } else if let Some(quale) = ripetitivo(bersaglio, &campi) {
                ripetitivi.vaglia(quale, Instant::now())
            } else {
                (true, Vec::new())
            }
        };
        for racconto in racconti {
            nota!("[iroh] {racconto}");
        }
        if scrivi {
            nota!("[iroh] {}", self.riga(evento.metadata(), campi));
        }
    }

    fn enter(&self, _: &Id) {}

    fn exit(&self, _: &Id) {}
}

fn da_scrivere(metadati: &Metadata<'_>) -> bool {
    da_scrivere_per(metadati.target(), *metadati.level(), metadati.is_event())
}

/// La regola di [`da_scrivere`], sui tre dati che guarda: gli eventi di iroh
/// fino a `DEBUG`, avvisi ed errori del collegamento, nient'altro.
fn da_scrivere_per(bersaglio: &str, livello: Level, evento: bool) -> bool {
    if di(bersaglio, EVENTI) {
        return livello <= Level::DEBUG;
    }
    evento && livello <= Level::WARN && DEL_COLLEGAMENTO.iter().any(|radice| di(bersaglio, radice))
}

/// `bersaglio` è `radice` o sta sotto di lei (`radice::…`).
fn di(bersaglio: &str, radice: &str) -> bool {
    bersaglio
        .strip_prefix(radice)
        .is_some_and(|resto| resto.is_empty() || resto.starts_with("::"))
}

/// Se l'evento è uno degli avvisi che si ripetono, il suo nome: quel che il
/// conto ne dice nel diario. Vedi «Gli avvisi che si ripetono».
fn ripetitivo(bersaglio: &str, campi: &Campi) -> Option<&'static str> {
    let messaggio = campi.messaggio.as_deref().unwrap_or_default();
    match bersaglio {
        "iroh::net_report::report"
            if messaggio.ends_with("detected by QAD varies by destination") =>
        {
            Some(if messaggio.starts_with("IPv6") {
                "WARN iroh::net_report::report IPv6 address detected by QAD varies by destination"
            } else {
                "WARN iroh::net_report::report IPv4 address detected by QAD varies by destination"
            })
        }
        "iroh::protocol"
            if messaggio.starts_with("Ignoring connection: accepting failed")
                && messaggio.contains("authentication failed") =>
        {
            Some(
                "WARN iroh::protocol Ignoring connection: accepting failed: … authentication failed",
            )
        }
        "iroh::_events::conn::incoming"
            if campi.altri.iter().any(|(nome, valore)| {
                *nome == "remote_addr" && valore.ends_with(PORTA_QAD_DEI_RELAY)
            }) =>
        {
            Some("conn::incoming dalla porta 7842 di un relay")
        }
        "iroh::address_lookup::pkarr" if messaggio.starts_with("Failed to publish to pkarr") => {
            Some("WARN iroh::address_lookup::pkarr Failed to publish to pkarr")
        }
        "netwatch::udp" if messaggio == "socket closed" => Some("WARN netwatch::udp socket closed"),
        _ => None,
    }
}

/// Gli avvisi ripetitivi visti da poco: per ognuno, quando si è scritto e
/// quante volte si è taciuto da allora.
///
/// Puro rispetto all'orologio, che gli passa chi chiama: la prova non aspetta
/// un'ora.
#[derive(Debug, Default)]
struct Ripetitivi {
    per_nome: HashMap<&'static str, Taciuto>,
}

#[derive(Debug)]
struct Taciuto {
    /// Quando si è scritto l'ultima volta.
    scritto_alle: Instant,
    /// Quante volte è passato da allora senza essere scritto.
    volte: u32,
}

impl Ripetitivi {
    /// Se l'avviso `nome`, che passa adesso (`ora`), si scrive, e le righe da
    /// scrivere prima: il conto delle volte taciute, quando la finestra si
    /// chiude e l'avviso torna.
    fn vaglia(&mut self, nome: &'static str, ora: Instant) -> (bool, Vec<String>) {
        match self.per_nome.get_mut(nome) {
            Some(taciuto)
                if ora.saturating_duration_since(taciuto.scritto_alle)
                    < FINESTRA_DEI_RIPETITIVI =>
            {
                taciuto.volte = taciuto.volte.saturating_add(1);
                (false, Vec::new())
            }
            Some(taciuto) => {
                let racconti = racconto(nome, taciuto.volte).into_iter().collect();
                taciuto.scritto_alle = ora;
                taciuto.volte = 0;
                (true, racconti)
            }
            None => {
                self.per_nome.insert(
                    nome,
                    Taciuto {
                        scritto_alle: ora,
                        volte: 0,
                    },
                );
                (true, Vec::new())
            }
        }
    }

    /// Un cambio di rete: i conti in sospeso si scrivono, e ogni avviso torna
    /// a scriversi la prima volta che ripassa.
    fn cambio_di_rete(&mut self) -> Vec<String> {
        let mut racconti: Vec<String> = self
            .per_nome
            .drain()
            .filter_map(|(nome, taciuto)| racconto(nome, taciuto.volte))
            .collect();
        racconti.sort();
        racconti
    }
}

/// La riga che dice quante volte un avviso si è taciuto, se almeno una.
fn racconto(nome: &str, volte: u32) -> Option<String> {
    (volte > 0).then(|| {
        format!("altre {volte} volte dall'ultima riga, non scritte (una riga per cambio di rete o per ora): {nome}")
    })
}

/// I campi di un evento, già scritti come testo.
#[derive(Default)]
struct Campi {
    messaggio: Option<String>,
    altri: Vec<(&'static str, String)>,
}

impl Campi {
    fn metti(&mut self, campo: &Field, testo: String) {
        if campo.name() == "message" {
            self.messaggio = Some(testo);
        } else {
            self.altri.push((campo.name(), testo));
        }
    }
}

impl Visit for Campi {
    fn record_debug(&mut self, campo: &Field, valore: &dyn std::fmt::Debug) {
        self.metti(campo, format!("{valore:?}"));
    }

    fn record_str(&mut self, campo: &Field, valore: &str) {
        self.metti(campo, valore.to_owned());
    }
}

/// Il testo con gli indirizzi pubblici e le chiavi al posto loro.
///
/// Si scorre il testo a corse di cifre esadecimali, `:` e `.` — quel di cui è
/// fatto un indirizzo, con la sua porta, e una chiave —, e ogni corsa si
/// guarda da sola:
///
/// - un indirizzo IPv6, o IPv4 con o senza `:porta`: se è di casa — privato,
///   locale, di collegamento, il NAT dell'operatore (`100.64.0.0/10`) — resta
///   com'è; se è pubblico diventa `pubblico` più `maschera`, e la porta resta;
/// - dieci o più cifre esadecimali di fila con almeno una lettera, cioè una
///   chiave o un suo pezzo: diventa `maschera`. Un numero di sole cifre resta:
///   sono byte, millisecondi, conti;
/// - il resto resta com'è.
fn senza_indirizzi(testo: &str, maschera: impl Fn(&str) -> String) -> String {
    let mut fuori = String::with_capacity(testo.len());
    let mut corsa = String::new();
    for carattere in testo.chars() {
        if carattere.is_ascii_hexdigit() || carattere == ':' || carattere == '.' {
            corsa.push(carattere);
        } else {
            fuori.push_str(&pezzo(&corsa, &maschera));
            corsa.clear();
            fuori.push(carattere);
        }
    }
    fuori.push_str(&pezzo(&corsa, &maschera));
    fuori
}

/// Una corsa di [`senza_indirizzi`].
fn pezzo(corsa: &str, maschera: &impl Fn(&str) -> String) -> String {
    // Almeno due gruppi: `::c` e `::ac` sono indirizzi validi, ma in un
    // messaggio sono quasi sempre un percorso di Rust — `Limits::client_rx`,
    // `relay::actor` — e un indirizzo vero ne ha più d'uno (`fe80::1`).
    // `::1` resta com'è comunque: è di casa.
    if corsa.matches(':').count() >= 2
        && corsa.split(':').filter(|gruppo| !gruppo.is_empty()).count() >= 2
        && let Ok(ip) = corsa.parse::<Ipv6Addr>()
    {
        return indirizzo(IpAddr::V6(ip), corsa, maschera);
    }
    let (testa, porta) = match corsa.split_once(':') {
        Some((testa, porta)) if !porta.is_empty() && porta.chars().all(|c| c.is_ascii_digit()) => {
            (testa, Some(porta))
        }
        _ => (corsa, None),
    };
    if let Ok(ip) = testa.parse::<Ipv4Addr>() {
        let detto = indirizzo(IpAddr::V4(ip), testa, maschera);
        return porta.map_or_else(|| detto.clone(), |porta| format!("{detto}:{porta}"));
    }
    if corsa.len() >= 10
        && corsa.chars().all(|c| c.is_ascii_hexdigit())
        && corsa.chars().any(|c| c.is_ascii_alphabetic())
    {
        return maschera(corsa);
    }
    corsa.to_owned()
}

/// Un indirizzo: com'è se è di casa, mascherato se è pubblico.
fn indirizzo(ip: IpAddr, testo: &str, maschera: &impl Fn(&str) -> String) -> String {
    if di_casa(ip) {
        testo.to_owned()
    } else {
        format!("pubblico{}", maschera(testo))
    }
}

/// Un indirizzo che fuori da casa non dice niente di nessuno.
fn di_casa(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(v4) => {
            let [primo, secondo, ..] = v4.octets();
            v4.is_private()
                || v4.is_loopback()
                || v4.is_link_local()
                || v4.is_unspecified()
                || v4.is_broadcast()
                || v4.is_multicast()
                // Il NAT dell'operatore: condiviso da migliaia di telefoni.
                || (primo == 100 && (64..128).contains(&secondo))
        }
        IpAddr::V6(v6) => {
            let [primo, ..] = v6.segments();
            v6.is_loopback()
                || v6.is_unspecified()
                || v6.is_multicast()
                // Locale unico (`fc00::/7`) e di collegamento (`fe80::/10`).
                || primo & 0xfe00 == 0xfc00
                || primo & 0xffc0 == 0xfe80
                || v6.to_ipv4_mapped().is_some_and(|v4| di_casa(IpAddr::V4(v4)))
        }
    }
}

#[cfg(test)]
mod prove {
    use super::*;

    fn finta(testo: &str) -> String {
        format!("<{}>", testo.len())
    }

    #[test]
    fn gli_indirizzi_di_casa_restano_e_i_pubblici_no() {
        assert_eq!(
            senza_indirizzi("Ip(192.168.1.20:51820)", finta),
            "Ip(192.168.1.20:51820)"
        );
        assert_eq!(
            senza_indirizzi("Ip(172.20.48.1:1234) e 10.0.0.2", finta),
            "Ip(172.20.48.1:1234) e 10.0.0.2"
        );
        assert_eq!(
            senza_indirizzi("addr=93.184.216.34:443", finta),
            "addr=pubblico<13>:443"
        );
        // Il NAT dell'operatore resta: non è di nessuno.
        assert_eq!(senza_indirizzi("100.72.1.9:5000", finta), "100.72.1.9:5000");
        assert_eq!(
            senza_indirizzi("[fe80::1c2b:3a4d:5e6f:7081%12]:7777", finta),
            "[fe80::1c2b:3a4d:5e6f:7081%12]:7777"
        );
        assert_eq!(
            senza_indirizzi("[2a01:4f8:c17:b8f::2]:443", finta),
            "[pubblico<19>]:443"
        );
    }

    #[test]
    fn le_chiavi_si_mascherano_e_i_numeri_restano() {
        let chiave = "ae58ff8833241ac82d6ff7611046ed67b5072d142c588d0063e942d9a75502b6";
        assert_eq!(
            senza_indirizzi(&format!("id={chiave} byte=1234567890123"), finta),
            "id=<64> byte=1234567890123"
        );
        // Una versione, un tempo, un'ora: non sono indirizzi né chiavi.
        assert_eq!(
            senza_indirizzi("v1.4.1 rtt=7.25ms alle 12:34:56", finta),
            "v1.4.1 rtt=7.25ms alle 12:34:56"
        );
        // Un percorso di Rust in un messaggio non è un indirizzo IPv6, anche
        // se `::c` lo sarebbe.
        assert_eq!(
            senza_indirizzi("raise Limits::client_rx in relay::actor", finta),
            "raise Limits::client_rx in relay::actor"
        );
        // Il relay di n0 resta leggibile: è di tutti.
        assert_eq!(
            senza_indirizzi("https://euc1-1.relay.n0.iroh-canary.iroh.link./", finta),
            "https://euc1-1.relay.n0.iroh-canary.iroh.link./"
        );
    }

    #[test]
    fn si_ascoltano_gli_eventi_di_iroh_e_gli_avvisi_del_collegamento() {
        assert!(da_scrivere_per(
            "iroh::_events::path::abandoned",
            Level::DEBUG,
            true
        ));
        assert!(!da_scrivere_per(
            "iroh::_events::path::abandoned",
            Level::TRACE,
            true
        ));
        assert!(da_scrivere_per(
            "iroh::socket::remote_map",
            Level::WARN,
            true
        ));
        assert!(!da_scrivere_per(
            "iroh::socket::remote_map",
            Level::DEBUG,
            true
        ));
        assert!(!da_scrivere_per(
            "iroh::socket::remote_map",
            Level::WARN,
            false
        ));
        assert!(da_scrivere_per("noq_proto::connection", Level::ERROR, true));
        // Un crate che comincia con le stesse lettere non è del collegamento.
        assert!(!da_scrivere_per("irohx::qualcosa", Level::ERROR, true));
        assert!(!da_scrivere_per("tauri::app", Level::ERROR, true));
    }

    #[test]
    fn una_chiave_nei_campi_diventa_un_etichetta_che_vale_per_la_sessione() {
        let ricevitore = AlDiario::nuovo();
        let a = ricevitore.ripulito("remote", "ae58ff8833");
        assert!(a.starts_with('#') && a.len() == 5, "{a}");
        assert_eq!(ricevitore.ripulito("remote", "ae58ff8833"), a);
        assert_ne!(ricevitore.ripulito("remote_id", "0000000001"), a);
        // Un campo qualunque passa dalla pulizia degli indirizzi.
        assert_eq!(
            ricevitore.ripulito("reason", "ApplicationClosed"),
            "ApplicationClosed"
        );
    }

    /// Da un capo all'altro: un evento di iroh arriva nel diario, già pulito;
    /// un `debug!` di un altro crate no.
    #[test]
    fn un_evento_di_iroh_arriva_nel_diario_pulito() {
        let ricevitore = AlDiario::nuovo();
        let diario = crate::diario::a_diario_aperto(|| {
            tracing::subscriber::with_default(ricevitore, || {
                tracing::event!(
                    target: "iroh::_events::path::selected",
                    Level::DEBUG,
                    remote = %"ae58ff8833",
                    network_path = %"Ip(192.168.1.20:51820)",
                    prev_network_path = %"Relay(https://euc1-1.relay.n0.iroh.link./)",
                );
                tracing::event!(
                    target: "iroh::_events::path::abandoned",
                    Level::DEBUG,
                    network_path = %"Ip(93.184.216.34:443)",
                    reason = ?"TimedOut",
                );
                tracing::event!(target: "tauri::app", Level::DEBUG, "da non scrivere");
            });
        });
        let righe: Vec<&str> = diario.lines().filter(|r| r.contains("[iroh]")).collect();
        assert_eq!(righe.len(), 2, "{diario}");
        let scelta = righe.first().copied().unwrap_or_default();
        assert!(
            scelta.contains("[iroh] path::selected remote=#"),
            "{scelta}"
        );
        assert!(
            scelta.contains("network_path=Ip(192.168.1.20:51820)"),
            "{scelta}"
        );
        assert!(
            !scelta.contains("ae58ff8833"),
            "la chiave è passata: {scelta}"
        );
        let abbandonata = righe.get(1).copied().unwrap_or_default();
        assert!(abbandonata.contains("path::abandoned"), "{abbandonata}");
        assert!(
            abbandonata.contains("network_path=Ip(pubblico#"),
            "{abbandonata}"
        );
        assert!(abbandonata.contains(":443)"), "{abbandonata}");
        assert!(
            !abbandonata.contains("93.184"),
            "l'indirizzo è passato: {abbandonata}"
        );
        assert!(abbandonata.contains("reason=\"TimedOut\""), "{abbandonata}");
        assert!(!diario.contains("da non scrivere"), "{diario}");
    }

    fn campi(messaggio: Option<&str>, altri: &[(&'static str, &str)]) -> Campi {
        Campi {
            messaggio: messaggio.map(ToOwned::to_owned),
            altri: altri
                .iter()
                .map(|(nome, valore)| (*nome, (*valore).to_owned()))
                .collect(),
        }
    }

    #[test]
    fn si_riconoscono_gli_avvisi_che_si_ripetono_e_solo_loro() {
        let qad = campi(
            Some("IPv4 address detected by QAD varies by destination"),
            &[],
        );
        assert!(ripetitivo("iroh::net_report::report", &qad).is_some_and(|n| n.contains("IPv4")));
        let qad6 = campi(
            Some("IPv6 address detected by QAD varies by destination"),
            &[],
        );
        assert!(ripetitivo("iroh::net_report::report", &qad6).is_some_and(|n| n.contains("IPv6")));
        let rifiuto = campi(
            Some(
                "Ignoring connection: accepting failed: detected an error with protocol                  compliance that was not covered by more specific error codes: authentication failed",
            ),
            &[],
        );
        assert!(ripetitivo("iroh::protocol", &rifiuto).is_some());
        // Un altro rifiuto di iroh resta riga per riga.
        let alpn = campi(Some("Ignoring connection: unsupported ALPN protocol"), &[]);
        assert!(ripetitivo("iroh::protocol", &alpn).is_none());
        // Dalla porta dei relay si conta; da un'altra porta si scrive sempre.
        let dal_relay = campi(None, &[("remote_addr", "Ip(93.184.216.34:7842)")]);
        assert!(ripetitivo("iroh::_events::conn::incoming", &dal_relay).is_some());
        let dal_relay6 = campi(None, &[("remote_addr", "Ip([2a01:4f8::2]:7842)")]);
        assert!(ripetitivo("iroh::_events::conn::incoming", &dal_relay6).is_some());
        let da_un_altro = campi(None, &[("remote_addr", "Ip(93.184.216.34:53576)")]);
        assert!(ripetitivo("iroh::_events::conn::incoming", &da_un_altro).is_none());
        let pkarr = campi(Some("Failed to publish to pkarr"), &[("err", "dns")]);
        assert!(ripetitivo("iroh::address_lookup::pkarr", &pkarr).is_some());
        let chiuso = campi(Some("socket closed"), &[]);
        assert!(ripetitivo("netwatch::udp", &chiuso).is_some());
        // Gli avvisi rari restano interi: dicono quando è successo.
        let rebind = campi(Some("failed to rebind transports: Os { code: 1 }"), &[]);
        assert!(ripetitivo("iroh::socket", &rebind).is_none());
        let limite = campi(
            Some(
                "The relay is rate-limiting this endpoint; outbound relay traffic is being throttled.",
            ),
            &[],
        );
        assert!(ripetitivo("iroh::socket::transports::relay::actor", &limite).is_none());
    }

    #[test]
    fn un_avviso_ripetitivo_si_scrive_una_volta_l_ora_col_conto_delle_taciute() {
        const NOME: &str = "WARN netwatch::udp socket closed";
        let mut ripetitivi = Ripetitivi::default();
        let inizio = Instant::now();
        assert_eq!(ripetitivi.vaglia(NOME, inizio), (true, Vec::new()));
        for secondi in 1..=3 {
            assert_eq!(
                ripetitivi.vaglia(NOME, inizio + Duration::from_secs(secondi)),
                (false, Vec::new())
            );
        }
        let (scrivi, racconti) = ripetitivi.vaglia(NOME, inizio + FINESTRA_DEI_RIPETITIVI);
        assert!(scrivi);
        assert_eq!(
            racconti,
            vec![format!(
                "altre 3 volte dall'ultima riga, non scritte (una riga per cambio di rete o per ora): {NOME}"
            )]
        );
        // Una finestra senza ripetute non lascia un conto di zero.
        let (scrivi, racconti) = ripetitivi.vaglia(NOME, inizio + 2 * FINESTRA_DEI_RIPETITIVI);
        assert!(scrivi);
        assert!(racconti.is_empty(), "{racconti:?}");
    }

    #[test]
    fn un_cambio_di_rete_scrive_i_conti_e_riapre_ogni_avviso() {
        const A: &str = "WARN netwatch::udp socket closed";
        const B: &str = "conn::incoming dalla porta 7842 di un relay";
        let mut ripetitivi = Ripetitivi::default();
        let inizio = Instant::now();
        let _ = ripetitivi.vaglia(A, inizio);
        let _ = ripetitivi.vaglia(A, inizio);
        let _ = ripetitivi.vaglia(B, inizio);
        let racconti = ripetitivi.cambio_di_rete();
        assert_eq!(racconti.len(), 1, "{racconti:?}");
        assert!(
            racconti
                .iter()
                .all(|r| r.starts_with("altre 1 volte") && r.ends_with(A))
        );
        // Dopo il cambio la prima volta si riscrive subito.
        assert_eq!(ripetitivi.vaglia(A, inizio), (true, Vec::new()));
        assert_eq!(ripetitivi.vaglia(B, inizio), (true, Vec::new()));
        assert!(ripetitivi.cambio_di_rete().is_empty());
    }

    /// Da un capo all'altro: cinque avvisi uguali sono una riga; il cambio di
    /// rete scrive il conto prima della sua riga, e l'avviso dopo si legge.
    #[test]
    fn gli_avvisi_ripetitivi_arrivano_nel_diario_una_volta_per_cambio_di_rete() {
        let diario = crate::diario::a_diario_aperto(|| {
            tracing::subscriber::with_default(AlDiario::nuovo(), || {
                for _ in 0..5 {
                    tracing::event!(
                        target: "iroh::net_report::report",
                        Level::WARN,
                        "IPv4 address detected by QAD varies by destination"
                    );
                }
                tracing::event!(
                    target: "iroh::_events::link_change",
                    Level::DEBUG,
                    is_major = true,
                );
                tracing::event!(
                    target: "iroh::net_report::report",
                    Level::WARN,
                    "IPv4 address detected by QAD varies by destination"
                );
            });
        });
        let righe: Vec<&str> = diario.lines().filter(|r| r.contains("[iroh]")).collect();
        assert_eq!(righe.len(), 4, "{diario}");
        assert!(
            righe
                .first()
                .is_some_and(|r| r.contains("WARN iroh::net_report::report IPv4")),
            "{diario}"
        );
        assert!(
            righe
                .get(1)
                .is_some_and(|r| r.contains("[iroh] altre 4 volte dall'ultima riga")),
            "{diario}"
        );
        assert!(
            righe
                .get(2)
                .is_some_and(|r| r.contains("[iroh] link_change")),
            "{diario}"
        );
        assert!(
            righe
                .get(3)
                .is_some_and(|r| r.contains("WARN iroh::net_report::report IPv4")),
            "{diario}"
        );
    }
}
