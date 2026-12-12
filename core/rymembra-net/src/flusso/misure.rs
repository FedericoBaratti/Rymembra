//! Quel che un flusso misura di sé mentre suona.
//!
//! # A cosa serve
//!
//! A poter dire *perché* un brano in rete va a scatti. Senza numeri le cause
//! si somigliano tutte — la linea lenta, la richiesta che parte tardi, quella
//! che arriva tutta insieme, chi legge fermo ad aspettare — e si finisce a
//! correggere quella sbagliata. Qui ogni richiesta lascia quanto ha chiesto,
//! quanto ci ha messo il primo byte e quanto l'ultimo, e chi legge lascia
//! quanto è rimasto fermo.
//!
//! # Cosa non c'è, apposta
//!
//! Niente che dica *cosa* si ascolta o *da dove*: né indirizzi, né nomi, né
//! chiavi. Solo scostamenti, byte e tempi, che è quel che il diario
//! dell'applicazione può scrivere. E niente che cresca col brano: i conti sono
//! somme e massimi, e la sequenza delle richieste si tiene solo per le prime
//! [`PASSI_TENUTI`] dopo l'apertura e dopo l'ultimo salto — un brano di
//! un'ora non deve lasciare un elenco di un'ora.
//!
//! # Quanto costa
//!
//! Un lucchetto preso due o tre volte per richiesta, cioè qualche volta al
//! secondo nel caso più fitto, e una volta per ogni lettura che ha dovuto
//! aspettare. Le letture servite dalla memoria — quasi tutte — non lo toccano.

use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

/// Quante richieste si ricordano per esteso dopo l'apertura e dopo un salto.
///
/// Sedici: l'apertura di un brano ne fa una manciata — la testa, a volte la
/// coda, di nuovo la testa — e la domanda a cui la sequenza risponde è «quanti
/// giri di rete prima del primo suono?». Oltre la sedicesima il brano sta già
/// suonando di fila, e le richieste si somigliano.
pub const PASSI_TENUTI: usize = 16;

/// Una richiesta della sequenza: dove, quanto, e quando è arrivata.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Passo {
    /// Da quale byte.
    pub da: u64,
    /// Quanti byte sono arrivati.
    pub byte: u64,
    /// Quando è partita, in millisecondi dall'apertura del flusso.
    pub partita_ms: u64,
    /// Quanto ci ha messo ad arrivare tutta.
    pub durata_ms: u64,
}

/// Un conto di tempi: quanti, la somma e il più lungo.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Tempi {
    /// Quanti se ne sono contati.
    pub quanti: u64,
    /// La loro somma, in millisecondi.
    pub somma_ms: u64,
    /// Il più lungo, in millisecondi.
    pub massimo_ms: u64,
}

impl Tempi {
    fn aggiungi(&mut self, tempo: Duration) {
        let ms = u64::try_from(tempo.as_millis()).unwrap_or(u64::MAX);
        self.quanti = self.quanti.saturating_add(1);
        self.somma_ms = self.somma_ms.saturating_add(ms);
        self.massimo_ms = self.massimo_ms.max(ms);
    }

    /// La media, in millisecondi; zero se non se n'è contato nessuno.
    #[must_use]
    pub fn media_ms(&self) -> u64 {
        self.somma_ms.checked_div(self.quanti).unwrap_or(0)
    }
}

