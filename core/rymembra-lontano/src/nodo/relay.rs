//! Il relay di casa e i tempi verso gli altri, nel diario.
//!
//! # Il difetto che chiude
//!
//! Ogni dispositivo riceve dal suo relay di casa: quello che il rapporto di
//! rete di iroh trova più vicino, e che tiene finché un altro non è sotto i
//! due terzi del suo tempo. Nel giro in macchina del 2 dicembre il telefono,
//! a ogni cambio di rete, finiva su un relay americano (`usw1-1`, `use1-1`),
//! e il diario non diceva né quale né perché: i tempi verso gli altri non si
//! vedevano da nessuna parte.
//!
//! # Cosa si scrive
//!
//! Una riga al primo rapporto, una per ciascuno dei primi due dopo un cambio
//! di rete ([`super::Nodo::cambio_di_rete`], [`RAPPORTI_DOPO_IL_CAMBIO`]) e una
//! quando il relay di casa cambia: il
//! relay di casa, quello di prima, e il tempo verso ogni relay, il più vicino
//! per primo. Dei relay di n0 il nome corto (`euc1-1`); un relay proprio è
//! «proprio», senza il suo indirizzo. Mai gli indirizzi pubblici che il
//! rapporto contiene.
//!
//! È un'interfaccia instabile di iroh (`unstable-net-report`): non aggiunge
//! dipendenze, ma può cambiare a un aggiornamento di iroh.

use std::collections::BTreeMap;
use std::sync::Arc;
use std::sync::atomic::{AtomicU8, Ordering};
use std::time::Duration;

use iroh::RelayUrl;
use iroh::Watcher;
use iroh::unstable_net_report::NetReport;

use super::Condiviso;

/// Quanti relay si scrivono, i più vicini.
const RELAY_NELLA_RIGA: usize = 8;

/// Quanti rapporti si scrivono dopo un cambio di rete. Due: il primo che
/// arriva può essere cominciato prima del cambio, coi tempi della rete di
/// prima; il secondo è di sicuro della rete nuova.
pub(super) const RAPPORTI_DOPO_IL_CAMBIO: u8 = 2;

/// Perché si scrive la riga.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Motivo {
    /// Il primo rapporto da quando il nodo è acceso.
    Primo,
    /// Il primo rapporto dopo un cambio di rete.
    CambioDiRete,
    /// Il relay di casa è cambiato da solo.
    CambioDiCasa,
}

impl Motivo {
    const fn testo(self) -> &'static str {
        match self {
            Self::Primo => "avvio",
            Self::CambioDiRete => "cambio di rete",
            Self::CambioDiCasa => "cambio del relay di casa",
        }
    }
}

/// Il nome di un relay nel diario: di quelli di n0 la prima parte del nome
/// (`euc1-1` da `euc1-1.relay.n0.iroh.link.`, il nome che iroh 1.4.1 ha in
/// `defaults::prod`; anche da `staging-relay` e dai canary), di un altro
/// «proprio». L'indirizzo di un relay proprio può dire di chi è.
fn nome(url: &RelayUrl) -> String {
    let host = url.host_str().unwrap_or_default();
    match host.split_once('.') {
        Some((corto, resto))
            if resto.contains("relay.n0.")
                && resto.contains("iroh.link")
                && !corto.is_empty()
                && corto.chars().all(|c| c.is_ascii_alphanumeric() || c == '-') =>
        {
            corto.to_owned()
        }
        _ => "proprio".to_owned(),
    }
}

/// Il relay di casa e il tempo più breve verso ogni relay, dal più vicino.
/// Per ogni relay le sonde sono fino a tre (HTTPS, QUIC su IPv4 e su IPv6):
/// conta la più veloce.
fn riassunto<'a>(
    casa: Option<&RelayUrl>,
    tempi: impl Iterator<Item = (&'a RelayUrl, Duration)>,
) -> (Option<String>, Vec<(String, Duration)>) {
    let mut migliori: BTreeMap<String, Duration> = BTreeMap::new();
    for (url, tempo) in tempi {
        migliori
            .entry(nome(url))
            .and_modify(|migliore| *migliore = (*migliore).min(tempo))
            .or_insert(tempo);
    }
    let mut tempi: Vec<(String, Duration)> = migliori.into_iter().collect();
    tempi.sort_by_key(|(nome, tempo)| (*tempo, nome.clone()));
    (casa.map(nome), tempi)
}

/// La riga di diario (il nodo la manda con `[lontano]` davanti).
fn riga(
    motivo: Motivo,
    casa: Option<&str>,
    prima: Option<&str>,
    tempi: &[(String, Duration)],
) -> String {
    let tempi = tempi
        .iter()
        .take(RELAY_NELLA_RIGA)
        .map(|(nome, tempo)| format!("{nome}={}", tempo.as_millis()))
        .collect::<Vec<_>>()
        .join(" ");
    let prima = match (motivo, prima) {
        (Motivo::Primo, _) | (_, None) => String::new(),
        (_, Some(prima)) if Some(prima) == casa => String::new(),
        (_, Some(prima)) => format!(", prima {prima}"),
    };
    format!(
        "relay di casa {}{prima} ({}); tempi ms: {}",
        casa.unwrap_or("nessuno"),
        motivo.testo(),
        if tempi.is_empty() {
            "nessuno"
        } else {
            tempi.as_str()
        }
    )
}

