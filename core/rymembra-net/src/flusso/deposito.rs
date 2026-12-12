//! Il deposito: i byte di un flusso che sono arrivati, quelli che stanno
//! arrivando, e chi decide quali chiedere.
//!
//! # La forma
//!
//! Chi legge — il decodificatore — non chiede più niente alla rete: prende dal
//! deposito quel che c'è, e se non c'è aspetta che arrivi. A chiedere sono dei
//! fili a parte, i **portatori**, uno per richiesta, che consegnano i byte al
//! deposito **mentre arrivano**. In mezzo, sotto un lucchetto solo, sta la
//! tabella dei tratti: quali byte del file sono in mano, quali sono in volo.
//!
//! Tre difetti se ne vanno con questa forma, ed erano la stessa cosa vista da
//! tre parti:
//!
//! - una finestra si poteva leggere solo quando era arrivata **tutta**: su una
//!   linea lenta i primi kilobyte di due megabyte c'erano dopo un istante, e
//!   si aspettava l'ultimo per usare il primo;
//! - in anticipo se ne chiedeva **una**, e solo quella dopo: un rallentamento
//!   a metà diventava un silenzio;
//! - le richieste partivano **una alla volta**, anche verso un altro
//!   dispositivo di chi ascolta, dove ognuna paga un giro di andata e ritorno
//!   a tubo vuoto.
//!
//! # Chi decide
//!
//! [`Deposito::pianifica`], ogni volta che cambia qualcosa — una lettura, un
//! arrivo, una richiesta finita. Le sue due domande, sempre in quest'ordine:
//!
//! 1. **il byte che chi legge vuole adesso c'è, o sta arrivando?** Se no, si
//!    chiede subito, lasciando le richieste che non servono più: è un salto, o
//!    l'apertura;
//! 2. **davanti al cursore c'è abbastanza?** Se no, e c'è posto fra le
//!    richieste in volo e nel bilancio di memoria, se ne chiede un altro
//!    pezzo.
//!
//! Quanto sia «abbastanza», quante richieste insieme e quanta memoria, lo dice
//! la [`Politica`]: è la sola differenza fra un catalogo e un dispositivo di
//! chi ascolta.
//!
//! # Quel che non si tiene
//!
//! Con la politica dei cataloghi restano in mano due tratti al più — quello
//! che si legge e quello dopo — e a ogni salto tutto il resto si butta: quel
//! che è passato non si conserva. È il patto di sempre (vedi il `//!` di
//! [`super`]), e [`Stato::massimo_in_mano`] è il numero che una prova guarda
//! per tenerlo.

use std::collections::VecDeque;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

use rymembra_domain::errors::{AppError, ErrorCode, ErrorCodeKind};

use super::misure::{Corsa, Misure};
use super::politica::{Davanti, Politica};
use super::{
    ANTICIPO_DOPO, FINESTRA, FINESTRA_MASSIMA, PAUSA_ANTICIPO, PAUSA_ANTICIPO_MASSIMA, Sorgente,
    lettura_interrotta,
};

/// Ogni quanto chi aspetta dei byte guarda se qualcuno ha chiesto di smettere.
///
/// La bandiera dell'annullo è un atomico, e un atomico non sveglia nessuno:
/// dieci millisecondi sono il ritardo più lungo fra un salto premuto e la
/// lettura che se ne accorge.
const RESPIRO: Duration = Duration::from_millis(10);

/// Quanto si chiede per una sonda: una lettura di chi sta cercando un punto,
/// non suonando.
///
/// Sedici kilobyte: una sonda legge un'intestazione di fotogramma e poco più,
/// e un fotogramma FLAC da CD ne pesa una decina. Di più sarebbero byte
/// trasportati per essere buttati alla sonda dopo.
const SONDA: u64 = 16 * 1024;

/// Sotto questa distanza dalla sonda di prima, le sonde si stanno stringendo
/// intorno al punto: vedi [`INTORNO`].
const SONDE_VICINE: u64 = 256 * 1024;

/// Quanto si chiede, da una parte e dall'altra, intorno a una sonda vicina
/// alla precedente.
///
/// Una bisezione dimezza la distanza a ogni passo: quando due sonde distano
/// meno di [`SONDE_VICINE`], tutte quelle che seguono cadono entro metà di
/// quella distanza dall'ultima. Un blocco solo che copre quell'intorno le
/// serve tutte dalla memoria, e tre o quattro giri di andata e ritorno
/// diventano uno.
const INTORNO: u64 = 128 * 1024;

/// Quanti byte deve aver letto chi legge perché un flusso a secondi cominci a
/// tenersi avanti.
///
/// Un quarto di mebibyte. Un brano aperto e messo **in canna** — quello che
/// suonerà dopo — si fa leggere la testa e una manciata di pacchetti, un
/// centinaio di kilobyte, e poi sta fermo per minuti: tenergli davanti un
/// minuto di musica vorrebbe dire scaricare mezza canzone che forse nessuno
/// ascolterà, e scaricarla proprio mentre il brano che suona riempie il suo
/// buffer. Uno che suona questa soglia la passa nei primi istanti: l'anello
/// del motore, da solo, ne chiede di più.
///
/// Per i cataloghi non vale: lì la regola è quella di sempre
/// ([`ANTICIPO_DOPO`]).
const LETTI_PER_ANTICIPARE: u64 = 256 * 1024;

/// Su quanti secondi si misura la velocità della rete.
const FINESTRA_DELLA_VELOCITA: Duration = Duration::from_secs(4);

/// Quanta linea chiede, al più, una richiesta di un flusso che si stringe
/// alla linea (`Ampiezza::alla_linea`).
///
/// Un secondo. Con due richieste in volo, chi chiede altro sulla stessa
/// connessione trova davanti due secondi di coda al più, non mezzo minuto. E
/// ogni richiesta resta abbastanza lunga che il giro di andata e ritorno che
/// la precede costi poco: col relay a cento millisecondi, un decimo.
const LINEA_PER_RICHIESTA: Duration = Duration::from_secs(1);

/// La richiesta più piccola di un flusso stretto alla linea.
///
/// Sessantaquattro kilobyte: un secondo del relay pubblico che rallenta. Più
/// piccole, chi serve rileggerebbe la libreria e riaprirebbe il file per
/// pochi byte.
const BLOCCO_MINIMO_ALLA_LINEA: u64 = 64 * 1024;

/// Sotto quanti byte una richiesta partita a linea ferma non entra nella
/// banda: una lettura dei tag in fondo al file misura il giro di andata e
/// ritorno, non la linea.
const MISURABILE: u64 = 32 * 1024;

/// Quanto tempo di linea occupata ricorda la banda: gli ultimi due secondi in
/// cui portava qualcosa, comunque lontani nel tempo dell'orologio. Così
/// la misura sopravvive alle pause fra un riempimento e l'altro, e il primo
/// blocco dopo una pausa non torna grande su una linea lenta.
const FINESTRA_DELLA_BANDA: Duration = Duration::from_secs(2);

/// Sotto quanto tempo di linea occupata la banda non si sa. Una linea che
/// porta tutto quel che le si chiede in meno di così è veloce, e non si
/// stringe niente.
const BANDA_MISURABILE: Duration = Duration::from_millis(50);

