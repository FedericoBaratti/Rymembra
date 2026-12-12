//! I servizi di metadati musicali, tutti senza chiave.
//!
//! Quattro fonti, e nessuna vuole una registrazione, un account o un segreto da
//! tenere nel portachiavi: **MusicBrainz** per il catalogo e gli identificativi,
//! il **Cover Art Archive** per le copertine che ne discendono, **iTunes** e
//! **Deezer** come secondo e terzo parere — questi due solo se l'utente li
//! accende: vedi [`Pareri`].
//!
//! # La regola di dipendenza
//!
//! ```text
//! rymembra-meta  ──►  rymembra-net  ──►  rymembra-domain
//! ```
//!
//! Questo crate **non vede `rusqlite`**, esattamente come `rymembra-catalogo` e
//! `rymembra-archivio`. Non è pulizia: è ciò che rende impossibile — e non solo
//! sconsigliato — scrivere il codice che tiene preso il lucchetto della libreria
//! mentre aspetta una risposta da MusicBrainz. Chi ha bisogno di ricordare le
//! risposte passa dal tratto [`Deposito`], che sta implementato dall'altra parte
//! del confine.
//!
//! E non decide niente. Quale pubblicazione sia quella giusta lo dice
//! [`rymembra_domain::enrich`], che è puro e si prova senza rete; qui si costruisce
//! una richiesta, si legge una risposta e si tiene il ritmo.
//!
//! # Il terzo parere non è ridondanza
//!
//! Senza impronta acustica, la prova che una corrispondenza è quella giusta è
//! che **due basi dati indipendenti** la nominano allo stesso modo — è la regola
//! di `decide_track`, e vale la pena dire da dove viene la seconda opinione.
//! iTunes e Deezer non sono cloni di MusicBrainz: hanno cataloghi propri,
//! costruiti da distributori invece che da collaboratori, e sbagliano in modi
//! diversi. È precisamente questo che rende il loro accordo un'informazione.
//!
//! # Come ci si presenta
//!
//! Con lo `User-Agent` di serie di [`rymembra_net::Rete`], che porta nome,
//! versione e indirizzo del progetto. Non è cortesia: la politica di MusicBrainz
//! chiede abbastanza informazioni da poter scrivere a qualcuno invece di
//! limitarsi a bloccare, e un client anonimo viene servito peggio.

//! # Il vicinato è un metadato come gli altri
//!
//! [`listenbrainz`] non identifica niente e non corregge niente: dice quali
//! altri brani ascolta chi ascolta questo. Sta qui e non in un crate nuovo per
//! la stessa ragione di [`lrclib`] — è un servizio senza chiave, senza account
//! e senza segreti, che eredita gratis il deposito, la cadenza, l'interruttore
//! e la distinzione fra «non ce l'ha» e «non si sa». Rymembra parla già con
//! MusicBrainz e già manda ascolti a ListenBrainz: questo è lo stesso genere di
//! vicino, non un genere nuovo di rapporto.
//!
//! È anche l'unico di questi servizi le cui richieste non seguono più il ritmo
//! «una domanda, una risposta»: i suoi punti accettano molti identificativi per
//! volta, e quel dettaglio si porta dietro tutto il resto del suo progetto —
//! vedi [`listenbrainz`] e [`Fornitori::json_senza_memoria`].

pub mod cadenza;
pub mod copertine;
pub mod deezer;
pub mod deposito;
pub mod itunes;
pub mod listenbrainz;
pub mod lrclib;
pub mod musicbrainz;

use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use rymembra_domain::enrich::{Candidate, RemoteRelease};
use rymembra_domain::errors::{AppError, ErrorCode, ErrorCodeKind};
use rymembra_net::http::{Corpo, Metodo, Rete, Richiesta, attesa_chiesta};

pub use cadenza::Cadenza;
pub use copertine::{Copertina, Provenienza, Sorgenti};
pub use deposito::{Deposito, Senza, Voce};

/// La scadenza di una richiesta ai servizi di metadati.
///
/// Venti secondi, e globale come tutte quelle di [`rymembra_net`]: copre anche il
/// caso che conta davvero qui, cioè un'immagine di mezzo megabyte che scende da
/// un archivio lento un pezzo per volta. Una scadenza di sola lettura lascerebbe
/// vivere per sempre una connessione che consegna un byte al secondo.
const SCADENZA: Duration = Duration::from_secs(20);

/// Quante volte si fa una domanda, in tutto, quando il servizio risponde di
/// aspettare e dice quanto: vedi [`Rete::ritenta_se_chiesto`]. Una e due
/// ripetizioni; oltre, la passata si ferma come prima.
const TENTATIVI_SE_CHIESTO: u32 = 3;

/// Se quel che il deposito ricorda vale ancora, o se la risposta si rivuole
/// fresca.
///
/// Due valori e non un `bool` perché al punto di chiamata `Memoria::Salta` si
/// legge, mentre `true` non dice di che cosa. La distinzione esiste per un caso
/// solo: il ritentativo esplicito di chi guarda un pannello vuoto (vedi
/// [`lrclib::cerca_di_nuovo`]). Ogni passata automatica usa [`Memoria::Vale`],
/// perché ripetere una domanda già fatta a un servizio che ci ospita gratis è
/// traffico che nessuno ha chiesto.
///
/// In **scrittura** il deposito si tocca sempre, in tutti e due i casi: saltare
/// la memoria vuol dire non fidarsi di quel che si ricordava adesso, non
/// smettere di ricordare.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Memoria {
    /// La risposta ricordata va bene: è il caso normale.
    Vale,
    /// La si rivuole dal servizio, comunque.
    Salta,
}

/// Cosa si è ottenuto interrogando le fonti per un brano.
///
/// # Perché «nessun candidato» e «nessuno ha risposto» sono due cose
///
/// Il primo è un fatto sul brano e si ricorda: quel file non lo riconosce
/// nessuno, e richiederlo fra un'ora darà la stessa risposta. Il secondo è un
/// fatto sulla **rete di adesso**, e ricordarlo vorrebbe dire marchiare come
/// introvabili tutti i brani che una passata ha incontrato mentre il portatile
/// era staccato dal wifi.
///
/// È lo stesso motivo per cui `enrich_status` resta `NULL` quando i servizi non
/// rispondono, invece di diventare `no-match`.
///
/// # E un terzo caso: la domanda rifiutata
///
/// «Nessuno ha risposto» si divide ancora in due, e lo dice la
/// [`Sigla::portata`] di [`Self::tutte_giu`]. Un guasto del **servizio** è
/// quello di sopra, un fatto sulla rete di adesso. Una domanda **rifiutata** —
/// un `400` su questo titolo — è invece un fatto su questo brano, come il «non
/// c'è», ma non è un «non c'è»: nessuno ha guardato. Chi chiama la ricorda come
/// un tentativo andato male, da rifare presto, e passa al brano dopo.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Esito {
    /// I candidati, in ordine di interrogazione delle fonti.
    pub candidati: Vec<Candidate>,
    /// Nessuna fonte ha risposto, e la sigla del perché. Non è «non c'è»: è
    /// «non si sa». `None` quando almeno una ha risposto, anche solo per dire
    /// che non ha niente.
    pub tutte_giu: Option<Sigla>,
}