/// Le misure di un flusso, lette in un istante.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Riassunto {
    /// Le richieste arrivate in fondo.
    pub richieste: u64,
    /// I byte che hanno portato.
    pub byte: u64,
    /// Le richieste lasciate a metà perché non servivano più.
    pub lasciate: u64,
    /// Le richieste cadute per un guasto.
    pub cadute: u64,
    /// Quante richieste sono state in volo insieme, al massimo.
    pub in_volo_massimo: u32,
    /// Il tempo fra la partenza di una richiesta e il suo primo byte.
    pub primo_byte: Tempi,
    /// Il tempo fra la partenza di una richiesta e il suo ultimo byte.
    pub durata: Tempi,
    /// Quanto chi legge è rimasto fermo ad aspettare la rete, lettura per
    /// lettura.
    pub attese: Tempi,
    /// I salti: le letture ripartite da un punto che non era il seguito.
    pub salti: u64,
    /// Il minimo dei byte pronti davanti al cursore, guardato a ogni
    /// richiesta partita; `None` finché non se n'è guardato uno.
    pub davanti_minimo: Option<u64>,
    /// La sequenza delle prime richieste dopo l'apertura.
    pub apertura: Vec<Passo>,
    /// La sequenza delle prime richieste dopo l'ultimo salto.
    pub ultimo_salto: Vec<Passo>,
}

impl Riassunto {
    /// La velocità media con cui i byte sono arrivati, in byte al secondo,
    /// contata sul tempo in cui una richiesta era in corso.
    ///
    /// Con più richieste insieme il tempo si somma, e questa media scende
    /// sotto quella della linea: è la velocità **di una richiesta**, che è
    /// quel che serve per scegliere quanto chiedere per volta.
    #[must_use]
    pub fn byte_al_secondo(&self) -> u64 {
        self.byte
            .saturating_mul(1000)
            .checked_div(self.durata.somma_ms)
            .unwrap_or(0)
    }
}

/// Lo stato sotto il lucchetto.
#[derive(Debug)]
struct Dentro {
    aperto: Instant,
    riassunto: Riassunto,
    in_volo: u32,
    /// C'è stato almeno un salto: le richieste vanno anche nella sequenza
    /// dell'ultimo.
    saltato: bool,
}

/// Le misure di un flusso. Si condividono con un `Arc`: chi suona le tiene
/// accanto al brano e le legge quando vuole, anche a flusso già chiuso.
#[derive(Debug)]
pub struct Misure {
    dentro: Mutex<Dentro>,
    /// I byte arrivati davanti al cursore, adesso.
    davanti: AtomicU64,
    /// Quanti se ne vogliono davanti. Zero per un catalogo, che non tiene una
    /// scorta.
    voluti: AtomicU64,
    /// Davanti al cursore c'è già tutto il resto del file.
    fino_in_fondo: AtomicBool,
}

impl Default for Misure {
    fn default() -> Self {
        Self {
            dentro: Mutex::new(Dentro {
                aperto: Instant::now(),
                riassunto: Riassunto::default(),
                in_volo: 0,
                saltato: false,
            }),
            davanti: AtomicU64::new(0),
            voluti: AtomicU64::new(0),
            fino_in_fondo: AtomicBool::new(false),
        }
    }
}

impl Misure {
    /// Misure nuove, con l'orologio che parte adesso.
    #[must_use]
    pub fn nuove() -> Arc<Self> {
        Arc::new(Self::default())
    }

    fn dentro(&self) -> std::sync::MutexGuard<'_, Dentro> {
        // Un lucchetto avvelenato non ferma la musica per una statistica: i
        // conti che ci sono dentro restano leggibili.
        self.dentro.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Le misure di adesso.
    #[must_use]
    pub fn riassunto(&self) -> Riassunto {
        self.dentro().riassunto.clone()
    }

    /// Il livello del buffer: quanti byte sono arrivati davanti al cursore,
    /// quanti se ne vogliono, e se davanti c'è già tutto il resto del file.
    /// Lo scrive il flusso ogni volta che decide cosa chiedere.
    pub fn livello(&self, davanti: u64, voluti: u64, fino_in_fondo: bool) {
        self.davanti.store(davanti, Ordering::Relaxed);
        self.voluti.store(voluti, Ordering::Relaxed);
        self.fino_in_fondo.store(fino_in_fondo, Ordering::Relaxed);
    }

    /// I byte arrivati davanti al cursore, e quanti se ne vogliono.
    #[must_use]
    pub fn davanti(&self) -> (u64, u64) {
        (
            self.davanti.load(Ordering::Relaxed),
            self.voluti.load(Ordering::Relaxed),
        )
    }