/// Quanti tratti ricorda la banda, al più: su una linea veloce i tratti sono
/// tanti e il loro tempo poco.
const TRATTI_DELLA_BANDA: usize = 512;

/// Un pezzo del file: i byte da `da` in poi che sono arrivati.
struct Tratto {
    da: u64,
    byte: Vec<u8>,
    /// La richiesta che lo sta ancora riempiendo, e quanti byte ha chiesto: è
    /// la sua prenotazione nel bilancio di memoria.
    in_arrivo: Option<(u64, u64)>,
}

impl Tratto {
    fn arrivati(&self) -> u64 {
        u64::try_from(self.byte.len()).unwrap_or(u64::MAX)
    }

    /// Dove finiscono i byte arrivati.
    fn fine(&self) -> u64 {
        self.da.saturating_add(self.arrivati())
    }

    /// Dove finirà, contando quel che deve ancora arrivare.
    fn fine_attesa(&self) -> u64 {
        let attesi = self.in_arrivo.map_or(0, |(_, quanti)| quanti);
        self.da.saturating_add(self.arrivati().max(attesi))
    }

    /// Quanto pesa nel bilancio: i byte in mano, o quelli prenotati se sono
    /// di più.
    fn peso(&self) -> u64 {
        self.fine_attesa().saturating_sub(self.da)
    }
}

/// Una richiesta in volo che serve ancora.
struct Volo {
    id: u64,
    da: u64,
    quanti: u64,
    /// Alzata quando la richiesta non serve più: il portatore la guarda.
    lasciata: Arc<AtomicBool>,
    /// Chiesta perché chi legge aspettava proprio quei byte: se cade, il
    /// guasto è suo. Una chiesta in anticipo che cade non si racconta — si
    /// richiede.
    per_il_cursore: bool,
    /// Quando è partita: vedi [`Banda`].
    partita: Instant,
    /// Ha già dato dei byte: da lì la linea la sta portando.
    scorre: bool,
}

/// Una richiesta decisa sotto il lucchetto, da far partire fuori.
pub(super) struct Lancio {
    id: u64,
    da: u64,
    quanti: u64,
    lasciata: Arc<AtomicBool>,
    corsa: Corsa,
}

/// Quel che la rete sta dando, misurato sugli arrivi.
#[derive(Default)]
struct Linea {
    /// L'ultimo arrivo, o la partenza della richiesta se prima non ce n'erano
    /// in volo: da lì si conta il silenzio.
    ultimo: Option<Instant>,
    /// Il silenzio più lungo fra due arrivi con una richiesta in volo.
    stallo_ms: u64,
    /// Gli arrivi recenti, per la velocità.
    recenti: VecDeque<(Instant, u64)>,
    /// La banda, per i flussi che si stringono alla linea.
    banda: Banda,
}

/// La banda della linea: i byte di **tutte** le richieste, sul tempo in cui
/// la linea li stava portando.
///
/// Non è [`Linea::velocita`], e non deve esserlo: quella conta anche le pause
/// fra un riempimento e l'altro, in cui nessuno chiedeva niente. Sul Wi-Fi di
/// casa un mebibyte ogni tre secondi sembrerebbe una linea da trecento
/// kilobyte al secondo, e i blocchi si stringerebbero per niente.
///
/// E non è quel che porta una richiesta da sola: con due in volo ognuna ne
/// vede metà. Misurata così, una linea da 8 Mbit/s sembrava da 4, e i blocchi
/// si stringevano già lì: sul banco, sulla linea B da 2,5 Mbit/s, le
/// richieste diventavano cinque volte tante.
///
/// Ogni tratto che arriva è un campione: i suoi byte, e il tempo dal tratto
/// prima, se la linea stava già portando una richiesta. Altrimenti si conta
/// dalla partenza della sua richiesta, o dall'ultimo tratto se è più tardi:
/// è il giro di andata e ritorno, e contarlo tiene la stima prudente.
#[derive(Default)]
struct Banda {
    /// L'ultimo tratto arrivato, di qualunque richiesta.
    ultimo: Option<Instant>,
    /// I tratti recenti: il tempo che hanno occupato la linea, e i byte.
    tratti: VecDeque<(Duration, u64)>,
    tempo: Duration,
    byte: u64,
}

impl Banda {
    /// Un tratto di `byte` arrivato `adesso`, che ha occupato la linea da
    /// `da`.
    fn tratto(&mut self, da: Instant, adesso: Instant, byte: u64) {
        let tempo = adesso.saturating_duration_since(da);
        self.tratti.push_back((tempo, byte));
        self.tempo = self.tempo.saturating_add(tempo);
        self.byte = self.byte.saturating_add(byte);
        while let Some(&(primo_tempo, primo_byte)) = self.tratti.front() {
            let senza = self.tempo.saturating_sub(primo_tempo);
            if senza < FINESTRA_DELLA_BANDA && self.tratti.len() <= TRATTI_DELLA_BANDA {
                break;
            }
            self.tratti.pop_front();
            self.tempo = senza;
            self.byte = self.byte.saturating_sub(primo_byte);
        }
        self.ultimo = Some(adesso);
    }

    /// I byte al secondo, o zero se non si sa: meno di
    /// [`BANDA_MISURABILE`] di linea occupata.
    fn al_secondo(&self) -> u64 {
        if self.tempo < BANDA_MISURABILE {
            return 0;
        }
        let micro = u64::try_from(self.tempo.as_micros()).unwrap_or(u64::MAX);
        self.byte
            .saturating_mul(1_000_000)
            .checked_div(micro)
            .unwrap_or(0)
    }
}

impl Linea {
    fn arrivo(&mut self, byte: u64) {
        let adesso = Instant::now();
        if let Some(ultimo) = self.ultimo {
            let silenzio = u64::try_from(adesso.duration_since(ultimo).as_millis()).unwrap_or(0);
            self.stallo_ms = self.stallo_ms.max(silenzio);
        }
        self.ultimo = Some(adesso);
        self.recenti.push_back((adesso, byte));
        while self
            .recenti
            .front()
            .is_some_and(|(quando, _)| adesso.duration_since(*quando) > FINESTRA_DELLA_VELOCITA)
        {
            self.recenti.pop_front();
        }
    }

    /// I byte al secondo degli ultimi secondi; zero finché non c'è abbastanza
    /// da misurare.
    fn velocita(&self) -> u64 {
        let (Some((primo, _)), Some((ultimo, _))) = (self.recenti.front(), self.recenti.back())
        else {
            return 0;
        };
        let ms = u64::try_from(ultimo.duration_since(*primo).as_millis()).unwrap_or(0);
        if ms < 500 {
            return 0;
        }
        // Il primo arrivo apre l'intervallo e non ci sta dentro.
        let byte: u64 = self.recenti.iter().skip(1).map(|(_, b)| *b).sum();
        byte.saturating_mul(1000).checked_div(ms).unwrap_or(0)
    }
}