/// Perché una fonte non ha risposto, ridotto a quel che si può scrivere nel
/// diario: il codice del guasto e, se c'è, lo stato HTTP — `net.http 403`,
/// `net.hostUnknown`, `net.timeout` — o l'attesa che il servizio ha chiesto,
/// `net.unavailable riprova_fra_s=120`.
///
/// # Perché una sigla e non l'errore
///
/// Perché l'errore di rete si porta dietro l'indirizzo della richiesta, e
/// nella query di MusicBrainz ci sono il titolo e l'interprete; e come causa i
/// primi cinquecento caratteri della risposta, che a una ricerca respinta
/// ripete la ricerca. Il diario promette codici e numeri, mai titoli né
/// interpreti (`PRIVACY.md`, «The log»).
///
/// La sigla è fatta **solo** del tipo del codice e di numeri: non ha un campo
/// in cui un titolo possa entrare, quindi non lo può portare nemmeno per
/// sbaglio. Si prende dove l'errore di rete è ancora intero — in
/// [`musicbrainz`] e in [`Fornitori::candidati`] — e da lì in su viaggia solo
/// lei. Fino alla 3.3.0 viaggiava l'errore, avvolto in
/// `metadata.musicbrainzUnavailable` con la risposta per causa, e chi ne
/// faceva la riga del diario lo buttava via e scriveva «niente rete, o
/// servizi giù»: un `403` e un DNS che non risponde davano la stessa riga.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Sigla {
    /// Il codice, senza i suoi parametri: sono loro a portare l'indirizzo.
    tipo: ErrorCodeKind,
    /// Lo stato HTTP, quando il codice è `net.http`.
    stato: Option<u16>,
    /// I secondi che il servizio ha chiesto di aspettare, quando l'ha detto: un
    /// `429` (`net.rateLimited`), un `503` col suo `Retry-After`
    /// (`net.unavailable`), l'interruttore aperto (`net.circuitOpen`).
    ///
    /// Sul PC di prova ogni passata falliva dal 28 novembre, e da quando il
    /// diario scrive il codice (2 dicembre) il codice è `net.unavailable`: un
    /// `503` che diceva quando tornare, e il diario non diceva quando. Senza
    /// quel numero non si sa se la passata dopo, mezz'ora più tardi, torna
    /// troppo presto.
    riprova_fra_s: Option<u64>,
}

/// Di chi è un guasto: del servizio, o della sola domanda che l'ha ricevuto.
///
/// La regola sta in [`Sigla::portata`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Portata {
    /// Del servizio, o della strada per arrivarci: la domanda dopo troverebbe
    /// lo stesso guasto. La passata si ferma, e non ricorda niente.
    Servizio,
    /// Di questa domanda e basta: il servizio c'è, e ha rifiutato lei.
    Domanda,
}

impl Sigla {
    /// La sigla di un errore.
    #[must_use]
    pub fn di(errore: &AppError) -> Self {
        let stato = match errore.code() {
            ErrorCode::NetHttp { status, .. } => Some(*status),
            _ => None,
        };
        let riprova_fra_s = match errore.code() {
            ErrorCode::NetRateLimited {
                retry_after_ms: Some(ms),
                ..
            }
            | ErrorCode::NetUnavailable {
                retry_after_ms: Some(ms),
                ..
            }
            | ErrorCode::NetCircuitOpen {
                retry_after_ms: Some(ms),
                ..
            } => Some(ms.div_ceil(1000)),
            _ => None,
        };
        Self {
            tipo: errore.code().kind(),
            stato,
            riprova_fra_s,
        }
    }

    /// Di chi è il guasto.
    ///
    /// # La regola
    ///
    /// Della **domanda** è un `4xx`: il servizio ha risposto, e ha risposto di
    /// no **a quella** — un `400` per una query che il motore di ricerca non sa
    /// leggere, un `414` per un indirizzo troppo lungo, un `422`. La domanda
    /// dopo, con un altro titolo, passa. Per una così non vale fermare la
    /// passata, e non vale nemmeno rifarla per prima a ogni passata: era il
    /// difetto, un disco che MusicBrainz respinge sempre teneva ferma tutta la
    /// libreria, perché i gruppi vanno dal più recente e un gruppo che falliva
    /// non lasciava traccia.
    ///
    /// Del **servizio** è tutto il resto:
    ///
    /// - i `4xx` che parlano di chi chiede e non di che cosa: `401` e `407`
    ///   (un'autenticazione, quasi sempre quella di un proxy), `403`
    ///   (MusicBrainz lo dà ai client che blocca), `408` e `429` (il tempo e il
    ///   ritmo);
    /// - un `3xx` arrivato fin qui: un rimando che nessuno segue è lo stesso
    ///   per ogni domanda — il servizio ha cambiato indirizzo, o un portale
    ///   della rete si mette in mezzo;
    /// - i `5xx`, e i guasti che non sono uno stato: niente rete, un nome che
    ///   non si risolve, un certificato rifiutato, il tempo scaduto, il limite,
    ///   l'interruttore aperto;
    /// - `net.badSchema`, anche se la sua frase parla di una risposta: è il
    ///   ripiego di `Rete::trasporto` per i guasti di TLS e di protocollo, che
    ///   valgono per ogni domanda, e dal solo codice non si distingue da un
    ///   corpo oltre il tetto. Una risposta che arriva e non si legge non passa
    ///   di qui: `interpreta_*` la legge come un elenco vuoto, cioè «non c'è»;
    /// - ogni codice che non è di rete.
    ///
    /// Nel dubbio vince il servizio, ed è il comportamento di sempre: uno
    /// sbaglio in quel verso lo dice la riga del diario a ogni passata. Nel
    /// verso opposto rimanderebbe di una settimana tutti i brani che una
    /// passata incontra mentre il guasto è della rete.
    ///
    /// E un interruttore che faccia da rete di sicurezza non c'è: un `4xx`
    /// conta come riuscita in `Fornitori::json_senza_memoria`, perché non è il
    /// servizio a essere giù, quindi un `400` che valesse per tutte le domande
    /// non lo aprirebbe mai. Se una passata si fermi, lo decide questa regola
    /// da sola.
    #[must_use]
    pub fn portata(self) -> Portata {
        if self.tipo != ErrorCodeKind::NetHttp {
            return Portata::Servizio;
        }
        match self.stato {
            Some(401 | 403 | 407 | 408 | 429) | None => Portata::Servizio,
            Some(400..=499) => Portata::Domanda,
            Some(_) => Portata::Servizio,
        }
    }

