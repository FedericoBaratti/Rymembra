//! Un flusso bloccante sopra un bi-stream QUIC: «Ascolta insieme» via
//! internet.
//!
//! # A cosa serve
//!
//! «Ascolta insieme» parla il suo protocollo — la stretta Noise, il saluto,
//! le cornici — sopra una presa che legge e scrive byte in ordine, con una
//! scadenza (`rymembra_insieme::Presa`). In casa è un `TcpStream`; fuori è
//! questo: una connessione QUIC verso un dispositivo associato, sull'ALPN
//! [`crate::protocollo::ALPN_INSIEME`], e il suo unico bi-stream. Il canale Noise
//! resta sopra, con la chiave di «Ascolta insieme» che l'associazione col QR
//! ha scambiato: due cifrature, e la seconda è quella che «Ascolta insieme»
//! sa provare.
//!
//! # Bloccante, da fuori del runtime
//!
//! Ogni lettura e scrittura è un `block_on` sul runtime del nodo, con la sua
//! scadenza: si chiamano dai fili di «Ascolta insieme», mai da uno del
//! runtime. Le due metà hanno un lucchetto ciascuna — chi legge e chi scrive
//! stanno su due fili — e chi taglia non ne prende nessuno: chiude la
//! connessione intera, e chi è fermo a leggere si sveglia con un errore.
//!
//! # Una connessione, più flussi
//!
//! Fino alla 3.3.0 ogni flusso aveva una connessione sua, e tagliarlo era
//! chiuderla. Costava caro proprio dove fa più male: «Ascolta insieme» butta
//! una connessione di lettura a ogni lettura annullata — un salto, un cambio di
//! brano — e ne apre un'altra, e via internet aprire una connessione QUIC
//! vuol dire diversi giri di andata e ritorno, spesso passando di nuovo dal
//! relay prima di ritrovare la strada diretta.
//!
//! Adesso, verso chi lo sa fare
//! ([`crate::protocollo::CAPACITA_INSIEME_FLUSSI`]), i flussi sono bi-stream
//! della **stessa** connessione, e tagliarne uno ferma quello: chi è fermo a
//! leggerlo si sveglia con un errore, l'altro capo se ne accorge, e gli altri
//! flussi — e la connessione, con la sua strada già trovata — restano. Quando
//! l'ultimo flusso se ne va, la connessione si chiude poco dopo.
//!
//! La stretta Noise resta **per flusso**: ogni flusso è per «Ascolta insieme»
//! una connessione a sé, con la sua chiave di sessione, come quando sotto
//! c'era un socket. Le domande della libreria (`rymembra/lontano/1`) non ne
//! risentono in nessuno dei due casi.

use std::io::{Error, ErrorKind, Read, Write};
use std::net::Shutdown;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use iroh::endpoint::{Connection, RecvStream, SendStream, VarInt};
use tokio::sync::watch;

use crate::errori::chiave;

/// Il motivo con cui si chiude una connessione di un flusso tagliato.
const CHIUSO: &[u8] = b"insieme.fine";

/// Un flusso: vedi il `//!`.
pub struct Flusso {
    invio: Arc<tokio::sync::Mutex<SendStream>>,
    ricevi: Arc<tokio::sync::Mutex<RecvStream>>,
    conn: Connection,
    runtime: tokio::runtime::Handle,
    /// Le scadenze, comuni alle copie come quelle di un socket.
    leggi_entro: Arc<Mutex<Option<Duration>>>,
    scrivi_entro: Arc<Mutex<Option<Duration>>>,
    /// Il nodo è ancora acceso: da chiuso (`Nodo::chiudi`) il suo runtime
    /// può non esserci più.
    vivo: Arc<AtomicBool>,
    /// Il flusso è stato tagliato: chi è fermo a leggere o a scrivere lo
    /// sente, senza che chi taglia debba aspettare il suo lucchetto.
    tagliato: Arc<watch::Sender<bool>>,
    /// La connessione porta anche altri flussi: tagliare questo non la
    /// chiude. Vedi «Una connessione, più flussi».
    con_altri: bool,
    /// Il conto dei flussi che usano la connessione: quando l'ultima copia di
    /// questo flusso se ne va, scende.
    _in_uso: Option<Arc<InUso>>,
}

