//! Quanto lavora questo processo: il tempo di processore, la memoria e — dove
//! il sistema lo dice senza chiedere niente — i fili uno per uno.
//!
//! # Perché sta qui
//!
//! Lo chiede il battito di salute delle build di prova (`sonda` nell'app), che
//! una volta al minuto scrive nel diario chi sta scaldando il telefono. Su
//! Windows le due risposte arrivano da `GetProcessTimes` e
//! `K32GetProcessMemoryInfo`, due chiamate `unsafe`: stanno in questo crate,
//! l'unico con l'eccezione dichiarata, come quelle di [`crate::Sottofondo`].
//! Su Android e su Linux arrivano da `/proc`, che è testo e non chiede
//! `unsafe` a nessuno: lì ci sono anche i fili, col loro nome.
//!
//! Altrove [`campione`] risponde `None`, e chi chiede scrive che non si sa.

use std::time::Duration;

/// Quel che si sa del processo in questo istante. I tempi sono cumulativi,
/// dall'avvio: chi li confronta fra due campioni sa quanto si è lavorato in
/// mezzo.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Campione {
    /// Processore usato, utente più sistema, da tutti i fili.
    pub processore: Duration,
    /// Memoria residente, in byte, se il sistema la dice.
    pub memoria: Option<u64>,
    /// I fili, ognuno col suo processore. Vuoto dove non si sa (Windows).
    pub fili: Vec<Filo>,
}

/// Un filo del processo.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Filo {
    /// L'identità del filo per il sistema: distingue due fili con lo stesso
    /// nome fra un campione e l'altro.
    pub id: u64,
    /// Il nome, come il sistema lo tiene: su Linux e Android al più quindici
    /// byte — «rymembra-analisi» diventa «rymembra-analis».
    pub nome: String,
    /// Processore usato da questo filo, dall'avvio.
    pub processore: Duration,
}

/// Il campione di adesso, o `None` dove il sistema non lo dice.
#[must_use]
pub fn campione() -> Option<Campione> {
    #[cfg(any(target_os = "linux", target_os = "android"))]
    {
        da_proc()
    }
    #[cfg(windows)]
    {
        da_windows()
    }
    #[cfg(not(any(target_os = "linux", target_os = "android", windows)))]
    {
        None
    }
}

/// I tick di `/proc` al secondo: `USER_HZ`, cento su Linux e su Android. Non
/// si chiede a `sysconf`, che vorrebbe `unsafe`: il valore è fisso per
/// l'interfaccia di `/proc`, non per il kernel.
#[cfg_attr(
    not(any(target_os = "linux", target_os = "android", test)),
    allow(dead_code, reason = "lo usa solo la lettura di /proc")
)]
const TICK_AL_SECONDO: u64 = 100;

/// Utente più sistema da una riga di `/proc/<…>/stat`.
///
/// Il nome del filo sta fra parentesi e può contenere spazi e parentesi: i
/// campi si contano **dopo l'ultima** `)`. Lì il primo è lo stato (il campo 3
/// del manuale), e `utime` e `stime` sono il 14 e il 15, cioè l'undicesimo e
/// il dodicesimo dopo la parentesi.
#[cfg_attr(
    not(any(target_os = "linux", target_os = "android", test)),
    allow(dead_code, reason = "lo usa solo la lettura di /proc")
)]
fn tempo_da_stat(riga: &str) -> Option<Duration> {
    let (_, resto) = riga.rsplit_once(')')?;
    let mut campi = resto.split_whitespace().skip(11);
    let utente: u64 = campi.next()?.parse().ok()?;
    let sistema: u64 = campi.next()?.parse().ok()?;
    let tick = utente.saturating_add(sistema);
    Some(Duration::from_millis(
        tick.saturating_mul(1_000)
            .checked_div(TICK_AL_SECONDO)
            .unwrap_or(0),
    ))
}

/// La memoria residente da `/proc/self/status`: la riga `VmRSS:`, in kB.
#[cfg_attr(
    not(any(target_os = "linux", target_os = "android", test)),
    allow(dead_code, reason = "lo usa solo la lettura di /proc")
)]
fn memoria_da_status(testo: &str) -> Option<u64> {
    let riga = testo.lines().find(|riga| riga.starts_with("VmRSS:"))?;
    let kb: u64 = riga
        .trim_start_matches("VmRSS:")
        .split_whitespace()
        .next()?
        .parse()
        .ok()?;
    Some(kb.saturating_mul(1_024))
}

