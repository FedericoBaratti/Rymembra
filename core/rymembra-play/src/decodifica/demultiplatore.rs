//! Chi legge i pacchetti dal contenitore: sul filo di chi decodifica, o su un
//! filo suo quando i byte arrivano dalla rete.
//!
//! # Il difetto che chiude
//!
//! Il filo della decodifica è anche quello che esegue i comandi, e leggere un
//! pacchetto vuol dire chiedere byte alla sorgente. Finché la sorgente è un
//! disco non si vede; quando è la rete — un catalogo, il cloud, un altro
//! dispositivo — quella lettura aspetta, e mentre aspetta nessun comando viene
//! eseguito: il volume arriva dopo secondi, la posizione resta ferma, gli
//! annunci non partono. Una rete lenta fermava l'interfaccia insieme alla
//! musica.
//!
//! # Perché un filo, e non una lettura che «salta il turno»
//!
//! Perché symphonia non si riprende a metà. Una lettura che tornasse «non
//! ancora» a metà di un pacchetto lascerebbe il demultiplatore con il cursore
//! in mezzo ai suoi byte: il lettore FLAC inghiotte l'errore e perde il
//! fotogramma, quello MP3 in un salto accurato conta i fotogrammi uno per uno
//! e ne salterebbe uno. E chiedere prima «ci sono abbastanza byte?» vuol dire
//! sapere quanti ne servono, che non si sa: un MP4 dopo un salto legge lontano
//! dal cursore, un APE legge un tratto intero.
//!
//! Qui invece `next_packet` e `seek` restano bloccanti, come symphonia li
//! vuole, ma **su un filo che non ha altro da fare**. Il filo dei comandi
//! prende i pacchetti da una coda: se c'è, lo decodifica; se non c'è, fa il suo
//! giro e torna.
//!
//! # Che cosa resta dov'era
//!
//! Tutto il resto. Il codec, il ricampionatore, i tagli, il passaggio senza
//! buco, i segni e le dissolvenze non si muovono: di là passa solo il
//! contenitore, cioè la parte che legge. E per un file sul disco non cambia
//! niente: [`Lettore::Qui`] è il `FormatReader` di sempre, chiamato come
//! sempre.
//!
//! # Il salto
//!
//! Un salto è una richiesta al filo, con un numero di giro. Chi la fa svuota la
//! coda e va avanti; i pacchetti del posto di prima che arrivassero dopo si
//! riconoscono dal giro e si buttano. L'esito arriva in coda come una voce
//! ([`Preso::Atterrato`]), prima dei pacchetti del posto nuovo.
//!
//! Chiederne un secondo mentre il primo aspetta la rete alza la bandiera
//! dell'annullo: la lettura in corso smette, e il filo passa al salto nuovo.
//! La bandiera è la stessa che la sorgente ha ricevuto all'apertura
//! (`Flusso::ascolta_annullo`); qui la alza chi chiede il salto e la abbassa
//! il filo quando lo prende in mano, tutti e due sotto lo stesso lucchetto.
//!
//! Tutti e due i salti — qui e su un filo suo — passano da [`cerca`], che in
//! un MP3 scavalca i falsi inizi di fotogramma.

use std::collections::VecDeque;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError};

use symphonia::core::errors::Error;
use symphonia::core::formats::well_known::{FORMAT_ID_MP1, FORMAT_ID_MP2, FORMAT_ID_MP3};
use symphonia::core::formats::{FormatReader, SeekMode, SeekTo, Track};
use symphonia::core::packet::Packet;
use symphonia::core::units::Timestamp;

