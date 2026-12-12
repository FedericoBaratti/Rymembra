//! Quel che il diario racconta di un brano suonato in rete.
//!
//! # A cosa serve
//!
//! A poter leggere, dopo, perché una sera lo streaming andava a scatti: da
//! quale strada arrivavano i byte, quanto ci metteva una richiesta, quante
//! volte chi leggeva è rimasto ad aspettare, quanto silenzio è uscito. Senza,
//! «andava a scatti» resta un ricordo, e la causa si indovina.
//!
//! # Che cosa scrive, e quanto
//!
//! **Una riga per brano**, quando finisce — il riassunto — e le anomalie
//! mentre suona: la musica che resta in attesa dei dati, la strada che cambia.
//! Non una riga per richiesta: un brano ne fa decine, e un diario che le
//! scrivesse tutte seppellirebbe quella che serve. Le anomalie hanno un tetto
//! per brano ([`ANOMALIE_PER_BRANO`]), e quelle oltre si contano nel riassunto.
//!
//! # Che cosa non scrive mai
//!
//! Né il brano — niente titolo, niente identificativo — né da dove arriva:
//! niente indirizzi, niente chiavi di dispositivo. Solo numeri: byte, tempi,
//! scostamenti dentro il file, e la strada come «diretta» o «relay».

use std::sync::{Arc, Mutex, PoisonError};
use std::time::Instant;

use rymembra_net::flusso::misure::{Misure, Passo, Riassunto};
use rymembra_play::Motore;

use crate::nota;

/// Quante anomalie si scrivono per brano, al più.
///
/// Otto: un brano su una rete che cade ogni minuto ne produce una al minuto,
/// e otto coprono una canzone. Su una rete che cade ogni secondo la nona riga
/// non direbbe niente che le prime otto non abbiano già detto.
const ANOMALIE_PER_BRANO: u32 = 8;

/// Quanti brani aperti e non ancora cominciati si ricordano: quello che suona,
/// quello in canna, e un paio aperti e poi lasciati da una coda che è cambiata.
const APERTI_TENUTI: usize = 4;

/// Ogni quanti giri dell'orologio si guarda la strada: l'orologio gira quattro
/// volte al secondo, e una strada che cambia — dal relay alla connessione
/// diretta, di solito una volta, nei primi secondi — non ha bisogno di più.
const GIRI_FRA_DUE_STRADE: u32 = 8;

/// Da dove arriva un brano in rete, per il riassunto.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Percorso {
    /// Una riga della libreria unica che sta su un altro dispositivo.
    Dispositivo,
    /// Una voce di una sessione di «Ascolta insieme».
    Insieme,
    /// Una cartella cloud.
    Nuvola,
    /// Un catalogo di solo ascolto.
    Catalogo,
}

impl Percorso {
    const fn nome(self) -> &'static str {
        match self {
            Self::Dispositivo => "dispositivo",
            Self::Insieme => "insieme",
            Self::Nuvola => "nuvola",
            Self::Catalogo => "catalogo",
        }
    }
}