    /// Fra due guasti, quello da tenere: uno del servizio, se c'è; altrimenti
    /// il primo.
    ///
    /// Il servizio vince perché è lui a fermare la passata, e la sigla che il
    /// diario scrive deve essere quella del guasto che l'ha fermata.
    #[must_use]
    pub fn piu_grave(self, altra: Self) -> Self {
        if self.portata() == Portata::Domanda && altra.portata() == Portata::Servizio {
            altra
        } else {
            self
        }
    }
}

impl std::fmt::Display for Sigla {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.tipo.code())?;
        if let Some(stato) = self.stato {
            write!(f, " {stato}")?;
        }
        if let Some(secondi) = self.riprova_fra_s {
            write!(f, " riprova_fra_s={secondi}")?;
        }
        Ok(())
    }
}

/// I due pareri in più che l'utente accende a mano: iTunes e Deezer.
///
/// # Perché sono spenti di serie
///
/// Perché i loro termini non coprono l'uso che se ne farebbe. Quelli di Apple
/// ammettono la ricerca di iTunes e le sue copertine solo per promuovere lo
/// Store, accanto a un rimando allo Store; quelli di Deezer vogliono un uso non
/// commerciale e un permesso per riprodurre le immagini, e il progetto riceve
/// donazioni. Fino alla 3.2.0 erano accesi con l'arricchimento, senza un
/// interruttore loro e senza che l'interfaccia li nominasse. Adesso li accende
/// chi li vuole, in Impostazioni › Metadati, con la nota sui termini accanto.
///
/// # Quel che costa spegnerli
///
/// Il consenso di `decide_track` si misura fra fonti **diverse**: con la sola
/// MusicBrainz un brano sciolto non arriva mai ad «applica», e restano gli album
/// riconosciuti interi. Il genere lo dà soltanto iTunes, e le copertine
/// arrivano solo dal Cover Art Archive.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Pareri {
    /// iTunes Search: secondo parere, genere, copertina.
    pub itunes: bool,
    /// Deezer: terzo parere e copertina.
    pub deezer: bool,
}

/// I servizi di metadati, con il loro ritmo e la loro memoria.
///
/// Si costruisce una volta sola e si tiene viva: dentro ci sono la riserva di
/// connessioni di `ureq` — che è quel che rende una passata di venti richieste
/// un solo saluto TLS invece di venti — e lo stato degli interruttori, che
/// perderebbe senso se rinascesse a ogni brano.
pub struct Fornitori {
    rete: Rete,
    deposito: Box<dyn Deposito>,
    /// Il cancello di MusicBrainz: una richiesta al secondo, e vale per tutte
    /// le sue chiamate insieme — ricerca, lettura di una pubblicazione,
    /// ricerca di una registrazione.
    pub musicbrainz: Cadenza,
    /// Il cancello del Cover Art Archive.
    pub copertine: Cadenza,
    /// Il cancello delle copertine dirette, quelle sui CDN di iTunes e Deezer.
    ///
    /// Separato da [`Self::copertine`] perché sono altri host, che cadono per
    /// altre ragioni: con un cancello solo, archive.org giù spegneva anche le
    /// copertine dei CDN che funzionavano. Vedi `copertine::cadenza_per`.
    pub immagini: Cadenza,
    /// Il cancello di iTunes.
    pub itunes: Cadenza,
    /// Il cancello di Deezer.
    pub deezer: Cadenza,
    /// Il cancello del catalogo dei testi.
    pub lrclib: Cadenza,
    /// Il cancello di ListenBrainz Labs, cioè delle affinità.
    ///
    /// Separato da quello dello scrobbling, che vive in `rymembra-scrobble` e
    /// parla con un altro host (`api.listenbrainz.org`): sono due servizi con
    /// due limiti e due modi di cadere, e un cancello solo per tutti e due
    /// vorrebbe dire che una coda di ascolti da mandare rallenta il calcolo
    /// delle somiglianze, o peggio che l'interruttore di uno spegne l'altro.
    pub listenbrainz: Cadenza,
    /// iTunes è acceso dall'utente: vedi [`Pareri`].
    ///
    /// Un atomico e non un campo semplice perché il `Fornitori` vive per tutta
    /// la sessione sul filo dell'arricchimento, e l'interruttore si rilegge dal
    /// database prima di ogni gruppo: spento a metà passata, la richiesta dopo
    /// non parte.
    itunes_acceso: AtomicBool,
    /// Deezer è acceso dall'utente: vedi [`Pareri`].
    deezer_acceso: AtomicBool,
}

impl std::fmt::Debug for Fornitori {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Fornitori")
            .field("musicbrainz", &self.musicbrainz)
            .field("copertine", &self.copertine)
            .field("immagini", &self.immagini)
            .finish_non_exhaustive()
    }
}

impl Fornitori {
    /// I servizi, che ricordano nel deposito dato.
    #[must_use]
    pub fn nuovo(deposito: Box<dyn Deposito>) -> Self {
        Self {
            rete: Rete::nuova("metadati", SCADENZA),
            deposito,
            musicbrainz: Cadenza::nuova("musicbrainz", cadenza::RITMO_MUSICBRAINZ),
            copertine: Cadenza::nuova("coverartarchive", cadenza::RITMO_COVERART),
            immagini: Cadenza::nuova("immagini", cadenza::RITMO_COVERART),
            // Oltre il suo limite iTunes risponde `403`: vedi
            // `Cadenza::con_rifiuto_come_limite`.
            itunes: Cadenza::nuova("itunes", cadenza::RITMO_ITUNES).con_rifiuto_come_limite(),
            // Deezer scrive i suoi guasti dentro un `200`: vedi
            // `deezer::guasto_nel_corpo`.
            deezer: Cadenza::nuova("deezer", cadenza::RITMO_DEEZER)
                .con_vaglio(deezer::guasto_nel_corpo),
            lrclib: Cadenza::nuova("lrclib", cadenza::RITMO_LRCLIB),
            listenbrainz: Cadenza::nuova("listenbrainz-labs", cadenza::RITMO_LISTENBRAINZ),
            // Spenti finché chi li usa non dice altrimenti: vedi `Pareri`.
            itunes_acceso: AtomicBool::new(false),
            deezer_acceso: AtomicBool::new(false),
        }
    }

    /// Accende o spegne i pareri di iTunes e Deezer, per le richieste da qui in
    /// poi.
    pub fn usa_pareri(&self, pareri: Pareri) {
        self.itunes_acceso.store(pareri.itunes, Ordering::Relaxed);
        self.deezer_acceso.store(pareri.deezer, Ordering::Relaxed);
    }

