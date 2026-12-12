//! Quale strada usare verso un dispositivo, fra quelle aperte.
//!
//! # Il difetto
//!
//! iroh tiene aperta **una** strada diretta per connessione, più il relay, e
//! la sceglie col tempo di andata e ritorno: passa a un'altra appena è più
//! veloce di cinque millisecondi. In casa, però, le strade dirette verso il
//! telefono sono due:
//!
//! - l'indirizzo della rete di casa;
//! - l'indirizzo pubblico del router, che il router rigira dentro casa
//!   (*hairpin*).
//!
//! Sul Wi-Fi i due tempi si scavalcano di continuo. A ogni giro di fori nel NAT,
//! cioè una volta al minuto, la scelta saltava dall'una all'altra e chiudeva
//! quella lasciata: nel diario del PC del 1° dicembre, otto volte in dieci
//! minuti. E la strada del router non regge sempre. Alle 13:10 di quel giorno
//! è caduta appena scelta, e con l'unica strada diretta chiusa è restato il
//! relay. Il telefono era in casa, e il collegamento è passato dal relay
//! pubblico per cinque minuti e mezzo, finché un giro di fori non ha riaperto
//! una strada diretta.
//!
//! # La regola
//!
//! Prima la rete di casa, poi gli indirizzi pubblici, poi il relay
//! ([`Gradino`]). Fra due strade dello stesso gradino decide la regola di iroh,
//! identica: vince il tempo più basso, l'IPv6 ha tre millisecondi di vantaggio,
//! e si cambia solo per almeno cinque millisecondi di meglio. Fra due gradini
//! si cambia subito.
//!
//! Una strada di casa che iroh ci propone è sicura: la propone solo dopo che
//! ha risposto, e ha risposto il dispositivo giusto, perché la verifica è
//! cifrata. Un indirizzo di casa uguale per caso a uno della rete del bar non
//! diventa mai una strada.
//!
//! Il prezzo: due dispositivi dentro la stessa VPN aziendale, con indirizzi
//! privati, passano dalla VPN anche quando una strada pubblica sarebbe più
//! veloce. Gli indirizzi di Tailscale (100.64.0.0/10) contano come pubblici.
//!
//! # Perché `=1.4.1`
//!
//! Il selettore si dà a iroh con un'interfaccia che iroh dichiara instabile
//! (la feature `unstable-custom-transports`). Quella feature aggiunge solo
//! interfacce e non cambia nessun comportamento. Però può cambiare forma a
//! ogni versione, per questo `Cargo.toml` fissa iroh alla 1.4.1.

use std::net::IpAddr;
use std::time::Duration;

use iroh::endpoint::transports::{
    Addr, FourTuple, PathSelection, PathSelectionContext, PathSelector,
};

/// Il vantaggio dell'IPv6, come in iroh (`IPV6_RTT_ADVANTAGE`).
const VANTAGGIO_IPV6: Duration = Duration::from_millis(3);

/// Di quanto deve essere migliore una strada dello stesso gradino per
/// prendere il posto di quella scelta, come in iroh (`RTT_SWITCHING_MIN`).
const MEGLIO_DI_ALMENO: Duration = Duration::from_millis(5);

/// Da dove passa una strada, dal gradino migliore al peggiore.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(super) enum Gradino {
    /// Un indirizzo della rete di casa, o di questa macchina.
    Casa,
    /// Un indirizzo pubblico, compreso quello del router visto da dentro.
    Pubblica,
    /// Il relay: solo quando non c'è altro.
    Relay,
}

/// Il gradino di un indirizzo.
pub(super) fn gradino(indirizzo: &Addr) -> Gradino {
    match indirizzo {
        Addr::Ip(diretto) if di_casa(diretto.ip()) => Gradino::Casa,
        Addr::Relay(..) => Gradino::Relay,
        // Un trasporto su misura (Rymembra non ne ha) conta come iroh: una
        // strada vera.
        _ => Gradino::Pubblica,
    }
}

/// L'indirizzo è della rete di casa, o di questa macchina: privato,
/// locale al collegamento o di loopback. Un IPv4 scritto come IPv6
/// (`::ffff:a.b.c.d`) vale per quello che è.
pub(super) fn di_casa(ip: IpAddr) -> bool {
    match ip.to_canonical() {
        IpAddr::V4(v4) => v4.is_private() || v4.is_link_local() || v4.is_loopback(),
        IpAddr::V6(v6) => v6.is_loopback() || v6.is_unique_local() || v6.is_unicast_link_local(),
    }
}

/// Come si confrontano due strade: prima il gradino, poi il tempo di andata e
/// ritorno, in nanosecondi, col vantaggio dell'IPv6. Più basso è meglio.
pub(super) fn chiave(indirizzo: &Addr, rtt: Duration) -> (Gradino, i128) {
    let mut tempo = i128::try_from(rtt.as_nanos()).unwrap_or(i128::MAX);
    if matches!(indirizzo, Addr::Ip(diretto) if diretto.is_ipv6()) {
        tempo = tempo.saturating_sub(i128::try_from(VANTAGGIO_IPV6.as_nanos()).unwrap_or(0));
    }
    (gradino(indirizzo), tempo)
}

