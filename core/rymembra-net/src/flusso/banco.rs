//! Una linea finta: il tempo di andata e ritorno, la banda, lo scarto e gli
//! stalli di una rete vera, senza la rete.
//!
//! # A cosa serve
//!
//! A misurare lo streaming prima e dopo una modifica con gli stessi numeri.
//! Una rete vera non si ripete: il 4G di oggi non è quello di ieri, e una
//! prova che dipende da lei dice com'era la rete, non com'è il codice. Qui la
//! linea è una tabella — tanti millisecondi a richiesta, tanti bit al secondo,
//! uno stallo ogni tanto — e due corse sullo stesso profilo attraversano gli
//! stessi ostacoli.
//!
//! # Che cosa modella, e che cosa no
//!
//! Ogni richiesta paga **un** giro di andata e ritorno prima del primo byte,
//! poi i suoi byte passano alla velocità della linea, divisa con le altre
//! richieste in volo: la banda è una sola, e chi ne chiede due volte tanto
//! non la raddoppia. Durante uno stallo non passa niente.
//!
//! Non modella la partenza lenta di una connessione, né le perdite: sono
//! effetti del trasporto, che la prova su una rete vera vede e questa no.
//! Quel che resta è abbastanza per le domande a cui il banco deve rispondere
//! — quante richieste partono, quando, quanto grandi, e quanto resta fermo
//! chi legge.
//!
//! # Il tempo è quello vero
//!
//! Cinque minuti di musica attraverso questa linea durano cinque minuti:
//! dall'altra parte c'è il motore, che consuma l'anello col suo metronomo. Gli
//! istanti però sono **dovuti**, non contati a sonni: ogni fetta ha la sua ora
//! sul calendario della linea, e un filo svegliato tardi non la sposta — così
//! la banda è quella dichiarata anche su una macchina carica.

use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

use rymembra_domain::errors::{AppError, ErrorCode};

use super::Sorgente;
use crate::http::Pezzo;

/// Come si comporta una linea.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Profilo {
    /// Il tempo di andata e ritorno, al centro.
    pub rtt: Duration,
    /// Di quanto il tempo di andata e ritorno si scosta, in più o in meno, a
    /// ogni richiesta.
    pub scarto: Duration,
    /// La banda, in bit al secondo.
    pub bit_al_secondo: u64,
    /// Uno stallo che torna: quanto dura, e ogni quanto comincia.
    pub stallo: Option<(Duration, Duration)>,
}

impl Profilo {
    /// «4G buono, via relay»: 120 ms ± 40, 8 Mbit/s.
    pub const A: Self = Self {
        rtt: Duration::from_millis(120),
        scarto: Duration::from_millis(40),
        bit_al_secondo: 8_000_000,
        stallo: None,
    };

    /// «4G scarso»: 300 ms ± 150, 2,5 Mbit/s, e quattro secondi di stallo
    /// ogni sessanta.
    pub const B: Self = Self {
        rtt: Duration::from_millis(300),
        scarto: Duration::from_millis(150),
        bit_al_secondo: 2_500_000,
        stallo: Some((Duration::from_secs(4), Duration::from_secs(60))),
    };

    /// «Il PC di casa su FTTC che serve»: 40 ms, 10 Mbit/s.
    pub const C: Self = Self {
        rtt: Duration::from_millis(40),
        scarto: Duration::ZERO,
        bit_al_secondo: 10_000_000,
        stallo: None,
    };

    /// «Un relay pubblico»: 110 ms ± 30, 0,9 Mbit/s. Meno di un FLAC da CD,
    /// che ne chiede da uno a uno e due: la linea su cui un FLAC non può
    /// tenere il passo, come nel diario del telefono del 1° dicembre.
    pub const R: Self = Self {
        rtt: Duration::from_millis(110),
        scarto: Duration::from_millis(30),
        bit_al_secondo: 900_000,
        stallo: None,
    };
}

/// Quanto dura una fetta di banda.
///
/// Venti millisecondi: abbastanza corta perché due richieste insieme si
/// alternino fitte — la banda si divide davvero, non a turni di secondi — e
/// perché un annullo si veda subito; abbastanza lunga da non fare di ogni
/// kilobyte un risveglio.
const FETTA: Duration = Duration::from_millis(20);

/// Ogni quanto chi aspetta guarda se qualcuno ha smesso di volerlo.
const RESPIRO: Duration = Duration::from_millis(5);