/// La strada verso un dispositivo, in un istante: «diretta» o «relay», e il
/// tempo di andata e ritorno in millisecondi.
pub(crate) type Strada = (&'static str, u64);

/// Chi sa dire la strada di adesso. Lo dà chi apre il brano e conosce il
/// dispositivo; qui dentro resta una domanda senza nome.
pub(crate) type ChiedeLaStrada = Arc<dyn Fn() -> Option<Strada> + Send + Sync>;

thread_local! {
    /// La strada del brano che questo filo sta aprendo: vedi [`annota_la_strada`].
    static STRADA_IN_APERTURA: std::cell::RefCell<Option<ChiedeLaStrada>> =
        const { std::cell::RefCell::new(None) };
}

/// Chi apre la sorgente di un altro dispositivo lascia qui come chiedere la
/// strada; [`registra`], sullo stesso filo, un istante dopo, la raccoglie.
///
/// Un'etichetta sul filo e non un parametro, come `lontano::sfoglia::ConLaPagina`
/// e per la stessa ragione: fra chi conosce il dispositivo e chi conosce il
/// flusso c'è una chiusura che restituisce una sorgente e nient'altro, usata da
/// quattro strade che della strada non sanno che farsene.
pub(crate) fn annota_la_strada(chiede: ChiedeLaStrada) {
    STRADA_IN_APERTURA.with(|casella| *casella.borrow_mut() = Some(chiede));
}

/// Un brano aperto, con quel che serve a raccontarlo.
struct Aperto {
    track_id: i64,
    percorso: Percorso,
    misure: Arc<Misure>,
    strada: Option<ChiedeLaStrada>,
    /// La strada all'apertura.
    prima_strada: Option<Strada>,
}

/// Il brano che sta suonando.
struct Suona {
    aperto: Aperto,
    da: Instant,
    /// I campioni a vuoto del motore quando è cominciato, o quando il motore si
    /// è rifatto: vedi [`motore_rifatto`].
    vuoti: u64,
    /// La musica che il motore aveva già consegnato quando è cominciato, o
    /// quando si è rifatto, in millisecondi: vedi `Motore::suonati_ms`.
    suonati_ms: u64,
    /// Quel che i motori di prima hanno contato per questo brano: i campioni a
    /// vuoto e la musica consegnata, in millisecondi. Vedi [`motore_rifatto`].
    contati_prima: (u64, u64),
    ultima_strada: Option<Strada>,
    anomalie: u32,
    /// Da quando la musica aspetta i dati, se sta aspettando.
    in_attesa_da: Option<Instant>,
    giri: u32,
}

#[derive(Default)]
struct Stato {
    aperti: Vec<Aperto>,
    suona: Option<Suona>,
}

static STATO: Mutex<Option<Stato>> = Mutex::new(None);

fn con_lo_stato<R>(fai: impl FnOnce(&mut Stato) -> R) -> R {
    // Un lucchetto avvelenato non ferma la musica per una riga di diario.
    let mut stato = STATO.lock().unwrap_or_else(PoisonError::into_inner);
    fai(stato.get_or_insert_with(Stato::default))
}

/// Un brano in rete è stato aperto: da qui le sue misure si possono leggere.
pub(crate) fn registra(track_id: i64, percorso: Percorso, misure: Arc<Misure>) {
    let strada = STRADA_IN_APERTURA.with(|casella| casella.borrow_mut().take());
    let prima_strada = strada.as_ref().and_then(|chiede| chiede());
    con_lo_stato(|stato| {
        stato.aperti.retain(|aperto| aperto.track_id != track_id);
        if stato.aperti.len() >= APERTI_TENUTI {
            stato.aperti.remove(0);
        }
        stato.aperti.push(Aperto {
            track_id,
            percorso,
            misure,
            strada,
            prima_strada,
        });
    });
}

/// Si apre di nuovo il brano `track_id`: le misure di una sua apertura di
/// prima non sono più sue.
///
/// # Il difetto che chiude
///
/// Una voce si apre col suo `track_id` qualunque copia si scelga, e solo una
/// copia in rete [`registra`] le sue misure. Se la copia in rete si apriva e
/// poi la voce si riapriva da quella di qui — il PC che sparisce, il cambio
/// d'uscita in macchina del 2 dicembre — l'annuncio trovava ancora le misure
/// della copia in rete, e il riassunto attribuiva a un file del telefono le
/// richieste e i byte di un flusso che non suonava. Chi apre una voce chiama
/// questa prima di aprire: la copia in rete, se è lei, si registra dopo.
pub(crate) fn si_riapre(track_id: i64) {
    con_lo_stato(|stato| stato.aperti.retain(|aperto| aperto.track_id != track_id));
}

/// Il motore si è rifatto — l'uscita è cambiata, e un motore nuovo conta da
/// zero —: quel che il vecchio aveva contato per il brano che suona resta suo.
///
/// # Il difetto che chiude
///
/// Il riassunto sottraeva i contatori del motore nuovo dalla fotografia presa
/// sul vecchio, e la sottrazione satura dava zero: il 2 dicembre, in
/// macchina, un brano che aveva suonato 74 s diceva `suonato_s=0` e
/// `campioni_a_vuoto=0`. Chi rifà il motore chiama questa prima di buttare il
/// vecchio.
pub(crate) fn motore_rifatto(vecchio: &Motore, nuovo: &Motore) {
    con_lo_stato(|stato| {
        if let Some(suona) = stato.suona.as_mut() {
            riporta(
                suona,
                (vecchio.vuoti(), vecchio.suonati_ms()),
                (nuovo.vuoti(), nuovo.suonati_ms()),
            );
        }
    });
}

/// Il conto di [`motore_rifatto`]: i contatori sono `(vuoti, suonati_ms)`.
const fn riporta(suona: &mut Suona, vecchio: (u64, u64), nuovo: (u64, u64)) {
    suona.contati_prima = (
        suona
            .contati_prima
            .0
            .saturating_add(vecchio.0.saturating_sub(suona.vuoti)),
        suona
            .contati_prima
            .1
            .saturating_add(vecchio.1.saturating_sub(suona.suonati_ms)),
    );
    suona.vuoti = nuovo.0;
    suona.suonati_ms = nuovo.1;
}

/// Un brano ha cominciato a sentirsi: si chiude il riassunto di quello di
/// prima, e se questo arriva dalla rete comincia il suo.
pub(crate) fn iniziato(track_id: i64, motore: &Motore) {
    let (finito, vuoti, suonati_ms) = con_lo_stato(|stato| {
        let finito = stato.suona.take();
        let vuoti = motore.vuoti();
        let suonati_ms = motore.suonati_ms();
        let aperto = stato
            .aperti
            .iter()
            .position(|aperto| aperto.track_id == track_id)
            .map(|posto| stato.aperti.remove(posto));
        if let Some(aperto) = aperto {
            let ultima_strada = aperto.prima_strada;
            stato.suona = Some(Suona {
                aperto,
                da: Instant::now(),
                vuoti,
                suonati_ms,
                contati_prima: (0, 0),
                ultima_strada,
                anomalie: 0,
                in_attesa_da: None,
                giri: 0,
            });
        }
        (finito, vuoti, suonati_ms)
    });
    // I tempi del filo si ritirano a ogni brano, anche per un file: il
    // riassunto del brano in rete che viene dopo deve parlare solo di sé.
    let tempi = motore.ritira_i_tempi();
    if let Some(finito) = finito {
        riassumi(&finito, vuoti, suonati_ms, tempi);
    }
}

/// La musica si è fermata: si chiude il riassunto del brano che suonava.
pub(crate) fn fermato(motore: &Motore) {
    let finito = con_lo_stato(|stato| stato.suona.take());
    let tempi = motore.ritira_i_tempi();
    if let Some(finito) = finito {
        riassumi(&finito, motore.vuoti(), motore.suonati_ms(), tempi);
    }
}

/// Il brano in rete che sta suonando ha davanti la scorta che vuole? `None`
/// se quel che suona non arriva dalla rete, o non suona niente.
///
/// Lo chiede il preparatore del brano dopo, per non aprire il successivo —
/// che è un'altra richiesta sulla stessa linea — proprio mentre questo sta
/// ancora riempiendo il suo buffer.
pub(crate) fn il_corrente_e_comodo() -> Option<bool> {
    con_lo_stato(|stato| {
        stato
            .suona
            .as_ref()
            .map(|suona| suona.aperto.misure.comodo())
    })
}

/// Un giro dell'orologio del lettore: le anomalie del brano che suona.
///
/// `di_chi` è il brano di cui il motore sta raccontando la posizione, e
/// `in_attesa` è quel che la finestra mostra come «In attesa dei dati…».
pub(crate) fn giro(di_chi: Option<i64>, in_attesa: bool) {
    let righe = con_lo_stato(|stato| {
        let mut righe = Vec::new();
        let Some(suona) = stato.suona.as_mut() else {
            return righe;
        };
        if di_chi != Some(suona.aperto.track_id) {
            return righe;
        }
        match (in_attesa, suona.in_attesa_da) {
            (true, None) => {
                suona.in_attesa_da = Some(Instant::now());
                let adesso = suona.aperto.misure.riassunto();
                if anomalia(suona) {
                    righe.push(format!(
                        "[flusso] la musica aspetta i dati: percorso={} dopo_s={} richieste={} \
                         in_volo={} davanti_minimo={} attesa_max_ms={}",
                        suona.aperto.percorso.nome(),
                        suona.da.elapsed().as_secs(),
                        adesso.richieste,
                        adesso.in_volo_massimo,
                        adesso
                            .davanti_minimo
                            .map_or_else(|| "?".to_owned(), |b| b.to_string()),
                        adesso.attese.massimo_ms,
                    ));
                }
            }
            (false, Some(da)) => {
                suona.in_attesa_da = None;
                if anomalia(suona) {
                    righe.push(format!(
                        "[flusso] la musica riprende: percorso={} attesa_ms={}",
                        suona.aperto.percorso.nome(),
                        da.elapsed().as_millis(),
                    ));
                }
            }
            _ => {}
        }
        suona.giri = suona.giri.wrapping_add(1);
        if suona.giri % GIRI_FRA_DUE_STRADE == 0
            && let Some(chiede) = suona.aperto.strada.as_ref()
        {
            let adesso = chiede();
            let cambiata = match (suona.ultima_strada, adesso) {
                (Some((prima, _)), Some((ora, _))) => prima != ora,
                (None, Some(_)) => true,
                _ => false,
            };
            if cambiata {
                let prima = suona.ultima_strada.map_or("?", |(via, _)| via);
                suona.ultima_strada = adesso;
                if let Some((via, rtt_ms)) = adesso
                    && anomalia(suona)
                {
                    righe.push(format!(
                        "[flusso] la strada è cambiata: da={prima} a={via} rtt_ms={rtt_ms} \
                         dopo_s={}",
                        suona.da.elapsed().as_secs(),
                    ));
                }
            } else if adesso.is_some() {
                // La stessa strada: si tiene l'ultimo tempo di andata e
                // ritorno, che il riassunto riporta accanto a quello d'apertura.
                suona.ultima_strada = adesso;
            }
        }
        righe
    });
    // Fuori dal lucchetto: scrivere nel diario può aspettare il disco.
    for riga in righe {
        nota!("{riga}");
    }
}

/// Conta un'anomalia e dice se si può ancora scrivere.
const fn anomalia(suona: &mut Suona) -> bool {
    suona.anomalie = suona.anomalie.saturating_add(1);
    suona.anomalie <= ANOMALIE_PER_BRANO
}

/// La riga di riassunto di un brano in rete che ha finito di suonare.
fn riassumi(
    finito: &Suona,
    vuoti_adesso: u64,
    suonati_adesso_ms: u64,
    tempi: rymembra_play::Tempi,
) {
    let flusso = finito.aperto.misure.riassunto();
    let (vuoti, suonati_ms) = contati(finito, vuoti_adesso, suonati_adesso_ms);
    nota!(
        "{}",
        riga_di_riassunto(
            finito.aperto.percorso,
            finito.aperto.prima_strada,
            finito.ultima_strada,
            Durate {
                suonato_s: suonati_ms.checked_div(1000).unwrap_or(0),
                aperto_s: finito.da.elapsed().as_secs(),
            },
            &flusso,
            vuoti,
            tempi,
            finito.anomalie,
        )
    );
}

/// I campioni a vuoto e la musica consegnata (ms) per tutto il brano: quel
/// che hanno contato i motori di prima, e il motore di adesso dalla sua
/// fotografia.
const fn contati(suona: &Suona, vuoti_adesso: u64, suonati_adesso_ms: u64) -> (u64, u64) {
    (
        suona
            .contati_prima
            .0
            .saturating_add(vuoti_adesso.saturating_sub(suona.vuoti)),
        suona
            .contati_prima
            .1
            .saturating_add(suonati_adesso_ms.saturating_sub(suona.suonati_ms)),
    )
}

/// I due tempi di un brano, nella riga di riassunto.
///
/// # Il difetto che chiude
///
/// La riga aveva un solo tempo, `suonato_s`, ed era il tempo da quando il brano
/// era cominciato: pause comprese, e sul telefono senza il sonno, perché
/// l'orologio monotono di Android si ferma con lui. Nel diario del 1° dicembre
/// un brano lasciato in pausa quattro ore diceva `suonato_s=15952`. Adesso
/// `suonato_s` è la musica consegnata davvero, senza pause né attese, e
/// `aperto_s` il tempo da quando è cominciato.
#[derive(Debug, Clone, Copy)]
struct Durate {
    suonato_s: u64,
    aperto_s: u64,
}

/// Compone la riga di riassunto. Fuori da [`riassumi`] per poterla provare:
/// quel che si scrive nel diario è una promessa — niente indirizzi, niente
/// nomi — e una promessa si guarda con una prova.
#[expect(
    clippy::too_many_arguments,
    reason = "sono i numeri di una riga di diario, ognuno da un posto diverso: \
              un tipo che li raggruppasse esisterebbe per una chiamata sola"
)]
fn riga_di_riassunto(
    percorso: Percorso,
    prima_strada: Option<Strada>,
    ultima_strada: Option<Strada>,
    durate: Durate,
    flusso: &Riassunto,
    campioni_a_vuoto: u64,
    tempi: rymembra_play::Tempi,
    anomalie: u32,
) -> String {
    let strada = match (prima_strada, ultima_strada) {
        (Some((via, rtt)), Some((ultima, ultimo_rtt))) if via != ultima => {
            format!(" strada={via}>{ultima} rtt_ms={rtt}>{ultimo_rtt}")
        }
        (Some((via, rtt)), Some((_, ultimo_rtt))) if rtt != ultimo_rtt => {
            format!(" strada={via} rtt_ms={rtt}>{ultimo_rtt}")
        }
        (Some((via, rtt)), _) | (None, Some((via, rtt))) => {
            format!(" strada={via} rtt_ms={rtt}")
        }
        (None, None) => String::new(),
    };
    format!(
        "[flusso] brano in rete finito: percorso={}{strada} suonato_s={} aperto_s={} richieste={} \
         lasciate={} cadute={} in_volo={} kib={} kbit_s={} primo_byte_ms={}/{} richiesta_ms={}/{} \
         attese={} attesa_ms={}/{} salti={} davanti_minimo={} campioni_a_vuoto={campioni_a_vuoto} \
         ritardo_comandi_ms={} lettura_ms={} anomalie={anomalie} apertura=[{}] ultimo_salto=[{}]",
        percorso.nome(),
        durate.suonato_s,
        durate.aperto_s,
        flusso.richieste,
        flusso.lasciate,
        flusso.cadute,
        flusso.in_volo_massimo,
        flusso.byte.checked_div(1024).unwrap_or(0),
        flusso
            .byte_al_secondo()
            .saturating_mul(8)
            .checked_div(1000)
            .unwrap_or(0),
        flusso.primo_byte.media_ms(),
        flusso.primo_byte.massimo_ms,
        flusso.durata.media_ms(),
        flusso.durata.massimo_ms,
        flusso.attese.quanti,
        flusso.attese.media_ms(),
        flusso.attese.massimo_ms,
        flusso.salti,
        flusso
            .davanti_minimo
            .map_or_else(|| "?".to_owned(), |b| b.to_string()),
        tempi.ritardo_massimo_us.checked_div(1000).unwrap_or(0),
        tempi.lettura_massima_us.checked_div(1000).unwrap_or(0),
        passi(&flusso.apertura),
        passi(&flusso.ultimo_salto),
    )
}