/// Quanto chiede al più una richiesta di un flusso stretto alla linea, se la
/// linea porta `banda` byte al secondo: un secondo di linea
/// ([`LINEA_PER_RICHIESTA`]), e mai meno di [`BLOCCO_MINIMO_ALLA_LINEA`].
/// `None` finché la linea non si è misurata.
fn tetto_della_linea(banda: u64) -> Option<u64> {
    if banda == 0 {
        return None;
    }
    let ms = u64::try_from(LINEA_PER_RICHIESTA.as_millis()).unwrap_or(u64::MAX);
    let di_linea = banda
        .saturating_mul(ms)
        .checked_div(1000)
        .unwrap_or(u64::MAX);
    Some(di_linea.max(BLOCCO_MINIMO_ALLA_LINEA))
}

/// Lo stato del deposito, sotto il lucchetto.
struct Stato {
    /// Quanto è lungo il file, quando la sorgente lo dichiara. Si impara alla
    /// prima risposta che lo dice e non si disimpara: certi servizi lo mettono
    /// solo sulla prima.
    totale: Option<u64>,
    /// Dove il file finisce, scoperto da una richiesta tornata vuota: è il
    /// modo di dire «fine» di una sorgente che non dichiara la lunghezza.
    fine: Option<u64>,
    /// Dove il file *forse* finisce: lì una sorgente che non dichiara la
    /// lunghezza ha dato meno del chiesto. Oltre non si chiede in anticipo —
    /// sarebbe una richiesta buttata, se è davvero la fine — ma chi legge e
    /// ci arriva chiede, e la risposta vuota lo conferma.
    forse_fine: Option<u64>,
    /// Chi legge sta aspettando dei byte: la richiesta che parte per lui è
    /// sua, e se cade il guasto è suo. Una che parte senza nessuno ad
    /// aspettarla — anche se comincia proprio dal cursore — è un anticipo.
    qualcuno_aspetta: bool,
    /// I tratti, in ordine e senza sovrapposizioni.
    tratti: Vec<Tratto>,
    voli: Vec<Volo>,
    /// Dov'è chi legge.
    cursore: u64,
    /// La finestra dell'ultima richiesta di una lettura di fila, per la
    /// politica dei cataloghi: raddoppia finché si legge di seguito.
    passo: u64,
    /// La prossima richiesta è la prima dopo l'apertura o dopo un salto: per
    /// la politica a secondi è quella piccola, che fa partire il suono.
    primo_blocco: bool,
    prossimo_id: u64,
    /// Il guasto della richiesta che chi legge aspettava.
    guasto: Option<AppError>,
    /// Quante richieste anticipate di fila sono cadute, e prima di quando non
    /// se ne fanno altre: vedi [`PAUSA_ANTICIPO`].
    guasti_di_fila: u32,
    non_prima: Option<Instant>,
    pausa: Duration,
    /// La prima richiesta è arrivata in fondo, bene o male.
    aperto: bool,
    chiuso: bool,
    linea: Linea,
    /// Chi legge sta cercando un punto, non suonando: vedi
    /// `FlussoHttp::ascolta_ricerca`.
    cercando: bool,
    /// Da dove cominciava l'ultima sonda di questa ricerca.
    ultima_sonda: Option<u64>,
    /// Chi cerca sta **scorrendo**: legge di fila, un pezzo dopo l'altro,
    /// invece di saltare qua e là. È il salto esatto di un MP3, che conta i
    /// fotogrammi fino al punto: lì le sonde piccole e senza anticipo
    /// sarebbero il modo più lento di leggere dei megabyte, e si torna a
    /// leggere come quando si suona.
    scorrendo: bool,
    /// Quanti byte ha letto chi legge, in tutto: vedi
    /// [`LETTI_PER_ANTICIPARE`].
    letti: u64,
    /// Il massimo dei byte in mano, prenotati compresi, da quando il flusso è
    /// nato.
    massimo_in_mano: u64,
    /// Quante richieste vive insieme, al massimo.
    massimo_in_volo: usize,
}

impl Stato {
    /// Un tratto di `byte` è arrivato per la richiesta `id`: entra nella
    /// banda. Vedi [`Banda`]. Una richiesta lasciata non è più fra i voli, e
    /// i suoi ultimi tratti non contano.
    fn misura_la_banda(&mut self, id: u64, byte: u64) {
        if byte == 0 {
            return;
        }
        let adesso = Instant::now();
        let portava = self.voli.iter().any(|volo| volo.scorre);
        let ultimo = self.linea.banda.ultimo;
        let Some(volo) = self.voli.iter_mut().find(|volo| volo.id == id) else {
            return;
        };
        volo.scorre = true;
        let da = if portava {
            ultimo.unwrap_or(volo.partita)
        } else if volo.quanti >= MISURABILE {
            ultimo.map_or(volo.partita, |ultimo| ultimo.max(volo.partita))
        } else {
            // Partita a linea ferma, e piccola: niente da misurare.
            self.linea.banda.ultimo = Some(adesso);
            return;
        };
        self.linea.banda.tratto(da, adesso, byte);
    }

    /// Dove il file finisce, se si sa.
    fn fine_nota(&self) -> Option<u64> {
        match (self.totale, self.fine) {
            (Some(totale), Some(fine)) => Some(totale.min(fine)),
            (totale, fine) => totale.or(fine),
        }
    }

    /// I byte in mano, contando le prenotazioni.
    fn in_mano(&self) -> u64 {
        self.tratti.iter().map(Tratto::peso).sum()
    }

    /// Il tratto che ha già il byte `posizione`.
    fn tratto_con(&self, posizione: u64) -> Option<&Tratto> {
        self.tratti
            .iter()
            .find(|tratto| tratto.da <= posizione && posizione < tratto.fine())
    }

    /// Fin dove, da `posizione`, i byte sono già arrivati senza buchi.
    fn pronti_fino_a(&self, posizione: u64) -> u64 {
        let mut fin_qui = posizione;
        for tratto in &self.tratti {
            if tratto.da <= fin_qui && fin_qui < tratto.fine() {
                fin_qui = tratto.fine();
            }
        }
        fin_qui
    }

    /// Fin dove, da `posizione`, i byte sono arrivati o stanno arrivando.
    fn orizzonte(&self, posizione: u64) -> u64 {
        let mut fin_qui = posizione;
        for tratto in &self.tratti {
            if tratto.da <= fin_qui && fin_qui < tratto.fine_attesa() {
                fin_qui = tratto.fine_attesa();
            }
        }
        fin_qui
    }

    /// Il primo tratto che comincia dopo `posizione`: una richiesta nuova non
    /// lo deve scavalcare.
    fn prossimo_inizio(&self, posizione: u64) -> Option<u64> {
        self.tratti
            .iter()
            .map(|tratto| tratto.da)
            .filter(|da| *da > posizione)
            .min()
    }

    /// Copia in `dove` i byte da `posizione`, quanti ce ne sono in un tratto.
    fn copia(&self, posizione: u64, dove: &mut [u8]) -> usize {
        let Some(tratto) = self.tratto_con(posizione) else {
            return 0;
        };
        let scarto = usize::try_from(posizione.saturating_sub(tratto.da)).unwrap_or(usize::MAX);
        let Some(resto) = tratto.byte.get(scarto..) else {
            return 0;
        };
        let quanti = resto.len().min(dove.len());
        if let (Some(da), Some(a)) = (resto.get(..quanti), dove.get_mut(..quanti)) {
            a.copy_from_slice(da);
            return quanti;
        }
        0
    }