/// Un flusso che usa una connessione condivisa. Cadendo l'ultima copia, il
/// conto scende: chi tiene la connessione sa quando non serve più a nessuno.
#[derive(Debug)]
pub(crate) struct InUso(pub(crate) Arc<std::sync::atomic::AtomicUsize>);

impl InUso {
    /// Un flusso in più sulla connessione.
    pub(crate) fn nuovo(conto: &Arc<std::sync::atomic::AtomicUsize>) -> Arc<Self> {
        conto.fetch_add(1, Ordering::AcqRel);
        Arc::new(Self(Arc::clone(conto)))
    }
}

impl Drop for InUso {
    fn drop(&mut self) {
        self.0.fetch_sub(1, Ordering::AcqRel);
    }
}

/// Senza la chiave dell'altro: una stampa di prova finisce in un diario.
impl std::fmt::Debug for Flusso {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Flusso").finish_non_exhaustive()
    }
}

impl Flusso {
    /// Un flusso sull'unico bi-stream della sua connessione: tagliarlo la
    /// chiude.
    pub(crate) fn nuovo(
        conn: Connection,
        invio: SendStream,
        ricevi: RecvStream,
        runtime: tokio::runtime::Handle,
        vivo: Arc<AtomicBool>,
    ) -> Self {
        Self {
            invio: Arc::new(tokio::sync::Mutex::new(invio)),
            ricevi: Arc::new(tokio::sync::Mutex::new(ricevi)),
            conn,
            runtime,
            leggi_entro: Arc::new(Mutex::new(None)),
            scrivi_entro: Arc::new(Mutex::new(None)),
            vivo,
            tagliato: Arc::new(watch::Sender::new(false)),
            con_altri: false,
            _in_uso: None,
        }
    }

    /// Lo stesso flusso, su una connessione che ne porta anche altri:
    /// tagliarlo ferma lui e non loro. `in_uso` è il suo posto nel conto di
    /// chi tiene la connessione, se qualcuno la tiene.
    #[must_use]
    pub(crate) fn con_altri(mut self, in_uso: Option<Arc<InUso>>) -> Self {
        self.con_altri = true;
        self._in_uso = in_uso;
        self
    }

    /// Taglia questo flusso e solo lui: chi è fermo a leggere o a scrivere si
    /// sveglia, le due metà si chiudono — subito se sono libere, per mano di
    /// chi le tiene se sono occupate — e l'altro capo lo viene a sapere.
    fn taglia(&self) {
        let _ = self.tagliato.send(true);
        if let Ok(mut ricevi) = self.ricevi.try_lock() {
            let _ = ricevi.stop(VarInt::from_u32(0));
        }
        if let Ok(mut invio) = self.invio.try_lock() {
            let _ = invio.reset(VarInt::from_u32(0));
        }
    }

    /// La chiave pubblica dell'altro capo, che QUIC ha già provato: per i
    /// tetti di chi accoglie.
    #[must_use]
    pub fn chiave_remota(&self) -> [u8; 32] {
        *self.conn.remote_id().as_bytes()
    }

    /// Un numero che distingue la connessione su cui il flusso viaggia, per
    /// le prove e per il diario: due flussi con lo stesso numero la
    /// condividono. Non dice niente di chi c'è dall'altra parte.
    #[must_use]
    pub fn connessione(&self) -> usize {
        self.conn.stable_id()
    }

    /// La scadenza delle letture; `None` è nessuna.
    pub fn set_read_timeout(&self, scadenza: Option<Duration>) {
        *chiave(&self.leggi_entro) = scadenza;
    }

    /// La scadenza delle scritture; `None` è nessuna.
    pub fn set_write_timeout(&self, scadenza: Option<Duration>) {
        *chiave(&self.scrivi_entro) = scadenza;
    }

    /// Un'altra maniglia dello stesso flusso.
    #[must_use]
    pub fn try_clone(&self) -> Self {
        Self {
            invio: Arc::clone(&self.invio),
            ricevi: Arc::clone(&self.ricevi),
            conn: self.conn.clone(),
            runtime: self.runtime.clone(),
            leggi_entro: Arc::clone(&self.leggi_entro),
            scrivi_entro: Arc::clone(&self.scrivi_entro),
            vivo: Arc::clone(&self.vivo),
            tagliato: Arc::clone(&self.tagliato),
            con_altri: self.con_altri,
            _in_uso: self._in_uso.clone(),
        }
    }