    /// I pareri accesi adesso.
    #[must_use]
    pub fn pareri(&self) -> Pareri {
        Pareri {
            itunes: self.itunes_acceso.load(Ordering::Relaxed),
            deezer: self.deezer_acceso.load(Ordering::Relaxed),
        }
    }

    /// Vale la pena cominciare una passata **di arricchimento**.
    ///
    /// MusicBrainz è l'unica fonte da cui arrivano gli identificativi e la
    /// catena delle copertine: con il suo interruttore aperto le altre due
    /// possono al massimo correggere un titolo, e non vale il traffico.
    ///
    /// # Perché non parla per tutto il crate
    ///
    /// Perché guarda **solo** MusicBrainz, e questo era vero senza conseguenze
    /// finché ogni cosa qui dentro dipendeva da MusicBrainz. Le affinità no:
    /// arrivano da un altro host, con un altro interruttore, e chiedono
    /// identificativi che in libreria ci sono già. Usare questa come cancello
    /// anche per loro vorrebbe dire spegnere il vicinato perché il catalogo è
    /// giù — cioè legare due guasti che non hanno niente in comune.
    ///
    /// Chi chiama le affinità usa [`Self::affinita_in_piedi`].
    #[must_use]
    pub fn in_piedi(&self) -> bool {
        !self.musicbrainz.aperta()
    }

    /// Vale la pena chiedere delle affinità.
    ///
    /// Guarda l'interruttore di ListenBrainz Labs e nient'altro: vedi la nota
    /// in [`Self::in_piedi`] sul perché i due cancelli sono due.
    #[must_use]
    pub fn affinita_in_piedi(&self) -> bool {
        !self.listenbrainz.aperta()
    }

    /// Chiede un JSON a un servizio, passando dal deposito e dalla cadenza.
    ///
    /// `Ok(None)` è la risposta «non ce l'ho» — un `404`, o un no già ricordato.
    /// `Err` è «non si sa»: trasporto caduto, servizio in errore (anche quando
    /// l'errore arriva dentro un `200`, vedi `Cadenza::con_vaglio`),
    /// interruttore aperto. La differenza fra i due attraversa tutto il resto
    /// del sistema, e nasce qui.
    fn json(
        &self,
        cadenza: &Cadenza,
        servizio: &str,
        chiave: &str,
        url: &str,
        vive_ms: i64,
    ) -> Result<Option<Vec<u8>>, AppError> {
        self.json_con_memoria(cadenza, servizio, chiave, url, vive_ms, Memoria::Vale)
    }

    /// Come [`Self::json`], ma potendo dire di **non rileggere** il deposito.
    ///
    /// Serve al ritentativo esplicito, ed è l'unico posto in cui la memoria si
    /// salta: il perché sta su [`Memoria`]. Con [`Memoria::Vale`] è
    /// [`Self::json`] parola per parola — le due non sono due strade, è una
    /// sola con una condizione in cima.
    ///
    /// # Errori
    ///
    /// Gli stessi di [`Self::json`].
    fn json_con_memoria(
        &self,
        cadenza: &Cadenza,
        servizio: &str,
        chiave: &str,
        url: &str,
        vive_ms: i64,
        memoria: Memoria,
    ) -> Result<Option<Vec<u8>>, AppError> {
        if memoria == Memoria::Vale {
            match self.deposito.leggi(servizio, chiave) {
                // Un corpo che il vaglio del servizio rifiuta vale come
                // assente: è un errore ricordato prima che il vaglio ci fosse
                // (vedi `Cadenza::con_vaglio`), e si richiede. Così le voci già
                // scritte si risanano da sole invece di durare una settimana.
                Some(Voce::Corpo(corpo)) if cadenza.guasto_nel_corpo(&corpo).is_none() => {
                    return Ok(Some(corpo));
                }
                Some(Voce::Niente) => return Ok(None),
                Some(Voce::Corpo(_)) | None => {}
            }
        }
        match self.json_senza_memoria(cadenza, url)? {
            Some(corpo) => {
                self.deposito
                    .scrivi(servizio, chiave, &Voce::Corpo(corpo.clone()), vive_ms);
                Ok(Some(corpo))
            }
            None => {
                self.deposito
                    .scrivi(servizio, chiave, &Voce::Niente, deposito::VIVE_NIENTE_MS);
                Ok(None)
            }
        }
    }

    /// Come [`Self::json`], ma senza toccare il deposito.
    ///
    /// # Perché esiste
    ///
    /// Perché [`Self::json`] scrive **una voce di cache per chiamata**, e quella
    /// è la forma giusta finché una richiesta corrisponde a una domanda. I punti
    /// delle affinità non funzionano così: una richiesta porta gli
    /// identificativi di venticinque brani e torna con una risposta sola, da
    /// dividere e ricordare **per brano**.
    ///
    /// Ricordarla intera sotto una chiave che descrive il lotto sarebbe la cosa
    /// peggiore che si possa fare a una cache: la chiave dipenderebbe da *come*
    /// i brani sono stati raggruppati, e un lotto composto anche solo in un
    /// ordine diverso — cioè quasi sempre, perché i lotti li compone chi chiama
    /// scorrendo una libreria che intanto cambia — sarebbe un errore in cache a
    /// ogni passata. Il deposito si riempirebbe di risposte che non verranno
    /// mai più rilette.
    ///
    /// Quindi il cancello di ritmo e l'interruttore restano qui — sono
    /// proprietà del **servizio**, e vanno rispettati da chiunque gli parli — e
    /// la memoria se la gestisce chi sa dividere la risposta, con la chiave che
    /// deve avere: il singolo identificativo. Vedi [`listenbrainz`].
    ///
    /// # Errori
    ///
    /// Gli stessi di [`Self::json`], con la stessa distinzione: `Ok(None)` è un
    /// `404`, cioè «non ce l'ho», ed `Err` è «non si sa».
    fn json_senza_memoria(
        &self,
        cadenza: &Cadenza,
        url: &str,
    ) -> Result<Option<Vec<u8>>, AppError> {
        if cadenza.aperta() {
            return Err(AppError::new(
                rymembra_domain::errors::ErrorCode::NetCircuitOpen {
                    service: cadenza.nome().to_owned(),
                    retry_after_ms: None,
                },
            ));
        }

        // Un `429` o un `503` che dice quanto aspettare si aspetta e si rifà
        // (`ritenta_se_chiesto`), col ritmo del servizio fra un tentativo e
        // l'altro; conta come un guasto solo se anche l'ultimo tentativo lo
        // riceve. Ogni altra risposta esce dal ciclo così com'è, e la
        // giudica il resto di questa funzione.
        let risposta = match self.rete.ritenta_se_chiesto(TENTATIVI_SE_CHIESTO, || {
            cadenza.attendi();
            let risposta = self.rete.esegui(Richiesta {
                metodo: Metodo::Get,
                url,
                intestazioni: &[("Accept", "application/json")],
                corpo: Corpo::Niente,
            })?;
            if risposta.stato != 404 && !risposta.e_andata() {
                let errore = self.rete.stato_a_errore(&risposta, url);
                if attesa_chiesta(&errore).is_some() {
                    return Err(errore);
                }
            }
            Ok(risposta)
        }) {
            Ok(risposta) => risposta,
            Err(err) => {
                cadenza.guasto();
                return Err(err);
            }
        };

        // Un `404` è una risposta, e una risposta veloce: contarla come un
        // guasto spegnerebbe l'interruttore proprio sul servizio che sta
        // funzionando meglio di tutti, cioè quello che risponde subito di no.
        if risposta.stato == 404 {
            cadenza.riuscita();
            return Ok(None);
        }
        if !risposta.e_andata() {
            let errore = self.rete.stato_a_errore(&risposta, url);
            // Solo quel che si può ritentare conta come guasto del servizio: un
            // `400` è una query che abbiamo scritto male noi, e aprire
            // l'interruttore nasconderebbe il nostro difetto dietro «il
            // servizio è giù». L'eccezione è il `403` di chi lo usa per dire
            // «troppo veloce» (iTunes): quello è un limite, e se ne riposa.
            if errore.is_retryable() || (risposta.stato == 403 && cadenza.rifiuto_e_limite()) {
                cadenza.guasto();
            } else {
                cadenza.riuscita();
            }
            return Err(errore);
        }

        // Un `200` che dentro dice «errore» (Deezer) non è una risposta: non si
        // conta come riuscita, non si ricorda — l'`Err` esce prima che
        // `json_con_memoria` scriva — e, se è un limite, conta come guasto.
        if let Some(guasto) = cadenza.guasto_nel_corpo(&risposta.corpo) {
            if guasto.is_retryable() {
                cadenza.guasto();
            } else {
                cadenza.riuscita();
            }
            return Err(guasto);
        }

        cadenza.riuscita();
        Ok(Some(risposta.corpo))
    }