    /// Lascia le richieste che `via` indica: alza la loro bandiera e le toglie
    /// dal conto. Dei loro tratti resta quel che era già arrivato, se `tieni`.
    fn lascia(&mut self, via: impl Fn(&Volo) -> bool, tieni: bool) {
        let mut lasciati = Vec::new();
        self.voli.retain(|volo| {
            if via(volo) {
                volo.lasciata.store(true, Ordering::Release);
                lasciati.push(volo.id);
                false
            } else {
                true
            }
        });
        for id in lasciati {
            self.chiudi_il_tratto(id, tieni);
        }
    }

    /// Il tratto della richiesta `id` non crescerà più: resta coi byte che ha,
    /// o se ne va se è vuoto o se non si deve tenere.
    fn chiudi_il_tratto(&mut self, id: u64, tieni: bool) {
        let Some(posto) = self
            .tratti
            .iter()
            .position(|tratto| tratto.in_arrivo.is_some_and(|(suo, _)| suo == id))
        else {
            return;
        };
        let vuoto = self.tratti.get(posto).is_none_or(|t| t.byte.is_empty());
        if vuoto || !tieni {
            self.tratti.remove(posto);
        } else if let Some(tratto) = self.tratti.get_mut(posto) {
            tratto.in_arrivo = None;
            tratto.byte.shrink_to_fit();
        }
    }
}

/// Il deposito di un flusso: vedi il `//!`.
pub(super) struct Deposito {
    stato: Mutex<Stato>,
    cambiato: Condvar,
    sorgente: Arc<dyn Sorgente>,
    politica: Politica,
    misure: Arc<Misure>,
    /// Alzata da fuori quando nessuno aspetta più questo flusso: vedi
    /// [`Deposito::e_lasciato`].
    lasciato: Option<Arc<AtomicBool>>,
}

impl std::fmt::Debug for Deposito {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Deposito")
            .field("politica", &self.politica)
            .finish_non_exhaustive()
    }
}

/// La chiusura, col lucchetto già in mano: le richieste in volo si lasciano
/// e i byte si buttano. Vedi [`Deposito::chiudi`]; chi la chiama sveglia poi
/// chi aspetta.
fn chiudi_dentro(stato: &mut Stato) {
    stato.chiuso = true;
    stato.lascia(|_| true, false);
    stato.tratti.clear();
}

impl Deposito {
    /// Un deposito vuoto sopra una sorgente: niente parte finché qualcuno non
    /// chiama [`Deposito::apri`].
    ///
    /// `lasciato`, se c'è, è la bandiera di chi ha dato una scadenza
    /// all'apertura: alzata, il deposito si chiude da sé. Vedi
    /// [`Deposito::e_lasciato`].
    pub(super) fn nuovo(
        sorgente: Arc<dyn Sorgente>,
        politica: Politica,
        lasciato: Option<Arc<AtomicBool>>,
    ) -> Arc<Self> {
        Arc::new(Self {
            stato: Mutex::new(Stato {
                totale: None,
                fine: None,
                forse_fine: None,
                qualcuno_aspetta: false,
                tratti: Vec::new(),
                voli: Vec::new(),
                cursore: 0,
                passo: FINESTRA,
                primo_blocco: true,
                prossimo_id: 1,
                guasto: None,
                guasti_di_fila: 0,
                non_prima: None,
                pausa: PAUSA_ANTICIPO,
                aperto: false,
                chiuso: false,
                linea: Linea::default(),
                cercando: false,
                ultima_sonda: None,
                scorrendo: false,
                letti: 0,
                massimo_in_mano: 0,
                massimo_in_volo: 0,
            }),
            cambiato: Condvar::new(),
            sorgente,
            politica,
            misure: Misure::nuove(),
            lasciato,
        })
    }

    /// Chi aspettava questo flusso se n'è andato?
    ///
    /// # Il difetto che chiude
    ///
    /// Chi apre un brano da un altro dispositivo lo fa con una scadenza
    /// (`rymembra_app::scadenza`), che smette di **aspettare** ma non può
    /// fermare il filo che apre: il deposito restava vivo dentro quel filo e
    /// la sua richiesta andava avanti fino all'ultimo byte. Su una linea lenta
    /// il diario ne mostrava due alla volta — il brano dopo, scaduto e subito
    /// ritentato — a togliere banda al brano che suonava, che è proprio quel
    /// che li faceva scadere. Adesso chi dà la scadenza alza questa bandiera,
    /// e il deposito la guarda mentre aspetta, aprendo o leggendo: si chiude,
    /// e le richieste in volo si lasciano come alla chiusura.
    fn e_lasciato(&self) -> bool {
        self.lasciato
            .as_ref()
            .is_some_and(|bandiera| bandiera.load(Ordering::Acquire))
    }

    fn stato(&self) -> MutexGuard<'_, Stato> {
        // Un portatore caduto in panico col lucchetto in mano non deve fermare
        // chi legge: la tabella resta leggibile, e la sua richiesta non
        // arriverà — che è un guasto di rete come un altro.
        self.stato.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Le misure del flusso.
    pub(super) fn misure(&self) -> Arc<Misure> {
        Arc::clone(&self.misure)
    }

    /// Quanto è lungo il file, se la sorgente lo ha detto.
    pub(super) fn totale(&self) -> Option<u64> {
        self.stato().totale
    }

    /// La prima pausa dopo una richiesta anticipata caduta: solo per le prove,
    /// che non aspettano un secondo per vedere succedere una cosa.
    #[cfg(test)]
    pub(super) fn con_pausa(&self, pausa: Duration) {
        self.stato().pausa = pausa;
    }

    /// Il massimo dei byte tenuti in mano, prenotati compresi, e delle
    /// richieste insieme: quel che le prove del tetto guardano.
    #[cfg(test)]
    pub(super) fn massimi(&self) -> (u64, usize) {
        let stato = self.stato();
        (stato.massimo_in_mano, stato.massimo_in_volo)
    }

    /// Quante richieste anticipate di fila sono cadute, e se c'è una pausa in
    /// corso: solo per le prove.
    #[cfg(test)]
    pub(super) fn guasti(&self) -> (u32, bool) {
        let stato = self.stato();
        (stato.guasti_di_fila, stato.non_prima.is_some())
    }

    /// Quante richieste sono in volo adesso: solo per le prove.
    #[cfg(test)]
    pub(super) fn in_volo(&self) -> usize {
        self.stato().voli.len()
    }

