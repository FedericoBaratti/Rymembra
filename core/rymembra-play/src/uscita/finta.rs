//! L'uscita senza scheda audio, per il banco di prova.
//!
//! # A cosa serve
//!
//! A misurare il motore intero — il filo della decodifica, l'anello, la
//! callback — su una macchina che una scheda non ce l'ha o non deve suonare:
//! il banco dello streaming fa girare cinque minuti di musica attraverso una
//! rete finta, e quel che conta sono i campioni serviti a vuoto e i tempi dei
//! comandi, non il suono.
//!
//! # Perché la callback è quella vera
//!
//! Perché i campioni a vuoto li conta lei. Un consumatore scritto apposta per
//! il banco conterebbe a modo suo — senza la porta, senza lo svuotamento, senza
//! l'avvio programmato — e il banco misurerebbe un motore che non esiste. Qui
//! un filo chiama [`super::riempi`], la stessa funzione che `cpal` chiama, con
//! un blocco ogni [`PERIODO`]: cambia solo chi tiene il metronomo.
//!
//! # Cosa non fa
//!
//! Non riposa. Il flusso vero in pausa si ferma, e la callback con lui; qui il
//! filo continua a girare, perché un banco che dorme non misura. La callback
//! in pausa scrive zeri senza toccare l'anello, come quella vera nei trenta
//! secondi prima del riposo.

use std::sync::Arc;
use std::sync::mpsc;
use std::time::{Duration, Instant};

use rymembra_domain::errors::{AppError, ErrorCode};

use super::{
    Andamento, Battito, Filtro, FormatoUscita, Ordine, Ponte, Spia, StatoEq, Uscita, Veglia, Voce,
    a_f32, riempi,
};
use crate::Condiviso;
use crate::equalizzatore::Coefficienti;

/// Ogni quanto il filo serve un blocco.
///
/// Dieci millisecondi: il periodo di un dispositivo in modalità condivisa su
/// Windows. Più lungo, e la stretta di mano dello svuotamento — che aspetta la
/// callback un decimo di secondo — comincerebbe a scadere da sola.
const PERIODO: Duration = Duration::from_millis(10);

/// Quanto il blocco «aspetta nel buffer del dispositivo», per il battito.
///
/// Due periodi, come un dispositivo vero in modalità condivisa. Non cambia
/// quanti campioni escono: serve solo all'ancora, che senza un anticipo
/// plausibile direbbe che il suono esce nell'istante in cui lo si consegna.
const ANTICIPO: Duration = Duration::from_millis(20);

/// Apre l'uscita finta, alla forma chiesta.
///
/// # Errori
///
/// `playback.engineUnavailable` se il filo non parte.
pub(crate) fn apri_finta(
    anello: rtrb::Consumer<f32>,
    coefficienti: rtrb::Consumer<Coefficienti>,
    campioni_spettro: rtrb::Producer<f32>,
    condiviso: Arc<Condiviso>,
    formato: FormatoUscita,
) -> Result<Uscita, AppError> {
    let (ordini, ricevi) = mpsc::channel::<Ordine>();
    let veglia = Arc::new(Veglia::nuova());
    let mut voce = Voce {
        lettore: anello,
        andamento: Andamento::nuovo(formato.frequenza),
        filtro: Filtro {
            stato: StatoEq::nuovo(),
            ricevi: coefficienti,
        },
        spia: Spia {
            manda: campioni_spettro,
            somma: 0.0,
            quanti: 0,
        },
        veglia,
    };
    std::thread::Builder::new()
        .name("rymembra-uscita-finta".to_owned())
        .spawn(move || metronomo(&ricevi, &mut voce, &condiviso, formato))
        .map_err(|err| {
            AppError::new(ErrorCode::PlaybackEngineUnavailable)
                .with_cause(format!("filo dell'uscita finta: {err}"))
        })?;
    Ok(Uscita {
        formato,
        dispositivo: "banco".to_owned(),
        era_predefinito: true,
        bluetooth: false,
        integrata: None,
        ponte: Ponte::default(),
        ordini: Arc::new(ordini),
    })
}

/// Il giro del filo: un blocco ogni [`PERIODO`], finché l'`Uscita` è viva.
///
/// I blocchi si contano sul tempo passato dall'inizio e non uno per risveglio:
/// un filo svegliato in ritardo dallo scheduler serve quelli arretrati, così
/// in cinque minuti escono cinque minuti di fotogrammi — un metronomo che
/// perdesse i colpi farebbe sembrare la rete più svelta di quel che è.
#[expect(
    clippy::integer_division,
    reason = "i fotogrammi di un periodo: il resto è meno di un fotogramma su \
              centinaia, e il conto dei blocchi è sul tempo, non su questo numero"
)]
fn metronomo(
    ordini: &mpsc::Receiver<Ordine>,
    voce: &mut Voce,
    condiviso: &Condiviso,
    formato: FormatoUscita,
) {
    let canali = usize::from(formato.canali.max(1));
    let periodo_ms = u32::try_from(PERIODO.as_millis()).unwrap_or(10).max(1);
    let per_blocco = usize::try_from(formato.frequenza / (1000 / periodo_ms)).unwrap_or(480);
    let mut dati = vec![0.0_f32; per_blocco.saturating_mul(canali)];
    let anticipo_ns = u64::try_from(ANTICIPO.as_nanos()).unwrap_or(0);
    let inizio = Instant::now();
    let mut serviti: u32 = 0;
    loop {
        let prossimo = inizio + PERIODO.saturating_mul(serviti);
        let attesa = prossimo.saturating_duration_since(Instant::now());
        match ordini.recv_timeout(attesa) {
            // La callback gira sempre: chi suona il campanello ha già quel
            // che voleva.
            Ok(Ordine::Sveglia(risposta)) => {
                let _ = risposta.send(());
                continue;
            }
            Err(mpsc::RecvTimeoutError::Timeout) => {}
            Err(mpsc::RecvTimeoutError::Disconnected) => return,
        }
        while inizio + PERIODO.saturating_mul(serviti) <= Instant::now() {
            let ingresso_ns = crate::tempo::adesso_ns();
            let battito = Battito {
                playback_ns: ingresso_ns.saturating_add(anticipo_ns),
                anticipo_ns,
                frequenza: formato.frequenza,
                ingresso_ns,
            };
            riempi(&mut dati, voce, condiviso, &battito, a_f32);
            serviti = serviti.saturating_add(1);
        }
    }
}