/// Il calendario della linea, sotto il lucchetto.
#[derive(Debug)]
struct Stato {
    /// Da quando la linea è libera per la prossima fetta.
    libera_da: Instant,
    /// Il generatore dello scarto: uno xorshift, che con lo stesso seme dà la
    /// stessa sequenza. Una dipendenza per dei numeri a caso sarebbe un crate
    /// in più per quattro righe.
    seme: u64,
    in_volo: u32,
    in_volo_massimo: u32,
    richieste: u64,
}

/// Una linea finta, condivisa da tutte le richieste che ci passano.
#[derive(Debug)]
pub struct Linea {
    profilo: Profilo,
    nata: Instant,
    stato: Mutex<Stato>,
}

impl Linea {
    /// Una linea con questo profilo. Lo stesso `seme` dà la stessa sequenza
    /// di scarti.
    #[must_use]
    pub fn nuova(profilo: Profilo, seme: u64) -> Arc<Self> {
        let adesso = Instant::now();
        Arc::new(Self {
            profilo,
            nata: adesso,
            stato: Mutex::new(Stato {
                libera_da: adesso,
                // Lo xorshift non esce mai dallo zero.
                seme: seme.max(1),
                in_volo: 0,
                in_volo_massimo: 0,
                richieste: 0,
            }),
        })
    }

    fn stato(&self) -> std::sync::MutexGuard<'_, Stato> {
        self.stato.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Quante richieste sono passate, e quante insieme al massimo.
    #[must_use]
    pub fn conti(&self) -> (u64, u32) {
        let stato = self.stato();
        (stato.richieste, stato.in_volo_massimo)
    }

    /// Il tempo di andata e ritorno di questa richiesta: il centro, più o
    /// meno lo scarto.
    fn giro(&self, stato: &mut Stato) -> Duration {
        let mut x = stato.seme;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        stato.seme = x;
        let scarto_ns = u64::try_from(self.profilo.scarto.as_nanos()).unwrap_or(0);
        if scarto_ns == 0 {
            return self.profilo.rtt;
        }
        // Un numero fra zero e due volte lo scarto, da cui si toglie lo
        // scarto: uniforme intorno al centro.
        let spostato = x.checked_rem(scarto_ns.saturating_mul(2)).unwrap_or(0);
        let rtt_ns = u64::try_from(self.profilo.rtt.as_nanos()).unwrap_or(0);
        Duration::from_nanos(rtt_ns.saturating_add(spostato).saturating_sub(scarto_ns))
    }

    /// Se `quando` cade in uno stallo, la fine di quello stallo.
    ///
    /// Gli stalli cominciano a ogni multiplo del loro periodo, il primo dopo
    /// un periodo intero: una linea che nasce ferma non lascerebbe partire
    /// nemmeno il brano, e quel che si misurerebbe è l'avvio, non lo stallo.
    fn dopo_lo_stallo(&self, quando: Instant) -> Instant {
        let Some((durata, ogni)) = self.profilo.stallo else {
            return quando;
        };
        let ogni_ns = ogni.as_nanos().max(1);
        let passato = quando.saturating_duration_since(self.nata).as_nanos();
        let giri = passato.checked_div(ogni_ns).unwrap_or(0);
        if giri == 0 {
            return quando;
        }
        let dentro = passato.saturating_sub(giri.saturating_mul(ogni_ns));
        if dentro >= durata.as_nanos() {
            return quando;
        }
        let resta = durata.as_nanos().saturating_sub(dentro);
        quando + Duration::from_nanos(u64::try_from(resta).unwrap_or(u64::MAX))
    }

    /// Dorme fino a `quando`, guardando `avanti`. `false` se ha detto di no.
    fn aspetta(quando: Instant, avanti: &dyn Fn() -> bool) -> bool {
        loop {
            if !avanti() {
                return false;
            }
            let resta = quando.saturating_duration_since(Instant::now());
            if resta.is_zero() {
                return true;
            }
            std::thread::sleep(resta.min(RESPIRO));
        }
    }

    /// Fa passare una richiesta di `quanti` byte: un giro di andata e ritorno,
    /// poi i byte, una fetta alla volta. `arriva` sente ogni fetta consegnata.
    ///
    /// `false` se `avanti` ha detto di no prima della fine.
    pub fn trasporta(
        &self,
        quanti: u64,
        avanti: &dyn Fn() -> bool,
        arriva: &mut dyn FnMut(u64),
    ) -> bool {
        let giro = {
            let mut stato = self.stato();
            stato.richieste = stato.richieste.saturating_add(1);
            stato.in_volo = stato.in_volo.saturating_add(1);
            stato.in_volo_massimo = stato.in_volo_massimo.max(stato.in_volo);
            self.giro(&mut stato)
        };
        let riuscita = self.trasporta_dentro(giro, quanti, avanti, arriva);
        let mut stato = self.stato();
        stato.in_volo = stato.in_volo.saturating_sub(1);
        riuscita
    }