/// Si passa alla `migliore`, lasciando quella scelta adesso (`attuale`, se ha
/// un tempo)?
pub(super) fn si_cambia(attuale: Option<(Gradino, i128)>, migliore: (Gradino, i128)) -> bool {
    let Some((gradino_attuale, tempo_attuale)) = attuale else {
        return true;
    };
    if gradino_attuale != migliore.0 {
        return migliore.0 < gradino_attuale;
    }
    let margine = i128::try_from(MEGLIO_DI_ALMENO.as_nanos()).unwrap_or(0);
    migliore.1.saturating_add(margine) <= tempo_attuale
}

/// Il selettore di Rymembra: vedi il modulo.
#[derive(Debug, Default)]
pub(super) struct PrimaLaCasa;

impl PathSelector for PrimaLaCasa {
    fn select(&self, ctx: &PathSelectionContext<'_>) -> PathSelection {
        let attuale_strada: Option<&FourTuple> = ctx.current();
        let mut migliore = None;
        let mut attuale = None;
        for candidata in ctx.paths() {
            // Una strada chiusa mentre si sceglie non ha più numeri: si salta.
            let Some(numeri) = candidata.stats() else {
                continue;
            };
            let strada = candidata.network_path();
            let sua = chiave(&strada.remote(), numeri.rtt);
            // La stessa strada può stare su più connessioni: vale il suo
            // tempo migliore.
            if attuale_strada == Some(strada) && attuale.is_none_or(|prima| sua < prima) {
                attuale = Some(sua);
            }
            if migliore
                .as_ref()
                .is_none_or(|(_, chiave_migliore)| sua < *chiave_migliore)
            {
                migliore = Some((candidata, sua));
            }
        }
        let mut scelta = PathSelection::none();
        if let Some((candidata, sua)) = migliore
            && si_cambia(attuale, sua)
        {
            scelta.set(&candidata);
        }
        scelta
    }
}

#[cfg(test)]
mod prove {
    use super::*;
    use std::net::{Ipv4Addr, Ipv6Addr, SocketAddr};

    fn ip(testo: &str) -> Addr {
        Addr::Ip(testo.parse::<SocketAddr>().expect("un indirizzo"))
    }

    fn ms(quanti: u64) -> Duration {
        Duration::from_millis(quanti)
    }

    #[test]
    fn la_rete_di_casa_si_riconosce() {
        for casa in [
            "10.88.10.44",
            "172.16.0.1",
            "192.168.1.20",
            "169.254.3.4",
            "127.0.0.1",
            "::1",
            "fd00::1",
            "fe80::1",
            "::ffff:192.168.1.20",
        ] {
            assert!(di_casa(casa.parse().expect("un ip")), "{casa}");
        }
        for fuori in [
            "8.8.8.8",
            "100.64.0.1",
            "2a01:4f8::1",
            "::ffff:8.8.8.8",
            "172.32.0.1",
        ] {
            assert!(!di_casa(fuori.parse().expect("un ip")), "{fuori}");
        }
        assert!(!di_casa(IpAddr::V4(Ipv4Addr::UNSPECIFIED)));
        assert!(!di_casa(IpAddr::V6(Ipv6Addr::UNSPECIFIED)));
    }

    /// Il difetto del 1° dicembre: la strada del router, più veloce di un
    /// soffio, non prende il posto di quella di casa.
    #[test]
    fn la_strada_del_router_non_scavalca_quella_di_casa() {
        let casa = chiave(&ip("10.88.10.44:57084"), ms(12));
        let router = chiave(&ip("93.40.1.2:57084"), ms(4));
        assert!(!si_cambia(Some(casa), router));
        // Al contrario sì, e subito: si torna a casa appena si può.
        assert!(si_cambia(Some(router), casa));
        // E fra le due la migliore è quella di casa, qualunque sia il tempo.
        assert!(casa < router);
    }

    #[test]
    fn il_relay_resta_l_ultimo() {
        let relay = chiave(
            &Addr::Relay(
                "https://relay.example./".parse().expect("un url"),
                iroh::SecretKey::from_bytes(&[7; 32]).public(),
            ),
            ms(1),
        );
        let pubblica = chiave(&ip("93.40.1.2:1"), ms(300));
        assert!(pubblica < relay);
        assert!(si_cambia(Some(relay), pubblica));
        assert!(!si_cambia(Some(pubblica), relay));
    }

    /// Dentro lo stesso gradino, la regola di iroh: cinque millisecondi di
    /// meglio, e tre di vantaggio all'IPv6.
    #[test]
    fn nello_stesso_gradino_decide_il_tempo_come_in_iroh() {
        let attuale = chiave(&ip("93.40.1.2:1"), ms(40));
        assert!(!si_cambia(
            Some(attuale),
            chiave(&ip("93.40.1.3:1"), ms(36))
        ));
        assert!(si_cambia(Some(attuale), chiave(&ip("93.40.1.3:1"), ms(35))));
        // Un IPv6 a 38 vale 35: abbastanza.
        assert!(si_cambia(
            Some(attuale),
            chiave(&ip("[2a01:4f8::1]:1"), ms(38))
        ));
        // Senza una strada scelta, si prende la migliore.
        assert!(si_cambia(None, attuale));
    }
}