/// Toglie uno dai rapporti da scrivere, se ce n'è: `true` se questo va scritto.
/// Un cambio di rete che arriva nel mezzo rimette il conto, e vince lui.
fn scala(da_scrivere: &AtomicU8) -> bool {
    let restano = da_scrivere.load(Ordering::Acquire);
    restano > 0
        && da_scrivere
            .compare_exchange(restano, restano - 1, Ordering::AcqRel, Ordering::Acquire)
            .is_ok()
}

/// Il filo che guarda i rapporti di rete, finché il nodo vive: vedi il `//!`.
/// [`super::Nodo::cambio_di_rete`] mette `da_scrivere` a
/// [`RAPPORTI_DOPO_IL_CAMBIO`], e ogni rapporto scritto lo scala.
pub(super) async fn guarda(
    mut rapporti: impl Watcher<Value = Option<NetReport>>,
    condiviso: Arc<Condiviso>,
    da_scrivere: Arc<AtomicU8>,
) {
    let mut casa_di_prima: Option<Option<String>> = None;
    while let Ok(rapporto) = rapporti.updated().await {
        let Some(rapporto) = rapporto else {
            continue;
        };
        if !condiviso.vivo.load(Ordering::Acquire) {
            return;
        }
        let (casa, tempi) = riassunto(
            rapporto.preferred_relay.as_ref(),
            rapporto
                .relay_latency
                .iter()
                .map(|(_, url, tempo)| (url, tempo)),
        );
        let motivo = match &casa_di_prima {
            None => Some(Motivo::Primo),
            Some(_) if scala(&da_scrivere) => Some(Motivo::CambioDiRete),
            Some(prima) if *prima != casa => Some(Motivo::CambioDiCasa),
            Some(_) => None,
        };
        if let Some(motivo) = motivo {
            let prima = casa_di_prima.as_ref().and_then(Option::as_deref);
            condiviso.diario(riga(motivo, casa.as_deref(), prima, &tempi));
        }
        casa_di_prima = Some(casa);
    }
}

#[cfg(test)]
mod prove {
    use super::*;
    use std::str::FromStr as _;

    fn url(testo: &str) -> RelayUrl {
        RelayUrl::from_str(testo).unwrap()
    }

    #[test]
    fn dei_relay_di_n0_il_nome_corto_e_di_un_altro_niente() {
        assert_eq!(nome(&url("https://euc1-1.relay.n0.iroh.link./")), "euc1-1");
        assert_eq!(nome(&url("https://usw1-1.relay.n0.iroh.link./")), "usw1-1");
        assert_eq!(
            nome(&url("https://use1-1.staging-relay.n0.iroh.link./")),
            "use1-1"
        );
        assert_eq!(
            nome(&url("https://euw1-1.relay.n0.iroh-canary.iroh.link./")),
            "euw1-1"
        );
        // Un nome che imita quelli di n0 sotto un altro dominio resta suo.
        assert_eq!(
            nome(&url("https://euc1-1.relay.n0.casa-mia.example/")),
            "proprio"
        );
        assert_eq!(nome(&url("https://relay.casa-mia.example/")), "proprio");
        assert_eq!(nome(&url("https://192.0.2.7:3340/")), "proprio");
    }

    #[test]
    fn il_riassunto_tiene_la_sonda_piu_veloce_di_ogni_relay_dal_piu_vicino() {
        let euc = url("https://euc1-1.relay.n0.iroh.link./");
        let use_ = url("https://use1-1.relay.n0.iroh.link./");
        let tempi = [
            (&use_, Duration::from_millis(140)),
            (&euc, Duration::from_millis(60)),
            (&euc, Duration::from_millis(35)),
            (&use_, Duration::from_millis(120)),
        ];
        let (casa, tempi) = riassunto(Some(&use_), tempi.into_iter());
        assert_eq!(casa.as_deref(), Some("use1-1"));
        assert_eq!(
            tempi,
            vec![
                ("euc1-1".to_owned(), Duration::from_millis(35)),
                ("use1-1".to_owned(), Duration::from_millis(120)),
            ]
        );
    }

    #[test]
    fn dopo_un_cambio_di_rete_si_scrivono_due_rapporti() {
        let da_scrivere = AtomicU8::new(RAPPORTI_DOPO_IL_CAMBIO);
        assert!(scala(&da_scrivere));
        assert!(scala(&da_scrivere));
        assert!(!scala(&da_scrivere));
        assert_eq!(da_scrivere.load(Ordering::Acquire), 0);
    }

    #[test]
    fn la_riga_dice_casa_prima_motivo_e_tempi_e_niente_altro() {
        let tempi = vec![
            ("euc1-1".to_owned(), Duration::from_millis(35)),
            ("use1-1".to_owned(), Duration::from_millis(120)),
        ];
        assert_eq!(
            riga(Motivo::CambioDiRete, Some("use1-1"), Some("euc1-1"), &tempi),
            "relay di casa use1-1, prima euc1-1 (cambio di rete); tempi ms: euc1-1=35 use1-1=120"
        );
        assert_eq!(
            riga(Motivo::Primo, Some("euc1-1"), None, &tempi),
            "relay di casa euc1-1 (avvio); tempi ms: euc1-1=35 use1-1=120"
        );
        // Stesso relay dopo un cambio di rete: niente «prima».
        assert_eq!(
            riga(Motivo::CambioDiRete, Some("euc1-1"), Some("euc1-1"), &[]),
            "relay di casa euc1-1 (cambio di rete); tempi ms: nessuno"
        );
        assert_eq!(
            riga(Motivo::CambioDiCasa, None, Some("euc1-1"), &[]),
            "relay di casa nessuno, prima euc1-1 (cambio del relay di casa); tempi ms: nessuno"
        );
    }
}
