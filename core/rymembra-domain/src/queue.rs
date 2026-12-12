//! La coda di riproduzione: cosa suona adesso, cosa suona dopo.
//!
//! Qui non si sente niente. Questo modulo decide **quale brano**, e il motore
//! audio decide come farlo uscire dagli altoparlanti: la separazione è la stessa
//! che c'è fra [`crate::scan_plan`] e chi cammina davvero sul disco, e serve alla
//! stessa cosa. Una coda che si prova come una chiamata di funzione è una coda
//! che si può provare in tutti i casi che contano — la fine dell'elenco, il
//! brano tolto mentre suona, lo shuffle acceso a metà — invece che nei due o tre
//! che si riescono a mettere in scena aprendo una finestra.
//!
//! # La coda non si mescola: si mescola l'ordine
//!
//! È la scelta strutturale di tutto il modulo, ed è ripresa dal vecchio albero
//! (`usePlayerStore.ts`) perché era giusta. I brani stanno in un `Vec` che non
//! cambia ordine quando si accende lo shuffle; quel che cambia è `order`, una
//! **permutazione** di indici che dice in che ordine attraversarli.
//!
//! Mescolare l'elenco vero avrebbe due conseguenze, entrambe visibili
//! all'utente: spegnere lo shuffle non potrebbe più ricostruire l'ordine
//! originale — è stato distrutto — e il pannello della coda cambierebbe
//! contenuto sotto le dita di chi lo sta guardando. Con la permutazione,
//! spegnere lo shuffle è tornare all'identità, e il brano che sta suonando resta
//! quello che sta suonando.
//!
//! # Il mescolamento prende un seme
//!
//! `shuffled_order` non chiama un generatore globale: riceve un `seed`. Il
//! dominio non guarda l'orologio e non tiene stato nascosto, e la conseguenza
//! pratica è che un ordine mescolato è riproducibile — cioè provabile. Il seme
//! lo procura chi ha un orologio, che è il livello sopra.
//!
//! # Due parti: «In coda» e «Prossimi da…»
//!
//! Come su Spotify. Quel che si fa partire da un album, una playlist, una
//! radio è il **contesto**; quel che l'utente mette in coda a mano è suo, e
//! suona **subito dopo il brano corrente**, prima del resto del contesto. Non è
//! un secondo elenco: ogni brano porta la sua [`Origine`], allineata a
//! `tracks`, e l'ordine resta uno solo — così il motore, la notifica, Android
//! Auto e «Ascolta insieme», che leggono la coda piatta, non cambiano.
//!
//! L'invariante che tiene insieme le due parti: **i brani dell'utente non
//! ancora sentiti stanno tutti, in fila, subito dopo il corrente**. Un brano
//! dell'utente che diventa il corrente è sentito, e torna del contesto
//! ([`Queue::consuma_il_corrente`]): «In coda» è quel che manca. Chi salta
//! avanti o torna indietro se li ritrova dopo il brano nuovo, nell'ordine in
//! cui li aveva messi ([`Queue::ricompatta`]), e un contesto nuovo li tiene.
//!
//! Lo shuffle mescola il contesto e non tocca la fila dell'utente; Smart
//! Shuffle ci aggiunge brani proposti ([`Origine::Consigliata`]), uno ogni
//! [`CONSIGLIATI_OGNI`], che spegnendolo se ne vanno.

/// Come si ripete alla fine della coda.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum RepeatMode {
    /// Finita la coda ci si ferma.
    #[default]
    Off,
    /// Il brano corrente ricomincia da solo.
    One,
    /// Finita la coda si riparte dall'inizio.
    All,
}

impl RepeatMode {
    /// Il modo successivo nel giro del pulsante: spento, tutto, uno.
    ///
    /// Quest'ordine e non «spento, uno, tutto»: è quello del vecchio albero, ed
    /// è anche quello meno sorprendente, perché mette accanto i due modi che
    /// continuano a suonare e lascia in fondo quello che si incaglia su un brano
    /// solo.
    #[must_use]
    pub const fn next(self) -> Self {
        match self {
            Self::Off => Self::All,
            Self::All => Self::One,
            Self::One => Self::Off,
        }
    }
}

/// Da dove viene un brano della coda, cioè in quale parte la si vede.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Origine {
    /// Dal contesto che suona: l'album, la playlist, la radio. «Prossimi da».
    #[default]
    Contesto,
    /// Messo in coda dall'utente e non ancora sentito: «In coda».
    Utente,
    /// Proposto da Smart Shuffle in mezzo al contesto.
    Consigliata,
    /// Scelto dall'autoplay a coda finita.
    Autoplay,
}

impl Origine {
    /// La lettera con cui si conserva: `c`, `u`, `s`, `a`.
    ///
    /// Una lettera per brano e non un nome: la coda di «Tutti i brani» ne ha
    /// decine di migliaia, e sul disco sono decine di migliaia di byte invece
    /// di centinaia di migliaia.
    #[must_use]
    pub const fn lettera(self) -> char {
        match self {
            Self::Contesto => 'c',
            Self::Utente => 'u',
            Self::Consigliata => 's',
            Self::Autoplay => 'a',
        }
    }

    /// Il contrario di [`Self::lettera`]; `None` per una lettera sconosciuta.
    #[must_use]
    pub const fn da_lettera(lettera: char) -> Option<Self> {
        match lettera {
            'c' => Some(Self::Contesto),
            'u' => Some(Self::Utente),
            's' => Some(Self::Consigliata),
            'a' => Some(Self::Autoplay),
            _ => None,
        }
    }
}

/// Ogni quanti brani del contesto Smart Shuffle ne propone uno.
///
/// Spotify non lo dice; uno ogni tre è quel che si sente usandolo, ed è
/// abbastanza raro da lasciare il contesto riconoscibile.
pub const CONSIGLIATI_OGNI: usize = 3;

/// Cosa deve fare il motore dopo aver chiesto alla coda di spostarsi.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Step {
    /// Ricominciare da capo il brano che sta già suonando.
    Restart,
    /// Passare a questo brano.
    Track(i64),
    /// Fermarsi: non c'è un dopo.
    Stop,
}

/// Sotto questa soglia, «precedente» vuol dire il brano prima.
///
/// Sopra, vuol dire ricominciare questo. È la convenzione di ogni lettore
/// esistente e la ragione è che il gesto ha due significati: a tre secondi
/// dall'inizio si è sbagliato brano, a tre minuti si vuole risentire il
/// ritornello.
pub const RIAVVIO_SOTTO_MS: u64 = 3_000;

/// Quel che [`Queue::remove_tracks`] ha tolto.
///
/// Due campi e non un `bool` solo: chi chiama deve decidere due cose diverse —
/// se vale la pena riscrivere e ripubblicare la coda (`quante`), e se il motore
/// va fermato perché quel che suonava non è più in elenco (`cera_il_corrente`)
/// — e dedurre la prima dalla seconda direbbe «niente da fare» proprio nel caso
/// più comune, cioè quando si toglie un brano che in quel momento non suonava.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Tolti {
    /// Quante occorrenze sono sparite. Zero vuol dire che la coda non è cambiata.
    pub quante: usize,
    /// Fra le occorrenze tolte c'era quella che stava suonando.
    pub cera_il_corrente: bool,
}