#[cfg(any(target_os = "linux", target_os = "android"))]
fn da_proc() -> Option<Campione> {
    let processore = tempo_da_stat(&std::fs::read_to_string("/proc/self/stat").ok()?)?;
    let memoria = std::fs::read_to_string("/proc/self/status")
        .ok()
        .and_then(|testo| memoria_da_status(&testo));
    let mut fili = Vec::new();
    // Un filo che finisce fra la lista e la lettura non c'è più: si salta.
    if let Ok(voci) = std::fs::read_dir("/proc/self/task") {
        for voce in voci.flatten() {
            let Some(id) = voce
                .file_name()
                .to_str()
                .and_then(|nome| nome.parse::<u64>().ok())
            else {
                continue;
            };
            let cartella = voce.path();
            let Some(tempo) = std::fs::read_to_string(cartella.join("stat"))
                .ok()
                .and_then(|riga| tempo_da_stat(&riga))
            else {
                continue;
            };
            let nome = std::fs::read_to_string(cartella.join("comm"))
                .map(|nome| nome.trim().to_owned())
                .unwrap_or_default();
            fili.push(Filo {
                id,
                nome,
                processore: tempo,
            });
        }
    }
    Some(Campione {
        processore,
        memoria,
        fili,
    })
}

#[cfg(windows)]
#[allow(
    unsafe_code,
    reason = "GetProcessTimes e K32GetProcessMemoryInfo non hanno un'interfaccia sicura: \
              ogni blocco dice perché è corretto"
)]
fn da_windows() -> Option<Campione> {
    use windows::Win32::Foundation::FILETIME;
    use windows::Win32::System::ProcessStatus::{K32GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS};
    use windows::Win32::System::Threading::{GetCurrentProcess, GetProcessTimes};

    let mut creato = FILETIME::default();
    let mut uscito = FILETIME::default();
    let mut sistema = FILETIME::default();
    let mut utente = FILETIME::default();
    // SAFETY: `GetCurrentProcess` restituisce la pseudo-maniglia del processo,
    // che non va chiusa. I quattro puntatori sono di `FILETIME` nostre, vive
    // per tutta la chiamata: Windows ci scrive e non le conserva.
    unsafe {
        GetProcessTimes(
            GetCurrentProcess(),
            &raw mut creato,
            &raw mut uscito,
            &raw mut sistema,
            &raw mut utente,
        )
    }
    .ok()?;
    let cento_ns =
        |tempo: FILETIME| (u64::from(tempo.dwHighDateTime) << 32) | u64::from(tempo.dwLowDateTime);
    let processore = Duration::from_nanos(
        cento_ns(sistema)
            .saturating_add(cento_ns(utente))
            .saturating_mul(100),
    );

    let mut contatori = PROCESS_MEMORY_COUNTERS::default();
    let dimensione = u32::try_from(std::mem::size_of::<PROCESS_MEMORY_COUNTERS>()).unwrap_or(0);
    // SAFETY: la stessa pseudo-maniglia, e una struttura nostra della
    // dimensione dichiarata: Windows la riempie e non la conserva.
    let letta =
        unsafe { K32GetProcessMemoryInfo(GetCurrentProcess(), &raw mut contatori, dimensione) };
    let memoria = letta
        .as_bool()
        .then(|| u64::try_from(contatori.WorkingSetSize).unwrap_or(u64::MAX));

    Some(Campione {
        processore,
        memoria,
        fili: Vec::new(),
    })
}

#[cfg(test)]
mod prove {
    use super::*;

    #[test]
    fn il_tempo_si_legge_dopo_l_ultima_parentesi() {
        // Un nome con uno spazio e una parentesi dentro: i campi si contano
        // dopo l'ultima `)`. utime = 250 tick, stime = 50: tre secondi.
        let riga =
            "1234 (filo (strano) x) S 1 1234 1234 0 -1 4194560 100 0 0 0 250 50 0 0 20 0 8 0";
        assert_eq!(tempo_da_stat(riga), Some(Duration::from_secs(3)));
        assert_eq!(tempo_da_stat("niente parentesi"), None);
        assert_eq!(tempo_da_stat("1 (corto) S 1 2"), None);
    }

    #[test]
    fn la_memoria_residente_si_legge_da_status() {
        let testo = "Name:\trymembra\nVmPeak:\t 900000 kB\nVmRSS:\t  186368 kB\nThreads:\t42\n";
        assert_eq!(memoria_da_status(testo), Some(186_368 * 1_024));
        assert_eq!(memoria_da_status("Name:\tx\n"), None);
    }

    /// Dove il sistema risponde, il processore usato cresce col lavoro.
    #[test]
    fn il_campione_vero_conta_il_lavoro() {
        let Some(prima) = campione() else {
            return;
        };
        let inizio = std::time::Instant::now();
        let mut conto = 0_u64;
        while inizio.elapsed() < Duration::from_millis(200) {
            conto = std::hint::black_box(conto.wrapping_add(1));
        }
        let dopo = campione().expect("il sistema rispondeva un istante fa");
        assert!(dopo.processore > prima.processore, "{prima:?} → {dopo:?}");
    }
}