/// Quanti byte di pacchetti si tengono in coda, al più.
///
/// Trentadue kilobyte, e mai più di [`PACCHETTI_IN_CODA`] pacchetti: fra un
/// quinto e un terzo di secondo di musica, in ogni formato. Non è la riserva —
/// quella è l'anello, e davanti a lui il buffer del flusso di rete — ma solo
/// quel che basta perché il filo dei comandi trovi qualcosa da decodificare
/// mentre questo legge. Un pacchetto passa sempre, anche se da solo supera il
/// tetto: un tratto di APE pesa megabyte.
///
/// # Perché così corta
///
/// Perché il contenitore, in coda, è **più avanti** di quel che si sente, e
/// un salto si misura da dove sta lui. La prima misura l'aveva di un quarto di
/// megabyte — sei secondi di un MP3 a 320 kbps, più i tre dell'anello — e un
/// salto di cinque secondi in avanti diventava per il contenitore un salto
/// all'indietro: quello accurato di un MP3, che le voci di «Ascolta insieme»
/// usano, torna allora all'inizio del file e conta i fotogrammi da capo,
/// attraverso la rete. Misurato sul banco: da quaranta millisecondi a sei
/// secondi, e a diciotto su una linea scarsa. Con la coda corta il
/// contenitore sta avanti quanto stava prima di avere un filo suo: l'anello, e
/// un soffio.
const TETTO_CODA: usize = 32 * 1024;

/// Quanti pacchetti in coda, al più: vedi [`TETTO_CODA`].
const PACCHETTI_IN_CODA: usize = 8;

/// Quel che un pacchetto pesa in coda oltre i suoi byte.
const PESO_FISSO: usize = 64;

/// I pacchetti da leggere al massimo cercando un anello dopo: da un secondo
/// prima della fine sono qualche decina, e oltre questo qualcosa non va come
/// si crede.
const TETTO_ANELLO: usize = 1_000;

/// Quante volte un salto in un MPEG si riaggancia dopo un falso inizio di
/// fotogramma, al più: vedi [`cerca`].
///
/// Ogni tentativo consuma almeno i quattro byte del falso inizio, quindi il
/// giro finisce comunque in fondo al file; il tetto è una cintura per un
/// errore che non avanzasse.
const RIAGGANCI: usize = 1_000;

/// Salta nel contenitore. In un MPEG (MP1, MP2, MP3) scavalca i falsi inizi
/// di fotogramma.
///
/// # Il difetto che chiude
///
/// Il salto di symphonia (`symphonia-bundle-mp3` 0.6.1) conta i fotogrammi
/// dal punto in cui si è — dall'inizio del file, all'indietro — e a ogni
/// parola di sincronia che passa il primo controllo legge l'intestazione con
/// un `?`. Un falso inizio — sporcizia fra due fotogrammi che sembra una
/// parola di sincronia, col bitrate «libero» o una combinazione di Layer II
/// vietata — ferma il salto con un errore di formato, e il brano diventava
/// `playback.decodeFailed`: «danneggiato», mentre da capo suonava benissimo,
/// perché la lettura dei pacchetti lo scavalca e cerca il fotogramma vero. Chi
/// segue una sessione di «Ascolta insieme» salta avanti per raggiungere chi
/// ospita, ci cadeva, e ritentava ogni nove secondi.
///
/// # Perché un altro salto, accurato
///
/// Il salto fallito lascia il contenitore in uno stato coerente: il cursore
/// subito dopo il falso inizio, e il timestamp del fotogramma vero che viene,
/// mai oltre il bersaglio. Un salto accurato riparte da lì, in avanti, senza
/// rileggere niente. Accurato anche se il primo era «a grandi linee»: rifatto
/// così stimerebbe lo stesso byte e cadrebbe sullo stesso falso inizio.
///
/// Solo gli errori di formato si riprovano. La rete, l'annullo, il salto oltre
/// la fine e gli altri contenitori — dove rifare un salto fallito vorrebbe
/// dire rifare lo stesso errore, magari rileggendo il file attraverso la rete
/// — vanno a chi chiama come prima.
///
/// # Errori
///
/// Quelli del salto di symphonia.
fn cerca(
    formato: &mut dyn FormatReader,
    modo: SeekMode,
    traccia: u32,
    ts: Timestamp,
) -> Result<(), Error> {
    let a = || SeekTo::Timestamp {
        ts,
        track_id: traccia,
    };
    let mut esito = formato.seek(modo, a()).map(|_| ());
    let contenitore = formato.format_info().format;
    if contenitore != FORMAT_ID_MP3 && contenitore != FORMAT_ID_MP2 && contenitore != FORMAT_ID_MP1
    {
        return esito;
    }
    for _ in 0..RIAGGANCI {
        if !matches!(esito, Err(Error::DecodeError(_) | Error::Unsupported(_))) {
            break;
        }
        esito = formato.seek(SeekMode::Accurate, a()).map(|_| ());
    }
    esito
}