    /// Le pubblicazioni che potrebbero essere questo gruppo d'album.
    ///
    /// Si veda [`musicbrainz::pubblicazioni`] per come si restringe il campo
    /// prima di spendere una lettura per candidato.
    ///
    /// # Errori
    ///
    /// La [`Sigla`] del guasto quando MusicBrainz non risponde, o rifiuta la
    /// domanda: quale dei due, lo dice [`Sigla::portata`]. Un catalogo che non
    /// ha quel disco restituisce invece un elenco vuoto: sono esiti diversi e
    /// chi chiama li tratta in modo diverso.
    pub fn pubblicazioni(
        &self,
        titolo: &str,
        artista: &str,
        tracce: usize,
    ) -> Result<Vec<RemoteRelease>, Sigla> {
        musicbrainz::pubblicazioni(self, titolo, artista, tracce)
    }

    /// I candidati per un singolo brano, dalle fonti testuali accese.
    ///
    /// MusicBrainz sempre; iTunes e Deezer solo se l'utente li ha accesi (vedi
    /// [`Pareri`]). Una fonte spenta non si interroga, nemmeno nella sua
    /// memoria: un candidato di iTunes ricordato porta l'indirizzo di una
    /// copertina sul suo CDN, che si andrebbe a prendere. E **non conta** fra
    /// le interrogate: con MusicBrainz giù e gli altri spenti la risposta è «non
    /// si sa», non «nessuno lo riconosce».
    ///
    /// Non fallisce: una fonte caduta è un parere in meno, e i pareri in meno si
    /// contano in [`Esito::tutte_giu`] invece di far cadere la ricerca. Chi
    /// decide ha comunque bisogno del consenso fra due fonti, quindi un elenco
    /// costruito da una sola non porterà mai ad applicare niente.
    #[must_use]
    pub fn candidati(&self, titolo: &str, artista: &str) -> Esito {
        let mut candidati = Vec::new();
        let mut giu: Option<Sigla> = None;
        let mut risposte = 0_usize;
        let pareri = self.pareri();

        // La sigla si prende qui, dove l'errore di iTunes e di Deezer è ancora
        // intero: da qui in su viaggia solo lei. Vedi [`Sigla`].
        let mut esiti = vec![musicbrainz::registrazioni(self, titolo, artista)];
        if pareri.itunes {
            esiti.push(itunes::cerca(self, titolo, artista).map_err(|err| Sigla::di(&err)));
        }
        if pareri.deezer {
            esiti.push(deezer::cerca(self, titolo, artista).map_err(|err| Sigla::di(&err)));
        }
        for esito in esiti {
            match esito {
                Ok(trovati) => {
                    risposte = risposte.saturating_add(1);
                    candidati.extend(trovati);
                }
                Err(sigla) => giu = Some(giu.map_or(sigla, |prima| prima.piu_grave(sigla))),
            }
        }

        Esito {
            candidati,
            tutte_giu: giu.filter(|_| risposte == 0),
        }
    }

    /// La copertina, per la catena di ripiego descritta in [`copertine`].
    #[must_use]
    pub fn copertina(&self, sorgenti: &Sorgenti<'_>) -> Option<Copertina> {
        copertine::risolvi(self, sorgenti)
    }
}

/// Toglie da un termine i caratteri che Lucene interpreta dentro una frase.
///
/// MusicBrainz cerca con Lucene, e le uniche due cose che rompono una frase fra
/// virgolette sono le virgolette stesse e la barra rovesciata. Non si sfugge
/// niente altro di proposito: sfuggire l'intera sintassi di Lucene su un titolo
/// che ne contiene un pezzo per caso — un `+`, un `-`, delle parentesi —
/// produrrebbe query più letterali di quel che serve, e la ricerca deve essere
/// generosa perché a restringere ci pensa il punteggio.
#[must_use]
pub fn termine_lucene(grezzo: &str) -> String {
    grezzo
        .chars()
        .filter(|c| *c != '"' && *c != '\\')
        .collect::<String>()
        .trim()
        .to_owned()
}

/// Quel che serve alle prove per parlare con un servitore su questa macchina.
///
/// Le prove non escono mai da questo computer: [`Fornitori::nuovo`] parla solo
/// `https://`, quindi qui si costruisce con una rete in chiaro verso
/// `127.0.0.1` ([`Rete::verso`]) e un servitore che risponde sempre la stessa
/// cosa e conta le richieste.
#[cfg(test)]
pub(crate) mod prova_rete {
    use std::sync::Arc;
    use std::sync::atomic::{AtomicUsize, Ordering};