    /// Chiude la metà in scrittura (l'altro legge la fine), o tutto: il
    /// flusso, se la connessione ne porta altri, o la connessione intera. In
    /// tutti e due i casi chi è fermo a leggere si sveglia.
    ///
    /// # Errori
    ///
    /// Mai: un flusso già chiuso resta chiuso.
    pub fn shutdown(&self, come: Shutdown) -> std::io::Result<()> {
        match come {
            Shutdown::Write => {
                // Senza aspettare il lucchetto: lo tiene una scrittura in
                // corso, che senza scadenza potrebbe non tornare mai. Allora
                // la fine non si può scrivere in ordine dopo di lei, e si
                // chiude tutto — che per chi legge dall'altra parte è comunque
                // la fine.
                match self.invio.try_lock() {
                    Ok(mut invio) => {
                        let _ = invio.finish();
                    }
                    Err(_) if self.con_altri => self.taglia(),
                    Err(_) => self.conn.close(VarInt::from_u32(0), CHIUSO),
                }
            }
            Shutdown::Read | Shutdown::Both if self.con_altri => self.taglia(),
            Shutdown::Read | Shutdown::Both => {
                self.conn.close(VarInt::from_u32(0), CHIUSO);
            }
        }
        Ok(())
    }

    /// Un `block_on` con la scadenza, o senza.
    fn aspetta<T, F: std::future::Future<Output = T>>(
        &self,
        entro: Option<Duration>,
        lavoro: F,
    ) -> std::io::Result<T> {
        if !self.vivo.load(Ordering::Acquire) {
            return Err(Error::new(ErrorKind::ConnectionAborted, "il nodo è spento"));
        }
        self.runtime.block_on(async move {
            match entro {
                Some(entro) => tokio::time::timeout(entro, lavoro)
                    .await
                    .map_err(|_| Error::new(ErrorKind::TimedOut, "scaduto")),
                None => Ok(lavoro.await),
            }
        })
    }
}

impl Read for Flusso {
    fn read(&mut self, buffer: &mut [u8]) -> std::io::Result<usize> {
        let entro = *chiave(&self.leggi_entro);
        let ricevi = Arc::clone(&self.ricevi);
        let mut tagliato = self.tagliato.subscribe();
        let letti = self.aspetta(entro, async move {
            // Il lucchetto resta preso mentre si aspetta: l'altra metà ha il
            // suo, e chi taglia non ne prende — alza il segnale, e a fermare
            // la metà è chi la tiene, cioè qui.
            let mut ricevi = ricevi.lock().await;
            tokio::select! {
                letti = ricevi.read(buffer) => Some(letti),
                _ = tagliato.wait_for(|tagliato| *tagliato) => {
                    let _ = ricevi.stop(VarInt::from_u32(0));
                    None
                }
            }
        })?;
        match letti {
            Some(Ok(Some(letti))) => Ok(letti),
            // La fine del flusso: come un socket chiuso dall'altra parte.
            Some(Ok(None)) => Ok(0),
            Some(Err(err)) => Err(Error::new(ErrorKind::ConnectionReset, err)),
            None => Err(Error::new(
                ErrorKind::ConnectionAborted,
                "il flusso è stato tagliato",
            )),
        }
    }
}

impl Write for Flusso {
    fn write(&mut self, byte: &[u8]) -> std::io::Result<usize> {
        let entro = *chiave(&self.scrivi_entro);
        let invio = Arc::clone(&self.invio);
        let mut tagliato = self.tagliato.subscribe();
        let scritti = self.aspetta(entro, async move {
            let mut invio = invio.lock().await;
            tokio::select! {
                scritti = invio.write(byte) => Some(scritti),
                _ = tagliato.wait_for(|tagliato| *tagliato) => {
                    let _ = invio.reset(VarInt::from_u32(0));
                    None
                }
            }
        })?;
        match scritti {
            Some(scritti) => scritti.map_err(|err| Error::new(ErrorKind::ConnectionReset, err)),
            None => Err(Error::new(
                ErrorKind::ConnectionAborted,
                "il flusso è stato tagliato",
            )),
        }
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}