/// Quel che esce chiedendo un pacchetto.
pub(super) enum Preso {
    /// Un pacchetto.
    Pacchetto(Packet),
    /// Il flusso è finito.
    Fine,
    /// Il contenitore ha dato un errore. Un Ogg concatenato che ricomincia
    /// arriva qui, come `ResetRequired`.
    Errore(Error),
    /// Non c'è ancora niente: il filo che legge sta aspettando la sorgente.
    /// Solo [`Lettore::Altrove`] lo dice.
    NonAncora,
    /// Il salto chiesto è arrivato, o no.
    Atterrato(Result<(), Fallito>),
}

/// Un salto che non è riuscito.
pub(super) struct Fallito {
    /// Perché.
    pub errore: Error,
    /// Dopo l'anello corrente di un Ogg ne comincia un altro: vedi
    /// [`anello_dopo`]. Falso se nessuno l'ha chiesto.
    pub anello_dopo: bool,
}

/// Dove andare a guardare se dopo l'anello corrente di un Ogg ne comincia un
/// altro: un secondo prima della sua fine.
#[derive(Clone, Copy)]
pub(super) struct Sonda {
    /// La traccia.
    pub traccia: u32,
    /// Il punto da cui leggere fino in fondo.
    pub ts: Timestamp,
}

/// Dopo l'anello corrente ne comincia un altro?
///
/// Si va al punto della sonda e si legge fino in fondo: qualche pagina, e o
/// comincia un anello nuovo (`ResetRequired`) o finisce il file.
///
/// # Errori
///
/// Quelli di lettura: chi chiama distingue la rete dal resto.
pub(super) fn anello_dopo(formato: &mut dyn FormatReader, sonda: Sonda) -> Result<bool, Error> {
    formato.seek(
        SeekMode::Accurate,
        SeekTo::Timestamp {
            ts: sonda.ts,
            track_id: sonda.traccia,
        },
    )?;
    for _ in 0..TETTO_ANELLO {
        match formato.next_packet() {
            Ok(Some(_)) => {}
            Ok(None) => return Ok(false),
            Err(Error::ResetRequired) => return Ok(true),
            Err(err) => return Err(err),
        }
    }
    Ok(false)
}

/// Una voce della coda fra il filo che legge e quello che decodifica.
enum Voce {
    Pacchetto(Packet),
    Fine,
    Errore(Error),
    /// Un Ogg concatenato ricomincia: le tracce sono quelle dell'anello nuovo.
    Rinizio(Vec<Track>),
    Atterrato(Result<(), Fallito>),
    /// Il filo che legge è caduto in panico: il messaggio.
    Panico(String),
}

/// Un salto chiesto e non ancora preso in mano.
struct Salto {
    modo: SeekMode,
    traccia: u32,
    ts: Timestamp,
    sonda: Option<Sonda>,
}

/// Quel che i due fili si dicono, sotto il lucchetto.
struct Stato {
    coda: VecDeque<Voce>,
    /// Il peso di quel che sta in coda.
    byte: usize,
    /// Cresce a ogni salto chiesto: quel che il filo ha letto durante un giro
    /// passato non entra in coda.
    giro: u64,
    salto: Option<Salto>,
    /// Il flusso è finito o si è rotto: il filo non legge altro finché non
    /// arriva un salto.
    fermo: bool,
    /// Il decodificatore se n'è andato: il filo esce.
    chiuso: bool,
}

struct Comune {
    stato: Mutex<Stato>,
    cambiato: Condvar,
    /// La bandiera che la sorgente guarda mentre aspetta la rete.
    annullo: Arc<AtomicBool>,
    /// Alzata per il tempo di un salto: la sorgente sa che le letture di
    /// adesso sono sonde, non musica. Vedi `Flusso::ascolta_ricerca`.
    ricerca: Arc<AtomicBool>,
}