    use super::{Deposito, Fornitori, Rete};

    impl Fornitori {
        /// I servizi con una rete data invece di quella di serie.
        pub(crate) fn con_rete(rete: Rete, deposito: Box<dyn Deposito>) -> Self {
            Self {
                rete,
                ..Self::nuovo(deposito)
            }
        }
    }

    /// Un servitore che risponde a ogni richiesta con `stato` e `corpo`.
    ///
    /// Restituisce l'indirizzo di base, una rete che ci arriva, e il conto delle
    /// richieste ricevute. La testa della richiesta si legge **tutta** prima di
    /// rispondere: su Windows un socket chiuso con byte ancora da leggere manda
    /// un RST, e il client potrebbe perdere la risposta.
    pub(crate) fn servitore(stato: u16, corpo: &'static str) -> (String, Rete, Arc<AtomicUsize>) {
        servitore_in_fila(vec![(stato, "", corpo)])
    }

    /// Come [`servitore`], ma la richiesta `n` riceve la risposta `n` della
    /// fila — stato, intestazioni in più (righe che finiscono in `\r\n`),
    /// corpo —, e dall'ultima in poi sempre quella.
    pub(crate) fn servitore_in_fila(
        risposte: Vec<(u16, &'static str, &'static str)>,
    ) -> (String, Rete, Arc<AtomicUsize>) {
        use std::io::{Read as _, Write as _};
        let ascolto =
            std::net::TcpListener::bind("127.0.0.1:0").expect("una porta su questa macchina");
        let porta = ascolto.local_addr().expect("la porta scelta").port();
        let contate = Arc::new(AtomicUsize::new(0));
        let conto = Arc::clone(&contate);
        std::thread::spawn(move || {
            for connessione in ascolto.incoming() {
                let Ok(mut connessione) = connessione else {
                    continue;
                };
                let mut testa = Vec::new();
                let mut byte = [0_u8; 1];
                while !testa.ends_with(b"\r\n\r\n") {
                    match connessione.read(&mut byte) {
                        Ok(1) => testa.push(byte[0]),
                        _ => break,
                    }
                }
                let numero = conto.fetch_add(1, Ordering::SeqCst);
                let Some(&(stato, intestazioni, corpo)) =
                    risposte.get(numero).or_else(|| risposte.last())
                else {
                    continue;
                };
                let _ = connessione.write_all(
                    format!(
                        "HTTP/1.1 {stato} Prova\r\nContent-Type: application/json\r\n\
                         {intestazioni}Content-Length: {}\r\nConnection: close\r\n\r\n{corpo}",
                        corpo.len()
                    )
                    .as_bytes(),
                );
            }
        });
        let base = format!("http://127.0.0.1:{porta}");
        let rete = Rete::verso("prova", std::time::Duration::from_secs(5), &base)
            .expect("un indirizzo di casa costruisce");
        (base, rete, contate)
    }
}

#[cfg(test)]
mod prove {
    use super::*;
    use crate::deposito::Senza;

    /// Apple documenta per iTunes Search «circa 20 richieste al minuto»: il
    /// ritmo non può essere più veloce.
    #[test]
    fn il_ritmo_di_itunes_rispetta_il_limite_dichiarato() {
        let limite_apple = Duration::from_secs(60) / 20;
        assert!(
            cadenza::RITMO_ITUNES >= limite_apple,
            "{:?} fra due richieste: più di venti al minuto",
            cadenza::RITMO_ITUNES
        );
    }

    /// Oltre il limite Apple risponde `403`, non `429`. Per la cadenza di
    /// iTunes un `403` è quindi un limite di frequenza: tre di fila aprono
    /// l'interruttore, invece di continuare a bussare a pieno ritmo.
    #[test]
    fn tre_rifiuti_di_itunes_aprono_l_interruttore() {
        let (base, rete, contate) = prova_rete::servitore(403, "{}");
        let fornitori = Fornitori::con_rete(rete, Box::new(Senza));
        let cadenza = Cadenza::nuova("itunes", Duration::from_millis(1)).con_rifiuto_come_limite();
        for _ in 0..cadenza::GUASTI_PER_APRIRE {
            let errore = fornitori
                .json_senza_memoria(&cadenza, &format!("{base}/search"))
                .expect_err("un 403 non è una risposta");
            assert!(
                matches!(
                    errore.code(),
                    rymembra_domain::errors::ErrorCode::NetHttp { status: 403, .. }
                ),
                "{errore:?}"
            );
        }
        assert_eq!(
            contate.load(std::sync::atomic::Ordering::SeqCst),
            3,
            "le tre richieste sono partite"
        );
        assert!(
            cadenza.aperta(),
            "tre 403 di fila devono aprire l'interruttore"
        );
        assert!(
            fornitori.itunes.rifiuto_e_limite(),
            "la cadenza di iTunes deve contare il 403 come limite"
        );
    }

    /// Per tutti gli altri un `403` resta quel che era: un no che non è un
    /// guasto del servizio, e non apre niente.
    #[test]
    fn per_gli_altri_un_403_non_apre_niente() {
        let (base, rete, _) = prova_rete::servitore(403, "{}");
        let fornitori = Fornitori::con_rete(rete, Box::new(Senza));
        assert!(!fornitori.deezer.rifiuto_e_limite());
        assert!(!fornitori.musicbrainz.rifiuto_e_limite());
        let cadenza = Cadenza::nuova("deezer", Duration::from_millis(1));
        for _ in 0..cadenza::GUASTI_PER_APRIRE {
            let _ = fornitori.json_senza_memoria(&cadenza, &format!("{base}/search"));
        }
        assert!(!cadenza.aperta());
    }

    /// Un deposito che non ricorda niente e tiene il conto dei servizi a cui
    /// si è chiesto: ogni domanda a una fonte comincia da lui, prima della rete.
    #[derive(Default)]
    struct Spia(std::sync::Mutex<Vec<String>>);

    impl Deposito for std::sync::Arc<Spia> {
        fn leggi(&self, servizio: &str, _chiave: &str) -> Option<Voce> {
            self.0.lock().unwrap().push(servizio.to_owned());
            None
        }

        fn scrivi(&self, _servizio: &str, _chiave: &str, _voce: &Voce, _vive_ms: i64) {}
    }

