//! Il battito di salute: una riga `[salute]` al minuto. Vedi `sonda`.
//!
//! Un esempio, dal telefono:
//!
//! ```text
//! [salute] cpu=14.2% fili=42 piu=[rymembra-analis 9.1%, intensita 3.8%, tokio-runtime-w 0.6%]
//!   mem_mib=183 batteria=71% carica=no temp=36.5 termico=1 schermo=spento doze=no
//!   risparmio=no rete=wifi consumo=no suona=sì analisi_a_batteria=no
//!   lontano=acceso presenti=1 in_volo=1 vie=[windows relay 92ms]
//! ```
//!
//! Il processore è in percento di **un** nucleo, nel minuto appena passato:
//! 100% è un nucleo occupato tutto il minuto. Sul computer i fili non ci sono
//! — Windows li dice solo con chiamate che qui non valgono il loro peso — e al
//! posto del telefono c'è se si va a batteria.

use std::collections::HashMap;
use std::time::{Duration, Instant};

use rymembra_barra::processo::{Campione, campione};

use crate::nota;
use crate::nucleo::Nucleo;

/// Ogni quanto. Un minuto: abbastanza per vedere un riscaldamento che dura,
/// abbastanza poco da non riempire il diario — sessanta righe l'ora.
const PASSO: Duration = Duration::from_secs(60);

/// Quanti fili nella riga, i più affamati.
const FILI_NELLA_RIGA: usize = 5;

/// Sotto quanto, in percento di un nucleo, un filo non vale la riga.
const SOGLIA_DEL_FILO: f64 = 0.1;

/// Il nome del filo, per il debugger e per la sua stessa riga.
const NOME: &str = "rymembra-battito";

/// Avvia il filo del battito. Non si ferma mai da sé: esce con
/// l'applicazione.
pub(crate) fn avvia(nucleo: &Nucleo) {
    let nucleo = nucleo.clone();
    let partito = std::thread::Builder::new()
        .name(NOME.to_owned())
        .spawn(move || {
            let mut prima = campione();
            let mut quando = Instant::now();
            loop {
                std::thread::sleep(PASSO);
                if crate::spegnimento::in_uscita() {
                    return;
                }
                let adesso = campione();
                let trascorso = quando.elapsed();
                quando = Instant::now();
                // Un panico qui — un ponte che risponde storto — perde una
                // riga, non il filo.
                let _ = crate::stato::sorvegliato(NOME, || {
                    nota!(
                        "[salute] {} {} {} lontano={}",
                        processore(prima.as_ref(), adesso.as_ref(), trascorso),
                        dispositivo(),
                        musica_e_analisi(),
                        crate::lontano::per_il_battito(&nucleo)
                    );
                });
                prima = adesso;
            }
        });
    if let Err(err) = partito {
        nota!("[avvio] il filo del battito di salute non è partito: {err}");
    }
}

/// Il processore e la memoria fra due campioni: `cpu=… fili=… piu=[…]
/// mem_mib=…`, o `cpu=?` dove il sistema non risponde.
fn processore(prima: Option<&Campione>, adesso: Option<&Campione>, trascorso: Duration) -> String {
    let (Some(prima), Some(adesso)) = (prima, adesso) else {
        return "cpu=?".to_owned();
    };
    let percento = |speso: Duration| {
        let muro = trascorso.as_secs_f64();
        if muro > 0.0 {
            speso.as_secs_f64() / muro * 100.0
        } else {
            0.0
        }
    };
    let mut riga = format!(
        "cpu={:.1}%",
        percento(adesso.processore.saturating_sub(prima.processore))
    );
    if !adesso.fili.is_empty() {
        let di_prima: HashMap<u64, Duration> = prima
            .fili
            .iter()
            .map(|filo| (filo.id, filo.processore))
            .collect();
        // Un filo nato nel minuto conta tutto quel che ha speso.
        let mut affamati: Vec<(&str, f64)> = adesso
            .fili
            .iter()
            .map(|filo| {
                let speso = filo
                    .processore
                    .saturating_sub(di_prima.get(&filo.id).copied().unwrap_or_default());
                (filo.nome.as_str(), percento(speso))
            })
            .filter(|(_, quanto)| *quanto >= SOGLIA_DEL_FILO)
            .collect();
        affamati.sort_by(|a, b| b.1.total_cmp(&a.1));
        let piu: Vec<String> = affamati
            .iter()
            .take(FILI_NELLA_RIGA)
            .map(|(nome, quanto)| format!("{} {quanto:.1}%", nome_del_filo(nome)))
            .collect();
        riga.push_str(&format!(
            " fili={} piu=[{}]",
            adesso.fili.len(),
            piu.join(", ")
        ));
    }
    if let Some(byte) = adesso.memoria {
        riga.push_str(&format!(" mem_mib={}", byte >> 20));
    }
    riga
}