/// La coda di riproduzione.
///
/// Gli invarianti, mantenuti da ogni metodo: `order` è sempre una permutazione
/// di `0..tracks.len()`, `order_pos` — quando c'è — indica sempre una
/// posizione valida dentro `order`, `origini` è lunga quanto `tracks`, e i
/// brani dell'utente stanno tutti in fila subito dopo il corrente (vedi «Due
/// parti» in testa al modulo). Unica eccezione voluta: [`Self::play_next`],
/// la strada piatta di «Ascolta insieme» e del successivo ritirato tardi.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Queue {
    /// Gli identificativi dei brani, nell'ordine in cui sono stati messi.
    tracks: Vec<i64>,
    /// La permutazione: in che ordine attraversare `tracks`.
    order: Vec<usize>,
    /// Dove siamo dentro `order`. `None` quando la coda è vuota o ferma.
    ///
    /// Un `Option` e non un `-1`: nel vecchio albero la posizione «nessuna» era
    /// un indice negativo, e ogni lettura doveva ricordarsi di controllarlo.
    order_pos: Option<usize>,
    /// Lo shuffle è acceso.
    shuffle: bool,
    /// Come si ripete.
    repeat: RepeatMode,
    /// Da dove viene ogni brano: allineata a `tracks`.
    origini: Vec<Origine>,
    /// Smart Shuffle: lo shuffle con i brani proposti in mezzo.
    smart: bool,
}

impl Queue {
    /// Una coda vuota.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    // ── quel che si legge ───────────────────────────────────────────────────

    /// Il brano che sta suonando.
    #[must_use]
    pub fn current(&self) -> Option<i64> {
        self.current_index()
            .and_then(|i| self.tracks.get(i))
            .copied()
    }

    /// L'indice, dentro l'elenco dei brani, di quello che sta suonando.
    #[must_use]
    pub fn current_index(&self) -> Option<usize> {
        self.order_pos.and_then(|pos| self.order.get(pos)).copied()
    }

    /// Quanti brani ci sono.
    #[must_use]
    pub fn len(&self) -> usize {
        self.tracks.len()
    }