    /// Fa partire la prima richiesta e aspetta di sapere quanto è lungo il
    /// file — o che la richiesta sia finita, per una sorgente che non lo dice.
    ///
    /// Senza quel numero `Seek(End)` non funziona e il decodificatore
    /// dichiara il flusso non percorribile: il cursore sparirebbe dalla
    /// finestra prima ancora che il brano cominci.
    ///
    /// # Errori
    ///
    /// Quelli della sorgente, col loro codice: chi apre un brano deve poter
    /// dire *perché* non si è aperto.
    pub(super) fn apri(self: &Arc<Self>) -> Result<(), AppError> {
        let lanci = {
            let mut stato = self.stato();
            // Chi apre aspetta la prima richiesta: se cade, il guasto è suo.
            stato.qualcuno_aspetta = true;
            self.pianifica(&mut stato)
        };
        self.lancia(lanci);
        let mut stato = self.stato();
        loop {
            if let Some(guasto) = stato.guasto.take() {
                stato.qualcuno_aspetta = false;
                return Err(guasto);
            }
            if stato.totale.is_some() || stato.aperto {
                stato.qualcuno_aspetta = false;
                return Ok(());
            }
            if self.e_lasciato() {
                stato.qualcuno_aspetta = false;
                chiudi_dentro(&mut stato);
                drop(stato);
                self.cambiato.notify_all();
                return Err(lettura_interrotta("l'apertura è stata lasciata".to_owned()));
            }
            stato = self
                .cambiato
                .wait_timeout(stato, RESPIRO)
                .map_or_else(|avvelenato| avvelenato.into_inner().0, |(stato, _)| stato);
        }
    }

    /// Chiude il deposito: le richieste in volo si lasciano e i byte si
    /// buttano. I portatori se ne vanno da soli appena guardano la bandiera, e
    /// non li aspetta nessuno.
    pub(super) fn chiudi(&self) {
        chiudi_dentro(&mut self.stato());
        self.cambiato.notify_all();
    }

    /// Legge da `posizione`: serve quel che c'è, e se non c'è aspetta che
    /// arrivi — guardando `annullo` mentre aspetta.
    ///
    /// # Errori
    ///
    /// Il guasto della richiesta che portava quei byte, e `internal.aborted`
    /// se `annullo` si è alzato.
    pub(super) fn leggi(
        self: &Arc<Self>,
        posizione: u64,
        dove: &mut [u8],
        annullo: Option<&AtomicBool>,
        cercando: bool,
    ) -> Result<usize, AppError> {
        let mut fermo_da: Option<Instant> = None;
        let mut stato = self.stato();
        if stato.cercando != cercando {
            stato.cercando = cercando;
            stato.ultima_sonda = None;
            stato.scorrendo = false;
        }
        let esito = loop {
            if stato.totale.is_some_and(|totale| posizione >= totale) {
                stato.qualcuno_aspetta = false;
                break Ok(0);
            }
            let letti = stato.copia(posizione, dove);
            if letti > 0 {
                stato.qualcuno_aspetta = false;
                let quanti = u64::try_from(letti).unwrap_or(u64::MAX);
                stato.letti = stato.letti.saturating_add(quanti);
                stato.cursore = posizione.saturating_add(quanti);
                let lanci = self.pianifica(&mut stato);
                drop(stato);
                self.lancia(lanci);
                break Ok(letti);
            }
            if stato.fine.is_some_and(|fine| posizione >= fine) {
                stato.qualcuno_aspetta = false;
                break Ok(0);
            }
            stato.cursore = posizione;
            if let Some(guasto) = stato.guasto.take() {
                stato.qualcuno_aspetta = false;
                break Err(guasto);
            }
            if annullo.is_some_and(|bandiera| bandiera.load(Ordering::Acquire)) {
                stato.qualcuno_aspetta = false;
                break Err(AppError::new(ErrorCode::InternalAborted {
                    what: Some("lettura di un flusso".to_owned()),
                }));
            }
            if stato.chiuso {
                break Err(lettura_interrotta("il flusso è chiuso".to_owned()));
            }
            if self.e_lasciato() {
                stato.qualcuno_aspetta = false;
                chiudi_dentro(&mut stato);
                self.cambiato.notify_all();
                break Err(lettura_interrotta("il flusso è stato lasciato".to_owned()));
            }
            stato.qualcuno_aspetta = true;
            let lanci = self.pianifica(&mut stato);
            if !lanci.is_empty() {
                drop(stato);
                self.lancia(lanci);
                stato = self.stato();
                continue;
            }
            if stato.voli.is_empty() {
                // Niente in volo e niente da far partire: non c'è nessuno da
                // aspettare. Non capita — una richiesta per il cursore trova
                // sempre posto — ma se capitasse, un errore è meglio di una
                // lettura che non torna.
                stato.qualcuno_aspetta = false;
                break Err(lettura_interrotta(
                    "nessuna richiesta porta i byte che servono".to_owned(),
                ));
            }
            fermo_da.get_or_insert_with(Instant::now);
            stato = self
                .cambiato
                .wait_timeout(stato, RESPIRO)
                .map_or_else(|avvelenato| avvelenato.into_inner().0, |(stato, _)| stato);
        };
        if let Some(da) = fermo_da {
            self.misure.attesa(da.elapsed());
        }
        esito
    }

    /// Fa partire i portatori delle richieste decise.
    fn lancia(self: &Arc<Self>, lanci: Vec<Lancio>) {
        for lancio in lanci {
            let id = lancio.id;
            let deposito = Arc::clone(self);
            let partito = std::thread::Builder::new()
                .name("flusso-portatore".to_owned())
                .spawn(move || deposito.porta(lancio));
            if partito.is_err() {
                // Il filo non parte: la richiesta è caduta prima di cominciare.
                // (La sua corsa, caduta con la chiusura, si conta lasciata.)
                self.finita(
                    id,
                    Err(lettura_interrotta(
                        "il filo che porta i byte non parte".to_owned(),
                    )),
                );
            }
        }
    }

    /// Il lavoro di un portatore: una richiesta, dall'inizio alla fine.
    fn porta(self: &Arc<Self>, lancio: Lancio) {
        let Lancio {
            id,
            da,
            quanti,
            lasciata,
            mut corsa,
        } = lancio;
        let mut portati = 0_u64;
        let esito = {
            let avanti = || !lasciata.load(Ordering::Acquire);
            let mut arriva = |byte: &[u8], totale: Option<u64>| {
                if portati == 0 && !byte.is_empty() {
                    corsa.primo_byte();
                }
                portati = portati.saturating_add(u64::try_from(byte.len()).unwrap_or(0));
                self.arrivati(id, byte, totale);
            };
            self.sorgente
                .pezzo_a_tratti(da, quanti, &avanti, &mut arriva)
        };
        match &esito {
            Ok(_) => corsa.arrivata(portati),
            Err(err) => corsa.caduta(err.code().kind() == ErrorCodeKind::InternalAborted),
        }
        self.finita(id, esito);
    }