/// Il nome di un filo com'è sicuro scriverlo: lettere, cifre, `-` e `_`, al
/// più sedici. I nomi li danno i programmi, non le persone; ma un nome vuoto
/// si vede lo stesso.
fn nome_del_filo(nome: &str) -> String {
    let pulito: String = nome
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | ':'))
        .take(16)
        .collect();
    if pulito.is_empty() {
        "?".to_owned()
    } else {
        pulito
    }
}

/// Come sta il telefono: batteria, temperatura, stato termico, schermo, Doze,
/// risparmio e rete. Vedi `rymembra_android::sistema::SaluteDelTelefono`.
#[cfg(target_os = "android")]
fn dispositivo() -> String {
    match rymembra_android::sistema::salute() {
        Ok(salute) => format!(
            "batteria={} carica={} temp={} termico={} schermo={} doze={} risparmio={} rete={} consumo={}",
            salute
                .batteria
                .map_or_else(|| "?".to_owned(), |b| format!("{b}%")),
            si_no(salute.in_carica),
            salute
                .temperatura
                .map_or_else(|| "?".to_owned(), |t| format!("{:.1}", f64::from(t) / 10.0)),
            salute
                .termico
                .map_or_else(|| "?".to_owned(), |t| t.to_string()),
            if salute.schermo { "acceso" } else { "spento" },
            si_no(salute.doze),
            si_no(salute.risparmio),
            salute
                .rete
                .chars()
                .filter(char::is_ascii_alphanumeric)
                .take(8)
                .collect::<String>(),
            si_no(salute.consumo),
        ),
        Err(err) => format!("telefono=? causa={err}"),
    }
}

/// Sul computer: se si va a batteria, quando Windows lo sa.
#[cfg(not(target_os = "android"))]
fn dispositivo() -> String {
    format!(
        "corrente={}",
        match rymembra_barra::a_batteria() {
            Some(true) => "batteria",
            Some(false) => "rete",
            None => "?",
        }
    )
}

/// Se la musica suona, e se l'analisi sta cedendo alla batteria del telefono.
fn musica_e_analisi() -> String {
    format!(
        "suona={} analisi_a_batteria={}",
        si_no(crate::analisi::suona()),
        si_no(crate::analisi::ferma_per_la_batteria())
    )
}

const fn si_no(vero: bool) -> &'static str {
    if vero { "sì" } else { "no" }
}

#[cfg(test)]
mod prove {
    use super::*;
    use rymembra_barra::processo::Filo;

    fn filo(id: u64, nome: &str, ms: u64) -> Filo {
        Filo {
            id,
            nome: nome.to_owned(),
            processore: Duration::from_millis(ms),
        }
    }

    #[test]
    fn il_minuto_dice_chi_ha_lavorato_e_quanto() {
        let prima = Campione {
            processore: Duration::from_secs(10),
            memoria: Some(100 << 20),
            fili: vec![filo(1, "rymembra-analis", 5_000), filo(2, "pigro", 1_000)],
        };
        let adesso = Campione {
            processore: Duration::from_secs(40),
            memoria: Some(180 << 20),
            fili: vec![
                filo(1, "rymembra-analis", 29_000),
                filo(2, "pigro", 1_000),
                // Nato nel minuto: conta tutto quel che ha speso.
                filo(3, "tokio-runtime-w", 600),
            ],
        };
        let riga = processore(Some(&prima), Some(&adesso), Duration::from_secs(60));
        assert_eq!(
            riga,
            "cpu=50.0% fili=3 piu=[rymembra-analis 40.0%, tokio-runtime-w 1.0%] mem_mib=180"
        );
    }

    #[test]
    fn senza_campioni_o_senza_fili_si_dice_quel_che_c_e() {
        assert_eq!(processore(None, None, PASSO), "cpu=?");
        let solo_il_processo = Campione {
            processore: Duration::from_secs(3),
            memoria: None,
            fili: Vec::new(),
        };
        assert_eq!(
            processore(
                Some(&Campione::default()),
                Some(&solo_il_processo),
                Duration::from_secs(60)
            ),
            "cpu=5.0%"
        );
    }

    #[test]
    fn un_nome_di_filo_si_scrive_pulito() {
        assert_eq!(nome_del_filo("rymembra-analisi"), "rymembra-analisi");
        assert_eq!(nome_del_filo("strano [nome]\n"), "stranonome");
        assert_eq!(nome_del_filo(""), "?");
    }
}