    /// La coda è vuota.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.tracks.is_empty()
    }

    /// Lo shuffle è acceso.
    #[must_use]
    pub const fn shuffle(&self) -> bool {
        self.shuffle
    }

    /// Come si ripete.
    #[must_use]
    pub const fn repeat(&self) -> RepeatMode {
        self.repeat
    }

    /// Smart Shuffle è acceso.
    #[must_use]
    pub const fn smart(&self) -> bool {
        self.smart
    }

    /// Da dove viene ogni brano, nell'ordine in cui suoneranno: allineata a
    /// [`Self::in_play_order`].
    #[must_use]
    pub fn origini_in_play_order(&self) -> Vec<Origine> {
        self.order.iter().map(|&i| self.origine(i)).collect()
    }

    /// Quanti brani dell'utente aspettano dopo il corrente: la parte «In coda».
    #[must_use]
    pub fn in_coda(&self) -> usize {
        let Some(pos) = self.order_pos else {
            return 0;
        };
        self.order
            .iter()
            .skip(pos.saturating_add(1))
            .take_while(|&&i| self.origine(i) == Origine::Utente)
            .count()
    }

    /// Le posizioni, nell'ordine in cui suoneranno, dei brani con questa
    /// origine: dove la finestra disegna il segno di un proposto o
    /// dell'autoplay, senza ricevere un'origine per ognuno dei brani.
    #[must_use]
    pub fn posizioni_di(&self, origine: Origine) -> Vec<usize> {
        self.order
            .iter()
            .enumerate()
            .filter(|&(_, &i)| self.origine(i) == origine)
            .map(|(posizione, _)| posizione)
            .collect()
    }

    /// L'origine del brano a questo indice dell'elenco.
    fn origine(&self, indice: usize) -> Origine {
        self.origini.get(indice).copied().unwrap_or_default()
    }

    /// I brani nell'ordine in cui suoneranno.
    ///
    /// È questo che il pannello della coda mostra — non `tracks`. Con lo shuffle
    /// acceso i due differiscono, e mostrare l'elenco non mescolato vorrebbe dire
    /// mostrare un «dopo» che non è il dopo.
    #[must_use]
    pub fn in_play_order(&self) -> Vec<i64> {
        self.order
            .iter()
            .filter_map(|&i| self.tracks.get(i))
            .copied()
            .collect()
    }

    /// La posizione del brano corrente dentro [`Self::in_play_order`].
    #[must_use]
    pub const fn position(&self) -> Option<usize> {
        self.order_pos
    }

    /// Il brano dopo, senza spostarsi.
    ///
    /// Serve al motore per aprirlo in anticipo: il gapless è esattamente questo,
    /// avere i campioni del brano seguente già pronti quando il corrente finisce.
    /// Con `Repeat::One` il brano dopo è quello corrente.
    #[must_use]
    pub fn peek_next(&self) -> Option<i64> {
        if self.repeat == RepeatMode::One {
            return self.current();
        }
        let pos = self.order_pos?;
        let next = pos.checked_add(1)?;
        if next < self.order.len() {
            self.order
                .get(next)
                .and_then(|&i| self.tracks.get(i))
                .copied()
        } else if self.repeat == RepeatMode::All {
            self.order
                .first()
                .and_then(|&i| self.tracks.get(i))
                .copied()
        } else {
            None
        }
    }

    /// Il brano prima e il brano dopo `track_id`, nell'ordine d'ascolto.
    ///
    /// Serve a capire se si sta ascoltando un disco: chi apre un brano vuole
    /// sapere chi gli sta accanto. Il brano si cerca prima dove è più probabile
    /// che stia — il corrente, poi il seguente, che il motore apre in anticipo —
    /// e solo dopo nel resto della coda, perché lo stesso brano può comparirci
    /// due volte e i vicini giusti sono quelli del punto in cui sta per
    /// suonare. Non si avvolge in cima con `Repeat::All`: il primo e l'ultimo
    /// di un disco non sono vicini. Un brano che nella coda non c'è non ha
    /// vicini.
    #[must_use]
    pub fn neighbors(&self, track_id: i64) -> (Option<i64>, Option<i64>) {
        let brano_a = |pos: usize| {
            self.order
                .get(pos)
                .and_then(|&i| self.tracks.get(i))
                .copied()
        };
        let probabili = self
            .order_pos
            .into_iter()
            .flat_map(|pos| [Some(pos), pos.checked_add(1)])
            .flatten();
        let Some(pos) = probabili
            .chain(0..self.order.len())
            .find(|&pos| brano_a(pos) == Some(track_id))
        else {
            return (None, None);
        };
        (
            pos.checked_sub(1).and_then(brano_a),
            pos.checked_add(1).and_then(brano_a),
        )
    }

    // ── quel che si cambia ──────────────────────────────────────────────────

    /// Sostituisce il contesto e comincia dal brano indicato.
    ///
    /// Con lo shuffle acceso il brano scelto va **in testa** all'ordine, non in
    /// una posizione a caso: chi clicca un brano vuole sentire quello, e poi il
    /// resto mescolato.
    ///
    /// Quel che l'utente aveva messo in coda e non ha ancora sentito **resta**,
    /// subito dopo il brano scelto: come su Spotify, la coda è dell'utente e
    /// non del disco che suonava. I proposti di Smart Shuffle e le scelte
    /// dell'autoplay erano del contesto di prima, e se ne vanno con lui.
    pub fn play_tracks(&mut self, tracks: Vec<i64>, start: usize, seed: u64) {
        if tracks.is_empty() {
            self.clear();
            return;
        }
        let pendenti: Vec<i64> = self
            .order
            .iter()
            .filter(|&&i| self.origine(i) == Origine::Utente)
            .filter_map(|&i| self.tracks.get(i))
            .copied()
            .collect();
        let quanti = tracks.len();
        let start = start.min(quanti.saturating_sub(1));
        let base: Vec<usize> = if self.shuffle {
            shuffled_order(quanti, start, seed)
        } else {
            (0..quanti).collect()
        };
        let dove = if self.shuffle { 0 } else { start };
        let fine = quanti.saturating_add(pendenti.len());
        let mut order = Vec::with_capacity(fine);
        order.extend(base.iter().take(dove.saturating_add(1)));
        order.extend(quanti..fine);
        order.extend(base.iter().skip(dove.saturating_add(1)));
        self.tracks = tracks;
        self.tracks.extend(pendenti);
        self.origini = vec![Origine::Contesto; quanti];
        self.origini.resize(fine, Origine::Utente);
        self.order = order;
        self.order_pos = Some(dove);
    }

    /// Salta al brano che sta a questo indice nell'elenco.
    ///
    /// Restituisce il brano su cui si è finiti, o `None` se l'indice non esiste.
    pub fn play_index(&mut self, index: usize) -> Option<i64> {
        let pos = self.order.iter().position(|&i| i == index)?;
        self.order_pos = Some(pos);
        self.dopo_lo_spostamento();
        self.current()
    }

    /// Salta alla posizione indicata di [`Self::in_play_order`].
    ///
    /// La variante che serve all'interfaccia: chi clicca una riga del pannello
    /// della coda indica una posizione in quel che sta guardando, non un indice
    /// dell'elenco interno. Con lo shuffle acceso i due numeri differiscono, e
    /// confonderli manderebbe a suonare un brano diverso da quello cliccato.
    pub fn play_at(&mut self, pos: usize) -> Option<i64> {
        if pos >= self.order.len() {
            return None;
        }
        self.order_pos = Some(pos);
        self.dopo_lo_spostamento();
        self.current()
    }

    /// Toglie il brano che sta a questa posizione di [`Self::in_play_order`].
    pub fn remove_at(&mut self, pos: usize) {
        let Some(&index) = self.order.get(pos) else {
            return;
        };
        self.remove(index);
    }

    /// Accoda in fondo, come brani del contesto.
    ///
    /// La strada piatta: quella di «Ascolta insieme», dove la coda è di tutti e
    /// non ha parti. L'utente fuori da una sessione accoda con [`Self::accoda`].
    pub fn enqueue(&mut self, ids: &[i64]) {
        self.enqueue_come(ids, Origine::Contesto);
    }

    /// Accoda in fondo, con questa origine: l'autoplay accoda le sue scelte.
    pub fn enqueue_come(&mut self, ids: &[i64], origine: Origine) {
        let base = self.tracks.len();
        self.tracks.extend_from_slice(ids);
        self.origini.resize(self.tracks.len(), origine);
        self.order.extend(base..self.tracks.len());
        if self.order_pos.is_none() && !self.order.is_empty() {
            self.order_pos = Some(0);
            self.consuma_il_corrente();
        }
    }

    /// Mette subito dopo il brano corrente, come brani del contesto.
    ///
    /// La strada piatta, come [`Self::enqueue`]: in «Ascolta insieme», e per il
    /// successivo ritirato tardi, che va proprio lì perché sta già suonando.
    /// Davanti alla fila dell'utente, quindi è la sola che la rompe: chi la usa
    /// fuori da una sessione avanza subito sul brano messo.
    pub fn play_next(&mut self, ids: &[i64]) {
        self.inserisci_dopo_il_corrente(ids, Origine::Contesto);
    }

    /// «Aggiungi alla coda»: in fondo alla fila dell'utente, dopo quel che ci
    /// aveva già messo e prima del resto del contesto.
    pub fn accoda(&mut self, ids: &[i64]) {
        let Some(pos) = self.order_pos else {
            self.enqueue_come(ids, Origine::Utente);
            return;
        };
        let dove = pos.saturating_add(1).saturating_add(self.in_coda());
        self.inserisci(dove, ids, Origine::Utente);
    }

    /// «Riproduci dopo»: in testa alla fila dell'utente, subito dopo il corrente.
    pub fn metti_dopo(&mut self, ids: &[i64]) {
        self.inserisci_dopo_il_corrente(ids, Origine::Utente);
    }

    fn inserisci_dopo_il_corrente(&mut self, ids: &[i64], origine: Origine) {
        let Some(pos) = self.order_pos else {
            self.enqueue_come(ids, origine);
            return;
        };
        self.inserisci(pos.saturating_add(1), ids, origine);
    }

    /// Mette `ids` alla posizione `dove` dell'ordine, con questa origine.
    fn inserisci(&mut self, dove: usize, ids: &[i64], origine: Origine) {
        let base = self.tracks.len();
        self.tracks.extend_from_slice(ids);
        self.origini.resize(self.tracks.len(), origine);
        let inserimento = dove.min(self.order.len());
        self.order
            .splice(inserimento..inserimento, base..self.tracks.len());
    }

    /// Toglie il brano che sta a questo indice nell'elenco.
    ///
    /// Se era quello che suonava, la posizione resta dov'è: lì è scivolato il
    /// brano seguente, e la coda è già pronta per lui. Fermare la riproduzione
    /// perché si è tolto dalla coda il brano in corso sarebbe una sorpresa —
    /// togliere dalla coda vuol dire «non risuonarlo», non «zitto adesso».
    pub fn remove(&mut self, index: usize) {
        if index >= self.tracks.len() {
            return;
        }
        let tolto = self.order.iter().position(|&i| i == index);
        self.tracks.remove(index);
        if index < self.origini.len() {
            self.origini.remove(index);
        }
        self.order.retain(|&i| i != index);
        for i in &mut self.order {
            if *i > index {
                *i -= 1;
            }
        }
        self.order_pos = match (self.order_pos, tolto) {
            _ if self.order.is_empty() => None,
            (Some(pos), Some(t)) if t < pos => Some(pos.saturating_sub(1)),
            (Some(pos), _) => Some(pos.min(self.order.len().saturating_sub(1))),
            (None, _) => None,
        };
        // Al posto del corrente tolto è scivolato il seguente, che adesso suona.
        if tolto == self.order_pos {
            self.consuma_il_corrente();
        }
    }

    /// Toglie **ogni** occorrenza di questi brani.
    ///
    /// Serve a chi cancella un brano dalla libreria. La coda è fatta di
    /// identificativi e vive in `settings` come JSON, non in una tabella:
    /// nessuna chiave esterna la ripulisce, quindi una riga tolta dal database
    /// resterebbe qui come un numero che non apre più niente — e il motore ci
    /// inciamperebbe alla fine del brano in corso, restituendo un
    /// `playback.sourceUnavailable` al posto della canzone dopo.
    ///
    /// Ogni occorrenza, perché la stessa canzone può stare due volte nella
    /// stessa coda — accodarla due volte è legittimo — e toglierne una sola
    /// lascerebbe indietro proprio il caso che ha fatto scrivere questa
    /// funzione.
    ///
    /// Si scorre **dall'ultimo al primo**: [`Self::remove`] ricompatta gli
    /// indici di quel che sta dopo, e andando in avanti ogni rimozione farebbe
    /// saltare l'elemento seguente.
    ///
    /// Il corrente si legge **prima** di cominciare: dopo la prima rimozione è
    /// già un altro, e la domanda a cui rispondere è «quello che stava suonando
    /// se n'è andato?».
    pub fn remove_tracks(&mut self, ids: &[i64]) -> Tolti {
        let corrente = self.current();
        let mut esito = Tolti::default();
        for indice in (0..self.tracks.len()).rev() {
            if self.tracks.get(indice).is_some_and(|id| ids.contains(id)) {
                self.remove(indice);
                esito.quante = esito.quante.saturating_add(1);
            }
        }
        esito.cera_il_corrente = corrente.is_some_and(|id| ids.contains(&id));
        esito
    }

    /// Sposta un brano dentro l'ordine di riproduzione.
    ///
    /// `from` e `to` sono posizioni in [`Self::in_play_order`], cioè in quel che
    /// l'utente sta guardando mentre trascina — non indici dell'elenco interno.
    /// La posizione corrente si aggiusta perché il brano che suona deve restare
    /// quello che suona anche quando gli si sposta qualcosa attorno.
    pub fn reorder(&mut self, from: usize, to: usize) {
        if from >= self.order.len() || to >= self.order.len() || from == to {
            return;
        }
        let spostato = self.order.remove(from);
        self.order.insert(to, spostato);
        let era_il_corrente = self.order_pos == Some(from);
        self.order_pos = self.order_pos.map(|pos| {
            if from == pos {
                to
            } else {
                let mut nuova = pos;
                if from < pos {
                    nuova = nuova.saturating_sub(1);
                }
                if to <= nuova {
                    nuova = nuova.saturating_add(1);
                }
                nuova.min(self.order.len().saturating_sub(1))
            }
        });
        if !era_il_corrente {
            self.rietichetta_lo_spostato(to, spostato);
        }
        self.ricompatta();
    }

    /// La parte in cui è caduto un brano trascinato, come su Spotify: dentro la
    /// fila dell'utente — o subito prima, se la fila comincia dopo di lui — è
    /// dell'utente; fuori, dell'utente non è più. Un proposto o una scelta
    /// dell'autoplay che restano fuori dalla fila tengono la loro origine.
    fn rietichetta_lo_spostato(&mut self, dove: usize, indice: usize) {
        let Some(pos) = self.order_pos else {
            return;
        };
        let origine_a = |p: usize| self.order.get(p).map(|&i| self.origine(i));
        let in_fila = dove > pos
            && ((dove > pos.saturating_add(1)
                && origine_a(dove.saturating_sub(1)) == Some(Origine::Utente))
                || (dove == pos.saturating_add(1)
                    && origine_a(dove.saturating_add(1)) == Some(Origine::Utente)));
        let Some(origine) = self.origini.get_mut(indice) else {
            return;
        };
        if in_fila {
            *origine = Origine::Utente;
        } else if *origine == Origine::Utente {
            *origine = Origine::Contesto;
        }
    }

    /// Svuota tutto.
    pub fn clear(&mut self) {
        self.tracks.clear();
        self.origini.clear();
        self.order.clear();
        self.order_pos = None;
    }

    /// Va al brano dopo.
    ///
    /// `manual` distingue il pulsante «prossimo» dalla fine naturale di un brano,
    /// e la differenza sta tutta in `Repeat::One`: un brano che finisce da solo
    /// ricomincia, ma chi preme «prossimo» vuole andare avanti. Confonderli
    /// significa un pulsante che non fa niente, che è il modo più rapido di far
    /// credere che l'applicazione si sia bloccata.
    pub fn advance(&mut self, manual: bool) -> Step {
        if self.order.is_empty() {
            return Step::Stop;
        }
        if !manual && self.repeat == RepeatMode::One {
            return Step::Restart;
        }
        let pos = match self.order_pos {
            Some(pos) => pos,
            None => {
                self.order_pos = Some(0);
                self.dopo_lo_spostamento();
                return self.current().map_or(Step::Stop, Step::Track);
            }
        };
        let next = pos.saturating_add(1);
        if next < self.order.len() {
            self.order_pos = Some(next);
        } else if self.repeat == RepeatMode::All {
            self.order_pos = Some(0);
        } else {
            return Step::Stop;
        }
        self.dopo_lo_spostamento();
        self.current().map_or(Step::Stop, Step::Track)
    }

    /// Va al brano prima, o ricomincia questo.
    ///
    /// Vedi [`RIAVVIO_SOTTO_MS`]: il gesto ha due significati e li separa la
    /// posizione nel brano.
    ///
    /// # In testa alla coda
    ///
    /// Con `Repeat::All` si avvolge all'**ultimo** brano, esattamente come
    /// [`Self::advance`] avvolge al primo. Senza, i due versi della stessa coda
    /// circolare si comporterebbero diversamente: andando avanti la coda gira,
    /// tornando indietro si incaglia sul primo brano. Con gli altri due modi non
    /// c'è un brano prima del primo, e allora il gesto vuol dire «ricomincia».
    pub fn previous(&mut self, position_ms: u64) -> Step {
        if self.order.is_empty() {
            return Step::Stop;
        }
        let pos = self.order_pos.unwrap_or(0);
        if position_ms >= RIAVVIO_SOTTO_MS {
            return Step::Restart;
        }
        let prima = match pos.checked_sub(1) {
            Some(prima) => prima,
            None if self.repeat == RepeatMode::All => self.order.len().saturating_sub(1),
            None => return Step::Restart,
        };
        self.order_pos = Some(prima);
        self.dopo_lo_spostamento();
        self.current().map_or(Step::Stop, Step::Track)
    }

    /// Accende o spegne lo shuffle, tenendo fermo il brano corrente.
    ///
    /// Acceso: il brano corrente va in testa a un ordine nuovo. Spento: l'ordine
    /// torna quello dell'elenco, e la posizione si ritrova lì dov'è il brano
    /// corrente. In nessuno dei due casi cambia quel che si sta sentendo — che è
    /// il punto: lo shuffle riguarda il dopo, non l'adesso.
    ///
    /// La fila dell'utente non si mescola: resta subito dopo il corrente, e si
    /// mescola il resto. Spegnere lo shuffle spegne anche Smart Shuffle, e i
    /// suoi proposti se ne vanno.
    pub fn toggle_shuffle(&mut self, seed: u64) {
        if self.tracks.is_empty() {
            self.shuffle = !self.shuffle;
            self.smart = false;
            return;
        }
        if self.shuffle {
            self.spegni_smart();
        }
        let corrente = self.current_index().unwrap_or(0);
        let fila: Vec<usize> = self
            .order
            .iter()
            .copied()
            .filter(|&i| i != corrente && self.origine(i) == Origine::Utente)
            .collect();
        let resto: Vec<usize> = if self.shuffle {
            (0..self.tracks.len())
                .filter(|&i| i != corrente && self.origine(i) != Origine::Utente)
                .collect()
        } else {
            shuffled_order(self.tracks.len(), corrente, seed)
                .into_iter()
                .skip(1)
                .filter(|&i| self.origine(i) != Origine::Utente)
                .collect()
        };
        let (prima, dopo): (Vec<usize>, Vec<usize>) = if self.shuffle {
            resto.into_iter().partition(|&i| i < corrente)
        } else {
            (Vec::new(), resto)
        };
        self.shuffle = !self.shuffle;
        self.order_pos = Some(prima.len());
        let mut order = prima;
        order.push(corrente);
        order.extend(fila);
        order.extend(dopo);
        self.order = order;
    }

    /// Accende Smart Shuffle: lo shuffle, con `consigliati` in mezzo al
    /// contesto, uno ogni [`CONSIGLIATI_OGNI`] brani dopo la fila dell'utente.
    ///
    /// I proposti li sceglie chi ha la libreria; qui si decide solo dove vanno.
    /// Se ce n'erano già, quelli non ancora sentiti lasciano il posto ai nuovi.
    pub fn accendi_smart(&mut self, consigliati: &[i64], seed: u64) {
        if !self.shuffle {
            self.toggle_shuffle(seed);
        }
        self.togli_i_consigliati();
        self.smart = true;
        let Some(pos) = self.order_pos else {
            return;
        };
        let mut dove = pos.saturating_add(1).saturating_add(self.in_coda());
        for &id in consigliati {
            dove = dove.saturating_add(CONSIGLIATI_OGNI);
            if dove > self.order.len() {
                break;
            }
            self.inserisci(dove, &[id], Origine::Consigliata);
            dove = dove.saturating_add(1);
        }
    }

    /// Spegne Smart Shuffle, lasciando acceso lo shuffle: i proposti non
    /// ancora sentiti se ne vanno.
    pub fn spegni_smart(&mut self) {
        self.smart = false;
        self.togli_i_consigliati();
    }

    /// Toglie i proposti di Smart Shuffle che devono ancora suonare.
    fn togli_i_consigliati(&mut self) {
        let Some(pos) = self.order_pos else {
            return;
        };
        let mut via: Vec<usize> = self
            .order
            .iter()
            .skip(pos.saturating_add(1))
            .copied()
            .filter(|&i| self.origine(i) == Origine::Consigliata)
            .collect();
        // Dall'ultimo indice al primo: `remove` ricompatta quelli che seguono.
        via.sort_unstable_by(|a, b| b.cmp(a));
        for indice in via {
            self.remove(indice);
        }
    }

    // ── le due parti ────────────────────────────────────────────────────────

    /// Dopo che il corrente è cambiato: vedi «Due parti» in testa al modulo.
    fn dopo_lo_spostamento(&mut self) {
        self.consuma_il_corrente();
        self.ricompatta();
    }

    /// Un brano dell'utente che diventa il corrente è sentito: torna del
    /// contesto. «In coda» è quel che manca, come su Spotify.
    fn consuma_il_corrente(&mut self) {
        let Some(indice) = self.current_index() else {
            return;
        };
        if let Some(origine) = self.origini.get_mut(indice)
            && *origine == Origine::Utente
        {
            *origine = Origine::Contesto;
        }
    }

    /// Rimette in fila, subito dopo il corrente, i brani dell'utente che non
    /// ci sono: chi ha saltato avanti o è tornato indietro li ritrova dopo il
    /// brano nuovo, nell'ordine in cui li aveva messi.
    fn ricompatta(&mut self) {
        let Some(pos) = self.order_pos else {
            return;
        };
        if !self.origini.contains(&Origine::Utente) {
            return;
        }
        let Some(&corrente) = self.order.get(pos) else {
            return;
        };
        let mut prima = Vec::with_capacity(pos);
        let mut fila = Vec::new();
        let mut dopo = Vec::with_capacity(self.order.len().saturating_sub(pos));
        for (passo, &indice) in self.order.iter().enumerate() {
            if passo == pos {
                continue;
            }
            if self.origine(indice) == Origine::Utente {
                fila.push(indice);
            } else if passo < pos {
                prima.push(indice);
            } else {
                dopo.push(indice);
            }
        }
        self.order_pos = Some(prima.len());
        let mut order = prima;
        order.push(corrente);
        order.extend(fila);
        order.extend(dopo);
        self.order = order;
    }

    /// Passa al modo di ripetizione successivo, e lo restituisce.
    pub fn cycle_repeat(&mut self) -> RepeatMode {
        self.repeat = self.repeat.next();
        self.repeat
    }

    /// Impone un modo di ripetizione.
    pub const fn set_repeat(&mut self, repeat: RepeatMode) {
        self.repeat = repeat;
    }

    // ── conservare e riprendere ─────────────────────────────────────────────

    /// Lo stato da scrivere per ritrovare la coda al prossimo avvio.
    #[must_use]
    pub fn snapshot(&self) -> QueueSnapshot {
        QueueSnapshot {
            tracks: self.tracks.clone(),
            order: self.order.clone(),
            order_pos: self.order_pos,
            shuffle: self.shuffle,
            repeat: self.repeat,
            origini: self.origini.clone(),
            smart: self.smart,
        }
    }

    /// Ricostruisce una coda da uno stato conservato.
    ///
    /// **Non si fida.** Quel che arriva è stato scritto da una versione
    /// precedente, o modificato a mano, o troncato da un disco pieno: se
    /// l'ordine non è una permutazione valida dell'elenco viene buttato e
    /// rifatto, invece di lasciare la coda in uno stato in cui `order` punta a
    /// brani che non ci sono. Una coda ripresa storta si nota tardi e in un
    /// posto lontano da qui.
    #[must_use]
    pub fn restore(snapshot: QueueSnapshot) -> Self {
        let QueueSnapshot {
            tracks,
            order,
            order_pos,
            shuffle,
            repeat,
            origini,
            smart,
        } = snapshot;
        let valido = order.len() == tracks.len() && {
            let mut visti = vec![false; tracks.len()];
            order.iter().all(|&i| match visti.get_mut(i) {
                Some(v) if !*v => {
                    *v = true;
                    true
                }
                _ => false,
            })
        };
        let order = if valido {
            order
        } else {
            (0..tracks.len()).collect()
        };
        let order_pos = order_pos.filter(|&p| p < order.len());
        // Le origini: una versione di prima non le scrive, e una lunghezza che
        // non torna è una coda scritta male. Tutto contesto, cioè la coda
        // piatta di prima.
        let origini = if origini.len() == tracks.len() {
            origini
        } else {
            vec![Origine::Contesto; tracks.len()]
        };
        let mut coda = Self {
            tracks,
            order,
            order_pos,
            shuffle,
            repeat,
            origini,
            smart: smart && shuffle,
        };
        coda.dopo_lo_spostamento();
        coda
    }
}