impl Comune {
    fn stato(&self) -> MutexGuard<'_, Stato> {
        // Un lucchetto avvelenato vuol dire che l'altro filo è caduto con lui
        // in mano: quel che c'è dentro si legge lo stesso, e la caduta la
        // racconta [`Voce::Panico`].
        self.stato.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// Il contenitore su un filo suo: vedi il `//!`.
pub(super) struct Demultiplatore {
    comune: Arc<Comune>,
    /// Le tracce, come le dichiarava il contenitore l'ultima volta che l'ha
    /// detto: all'apertura, e a ogni anello nuovo di un Ogg concatenato.
    tracce: Vec<Track>,
    ogg: bool,
}

impl Demultiplatore {
    /// Chiede un salto: svuota la coda, alza l'annullo perché la lettura in
    /// corso smetta, e torna subito. L'esito arriva in coda.
    fn salta(&self, modo: SeekMode, traccia: u32, ts: Timestamp, sonda: Option<Sonda>) {
        {
            let mut stato = self.comune.stato();
            stato.giro = stato.giro.wrapping_add(1);
            stato.salto = Some(Salto {
                modo,
                traccia,
                ts,
                sonda,
            });
            stato.coda.clear();
            stato.byte = 0;
            stato.fermo = false;
            // Sotto il lucchetto, come l'abbassarla di là: così una bandiera
            // alzata per questo salto non viene abbassata per quello di prima.
            self.comune.annullo.store(true, Ordering::Release);
        }
        self.comune.cambiato.notify_all();
    }