    /// iTunes e Deezer spenti di serie: non si chiedono nemmeno alla memoria, e
    /// con MusicBrainz giù la risposta è «non si sa», non «nessuno lo
    /// riconosce». Tutti gli interruttori sono aperti: nessuna richiesta può
    /// partire, nemmeno se una fonte venisse interrogata.
    #[test]
    fn itunes_e_deezer_spenti_di_serie_non_si_interrogano() {
        let spia = std::sync::Arc::new(Spia::default());
        let fornitori = Fornitori::nuovo(Box::new(std::sync::Arc::clone(&spia)));
        assert_eq!(fornitori.pareri(), Pareri::default(), "accesi di serie");
        for _ in 0..cadenza::GUASTI_PER_APRIRE {
            fornitori.musicbrainz.guasto();
            fornitori.itunes.guasto();
            fornitori.deezer.guasto();
        }
        let esito = fornitori.candidati("Poetica", "Cesare Cremonini");
        assert!(esito.candidati.is_empty());
        assert_eq!(
            esito.tutte_giu.map(Sigla::portata),
            Some(Portata::Servizio),
            "una fonte spenta contata come una che ha risposto"
        );
        let chiesti = std::mem::take(&mut *spia.0.lock().unwrap());
        assert!(
            chiesti
                .iter()
                .all(|s| !s.starts_with("itunes") && !s.starts_with("deezer")),
            "interrogati da spenti: {chiesti:?}"
        );

        // Accesi, si interrogano.
        fornitori.usa_pareri(Pareri {
            itunes: true,
            deezer: true,
        });
        assert!(
            fornitori
                .candidati("Poetica", "Cesare Cremonini")
                .tutte_giu
                .is_some()
        );
        let chiesti = spia.0.lock().unwrap().clone();
        assert!(
            chiesti.iter().any(|s| s.starts_with("itunes")),
            "{chiesti:?}"
        );
        assert!(
            chiesti.iter().any(|s| s.starts_with("deezer")),
            "{chiesti:?}"
        );
    }