/// La coda in una forma che si può scrivere e rileggere.
///
/// Sta qui e non nel livello che la salva perché gli invarianti che
/// [`Queue::restore`] verifica sono invarianti di dominio: chi scrive il JSON
/// non deve poter inventare una permutazione.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct QueueSnapshot {
    /// Gli identificativi dei brani.
    pub tracks: Vec<i64>,
    /// La permutazione.
    pub order: Vec<usize>,
    /// La posizione dentro la permutazione.
    pub order_pos: Option<usize>,
    /// Lo shuffle era acceso.
    pub shuffle: bool,
    /// Come si ripeteva.
    pub repeat: RepeatMode,
    /// Da dove veniva ogni brano, allineata a `tracks`. Vuota — una versione
    /// di prima — vuol dire tutto contesto.
    pub origini: Vec<Origine>,
    /// Smart Shuffle era acceso.
    pub smart: bool,
}

/// Una permutazione di `0..len` che comincia da `first`.
///
/// Il brano scelto in testa, il resto mescolato con Fisher-Yates. Il generatore
/// è uno SplitMix64 scritto qui invece che preso da una dipendenza: servono
/// numeri distribuiti bene per rimescolare un elenco, non numeri
/// imprevedibili, e questo crate ha una dipendenza sola.
#[must_use]
pub(crate) fn shuffled_order(len: usize, first: usize, seed: u64) -> Vec<usize> {
    if len == 0 {
        return Vec::new();
    }
    let first = first.min(len.saturating_sub(1));
    let mut resto: Vec<usize> = (0..len).filter(|&i| i != first).collect();
    let mut stato = seed;
    let mut i = resto.len();
    while i > 1 {
        i -= 1;
        let limite = u64::try_from(i).unwrap_or(u64::MAX).saturating_add(1);
        let j = usize::try_from(prossimo(&mut stato) % limite).unwrap_or(0);
        resto.swap(i, j);
    }
    let mut order = Vec::with_capacity(len);
    order.push(first);
    order.extend(resto);
    order
}