    /// Dei byte sono arrivati per la richiesta `id`.
    fn arrivati(&self, id: u64, byte: &[u8], totale: Option<u64>) {
        {
            let mut stato = self.stato();
            stato.misura_la_banda(id, u64::try_from(byte.len()).unwrap_or(0));
            if stato.totale.is_none() && totale.is_some() {
                stato.totale = totale;
            }
            let Some(tratto) = stato
                .tratti
                .iter_mut()
                .find(|tratto| tratto.in_arrivo.is_some_and(|(suo, _)| suo == id))
            else {
                // Lasciata nel frattempo: i suoi byte non sono più di nessuno.
                return;
            };
            // Mai più di quanto chiesto: chi risponde non decide quanto si
            // tiene qui.
            let chiesti = tratto.in_arrivo.map_or(0, |(_, quanti)| quanti);
            let posto = usize::try_from(chiesti.saturating_sub(tratto.arrivati())).unwrap_or(0);
            let buoni = byte.get(..byte.len().min(posto)).unwrap_or(&[]);
            tratto.byte.extend_from_slice(buoni);
            stato.linea.arrivo(u64::try_from(buoni.len()).unwrap_or(0));
        }
        self.cambiato.notify_all();
    }

    /// La richiesta `id` è finita: `Ok` porta la lunghezza del file, se la
    /// sorgente l'ha detta.
    fn finita(self: &Arc<Self>, id: u64, esito: Result<Option<u64>, AppError>) {
        let lanci = {
            let mut stato = self.stato();
            stato.aperto = true;
            let volo = stato
                .voli
                .iter()
                .position(|volo| volo.id == id)
                .map(|posto| stato.voli.remove(posto));
            if stato.voli.is_empty() {
                // Nessuno in volo: il silenzio da qui in poi non è uno stallo.
                stato.linea.ultimo = None;
            }
            let Some(volo) = volo else {
                // Era stata lasciata: il suo tratto è già stato sistemato.
                self.cambiato.notify_all();
                return;
            };
            match esito {
                Ok(totale) => {
                    if stato.totale.is_none() && totale.is_some() {
                        stato.totale = totale;
                    }
                    let arrivati = stato
                        .tratti
                        .iter()
                        .find(|t| t.in_arrivo.is_some_and(|(suo, _)| suo == id))
                        .map_or(0, Tratto::arrivati);
                    // Senza una lunghezza dichiarata, una risposta vuota è la
                    // fine del file, e una più corta del chiesto *forse*: lì
                    // l'anticipo si ferma, e chi legge arrivandoci chiede e lo
                    // scopre. Con la lunghezza dichiarata no: certi nodi
                    // tagliano ogni risposta a un tetto loro, e una risposta
                    // corta col file ancora lontano dalla fine non vuol dire
                    // niente.
                    if stato.totale.is_none() && arrivati < volo.quanti {
                        let qui = volo.da.saturating_add(arrivati);
                        if arrivati == 0 {
                            stato.fine = Some(stato.fine.map_or(qui, |prima| prima.min(qui)));
                        } else {
                            stato.forse_fine = Some(qui);
                        }
                    }
                    stato.chiudi_il_tratto(id, true);
                    stato.guasti_di_fila = 0;
                    stato.non_prima = None;
                }
                Err(err) => {
                    // Quel che era arrivato prima del guasto resta buono.
                    stato.chiudi_il_tratto(id, !self.politica.a_finestre());
                    if err.code().kind() == ErrorCodeKind::InternalAborted {
                        // Lasciata da chi la sorgente ascolta, non caduta: non
                        // è la rete che ha detto di no.
                    } else if volo.per_il_cursore {
                        stato.guasto = Some(err);
                    } else {
                        // Chiesta in anticipo: non si racconta, si richiede —
                        // dopo una pausa che raddoppia a ogni guasto di fila.
                        // Se nel frattempo chi legge ci è arrivato, la
                        // pianificazione qui sotto la richiede subito per lui.
                        stato.guasti_di_fila = stato.guasti_di_fila.saturating_add(1);
                        let raddoppi = stato.guasti_di_fila.saturating_sub(1).min(8);
                        let pausa = stato
                            .pausa
                            .saturating_mul(1_u32 << raddoppi)
                            .min(PAUSA_ANTICIPO_MASSIMA);
                        stato.non_prima = Some(Instant::now() + pausa);
                    }
                }
            }
            self.pianifica(&mut stato)
        };
        self.cambiato.notify_all();
        self.lancia(lanci);
    }

    /// Decide quali richieste far partire: vedi «Chi decide» nel `//!`.
    fn pianifica(&self, stato: &mut Stato) -> Vec<Lancio> {
        let mut lanci = Vec::new();
        if stato.chiuso {
            return lanci;
        }
        let stretta = self.politica.a_finestre();
        let cursore = stato.cursore;
        let fine = stato.fine_nota();

        // 1. Il byte che chi legge vuole adesso.
        let oltre = fine.is_some_and(|fine| cursore >= fine);
        if !oltre && stato.pronti_fino_a(cursore) == cursore && stato.guasto.is_none() {
            let portato = stato.voli.iter().any(|volo| {
                let dentro = volo.da <= cursore && cursore < volo.da.saturating_add(volo.quanti);
                if !dentro {
                    return false;
                }
                // Una finestra di catalogo arriva a blocchi, e può essere di
                // due megabyte: se il cursore è saltato lontano dal punto a
                // cui è arrivata, aspettarla vorrebbe dire scaricare tutto
                // quel che c'è in mezzo. Un blocco di un dispositivo invece
                // arriva tutto insieme, ed è piccolo: si aspetta.
                if !stretta {
                    return true;
                }
                let fronte = stato
                    .tratti
                    .iter()
                    .find(|t| t.in_arrivo.is_some_and(|(suo, _)| suo == volo.id))
                    .map_or(volo.da, Tratto::fine);
                cursore.saturating_sub(fronte) <= ANTICIPO_DOPO
            });
            if !portato {
                // Il cursore è arrivato in fondo a quel che c'era — una
                // lettura di fila che ha raggiunto l'anticipo, o lo ha
                // superato — oppure è altrove: un salto.
                // Anche se la sua richiesta non ha ancora detto di aver finito:
                // i byte sono arrivati tutti, e chi legge li ha già letti.
                let di_fila = stato.tratti.iter().any(|tratto| tratto.fine() == cursore);
                if !di_fila {
                    // La prima richiesta di tutte non è un salto: è l'apertura.
                    if stato.prossimo_id > 1 {
                        self.misure.salto();
                    }
                    stato.primo_blocco = true;
                }
                if stretta {
                    // Quel che non è il punto nuovo non serve più, e non si
                    // tiene: né le richieste, né i byte.
                    stato.lascia(|_| true, false);
                    stato.tratti.clear();
                } else {
                    // Le richieste lontane dal punto nuovo si lasciano: la
                    // banda serve a quella che fa ripartire il suono.
                    let voluti = self.byte_davanti(stato);
                    let limite = cursore.saturating_add(voluti);
                    stato.lascia(|volo| volo.da < cursore || volo.da >= limite, true);
                    // E se sono tutte vicine e non c'è posto, se ne va la più
                    // lontana: la richiesta per il cursore parte sempre.
                    while stato.voli.len() >= self.politica.in_volo {
                        let Some(lontana) = stato.voli.iter().map(|volo| volo.da).max() else {
                            break;
                        };
                        stato.lascia(|volo| volo.da == lontana, true);
                    }
                }
                let aspettata = stato.qualcuno_aspetta;
                // Chi cerca ed è arrivato in fondo a quel che aveva letto sta
                // scorrendo, non bisecando.
                if stato.cercando && di_fila {
                    stato.scorrendo = true;
                }
                let (da, quanti) = if stato.cercando && !stretta && !stato.scorrendo {
                    self.sonda(stato, cursore)
                } else {
                    (cursore, self.quanto_chiedere(stato, cursore, di_fila, true))
                };
                if let Some(lancio) = self.prenota(stato, da, quanti, aspettata) {
                    lanci.push(lancio);
                }
            }
        }

        // 2. Davanti al cursore. Non mentre chi legge sta cercando: dove sta
        // guardando adesso non resterà.
        let cerca = stato.cercando && !stretta && !stato.scorrendo;
        // E non per un flusso a secondi che nessuno sta ancora suonando: un
        // brano in canna, letto in testa e poi fermo.
        let fermo = !stretta && stato.letti < LETTI_PER_ANTICIPARE;
        while !cerca
            && !fermo
            && stato.voli.len() < self.politica.in_volo
            && !stato
                .non_prima
                .is_some_and(|non_prima| Instant::now() < non_prima)
        {
            let orizzonte = stato.orizzonte(cursore);
            if orizzonte == cursore
                || fine.is_some_and(|fine| orizzonte >= fine)
                || stato.forse_fine.is_some_and(|forse| orizzonte >= forse)
            {
                break;
            }
            if !self.serve_davanti(stato, cursore, orizzonte) {
                break;
            }
            let quanti = self.quanto_chiedere(stato, orizzonte, true, false);
            let Some(lancio) = self.prenota(stato, orizzonte, quanti, false) else {
                break;
            };
            lanci.push(lancio);
        }

        if stretta {
            // Al più due tratti: quello che si legge e quello dopo. Quel che il
            // cursore ha superato si butta adesso, non quando servirà il posto.
            // Quello che finisce proprio al cursore resta ancora un giro: è
            // lui a dire che si sta leggendo di fila.
            stato
                .tratti
                .retain(|tratto| tratto.fine_attesa() >= cursore);
        }
        stato.massimo_in_mano = stato.massimo_in_mano.max(stato.in_mano());
        stato.massimo_in_volo = stato.massimo_in_volo.max(stato.voli.len());
        let pronti = stato.pronti_fino_a(cursore);
        self.misure.livello(
            pronti.saturating_sub(cursore),
            self.byte_davanti(stato),
            fine.is_some_and(|fine| pronti >= fine),
        );
        lanci
    }