    /// La sigla di un `net.http`, con un indirizzo e un corpo che ripetono la
    /// ricerca: è quel che arriva davvero da una ricerca respinta.
    fn rifiuto(stato: u16) -> AppError {
        AppError::new(ErrorCode::NetHttp {
            status: stato,
            url: Some(
                "https://musicbrainz.org/ws/2/release?query=release%3A%22Segretissimo%22"
                    .to_owned(),
            ),
        })
        .with_cause(r#"{"error":"Invalid query: release:\"Segretissimo\""}"#)
    }

    /// Un `4xx` è della domanda, tranne quelli che parlano di chi chiede; tutto
    /// il resto è del servizio. La regola per esteso sta su [`Sigla::portata`].
    #[test]
    fn la_portata_si_legge_dal_codice() {
        for stato in [400, 404, 410, 413, 414, 422, 431] {
            assert_eq!(
                Sigla::di(&rifiuto(stato)).portata(),
                Portata::Domanda,
                "un {stato} è un no a quella domanda"
            );
        }
        for stato in [401, 403, 407, 408, 429, 500, 502, 503, 504, 301, 302] {
            assert_eq!(
                Sigla::di(&rifiuto(stato)).portata(),
                Portata::Servizio,
                "un {stato} vale per ogni domanda"
            );
        }
        let del_servizio = [
            ErrorCode::NetOffline { url: None },
            ErrorCode::NetHostUnknown { host: None },
            ErrorCode::NetTimeout {
                url: None,
                timeout_ms: None,
            },
            ErrorCode::NetRateLimited {
                service: None,
                retry_after_ms: None,
            },
            ErrorCode::NetUnavailable {
                service: None,
                retry_after_ms: None,
            },
            ErrorCode::NetUntrustedCertificate { host: None },
            // Il ripiego dei guasti di TLS e di protocollo: vedi `portata`.
            ErrorCode::NetBadSchema {
                service: None,
                detail: None,
            },
            ErrorCode::NetCircuitOpen {
                service: "musicbrainz".to_owned(),
                retry_after_ms: None,
            },
            ErrorCode::MetadataMusicbrainzUnavailable,
        ];
        for codice in del_servizio {
            assert_eq!(
                Sigla::di(&AppError::new(codice.clone())).portata(),
                Portata::Servizio,
                "{codice:?}"
            );
        }
    }

    /// Un `503` che chiede un secondo si aspetta e si rifà, e la domanda
    /// riesce: era la passata del PC di prova, ferma alla prima risposta così
    /// dal 28 novembre.
    #[test]
    fn un_503_che_dice_quanto_aspettare_si_aspetta_e_si_rifa() {
        let (base, rete, contate) = prova_rete::servitore_in_fila(vec![
            (503, "Retry-After: 1\r\n", "{}"),
            (200, "", "{\"ok\":1}"),
        ]);
        let fornitori = Fornitori::con_rete(rete, Box::new(Senza));
        let cadenza = Cadenza::nuova("musicbrainz", Duration::from_millis(1));
        let inizio = std::time::Instant::now();
        let corpo = fornitori
            .json_senza_memoria(&cadenza, &format!("{base}/ws/2/release"))
            .expect("il secondo tentativo risponde");
        assert_eq!(corpo.as_deref(), Some(&b"{\"ok\":1}"[..]));
        assert_eq!(contate.load(std::sync::atomic::Ordering::SeqCst), 2);
        assert!(
            inizio.elapsed() >= Duration::from_secs(1),
            "il secondo chiesto si aspetta per intero: {:?}",
            inizio.elapsed()
        );
        assert!(!cadenza.aperta());
    }

    /// Se il servizio continua a chiedere di aspettare, tre tentativi e poi il
    /// guasto di prima, con il tempo dentro; e conta come **un** guasto per
    /// l'interruttore, non tre.
    #[test]
    fn chi_chiede_sempre_di_aspettare_riceve_tre_domande_e_un_guasto() {
        let (base, rete, contate) =
            prova_rete::servitore_in_fila(vec![(503, "Retry-After: 1\r\n", "{}")]);
        let fornitori = Fornitori::con_rete(rete, Box::new(Senza));
        let cadenza = Cadenza::nuova("musicbrainz", Duration::from_millis(1));
        let errore = fornitori
            .json_senza_memoria(&cadenza, &format!("{base}/ws/2/release"))
            .expect_err("il servizio non risponde mai");
        assert_eq!(
            Sigla::di(&errore).to_string(),
            "net.unavailable riprova_fra_s=1"
        );
        assert_eq!(
            contate.load(std::sync::atomic::Ordering::SeqCst),
            TENTATIVI_SE_CHIESTO as usize
        );
        assert!(
            !cadenza.aperta(),
            "tre tentativi di una domanda sono un guasto"
        );
    }

    /// Senza un tempo chiesto non si ripete niente: un `503` muto e un `400`
    /// sono una domanda sola, come prima.
    #[test]
    fn senza_un_tempo_chiesto_non_si_ripete() {
        for stato in [503, 400] {
            let (base, rete, contate) = prova_rete::servitore(stato, "{}");
            let fornitori = Fornitori::con_rete(rete, Box::new(Senza));
            let cadenza = Cadenza::nuova("musicbrainz", Duration::from_millis(1));
            let errore = fornitori
                .json_senza_memoria(&cadenza, &format!("{base}/ws/2/release"))
                .expect_err("un errore non è una risposta");
            assert!(
                matches!(
                    errore.code(),
                    rymembra_domain::errors::ErrorCode::NetHttp { status, .. } if *status == stato
                ),
                "{errore:?}"
            );
            assert_eq!(
                contate.load(std::sync::atomic::Ordering::SeqCst),
                1,
                "{stato}"
            );
        }
    }

    /// Il diario promette codici e numeri: la sigla porta lo stato, e né
    /// l'indirizzo — che contiene la ricerca — né il corpo, che la ripete.
    #[test]
    fn la_sigla_dice_il_codice_e_lo_stato_e_nient_altro() {
        let errore = rifiuto(403);
        assert!(
            errore.cause().is_some_and(|c| c.contains("Segretissimo")),
            "la prova ha senso solo se l'errore il titolo lo porta"
        );
        let sigla = Sigla::di(&errore).to_string();
        assert_eq!(sigla, "net.http 403");
        assert!(!sigla.contains("Segretissimo"));
        assert!(!sigla.contains("musicbrainz.org"));

        let senza_stato = [
            (
                ErrorCode::NetHostUnknown {
                    host: Some("musicbrainz.org".to_owned()),
                },
                "net.hostUnknown",
            ),
            (
                ErrorCode::NetUntrustedCertificate {
                    host: Some("musicbrainz.org".to_owned()),
                },
                "net.untrustedCertificate",
            ),
            (
                ErrorCode::NetRateLimited {
                    service: Some("metadati".to_owned()),
                    retry_after_ms: None,
                },
                "net.rateLimited",
            ),
            (
                ErrorCode::NetTimeout {
                    url: Some("https://musicbrainz.org/ws/2/release?query=X".to_owned()),
                    timeout_ms: None,
                },
                "net.timeout",
            ),
        ];
        for (codice, atteso) in senza_stato {
            assert_eq!(
                Sigla::di(&AppError::new(codice).with_cause("Segretissimo")).to_string(),
                atteso
            );
        }
    }

    /// Un servizio che dice quando tornare: la sigla porta i secondi, per
    /// eccesso, e nient'altro. Era il guasto di ogni passata del PC di prova,
    /// scritto `net.unavailable` e basta.
    #[test]
    fn la_sigla_dice_quanto_il_servizio_ha_chiesto_di_aspettare() {
        let casi = [
            (
                ErrorCode::NetUnavailable {
                    service: Some("musicbrainz.org".to_owned()),
                    retry_after_ms: Some(120_000),
                },
                "net.unavailable riprova_fra_s=120",
            ),
            (
                ErrorCode::NetRateLimited {
                    service: Some("musicbrainz.org".to_owned()),
                    retry_after_ms: Some(1_500),
                },
                "net.rateLimited riprova_fra_s=2",
            ),
            (
                ErrorCode::NetCircuitOpen {
                    service: "musicbrainz.org".to_owned(),
                    retry_after_ms: Some(300_000),
                },
                "net.circuitOpen riprova_fra_s=300",
            ),
            (
                ErrorCode::NetUnavailable {
                    service: Some("musicbrainz.org".to_owned()),
                    retry_after_ms: None,
                },
                "net.unavailable",
            ),
        ];
        for (codice, atteso) in casi {
            let sigla = Sigla::di(&AppError::new(codice).with_cause("Segretissimo")).to_string();
            assert_eq!(sigla, atteso);
            assert!(!sigla.contains("musicbrainz.org"));
        }
        // L'attesa non cambia di chi è il guasto: resta del servizio.
        let giu = Sigla::di(&AppError::new(ErrorCode::NetUnavailable {
            service: None,
            retry_after_ms: Some(60_000),
        }));
        assert_eq!(giu.portata(), Portata::Servizio);
    }

    /// Fra più fonti giù, la sigla che resta è quella che ferma la passata.
    #[test]
    fn fra_due_guasti_vince_quello_del_servizio() {
        let domanda = Sigla::di(&rifiuto(400));
        let servizio = Sigla::di(&rifiuto(503));
        assert_eq!(domanda.piu_grave(servizio), servizio);
        assert_eq!(servizio.piu_grave(domanda), servizio);
        // A pari portata resta il primo, cioè MusicBrainz.
        let altra = Sigla::di(&rifiuto(414));
        assert_eq!(domanda.piu_grave(altra), domanda);
    }

    /// Un `400` di MusicBrainz è un no a quella ricerca, e la ricerca dopo
    /// parte lo stesso: l'interruttore non si apre, e la sigla non porta né la
    /// ricerca né l'indirizzo del servizio.
    ///
    /// È la metà di rete di «un disco respinto non ferma la libreria»: l'altra
    /// metà — il brano rimandato invece della passata fermata — sta in
    /// `rymembra-app` (`enrich`) e nel filo dell'arricchimento.
    #[test]
    fn un_rifiuto_della_domanda_non_ferma_quella_dopo() {
        let (base, rete, contate) = prova_rete::servitore(
            400,
            r#"{"error":"Invalid query: release:\"Segretissimo\""}"#,
        );
        let fornitori = Fornitori::con_rete(rete, Box::new(Senza));
        let cadenza = Cadenza::nuova("musicbrainz", Duration::from_millis(1));
        let giri = cadenza::GUASTI_PER_APRIRE.saturating_add(1);
        for _ in 0..giri {
            let errore = fornitori
                .json_senza_memoria(&cadenza, &format!("{base}/ws/2/release?query=Segretissimo"))
                .expect_err("un 400 non è una risposta");
            let sigla = Sigla::di(&errore);
            assert_eq!(sigla.portata(), Portata::Domanda);
            let scritta = sigla.to_string();
            assert_eq!(scritta, "net.http 400");
            assert!(!scritta.contains("Segretissimo"));
            assert!(!scritta.contains("127.0.0.1"));
        }
        assert!(
            !cadenza.aperta(),
            "un no alla domanda non è un servizio giù"
        );
        assert_eq!(
            contate.load(std::sync::atomic::Ordering::SeqCst),
            usize::try_from(giri).expect("pochi giri"),
            "ogni domanda è partita"
        );
    }

    #[test]
    fn un_termine_non_puo_spezzare_la_frase() {
        assert_eq!(termine_lucene(r#"Say "Hello""#), "Say Hello");
        assert_eq!(termine_lucene(r"AC\DC"), "ACDC");
        // Il resto della sintassi di Lucene resta: restringere tocca al
        // punteggio, non alla query.
        assert_eq!(
            termine_lucene("Sgt. Pepper's (Remix) + 1"),
            "Sgt. Pepper's (Remix) + 1"
        );
    }
}