    /// Il brano ha davanti quel che gli serve: la scorta che vuole, o tutto
    /// il resto del file. Un catalogo, che non tiene una scorta, lo è sempre.
    ///
    /// Serve a chi vuole usare la rete per altro — aprire il brano dopo — e
    /// non deve toglierla a quello che sta suonando proprio mentre riempie il
    /// suo buffer.
    #[must_use]
    pub fn comodo(&self) -> bool {
        let (davanti, voluti) = self.davanti();
        self.fino_in_fondo.load(Ordering::Relaxed) || davanti >= voluti
    }

    /// Una richiesta parte: `davanti` sono i byte già pronti davanti al
    /// cursore in quel momento.
    #[must_use]
    pub fn parte(self: &Arc<Self>, da: u64, davanti: u64) -> Corsa {
        let mut dentro = self.dentro();
        dentro.in_volo = dentro.in_volo.saturating_add(1);
        let in_volo = dentro.in_volo;
        let riassunto = &mut dentro.riassunto;
        riassunto.in_volo_massimo = riassunto.in_volo_massimo.max(in_volo);
        riassunto.davanti_minimo = Some(
            riassunto
                .davanti_minimo
                .map_or(davanti, |prima| prima.min(davanti)),
        );
        let salti = dentro.riassunto.salti;
        drop(dentro);
        Corsa {
            misure: Arc::clone(self),
            da,
            partita: Instant::now(),
            primo_byte: None,
            salti,
            chiusa: false,
        }
    }

    /// Chi legge è ripartito da un punto che non era il seguito.
    pub fn salto(&self) {
        let mut dentro = self.dentro();
        dentro.saltato = true;
        dentro.riassunto.salti = dentro.riassunto.salti.saturating_add(1);
        dentro.riassunto.ultimo_salto.clear();
    }

    /// Chi legge è rimasto fermo tanto ad aspettare la rete.
    pub fn attesa(&self, quanto: Duration) {
        self.dentro().riassunto.attese.aggiungi(quanto);
    }
}

/// Una richiesta in corso. Lasciata cadere senza dire com'è andata, conta
/// come lasciata a metà.
#[derive(Debug)]
pub struct Corsa {
    misure: Arc<Misure>,
    da: u64,
    partita: Instant,
    primo_byte: Option<Duration>,
    /// Quanti salti c'erano stati quando è partita: una richiesta partita
    /// prima dell'ultimo salto e arrivata dopo non è una richiesta di quel
    /// salto.
    salti: u64,
    chiusa: bool,
}

impl Corsa {
    /// È arrivato il primo byte. Chi non sa quando arriva il primo — una
    /// sorgente che consegna tutto insieme — non la chiama, e il primo byte
    /// vale quanto l'ultimo.
    pub fn primo_byte(&mut self) {
        if self.primo_byte.is_none() {
            self.primo_byte = Some(self.partita.elapsed());
        }
    }

    /// È arrivata in fondo, con tanti byte.
    pub fn arrivata(mut self, byte: u64) {
        self.chiusa = true;
        let durata = self.partita.elapsed();
        let primo = self.primo_byte.unwrap_or(durata);
        let mut dentro = self.misure.dentro();
        dentro.in_volo = dentro.in_volo.saturating_sub(1);
        let partita_ms = u64::try_from(self.partita.duration_since(dentro.aperto).as_millis())
            .unwrap_or(u64::MAX);
        let passo = Passo {
            da: self.da,
            byte,
            partita_ms,
            durata_ms: u64::try_from(durata.as_millis()).unwrap_or(u64::MAX),
        };
        let saltato = dentro.saltato;
        let riassunto = &mut dentro.riassunto;
        riassunto.richieste = riassunto.richieste.saturating_add(1);
        riassunto.byte = riassunto.byte.saturating_add(byte);
        riassunto.primo_byte.aggiungi(primo);
        riassunto.durata.aggiungi(durata);
        // L'apertura tiene le prime richieste comunque siano: all'apertura il
        // decodificatore salta, ed è proprio quella sequenza di salti che si
        // vuole leggere.
        if riassunto.apertura.len() < PASSI_TENUTI {
            riassunto.apertura.push(passo);
        }
        if saltato && self.salti == riassunto.salti && riassunto.ultimo_salto.len() < PASSI_TENUTI {
            riassunto.ultimo_salto.push(passo);
        }
    }