    fn prendi(&mut self) -> Preso {
        let voce = {
            let mut stato = self.comune.stato();
            let voce = stato.coda.pop_front();
            if let Some(Voce::Pacchetto(pacchetto)) = voce.as_ref() {
                stato.byte = stato.byte.saturating_sub(peso(pacchetto));
            }
            voce
        };
        match voce {
            None => Preso::NonAncora,
            Some(Voce::Pacchetto(pacchetto)) => {
                // C'è posto: il filo che legge, se aspettava quello, riparte.
                self.comune.cambiato.notify_all();
                Preso::Pacchetto(pacchetto)
            }
            Some(Voce::Fine) => Preso::Fine,
            Some(Voce::Errore(errore)) => Preso::Errore(errore),
            Some(Voce::Rinizio(tracce)) => {
                self.comune.cambiato.notify_all();
                self.tracce = tracce;
                Preso::Errore(Error::ResetRequired)
            }
            Some(Voce::Atterrato(esito)) => {
                self.comune.cambiato.notify_all();
                Preso::Atterrato(esito)
            }
            // Il panico continua sul filo che decodifica, dov'era prima che il
            // contenitore avesse un filo suo: la rete che lo raccoglie
            // (`filo_sorvegliato`) è già quella che annuncia il guasto e fa
            // ricostruire il motore. Fermarlo qui lascerebbe un brano muto e
            // un motore che crede di stare bene.
            Some(Voce::Panico(messaggio)) => std::panic::resume_unwind(Box::new(messaggio)),
        }
    }
}

impl Drop for Demultiplatore {
    /// Il filo esce da sé: gli si dice che non serve più e si alza l'annullo,
    /// perché se sta aspettando la rete smetta. Non lo si aspetta — sarebbe
    /// proprio l'attesa che questo tipo esiste per togliere.
    fn drop(&mut self) {
        {
            let mut stato = self.comune.stato();
            stato.chiuso = true;
            self.comune.annullo.store(true, Ordering::Release);
        }
        self.comune.cambiato.notify_all();
    }
}

/// Quanto pesa un pacchetto in coda.
fn peso(pacchetto: &Packet) -> usize {
    pacchetto.data.len().saturating_add(PESO_FISSO)
}

/// Il giro del filo che legge.
fn leggi(comune: &Comune, formato: &mut dyn FormatReader) {
    loop {
        let (giro, salto) = {
            let mut stato = comune.stato();
            while !stato.chiuso
                && stato.salto.is_none()
                && (stato.fermo
                    || stato.byte >= TETTO_CODA
                    || stato.coda.len() >= PACCHETTI_IN_CODA)
            {
                stato = comune
                    .cambiato
                    .wait(stato)
                    .unwrap_or_else(PoisonError::into_inner);
            }
            if stato.chiuso {
                return;
            }
            let salto = stato.salto.take();
            if salto.is_some() {
                // Il salto è in mano: la bandiera che l'ha annunciato non deve
                // fermare proprio lui.
                comune.annullo.store(false, Ordering::Release);
            }
            (stato.giro, salto)
        };
        let voce = match salto {
            Some(salto) => {
                comune.ricerca.store(true, Ordering::Release);
                let esito = salta(formato, &salto);
                comune.ricerca.store(false, Ordering::Release);
                Voce::Atterrato(esito)
            }
            None => match formato.next_packet() {
                Ok(Some(pacchetto)) => Voce::Pacchetto(pacchetto),
                Ok(None) => Voce::Fine,
                Err(Error::ResetRequired) => Voce::Rinizio(formato.tracks().to_vec()),
                Err(errore) => Voce::Errore(errore),
            },
        };
        let mut stato = comune.stato();
        // Nel frattempo è stato chiesto un altro salto: quel che si è letto è
        // del posto di prima, e l'errore — se c'è — è l'annullo di quel salto.
        if stato.giro != giro {
            continue;
        }
        match &voce {
            Voce::Pacchetto(pacchetto) => stato.byte = stato.byte.saturating_add(peso(pacchetto)),
            Voce::Fine | Voce::Errore(_) | Voce::Atterrato(Err(_)) => stato.fermo = true,
            Voce::Rinizio(_) | Voce::Atterrato(Ok(())) | Voce::Panico(_) => {}
        }
        stato.coda.push_back(voce);
    }
}

/// Esegue un salto sul contenitore, e se non riesce guarda l'anello dopo
/// quando gliel'hanno chiesto.
fn salta(formato: &mut dyn FormatReader, salto: &Salto) -> Result<(), Fallito> {
    let esito = cerca(formato, salto.modo, salto.traccia, salto.ts);
    let Err(errore) = esito else {
        return Ok(());
    };
    let Some(sonda) = salto.sonda.filter(|_| super::oltre_la_fine(&errore)) else {
        return Err(Fallito {
            errore,
            anello_dopo: false,
        });
    };
    match anello_dopo(formato, sonda) {
        Ok(anello_dopo) => Err(Fallito {
            errore,
            anello_dopo,
        }),
        // La sonda si è rotta a sua volta: è il suo guasto quello da
        // raccontare — la rete che cade proprio lì — non il «oltre la fine» di
        // prima, che farebbe passare per finito un brano che non si è letto.
        Err(della_sonda) => Err(Fallito {
            errore: della_sonda,
            anello_dopo: false,
        }),
    }
}

/// Il messaggio di un panico, per portarlo all'altro filo.
fn messaggio(carico: &(dyn std::any::Any + Send)) -> String {
    if let Some(testo) = carico.downcast_ref::<&'static str>() {
        return (*testo).to_owned();
    }
    if let Some(testo) = carico.downcast_ref::<String>() {
        return testo.clone();
    }
    "il filo che legge il contenitore è caduto".to_owned()
}

/// Chi legge i pacchetti: vedi il `//!`.
pub(super) enum Lettore {
    /// Sul filo di chi decodifica: un file, o chiunque decodifichi fuori dal
    /// motore — l'analisi, l'impronta — e possa aspettare.
    Qui(Box<dyn FormatReader>),
    /// Su un filo suo.
    Altrove(Demultiplatore),
}