    /// Da dove e quanto chiedere per una sonda al `cursore`: poco, se è
    /// lontana da quella di prima; un intorno che copra anche le prossime, se
    /// le sonde si stanno stringendo. Vedi [`SONDA`] e [`INTORNO`].
    fn sonda(&self, stato: &mut Stato, cursore: u64) -> (u64, u64) {
        let vicina = stato
            .ultima_sonda
            .is_some_and(|prima| prima.abs_diff(cursore) <= SONDE_VICINE);
        stato.ultima_sonda = Some(cursore);
        // La prima richiesta dopo la ricerca sarà quella che fa ripartire il
        // suono: piccola anche lei.
        stato.primo_blocco = true;
        let fine = stato.fine_nota().unwrap_or(u64::MAX);
        if !vicina {
            let fino_al_prossimo = stato.prossimo_inizio(cursore).unwrap_or(u64::MAX);
            let quanti = SONDA
                .min(fine.saturating_sub(cursore))
                .min(fino_al_prossimo.saturating_sub(cursore))
                .max(1);
            return (cursore, quanti);
        }
        // Un intorno: non prima della fine di quel che c'è già dietro, e non
        // sopra quel che c'è già davanti.
        let dietro = stato
            .tratti
            .iter()
            .map(Tratto::fine_attesa)
            .filter(|fine_del_tratto| *fine_del_tratto <= cursore)
            .max()
            .unwrap_or(0);
        let da = cursore.saturating_sub(INTORNO).max(dietro);
        let fino_al_prossimo = stato.prossimo_inizio(cursore).unwrap_or(u64::MAX);
        let a = cursore
            .saturating_add(INTORNO)
            .min(fine)
            .min(fino_al_prossimo);
        (da, a.saturating_sub(da).max(1))
    }

    /// Quanti byte si vogliono davanti al cursore, con la politica a secondi.
    fn byte_davanti(&self, stato: &Stato) -> u64 {
        self.politica.byte_davanti(
            stato.fine_nota(),
            stato.linea.velocita(),
            stato.linea.stallo_ms,
        )
    }

    /// Serve chiedere altro, oltre `orizzonte`?
    fn serve_davanti(&self, stato: &Stato, cursore: u64, orizzonte: u64) -> bool {
        match self.politica.davanti {
            // La finestra dopo, e solo quella, quando si sta leggendo di fila
            // da abbastanza: vedi [`ANTICIPO_DOPO`]. Con un annullo o un salto
            // appena fatto il cursore è in testa alla finestra, e non parte
            // niente.
            Davanti::Finestre => {
                let Some(tratto) = stato.tratto_con(cursore) else {
                    return false;
                };
                if tratto.in_arrivo.is_some() || tratto.fine() != orizzonte {
                    return false;
                }
                let letti = cursore.saturating_sub(tratto.da);
                letti >= ANTICIPO_DOPO || letti.saturating_mul(2) >= tratto.arrivati()
            }
            // Sui byte **arrivati**, non su quelli chiesti: una richiesta in
            // volo non è musica in mano, e se la linea si ferma proprio
            // adesso non lo diventa. Contandole, con due blocchi in viaggio la
            // scorta vera era un terzo di quella voluta. Quante se ne
            // aggiungano oltre lo decide il numero di richieste insieme.
            Davanti::Secondi { .. } => {
                let _ = orizzonte;
                stato.pronti_fino_a(cursore).saturating_sub(cursore) < self.byte_davanti(stato)
            }
        }
    }

    /// Quanto chiedere con una richiesta che comincia a `da`.
    fn quanto_chiedere(
        &self,
        stato: &mut Stato,
        da: u64,
        di_fila: bool,
        per_il_cursore: bool,
    ) -> u64 {
        let quanti = match self.politica.davanti {
            // La finestra raddoppia mentre si legge di fila, e torna piccola a
            // ogni salto vero: vedi [`FINESTRA_MASSIMA`].
            Davanti::Finestre => {
                stato.passo = if per_il_cursore && !di_fila {
                    FINESTRA
                } else {
                    stato.passo.saturating_mul(2).min(FINESTRA_MASSIMA)
                };
                stato.passo
            }
            Davanti::Secondi {
                primo,
                blocco,
                alla_linea,
                ..
            } => {
                let quanti = if std::mem::take(&mut stato.primo_blocco) {
                    primo
                } else {
                    blocco
                };
                match tetto_della_linea(stato.linea.banda.al_secondo()) {
                    Some(tetto) if alla_linea => quanti.min(tetto),
                    _ => quanti,
                }
            }
        };
        // Non sopra un tratto che c'è già; e, fuori dai cataloghi, non oltre
        // la fine. Ai cataloghi si chiede la finestra intera anche in fondo,
        // come si è sempre fatto: il servizio dà quel che c'è.
        let fino_alla_fine = stato
            .fine_nota()
            .filter(|_| !self.politica.a_finestre())
            .map_or(u64::MAX, |fine| fine.saturating_sub(da));
        let fino_al_prossimo = stato
            .prossimo_inizio(da)
            .map_or(u64::MAX, |inizio| inizio.saturating_sub(da));
        quanti.min(fino_alla_fine).min(fino_al_prossimo).max(1)
    }