    fn trasporta_dentro(
        &self,
        giro: Duration,
        quanti: u64,
        avanti: &dyn Fn() -> bool,
        arriva: &mut dyn FnMut(u64),
    ) -> bool {
        // Il giro si paga anche dentro uno stallo: la risposta parte quando
        // la linea riprende.
        let primo = self.dopo_lo_stallo(Instant::now() + giro);
        if !Self::aspetta(primo, avanti) {
            return false;
        }
        let byte_al_secondo = self
            .profilo
            .bit_al_secondo
            .checked_div(8)
            .unwrap_or(0)
            .max(1);
        let fetta_ms = u64::try_from(FETTA.as_millis()).unwrap_or(20);
        let per_fetta = byte_al_secondo
            .saturating_mul(fetta_ms)
            .checked_div(1000)
            .unwrap_or(1)
            .max(1);
        let mut resta = quanti;
        while resta > 0 {
            let adesso = resta.min(per_fetta);
            // La durata di questa fetta, in proporzione ai suoi byte: l'ultima
            // è più corta, e una richiesta piccola non paga una fetta intera.
            let durata = Duration::from_nanos(
                adesso
                    .saturating_mul(1_000_000_000)
                    .checked_div(byte_al_secondo)
                    .unwrap_or(0),
            );
            // Il posto sul calendario si prende sotto il lucchetto, il sonno
            // si fa fuori: due richieste insieme si alternano a fette.
            let consegna = {
                let mut stato = self.stato();
                let parte = self.dopo_lo_stallo(stato.libera_da.max(Instant::now()));
                stato.libera_da = parte + durata;
                stato.libera_da
            };
            if !Self::aspetta(consegna, avanti) {
                return false;
            }
            arriva(adesso);
            resta = resta.saturating_sub(adesso);
        }
        true
    }
}

/// Una sorgente dietro una linea: i byte sono quelli di `dentro`, il tempo è
/// quello della linea.
///
/// Di serie consegna i byte **mentre passano**, una fetta di linea alla
/// volta: è la forma di un catalogo letto con `Range`. Con
/// [`SuLinea::tutto_insieme`] li consegna a richiesta finita, come un servizio
/// di cui si riceve la risposta intera.
#[derive(Debug)]
pub struct SuLinea<S: Sorgente> {
    dentro: S,
    linea: Arc<Linea>,
    a_tratti: bool,
}

impl<S: Sorgente> SuLinea<S> {
    /// Mette `dentro` dietro `linea`.
    pub const fn nuova(dentro: S, linea: Arc<Linea>) -> Self {
        Self {
            dentro,
            linea,
            a_tratti: true,
        }
    }

    /// I byte arrivano tutti insieme, a richiesta finita.
    #[must_use]
    pub const fn tutto_insieme(mut self) -> Self {
        self.a_tratti = false;
        self
    }
}

/// L'errore di una richiesta lasciata sulla linea.
fn lasciata() -> AppError {
    AppError::new(ErrorCode::InternalAborted {
        what: Some("lettura sulla linea finta".to_owned()),
    })
}

impl<S: Sorgente> Sorgente for SuLinea<S> {
    fn pezzo(&self, da: u64, quanti: u64) -> Result<Pezzo, AppError> {
        self.pezzo_finche(da, quanti, &|| true)
    }

    fn pezzo_finche(
        &self,
        da: u64,
        quanti: u64,
        avanti: &dyn Fn() -> bool,
    ) -> Result<Pezzo, AppError> {
        let pezzo = self.dentro.pezzo(da, quanti)?;
        let byte = u64::try_from(pezzo.byte.len()).unwrap_or(u64::MAX);
        if self.linea.trasporta(byte, avanti, &mut |_| {}) {
            Ok(pezzo)
        } else {
            Err(lasciata())
        }
    }