impl Lettore {
    /// Sposta il contenitore su un filo suo. Se il filo non parte resta dov'è:
    /// il brano si sente lo stesso, con le attese di prima.
    pub(super) fn altrove(self, annullo: Arc<AtomicBool>, ricerca: Arc<AtomicBool>) -> Self {
        let formato = match self {
            Self::Qui(formato) => formato,
            altrove @ Self::Altrove(_) => return altrove,
        };
        let tracce = formato.tracks().to_vec();
        let ogg = super::e_ogg(formato.as_ref());
        let comune = Arc::new(Comune {
            stato: Mutex::new(Stato {
                coda: VecDeque::new(),
                byte: 0,
                giro: 0,
                salto: None,
                fermo: false,
                chiuso: false,
            }),
            cambiato: Condvar::new(),
            annullo,
            ricerca,
        });
        // Il contenitore passa da una casella: se il filo non parte, la
        // chiusura che lo portava cade con lui dentro, e così invece si
        // riprende.
        let casella = Arc::new(Mutex::new(Some(formato)));
        let per_il_filo = Arc::clone(&casella);
        let del_filo = Arc::clone(&comune);
        let partito = std::thread::Builder::new()
            .name("rymembra-demux".to_owned())
            .spawn(move || {
                let preso = per_il_filo
                    .lock()
                    .unwrap_or_else(PoisonError::into_inner)
                    .take();
                let Some(mut formato) = preso else {
                    return;
                };
                let esito = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                    leggi(&del_filo, formato.as_mut());
                }));
                if let Err(carico) = esito {
                    let mut stato = del_filo.stato();
                    stato.fermo = true;
                    stato
                        .coda
                        .push_back(Voce::Panico(messaggio(carico.as_ref())));
                }
            });
        if partito.is_err()
            && let Some(formato) = casella
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .take()
        {
            return Self::Qui(formato);
        }
        Self::Altrove(Demultiplatore {
            comune,
            tracce,
            ogg,
        })
    }

    /// Il contenitore sta su un filo suo.
    pub(super) const fn e_altrove(&self) -> bool {
        matches!(self, Self::Altrove(_))
    }

    /// Il prossimo pacchetto, o perché non c'è.
    pub(super) fn prendi(&mut self) -> Preso {
        match self {
            Self::Qui(formato) => match formato.next_packet() {
                Ok(Some(pacchetto)) => Preso::Pacchetto(pacchetto),
                Ok(None) => Preso::Fine,
                Err(errore) => Preso::Errore(errore),
            },
            Self::Altrove(demux) => demux.prendi(),
        }
    }

    /// Le tracce del contenitore.
    pub(super) fn tracce(&self) -> &[Track] {
        match self {
            Self::Qui(formato) => formato.tracks(),
            Self::Altrove(demux) => &demux.tracce,
        }
    }

    /// Il contenitore è un Ogg.
    pub(super) fn e_ogg(&self) -> bool {
        match self {
            Self::Qui(formato) => super::e_ogg(formato.as_ref()),
            Self::Altrove(demux) => demux.ogg,
        }
    }

    /// Salta, aspettando l'esito: solo per [`Lettore::Qui`]. `None` se il
    /// contenitore sta altrove, e allora il salto va chiesto con
    /// [`Lettore::chiedi_il_salto`].
    pub(super) fn salta_qui(
        &mut self,
        modo: SeekMode,
        traccia: u32,
        ts: Timestamp,
    ) -> Option<Result<(), Error>> {
        match self {
            Self::Qui(formato) => Some(cerca(formato.as_mut(), modo, traccia, ts)),
            Self::Altrove(_) => None,
        }
    }

    /// Chiede il salto al filo che legge: l'esito arriverà da
    /// [`Lettore::prendi`]. Non fa niente su [`Lettore::Qui`].
    pub(super) fn chiedi_il_salto(
        &self,
        modo: SeekMode,
        traccia: u32,
        ts: Timestamp,
        sonda: Option<Sonda>,
    ) {
        if let Self::Altrove(demux) = self {
            demux.salta(modo, traccia, ts, sonda);
        }
    }

    /// Guarda se dopo l'anello corrente ne comincia un altro, aspettando:
    /// solo per [`Lettore::Qui`].
    pub(super) fn anello_dopo_qui(&mut self, sonda: Sonda) -> Option<Result<bool, Error>> {
        match self {
            Self::Qui(formato) => Some(anello_dopo(formato.as_mut(), sonda)),
            Self::Altrove(_) => None,
        }
    }
}