    /// Prenota `quanti` byte da `da` e prepara la richiesta. `None` se non c'è
    /// posto nel bilancio.
    fn prenota(
        &self,
        stato: &mut Stato,
        da: u64,
        quanti: u64,
        per_il_cursore: bool,
    ) -> Option<Lancio> {
        if !self.fai_posto(stato, quanti, per_il_cursore) {
            return None;
        }
        let id = stato.prossimo_id;
        stato.prossimo_id = stato.prossimo_id.wrapping_add(1);
        let lasciata = Arc::new(AtomicBool::new(false));
        let posto = stato
            .tratti
            .iter()
            .position(|tratto| tratto.da > da)
            .unwrap_or(stato.tratti.len());
        stato.tratti.insert(
            posto,
            Tratto {
                da,
                byte: Vec::new(),
                in_arrivo: Some((id, quanti)),
            },
        );
        if stato.voli.is_empty() {
            // Da qui si conta il silenzio: prima non c'era nessuno in volo.
            stato.linea.ultimo = Some(Instant::now());
        }
        stato.voli.push(Volo {
            id,
            da,
            quanti,
            lasciata: Arc::clone(&lasciata),
            per_il_cursore,
            partita: Instant::now(),
            scorre: false,
        });
        let davanti = stato
            .pronti_fino_a(stato.cursore)
            .saturating_sub(stato.cursore);
        Some(Lancio {
            id,
            da,
            quanti,
            lasciata,
            corsa: self.misure.parte(da, davanti),
        })
    }

    /// Fa posto nel bilancio per `servono` byte, buttando quel che serve meno.
    /// `false` se non ci si riesce.
    fn fai_posto(&self, stato: &mut Stato, servono: u64, per_il_cursore: bool) -> bool {
        if self.politica.a_finestre() {
            // Qui il posto c'è per costruzione: due tratti al più, di una
            // finestra al più l'uno. Quel che il cursore ha superato se ne va
            // comunque.
            let cursore = stato.cursore;
            stato
                .tratti
                .retain(|tratto| tratto.fine_attesa() >= cursore);
            return stato.in_mano().saturating_add(servono) <= self.politica.bilancio;
        }
        let cursore = stato.cursore;
        let testa = self.politica.testa;
        let totale = stato.totale;
        loop {
            if stato.in_mano().saturating_add(servono) <= self.politica.bilancio {
                return true;
            }
            // Si può buttare un tratto arrivato che non è la testa, non è una
            // coda corta, e non è quello che si sta leggendo.
            let buttabile = |tratto: &Tratto| {
                let e_la_testa = tratto.da < testa;
                let e_la_coda =
                    totale.is_some_and(|t| tratto.fine() == t) && tratto.arrivati() <= testa;
                let si_legge = tratto.da <= cursore && cursore < tratto.fine();
                tratto.in_arrivo.is_none() && !e_la_testa && !e_la_coda && !si_legge
            };
            // Prima quel che sta dietro, dal più lontano; poi, per una
            // richiesta che fa ripartire il suono, anche quel che sta davanti
            // — dal più lontano anche lì.
            let dietro = stato
                .tratti
                .iter()
                .enumerate()
                .filter(|(_, tratto)| buttabile(tratto) && tratto.fine() <= cursore)
                .min_by_key(|(_, tratto)| tratto.da)
                .map(|(posto, _)| posto);
            let vittima = dietro.or_else(|| {
                if !per_il_cursore {
                    return None;
                }
                stato
                    .tratti
                    .iter()
                    .enumerate()
                    .filter(|(_, tratto)| buttabile(tratto))
                    .max_by_key(|(_, tratto)| tratto.da)
                    .map(|(posto, _)| posto)
            });
            match vittima {
                Some(posto) => {
                    stato.tratti.remove(posto);
                }
                None => return false,
            }
        }
    }
}

#[cfg(test)]
mod prove {
    use super::*;

    /// Una banda da cento kilobyte al secondo, in tratti da dieci ogni
    /// decimo di secondo, a partire da `inizio`.
    fn cento_al_secondo(banda: &mut Banda, inizio: Instant, quanti: u32) -> Instant {
        let mut qui = inizio;
        for _ in 0..quanti {
            let dopo = qui + Duration::from_millis(100);
            banda.tratto(qui, dopo, 10_000);
            qui = dopo;
        }
        qui
    }

    #[test]
    fn la_banda_conta_solo_il_tempo_in_cui_la_linea_porta() {
        let mut banda = Banda::default();
        assert_eq!(banda.al_secondo(), 0, "finché non si sa, zero");
        let inizio = Instant::now();
        let fine = cento_al_secondo(&mut banda, inizio, 10);
        assert_eq!(banda.al_secondo(), 100_000);
        // Tre secondi di pausa: nessuno chiedeva, e la pausa non entra. Il
        // riempimento dopo misura la stessa linea.
        cento_al_secondo(&mut banda, fine + Duration::from_secs(3), 10);
        assert_eq!(banda.al_secondo(), 100_000);
    }

    #[test]
    fn la_banda_ricorda_gli_ultimi_due_secondi_di_linea() {
        let mut banda = Banda::default();
        let mut qui = cento_al_secondo(&mut banda, Instant::now(), 30);
        // Poi la linea si dimezza: dieci kilobyte ogni due decimi.
        for _ in 0..10 {
            let dopo = qui + Duration::from_millis(200);
            banda.tratto(qui, dopo, 10_000);
            qui = dopo;
        }
        assert_eq!(
            banda.al_secondo(),
            50_000,
            "i tre secondi veloci sono usciti"
        );
        assert!(banda.tempo < FINESTRA_DELLA_BANDA + Duration::from_millis(200));
    }

    /// Su una linea veloce i tratti arrivano senza tempo in mezzo: la banda
    /// non si sa, e non si stringe niente.
    #[test]
    fn una_linea_istantanea_non_ha_banda() {
        let mut banda = Banda::default();
        let qui = Instant::now();
        for _ in 0..100 {
            banda.tratto(qui, qui + Duration::from_micros(100), 64 * 1024);
        }
        assert_eq!(banda.al_secondo(), 0);
    }

    #[test]
    fn un_blocco_chiede_un_secondo_di_linea_e_non_meno_di_64_kib() {
        assert_eq!(tetto_della_linea(0), None, "finché non si sa, nessun tetto");
        assert_eq!(tetto_della_linea(400 * 1024), Some(400 * 1024));
        // Il relay pubblico che rallenta: mezzo megabit.
        assert_eq!(tetto_della_linea(62_500), Some(BLOCCO_MINIMO_ALLA_LINEA));
        assert!(
            tetto_della_linea(u64::MAX).is_some_and(|tetto| tetto >= FINESTRA_MASSIMA),
            "una linea istantanea non stringe niente"
        );
    }
}