    /// È caduta: `lasciata` se qualcuno ha smesso di volerla, altrimenti un
    /// guasto.
    pub fn caduta(mut self, lasciata: bool) {
        self.chiusa = true;
        self.conta_la_caduta(lasciata);
    }

    fn conta_la_caduta(&self, lasciata: bool) {
        let mut dentro = self.misure.dentro();
        dentro.in_volo = dentro.in_volo.saturating_sub(1);
        let riassunto = &mut dentro.riassunto;
        if lasciata {
            riassunto.lasciate = riassunto.lasciate.saturating_add(1);
        } else {
            riassunto.cadute = riassunto.cadute.saturating_add(1);
        }
    }
}

impl Drop for Corsa {
    fn drop(&mut self) {
        if !self.chiusa {
            self.conta_la_caduta(true);
        }
    }
}

#[cfg(test)]
mod prove {
    use super::*;

    #[test]
    fn una_richiesta_arrivata_lascia_i_suoi_numeri() {
        let misure = Misure::nuove();
        let mut corsa = misure.parte(0, 0);
        corsa.primo_byte();
        corsa.arrivata(1000);
        let r = misure.riassunto();
        assert_eq!((r.richieste, r.byte, r.lasciate, r.cadute), (1, 1000, 0, 0));
        assert_eq!(r.in_volo_massimo, 1);
        assert_eq!(r.apertura.len(), 1);
        assert_eq!(r.apertura.first().map(|p| (p.da, p.byte)), Some((0, 1000)));
        assert_eq!(r.davanti_minimo, Some(0));
    }

    #[test]
    fn due_insieme_si_contano_e_una_lasciata_non_e_un_guasto() {
        let misure = Misure::nuove();
        let prima = misure.parte(0, 500);
        let seconda = misure.parte(1000, 200);
        assert_eq!(misure.riassunto().in_volo_massimo, 2);
        assert_eq!(misure.riassunto().davanti_minimo, Some(200));
        prima.caduta(false);
        // Lasciata cadere senza dire niente: è un annullo, non un guasto.
        drop(seconda);
        let r = misure.riassunto();
        assert_eq!((r.cadute, r.lasciate, r.richieste), (1, 1, 0));
        // E il conto di quelle in volo è tornato a zero.
        let terza = misure.parte(0, 0);
        assert_eq!(misure.riassunto().in_volo_massimo, 2);
        terza.arrivata(1);
    }

    #[test]
    fn la_sequenza_non_cresce_col_brano_e_il_salto_ne_apre_una_sua() {
        let misure = Misure::nuove();
        for n in 0..40_u64 {
            misure.parte(n * 10, 0).arrivata(10);
        }
        assert_eq!(misure.riassunto().apertura.len(), PASSI_TENUTI);
        misure.salto();
        misure.parte(9000, 0).arrivata(10);
        let r = misure.riassunto();
        assert_eq!(r.salti, 1);
        assert_eq!(r.apertura.len(), PASSI_TENUTI);
        assert_eq!(r.ultimo_salto.first().map(|p| p.da), Some(9000));
        assert_eq!(r.richieste, 41);
    }

    #[test]
    fn le_attese_di_chi_legge_si_sommano() {
        let misure = Misure::nuove();
        misure.attesa(Duration::from_millis(120));
        misure.attesa(Duration::from_millis(40));
        let attese = misure.riassunto().attese;
        assert_eq!(
            (attese.quanti, attese.somma_ms, attese.massimo_ms),
            (2, 160, 120)
        );
        assert_eq!(attese.media_ms(), 80);
    }
}