/// Una sequenza di richieste, come `scostamento+byte@quando/quanto`.
fn passi(passi: &[Passo]) -> String {
    passi
        .iter()
        .map(|p| format!("{}+{}@{}/{}", p.da, p.byte, p.partita_ms, p.durata_ms))
        .collect::<Vec<_>>()
        .join(" ")
}

#[cfg(test)]
mod prove {
    use super::*;

    #[test]
    fn il_riassunto_dice_i_numeri_e_la_strada_e_nient_altro() {
        let misure = Misure::nuove();
        misure.parte(0, 0).arrivata(262_144);
        misure.salto();
        misure.parte(4_000_000, 0).arrivata(262_144);
        misure.attesa(std::time::Duration::from_millis(900));
        let riga = riga_di_riassunto(
            Percorso::Dispositivo,
            Some(("relay", 120)),
            Some(("diretta", 35)),
            Durate {
                suonato_s: 215,
                aperto_s: 230,
            },
            &misure.riassunto(),
            9_600,
            rymembra_play::Tempi {
                ritardo_ultimo_us: 1_000,
                ritardo_massimo_us: 42_000,
                giro_massimo_us: 50_000,
                lettura_massima_us: 7_000,
            },
            2,
        );
        assert!(riga.starts_with("[flusso] brano in rete finito: percorso=dispositivo"));
        for pezzo in [
            "strada=relay>diretta",
            "rtt_ms=120>35",
            "suonato_s=215 aperto_s=230",
            "richieste=2",
            "kib=512",
            "attese=1",
            "attesa_ms=900/900",
            "salti=1",
            "campioni_a_vuoto=9600",
            "ritardo_comandi_ms=42",
            "lettura_ms=7",
            "anomalie=2",
            "apertura=[0+262144@",
            "ultimo_salto=[4000000+262144@",
        ] {
            assert!(riga.contains(pezzo), "manca «{pezzo}» in: {riga}");
        }
        // Niente che somigli a un indirizzo, a una chiave o a un nome di file.
        for vietato in ["://", "\\", ".mp3", ".flac", "192.", "http"] {
            assert!(!riga.contains(vietato), "«{vietato}» in: {riga}");
        }
    }