    fn pezzo_a_tratti(
        &self,
        da: u64,
        quanti: u64,
        avanti: &dyn Fn() -> bool,
        arriva: &mut dyn FnMut(&[u8], Option<u64>),
    ) -> Result<Option<u64>, AppError> {
        if !self.a_tratti {
            let pezzo = self.pezzo_finche(da, quanti, avanti)?;
            arriva(&pezzo.byte, pezzo.totale);
            return Ok(pezzo.totale);
        }
        let pezzo = self.dentro.pezzo(da, quanti)?;
        let byte = u64::try_from(pezzo.byte.len()).unwrap_or(u64::MAX);
        let mut consegnati = 0_usize;
        let passati = self.linea.trasporta(byte, avanti, &mut |fetta| {
            let fino = consegnati
                .saturating_add(usize::try_from(fetta).unwrap_or(0))
                .min(pezzo.byte.len());
            arriva(
                pezzo.byte.get(consegnati..fino).unwrap_or(&[]),
                pezzo.totale,
            );
            consegnati = fino;
        });
        if passati {
            Ok(pezzo.totale)
        } else {
            Err(lasciata())
        }
    }
}

#[cfg(test)]
mod prove {
    use super::*;
    use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};

    /// Una linea svelta, per non far durare le prove quanto una canzone.
    const SVELTA: Profilo = Profilo {
        rtt: Duration::from_millis(40),
        scarto: Duration::ZERO,
        bit_al_secondo: 8_000_000,
        stallo: None,
    };

    #[test]
    fn una_richiesta_paga_un_giro_e_poi_la_banda() {
        let linea = Linea::nuova(SVELTA, 1);
        let inizio = Instant::now();
        let mut arrivati = 0_u64;
        // Centomila byte a un megabyte al secondo: cento millisecondi, più
        // quaranta di giro.
        assert!(linea.trasporta(100_000, &|| true, &mut |n| arrivati += n));
        let passato = inizio.elapsed();
        assert_eq!(arrivati, 100_000);
        assert!(
            passato >= Duration::from_millis(135) && passato < Duration::from_millis(400),
            "centoquaranta millisecondi attesi, passati {passato:?}"
        );
    }

    #[test]
    fn due_richieste_insieme_si_dividono_la_banda() {
        let linea = Linea::nuova(SVELTA, 1);
        let inizio = Instant::now();
        std::thread::scope(|s| {
            for _ in 0..2 {
                let linea = Arc::clone(&linea);
                s.spawn(move || {
                    assert!(linea.trasporta(100_000, &|| true, &mut |_| {}));
                });
            }
        });
        let passato = inizio.elapsed();
        // Insieme ci mettono quanto una da duecentomila: la banda non
        // raddoppia. Il giro invece lo pagano nello stesso momento.
        assert!(
            passato >= Duration::from_millis(235) && passato < Duration::from_millis(600),
            "duecentoquaranta millisecondi attesi, passati {passato:?}"
        );
        assert_eq!(linea.conti(), (2, 2));
    }

    #[test]
    fn chi_smette_di_volerla_la_ferma_subito() {
        let linea = Linea::nuova(SVELTA, 1);
        let basta = AtomicBool::new(false);
        let arrivati = AtomicU64::new(0);
        let inizio = Instant::now();
        let riuscita = linea.trasporta(10_000_000, &|| !basta.load(Ordering::Relaxed), &mut |n| {
            if arrivati.fetch_add(n, Ordering::Relaxed) > 50_000 {
                basta.store(true, Ordering::Relaxed);
            }
        });
        assert!(!riuscita);
        assert!(inizio.elapsed() < Duration::from_secs(1));
        assert_eq!(linea.conti().0, 1);
    }

    #[test]
    fn durante_uno_stallo_non_passa_niente() {
        let profilo = Profilo {
            stallo: Some((Duration::from_millis(300), Duration::from_millis(200))),
            ..SVELTA
        };
        let linea = Linea::nuova(profilo, 1);
        // Il primo stallo comincia a duecento millisecondi dalla nascita e ne
        // dura trecento: una richiesta che a duecento è a metà finisce dopo
        // i cinquecento.
        let inizio = Instant::now();
        assert!(linea.trasporta(300_000, &|| true, &mut |_| {}));
        assert!(
            inizio.elapsed() >= Duration::from_millis(500),
            "passati {:?}",
            inizio.elapsed()
        );
    }

    #[test]
    fn lo_stesso_seme_da_gli_stessi_scarti() {
        let profilo = Profilo {
            scarto: Duration::from_millis(30),
            ..SVELTA
        };
        let giri = |seme| {
            let linea = Linea::nuova(profilo, seme);
            let mut stato = linea.stato();
            (0..8).map(|_| linea.giro(&mut stato)).collect::<Vec<_>>()
        };
        assert_eq!(giri(7), giri(7));
        assert_ne!(giri(7), giri(8));
        assert!(
            giri(7)
                .iter()
                .all(|g| *g >= Duration::from_millis(10) && *g <= Duration::from_millis(70))
        );
    }
}