/// SplitMix64: un passo del generatore.
fn prossimo(stato: &mut u64) -> u64 {
    *stato = stato.wrapping_add(0x9E37_79B9_7F4A_7C15);
    let mut z = *stato;
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

#[cfg(test)]
mod prove {
    use super::*;

    fn coda(n: i64) -> Queue {
        let mut q = Queue::new();
        q.play_tracks((1..=n).collect(), 0, 7);
        q
    }

    #[test]
    fn i_vicini_sono_quelli_del_punto_in_cui_il_brano_sta_per_suonare() {
        let mut q = Queue::new();
        // Il 20 compare due volte: in testa e dopo il 30.
        q.play_tracks(vec![20, 10, 30, 20, 40], 2, 0);
        // Il corrente.
        assert_eq!(q.neighbors(30), (Some(10), Some(20)));
        // Il seguente, che il motore apre in anticipo: i vicini sono 30 e 40,
        // non quelli del 20 in testa.
        assert_eq!(q.neighbors(20), (Some(30), Some(40)));
        // Uno qualunque, altrove nella coda.
        assert_eq!(q.neighbors(10), (Some(20), Some(30)));
        // L'ultimo non si avvolge sul primo, nemmeno con ripeti tutto.
        q.set_repeat(RepeatMode::All);
        assert_eq!(q.neighbors(40), (Some(20), None));
        // Fuori dalla coda, nessuno.
        assert_eq!(q.neighbors(99), (None, None));
        assert_eq!(Queue::new().neighbors(1), (None, None));
    }

    #[test]
    fn una_coda_nuova_comincia_dal_brano_scelto() {
        let mut q = Queue::new();
        q.play_tracks(vec![10, 20, 30], 1, 0);
        assert_eq!(q.current(), Some(20));
        assert_eq!(q.position(), Some(1));
    }

    #[test]
    fn avanzare_arriva_in_fondo_e_si_ferma() {
        let mut q = coda(3);
        assert_eq!(q.advance(true), Step::Track(2));
        assert_eq!(q.advance(true), Step::Track(3));
        assert_eq!(q.advance(true), Step::Stop);
    }

    #[test]
    fn repeat_all_riparte_dall_inizio() {
        let mut q = coda(2);
        q.set_repeat(RepeatMode::All);
        assert_eq!(q.advance(true), Step::Track(2));
        assert_eq!(q.advance(true), Step::Track(1));
    }

    #[test]
    fn repeat_one_ricomincia_solo_se_il_brano_e_finito_da_solo() {
        let mut q = coda(3);
        q.set_repeat(RepeatMode::One);
        // Finito da solo: ricomincia.
        assert_eq!(q.advance(false), Step::Restart);
        assert_eq!(q.current(), Some(1));
        // Premuto «prossimo»: avanza lo stesso. Un pulsante che non fa niente
        // sembra un'applicazione bloccata.
        assert_eq!(q.advance(true), Step::Track(2));
    }

    #[test]
    fn precedente_ricomincia_se_il_brano_e_gia_andato_avanti() {
        let mut q = coda(3);
        q.advance(true);
        assert_eq!(q.previous(RIAVVIO_SOTTO_MS), Step::Restart);
        assert_eq!(q.current(), Some(2));
        assert_eq!(q.previous(500), Step::Track(1));
    }

    #[test]
    fn precedente_sul_primo_brano_lo_ricomincia() {
        let mut q = coda(3);
        assert_eq!(q.previous(0), Step::Restart);
    }

    #[test]
    fn con_ripeti_tutto_precedente_avvolge_come_avvolge_prossimo() {
        // I due versi di una coda circolare devono comportarsi allo stesso modo.
        // Prima andando avanti la coda girava e tornando indietro si incagliava
        // sul primo brano: la stessa coda, dichiarata circolare, che gira in un
        // verso solo.
        let mut q = coda(3);
        q.set_repeat(RepeatMode::All);

        // Indietro dal primo: si arriva all'ultimo.
        assert_eq!(q.previous(0), Step::Track(3));
        assert_eq!(q.position(), Some(2));
        // E avanti dall'ultimo si torna al primo, com'è sempre stato.
        assert_eq!(q.advance(true), Step::Track(1));
        assert_eq!(q.position(), Some(0));
    }

    #[test]
    fn senza_ripeti_tutto_precedente_sul_primo_resta_un_riavvio() {
        // L'avvolgimento è una conseguenza di «ripeti tutto», non un cambio di
        // significato del gesto: con gli altri due modi non c'è un brano prima
        // del primo.
        for modo in [RepeatMode::Off, RepeatMode::One] {
            let mut q = coda(3);
            q.set_repeat(modo);
            assert_eq!(q.previous(0), Step::Restart, "modo {modo:?}");
            assert_eq!(q.current(), Some(1), "modo {modo:?}");
        }
    }

    #[test]
    fn lo_shuffle_e_una_permutazione_e_comincia_dal_brano_scelto() {
        let order = shuffled_order(50, 12, 999);
        assert_eq!(order.first(), Some(&12));
        let mut ordinato = order.clone();
        ordinato.sort_unstable();
        assert_eq!(ordinato, (0..50).collect::<Vec<_>>());
    }

    #[test]
    fn lo_shuffle_con_lo_stesso_seme_da_lo_stesso_ordine() {
        assert_eq!(shuffled_order(30, 0, 42), shuffled_order(30, 0, 42));
        assert_ne!(shuffled_order(30, 0, 42), shuffled_order(30, 0, 43));
    }

    #[test]
    fn accendere_e_spegnere_lo_shuffle_non_cambia_il_brano_corrente() {
        let mut q = coda(20);
        q.advance(true);
        q.advance(true);
        let prima = q.current();
        q.toggle_shuffle(5);
        assert_eq!(q.current(), prima);
        assert_eq!(q.position(), Some(0));
        q.toggle_shuffle(5);
        assert_eq!(q.current(), prima);
        // Spento, l'ordine è di nuovo quello dell'elenco.
        assert_eq!(q.in_play_order(), (1..=20).collect::<Vec<_>>());
    }

    #[test]
    fn spegnere_lo_shuffle_ritrova_la_posizione_nell_elenco() {
        let mut q = coda(10);
        q.toggle_shuffle(3);
        q.advance(true);
        q.advance(true);
        let corrente = q.current();
        q.toggle_shuffle(3);
        assert_eq!(q.current(), corrente);
        // La posizione è quella del brano nell'elenco non mescolato.
        assert_eq!(q.position(), q.current_index());
    }

    #[test]
    fn accodare_mette_in_fondo_e_dopo_mette_subito_dopo() {
        let mut q = coda(3);
        q.enqueue(&[99]);
        assert_eq!(q.in_play_order(), vec![1, 2, 3, 99]);
        q.play_next(&[77]);
        assert_eq!(q.in_play_order(), vec![1, 77, 2, 3, 99]);
        // Il brano corrente non è cambiato.
        assert_eq!(q.current(), Some(1));
        assert_eq!(q.advance(true), Step::Track(77));
    }

    #[test]
    fn accodare_su_una_coda_vuota_fa_partire() {
        let mut q = Queue::new();
        q.enqueue(&[5, 6]);
        assert_eq!(q.current(), Some(5));
        let mut q = Queue::new();
        q.play_next(&[5, 6]);
        assert_eq!(q.current(), Some(5));
    }

    #[test]
    fn togliere_prima_del_corrente_tiene_il_corrente() {
        let mut q = coda(4);
        q.advance(true);
        q.advance(true);
        assert_eq!(q.current(), Some(3));
        q.remove(0);
        assert_eq!(q.current(), Some(3));
        assert_eq!(q.in_play_order(), vec![2, 3, 4]);
    }

    #[test]
    fn togliere_il_corrente_scivola_sul_seguente() {
        let mut q = coda(3);
        q.advance(true);
        assert_eq!(q.current(), Some(2));
        q.remove(1);
        assert_eq!(q.current(), Some(3));
    }

    #[test]
    fn togliere_l_ultimo_brano_svuota() {
        let mut q = coda(1);
        q.remove(0);
        assert!(q.is_empty());
        assert_eq!(q.current(), None);
        assert_eq!(q.advance(true), Step::Stop);
    }

    #[test]
    fn cancellare_un_brano_lo_toglie_da_tutte_le_sue_occorrenze() {
        let mut q = Queue::new();
        q.play_tracks(vec![1, 2, 1, 3, 1], 0, 0);
        let esito = q.remove_tracks(&[1]);
        assert_eq!(esito.quante, 3);
        assert_eq!(q.in_play_order(), vec![2, 3]);
    }

    #[test]
    fn cancellare_dice_se_ha_portato_via_il_corrente() {
        let mut q = coda(4);
        q.advance(true);
        assert_eq!(q.current(), Some(2));
        // Un brano che non suonava: la coda cambia, il motore no.
        let altrove = q.remove_tracks(&[4]);
        assert_eq!(altrove.quante, 1);
        assert!(!altrove.cera_il_corrente);
        assert_eq!(q.current(), Some(2));
        // Quello che suonava: il seguente scivola sotto il cursore, come per
        // `remove`, e chi chiama sa che deve intervenire.
        let suo = q.remove_tracks(&[2]);
        assert!(suo.cera_il_corrente);
        assert_eq!(q.current(), Some(3));
    }

    #[test]
    fn cancellare_brani_che_nella_coda_non_ci_sono_non_la_tocca() {
        let mut q = coda(3);
        let prima = q.clone();
        let esito = q.remove_tracks(&[99, 100]);
        assert_eq!(esito.quante, 0);
        assert!(!esito.cera_il_corrente);
        assert_eq!(q, prima);
    }

    #[test]
    fn cancellare_tutta_la_coda_la_svuota() {
        let mut q = coda(3);
        let esito = q.remove_tracks(&[1, 2, 3]);
        assert_eq!(esito.quante, 3);
        assert!(esito.cera_il_corrente);
        assert!(q.is_empty());
        assert_eq!(q.current(), None);
        assert_eq!(q.advance(true), Step::Stop);
    }

    #[test]
    fn riordinare_non_fa_saltare_il_brano_corrente() {
        // Ogni coppia di posizioni, su una coda intera: il brano che suona deve
        // restare quello che suona, comunque gli si sposti qualcosa attorno.
        for from in 0..5 {
            for to in 0..5 {
                for pos in 0..5 {
                    let mut q = coda(5);
                    for _ in 0..pos {
                        q.advance(true);
                    }
                    let corrente = q.current();
                    q.reorder(from, to);
                    assert_eq!(
                        q.current(),
                        corrente,
                        "da {from} a {to} con il corrente in {pos}"
                    );
                }
            }
        }
    }

    #[test]
    fn riordinare_sposta_davvero() {
        let mut q = coda(4);
        q.reorder(0, 3);
        assert_eq!(q.in_play_order(), vec![2, 3, 4, 1]);
    }

    #[test]
    fn cliccare_una_riga_della_coda_suona_quella_riga() {
        // Con lo shuffle acceso l'indice visto e quello interno differiscono:
        // è il caso in cui confonderli farebbe partire un brano diverso da
        // quello cliccato.
        let mut q = coda(10);
        q.toggle_shuffle(4);
        let visti = q.in_play_order();
        for (posizione, atteso) in visti.iter().enumerate() {
            assert_eq!(q.play_at(posizione), Some(*atteso));
        }
        assert_eq!(q.play_at(99), None);
    }

    #[test]
    fn togliere_per_posizione_toglie_quello_che_si_vede() {
        let mut q = coda(5);
        q.toggle_shuffle(8);
        let visti = q.in_play_order();
        let da_togliere = visti.get(3).copied().expect("cinque brani");
        q.remove_at(3);
        assert!(!q.in_play_order().contains(&da_togliere));
        assert_eq!(q.len(), 4);
    }

    #[test]
    fn il_prossimo_si_sa_in_anticipo() {
        let mut q = coda(2);
        assert_eq!(q.peek_next(), Some(2));
        q.advance(true);
        assert_eq!(q.peek_next(), None);
        q.set_repeat(RepeatMode::All);
        assert_eq!(q.peek_next(), Some(1));
        q.set_repeat(RepeatMode::One);
        assert_eq!(q.peek_next(), Some(2));
    }

    #[test]
    fn il_giro_della_ripetizione() {
        let mut q = Queue::new();
        assert_eq!(q.cycle_repeat(), RepeatMode::All);
        assert_eq!(q.cycle_repeat(), RepeatMode::One);
        assert_eq!(q.cycle_repeat(), RepeatMode::Off);
    }

    #[test]
    fn una_coda_conservata_si_ritrova_uguale() {
        let mut q = coda(6);
        q.toggle_shuffle(11);
        q.advance(true);
        q.set_repeat(RepeatMode::All);
        let ripresa = Queue::restore(q.snapshot());
        assert_eq!(ripresa, q);
        assert_eq!(ripresa.current(), q.current());
    }

    #[test]
    fn una_coda_conservata_storta_non_avvelena_la_ripresa() {
        // Un ordine che non è una permutazione: indici fuori dall'elenco e un
        // doppione. Si butta e si rifà, invece di puntare a brani che non ci sono.
        let ripresa = Queue::restore(QueueSnapshot {
            tracks: vec![1, 2, 3],
            order: vec![0, 0, 9],
            order_pos: Some(2),
            shuffle: true,
            repeat: RepeatMode::All,
            ..QueueSnapshot::default()
        });
        assert_eq!(ripresa.in_play_order(), vec![1, 2, 3]);
        assert_eq!(ripresa.current(), Some(3));
    }

    #[test]
    fn una_posizione_conservata_fuori_dall_elenco_diventa_nessuna() {
        let ripresa = Queue::restore(QueueSnapshot {
            tracks: vec![1],
            order: vec![0],
            order_pos: Some(7),
            shuffle: false,
            repeat: RepeatMode::Off,
            ..QueueSnapshot::default()
        });
        assert_eq!(ripresa.position(), None);
        assert_eq!(ripresa.current(), None);
    }

    #[test]
    fn una_coda_vuota_non_esplode() {
        let mut q = Queue::new();
        assert_eq!(q.advance(true), Step::Stop);
        assert_eq!(q.previous(0), Step::Stop);
        assert_eq!(q.peek_next(), None);
        assert_eq!(q.play_index(3), None);
        q.remove(0);
        q.reorder(0, 1);
        q.toggle_shuffle(1);
        assert!(q.is_empty());
    }

    // ── le due parti ────────────────────────────────────────────────────────

    use Origine::{Consigliata, Contesto, Utente};

    /// Quel che deve valere dopo ogni gesto: vedi «Due parti».
    fn invarianti(q: &Queue, dopo: &str) {
        let mut visti = q.order.clone();
        visti.sort_unstable();
        assert_eq!(
            visti,
            (0..q.tracks.len()).collect::<Vec<_>>(),
            "permutazione, dopo {dopo}"
        );
        assert_eq!(
            q.origini.len(),
            q.tracks.len(),
            "origini allineate, dopo {dopo}"
        );
        if let Some(pos) = q.order_pos {
            assert!(pos < q.order.len(), "posizione valida, dopo {dopo}");
            let origini = q.origini_in_play_order();
            assert_ne!(
                origini.get(pos),
                Some(&Utente),
                "il corrente è sentito, dopo {dopo}"
            );
            let utenti = origini.iter().filter(|o| **o == Utente).count();
            assert_eq!(
                q.in_coda(),
                utenti,
                "la fila dell'utente subito dopo il corrente, dopo {dopo}"
            );
        } else {
            assert!(
                q.tracks.is_empty() || !q.origini.contains(&Utente),
                "nessun corrente, dopo {dopo}"
            );
        }
    }

    #[test]
    fn accodare_mette_in_fila_dopo_il_corrente_e_prima_del_contesto() {
        let mut q = coda(4);
        q.accoda(&[10]);
        q.accoda(&[11]);
        assert_eq!(q.in_play_order(), vec![1, 10, 11, 2, 3, 4]);
        assert_eq!(q.in_coda(), 2);
        // «Riproduci dopo» va in testa alla fila.
        q.metti_dopo(&[12]);
        assert_eq!(q.in_play_order(), vec![1, 12, 10, 11, 2, 3, 4]);
        assert_eq!(q.in_coda(), 3);
        invarianti(&q, "accoda");
        // Sentiti, se ne vanno da «In coda».
        q.advance(true);
        assert_eq!(q.current(), Some(12));
        assert_eq!(q.in_coda(), 2);
        q.advance(true);
        q.advance(true);
        assert_eq!(q.current(), Some(11));
        assert_eq!(q.in_coda(), 0);
        assert_eq!(q.peek_next(), Some(2));
        invarianti(&q, "avanti");
    }

    #[test]
    fn un_contesto_nuovo_tiene_la_fila_dell_utente() {
        let mut q = coda(3);
        q.accoda(&[10, 11]);
        q.play_tracks(vec![20, 21, 22], 1, 0);
        assert_eq!(q.current(), Some(21));
        assert_eq!(q.in_play_order(), vec![20, 21, 10, 11, 22]);
        assert_eq!(q.in_coda(), 2);
        invarianti(&q, "contesto nuovo");
        // Con lo shuffle: il brano scelto, la fila, poi il resto mescolato.
        let mut q = coda(3);
        q.toggle_shuffle(1);
        q.accoda(&[10]);
        q.play_tracks((20..30).collect(), 4, 9);
        let ordine = q.in_play_order();
        assert_eq!(ordine.first(), Some(&24));
        assert_eq!(ordine.get(1), Some(&10));
        invarianti(&q, "contesto nuovo mescolato");
    }

    #[test]
    fn saltare_avanti_o_tornare_indietro_ritrova_la_fila_dopo_il_brano_nuovo() {
        let mut q = coda(5);
        q.accoda(&[10, 11]);
        // Un tocco su un brano del contesto più in là.
        q.play_at(4);
        assert_eq!(q.current(), Some(3));
        assert_eq!(q.in_play_order(), vec![1, 2, 3, 10, 11, 4, 5]);
        invarianti(&q, "salto avanti");
        // Indietro: la fila resta subito dopo.
        assert_eq!(q.previous(0), Step::Track(2));
        assert_eq!(q.peek_next(), Some(10));
        invarianti(&q, "indietro");
    }

    #[test]
    fn lo_shuffle_non_mescola_la_fila_dell_utente() {
        let mut q = coda(20);
        q.accoda(&[100, 101, 102]);
        q.toggle_shuffle(77);
        let ordine = q.in_play_order();
        assert_eq!(ordine.get(..4), Some(&[1, 100, 101, 102][..]));
        assert_eq!(q.in_coda(), 3);
        invarianti(&q, "shuffle acceso");
        q.toggle_shuffle(77);
        assert_eq!(q.in_play_order().get(..4), Some(&[1, 100, 101, 102][..]));
        invarianti(&q, "shuffle spento");
    }

    #[test]
    fn trascinare_dentro_o_fuori_dalla_fila_cambia_la_parte() {
        let mut q = coda(5);
        q.accoda(&[10, 11]);
        // [1, 10, 11, 2, 3, 4, 5]: il 4 trascinato fra 10 e 11 diventa dell'utente.
        q.reorder(5, 2);
        assert_eq!(q.in_play_order(), vec![1, 10, 4, 11, 2, 3, 5]);
        assert_eq!(q.in_coda(), 3);
        // Il 10 portato in fondo esce dalla fila.
        q.reorder(1, 6);
        assert_eq!(q.in_coda(), 2);
        assert_eq!(q.origini_in_play_order().last(), Some(&Contesto));
        invarianti(&q, "trascina");
    }

    #[test]
    fn smart_shuffle_mette_un_proposto_ogni_tre_e_spento_li_toglie() {
        let mut q = coda(10);
        q.accoda(&[50]);
        q.accendi_smart(&[90, 91, 92, 93], 3);
        assert!(q.smart() && q.shuffle());
        let origini = q.origini_in_play_order();
        assert_eq!(origini.get(1), Some(&Utente));
        // Dopo la fila, tre del contesto e poi un proposto.
        assert_eq!(
            origini.get(2..6),
            Some(&[Contesto, Contesto, Contesto, Consigliata][..])
        );
        assert_eq!(origini.iter().filter(|o| **o == Consigliata).count(), 3);
        invarianti(&q, "smart");
        q.spegni_smart();
        assert!(!q.smart() && q.shuffle());
        assert!(!q.origini_in_play_order().contains(&Consigliata));
        assert_eq!(q.len(), 11);
        invarianti(&q, "smart spento");
        // Spegnere lo shuffle spegne anche Smart Shuffle.
        q.accendi_smart(&[90], 3);
        q.toggle_shuffle(3);
        assert!(!q.smart() && !q.shuffle());
        assert!(!q.origini_in_play_order().contains(&Consigliata));
    }

    #[test]
    fn una_coda_di_prima_senza_origini_e_tutta_contesto() {
        let ripresa = Queue::restore(QueueSnapshot {
            tracks: vec![1, 2, 3],
            order: vec![0, 1, 2],
            order_pos: Some(0),
            shuffle: false,
            repeat: RepeatMode::Off,
            ..QueueSnapshot::default()
        });
        assert_eq!(ripresa.origini_in_play_order(), vec![Contesto; 3]);
        // Lunghe sbagliate: lo stesso.
        let storta = Queue::restore(QueueSnapshot {
            tracks: vec![1, 2, 3],
            order: vec![0, 1, 2],
            order_pos: Some(0),
            origini: vec![Utente],
            smart: true,
            ..QueueSnapshot::default()
        });
        assert_eq!(storta.in_coda(), 0);
        // Smart Shuffle senza shuffle non esiste.
        assert!(!storta.smart());
        // E una coda con la fila si ritrova uguale.
        let mut q = coda(4);
        q.accoda(&[9]);
        q.accendi_smart(&[8], 1);
        assert_eq!(Queue::restore(q.snapshot()), q);
    }

    #[test]
    fn togliere_il_corrente_consuma_il_seguente_dell_utente() {
        let mut q = coda(3);
        q.accoda(&[10, 11]);
        q.remove_at(0);
        assert_eq!(q.current(), Some(10));
        assert_eq!(q.in_coda(), 1);
        invarianti(&q, "togli il corrente");
    }

    #[test]
    fn mille_gesti_a_caso_tengono_gli_invarianti() {
        // Senza dipendenze: lo stesso generatore dello shuffle, con un seme.
        for seme in 0..40_u64 {
            let mut stato = seme;
            let mut q = Queue::new();
            for passo in 0..250 {
                let r = prossimo(&mut stato);
                let n = u64::try_from(q.len()).unwrap_or(0).saturating_add(1);
                let a = usize::try_from(prossimo(&mut stato) % n).unwrap_or(0);
                let b = usize::try_from(prossimo(&mut stato) % n).unwrap_or(0);
                let id = i64::try_from(r % 50).unwrap_or(1).saturating_add(1);
                let gesto = match r % 16 {
                    0 => {
                        q.play_tracks((1..=8).map(|x| x * id).collect(), a % 8, r);
                        "play_tracks"
                    }
                    1 | 2 => {
                        q.accoda(&[id]);
                        "accoda"
                    }
                    3 => {
                        q.metti_dopo(&[id, id + 1]);
                        "metti_dopo"
                    }
                    4 => {
                        q.enqueue_come(&[id], Origine::Autoplay);
                        "autoplay"
                    }
                    5 => {
                        q.advance(r.is_multiple_of(2));
                        "advance"
                    }
                    6 => {
                        q.previous(r % 5000);
                        "previous"
                    }
                    7 => {
                        q.play_at(a);
                        "play_at"
                    }
                    8 => {
                        q.remove_at(a);
                        "remove_at"
                    }
                    9 => {
                        q.reorder(a, b);
                        "reorder"
                    }
                    10 => {
                        q.toggle_shuffle(r);
                        "toggle_shuffle"
                    }
                    11 => {
                        q.accendi_smart(&[id, id + 7], r);
                        "accendi_smart"
                    }
                    12 => {
                        q.spegni_smart();
                        "spegni_smart"
                    }
                    13 => {
                        q.remove_tracks(&[id]);
                        "remove_tracks"
                    }
                    14 => {
                        q.cycle_repeat();
                        "cycle_repeat"
                    }
                    _ => {
                        q = Queue::restore(q.snapshot());
                        "restore"
                    }
                };
                invarianti(&q, &format!("{gesto} (seme {seme}, passo {passo})"));
            }
        }
    }
}