    #[test]
    fn un_catalogo_non_ha_strada() {
        let riga = riga_di_riassunto(
            Percorso::Catalogo,
            None,
            None,
            Durate {
                suonato_s: 10,
                aperto_s: 12,
            },
            &Riassunto::default(),
            0,
            rymembra_play::Tempi::default(),
            0,
        );
        assert!(riga.contains("percorso=catalogo suonato_s=10"), "{riga}");
        assert!(!riga.contains("strada="), "{riga}");
    }

    fn un_brano_che_suona(vuoti: u64, suonati_ms: u64) -> Suona {
        Suona {
            aperto: Aperto {
                track_id: 1,
                percorso: Percorso::Nuvola,
                misure: Misure::nuove(),
                strada: None,
                prima_strada: None,
            },
            da: Instant::now(),
            vuoti,
            suonati_ms,
            contati_prima: (0, 0),
            ultima_strada: None,
            anomalie: 0,
            in_attesa_da: None,
            giri: 0,
        }
    }

    #[test]
    fn un_motore_rifatto_non_azzera_quel_che_il_brano_aveva_suonato() {
        // Il caso del 2 dicembre: il brano comincia col motore che aveva già
        // suonato 500 s, ne suona 74, l'uscita cambia, il motore nuovo conta da
        // zero e suona altri 40 s.
        let mut suona = un_brano_che_suona(1_000, 500_000);
        riporta(&mut suona, (1_300, 574_000), (0, 0));
        assert_eq!(contati(&suona, 50, 40_000), (350, 114_000));
        // Prima della correzione la sottrazione saturava: zero e zero.
        assert_eq!(
            (
                40_000_u64.saturating_sub(500_000),
                50_u64.saturating_sub(1_000)
            ),
            (0, 0)
        );
        // Due cambi di fila si sommano.
        riporta(&mut suona, (80, 60_000), (0, 0));
        assert_eq!(contati(&suona, 0, 10_000), (380, 144_000));
    }

    #[test]
    fn una_riapertura_toglie_le_misure_della_copia_di_prima() {
        registra(-77, Percorso::Dispositivo, Misure::nuove());
        si_riapre(-77);
        let rimasta = con_lo_stato(|stato| stato.aperti.iter().any(|a| a.track_id == -77));
        assert!(
            !rimasta,
            "le misure della copia in rete restavano alla voce"
        );
    }

    #[test]
    fn le_anomalie_hanno_un_tetto_per_brano() {
        let mut suona = un_brano_che_suona(0, 0);
        let scritte = (0..20).filter(|_| anomalia(&mut suona)).count();
        assert_eq!(scritte, usize::try_from(ANOMALIE_PER_BRANO).unwrap());
        assert_eq!(
            suona.anomalie, 20,
            "quelle non scritte si contano lo stesso"
        );
    }
}
