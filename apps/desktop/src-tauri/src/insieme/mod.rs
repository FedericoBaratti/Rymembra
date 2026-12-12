//! «Ascolta insieme»: la sessione d'ascolto fra PC della stessa rete.
//!
//! # Chi fa che cosa
//!
//! - [`fasi`]: il riduttore puro. Decide, e basta.
//! - [`filo`]: il filo della sessione. Esegue quel che il riduttore decide —
//!   rete, lettore, libreria, finestra — e tiene la situazione.
//! - [`voci`]: le voci sul filo nei due versi, i gettoni (di chi ospita, e
//!   di chi segue per i brani che aggiunge), le copertine arrivate, i
//!   descrittori delle copie (fase 3).
//! - [`gesti`]: fase 2, i gesti di chi segue tradotti in azioni per `uid`, e
//!   le azioni tradotte di nuovo, da chi ospita, nei comandi del lettore.
//! - [`flusso`]: i byte di una voce altrui letti in rete, come `Sorgente`.
//! - [`segui`]: il regolatore di chi segue, a dieci colpi al secondo.
//! - [`fiducia`]: l'identità nel portachiavi, i fidati, i vicini.
//! - [`strada`]: che strada prende un gesto del lettore.
//!
//! # Le porte verso il resto
//!
//! Le funzioni di questo modulo sono le sole che il resto del programma
//! chiama: `riproduzione` ([`ruolo`], [`instrada`], [`lettore_cambiato`],
//! [`copertina`], [`nel_lettore`], [`uscita_cambiata`]), `media` (le schede del
//! sistema: [`e_una_chiave_di_sessione`], [`copertina_su_file`]), `main`
//! ([`StatoInsieme`], [`avvia_filo`], i comandi) e `spegnimento` ([`ferma`]).
//! Nessuna aspetta la rete, e nessuna prende il lucchetto del lettore: chi le
//! chiama può averlo in mano.
//!
//! # I comandi
//!
//! Ognuno passa dalla cassetta del filo e aspetta la risposta, al più
//! [`ATTESA_COMANDO`]; quelli che restituiscono il pannello lo leggono dalla
//! vetrina, che il filo aggiorna **prima** di rispondere. I due sincroni —
//! [`insieme_stato`] e [`insieme_cerca`] — girano sul filo della finestra, e
//! non aspettano niente: una lettura della vetrina e un messaggio imbucato.

mod fasi;
mod fiducia;
mod filo;
// Visibile nel crate per il banco di prova dello streaming
// (`riproduzione/banco.rs`), che mette una linea finta sotto `DaPari`.
pub(crate) mod flusso;
mod gesti;
mod ipc;
mod offerte;
mod preparazione;
mod segui;
pub mod strada;
mod su_file;
mod voci;

use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use crate::nucleo::{ComeNucleo, Nucleo};
use rymembra_domain::errors::{AppError, ErrorCode};
use rymembra_insieme::messaggi::Diritti;

use crate::errore::{Esito, errore};
use crate::nota;
use filo::{Comune, Posta, Richiesta};

pub(crate) use filo::nome_del_dispositivo;
pub use ipc::{
    AssociazioneIpc, AvvisoIpc, FaseIpc, FidatoIpc, InsiemeNelLettore, InvitoIpc, PersonaIpc,
    ProprietarioIpc, RichiestaIpc, SessioneIpc, SincroniaIpc, StatoInsiemeIpc, VicinoIpc,
};
#[cfg(mobile)]
pub use offerte::senza_aspettare;
pub use strada::{Gesto, Instradato, Regola, Ruolo, VociCreate};

/// Quanto un comando aspetta il filo della sessione.
///
/// Venti secondi: il filo può essere dentro un'apertura del lettore — entrare
/// come host riapre la voce corrente, magari da un disco di rete — e un
/// comando che rinuncia prima direbbe «non riuscito» per una cosa che riesce.
/// Oltre, il filo è fermo davvero, e la finestra merita una risposta.
pub const ATTESA_COMANDO: Duration = Duration::from_secs(20);

/// Quanto [`ferma`] aspetta il filo, al più.
const ATTESA_FERMA: Duration = Duration::from_millis(400);

/// Il corpo dello stato di «Ascolta insieme».
pub struct CorpoInsieme {
    /// Quel che il filo condivide con chi legge senza passare dalla cassetta:
    /// il ruolo (vedi [`ruolo`]), il pannello, il campo del lettore, le
    /// copertine.
    comune: Arc<Comune>,
    /// Il campanello del lettore: [`lettore_cambiato`].
    sveglia: Sender<()>,
    /// La cassetta del filo della sessione.
    posta: Sender<Posta>,
    /// Il capo da cui il filo legge la cassetta, finché non parte.
    cassetta: Mutex<Option<Receiver<Posta>>>,
    /// L'orecchio del campanello del lettore, finché il filo non parte. Lo stato
    /// nasce nel nucleo e il filo con la finestra: qui aspetta chi lo avvia
    /// ([`StatoInsieme::prendi_l_orecchio`]).
    orecchio: Mutex<Option<Receiver<()>>>,
}

crate::nucleo::condiviso! {
    /// Lo stato di «Ascolta insieme»: un handle `Clone` sul [`CorpoInsieme`], perché il nucleo
    /// e Tauri lo possiedono insieme (vedi `nucleo`).
    pub struct StatoInsieme(CorpoInsieme);
}

impl StatoInsieme {
    /// Lo stato, inerte: il filo non parte finché qualcuno non ne prende l'orecchio
    /// ([`StatoInsieme::prendi_l_orecchio`]) e lo passa a [`avvia_filo`].
    #[must_use]
    pub fn nuovo() -> Self {
        let (sveglia, orecchio) = channel();
        let (posta, cassetta) = channel();
        Self::da_corpo(CorpoInsieme {
            comune: Arc::new(Comune::nuovo()),
            sveglia,
            posta,
            cassetta: Mutex::new(Some(cassetta)),
            orecchio: Mutex::new(Some(orecchio)),
        })
    }

    /// L'orecchio con cui far partire il filo, **una volta**: le chiamate dopo la
    /// prima non trovano più niente. Così il filo lo avvia il nucleo sul computer e
    /// la finestra sul telefono, con la stessa funzione (`avvia_il_filo_di_insieme`
    /// in `lib.rs`), anche se lo stato lo ha creato il nucleo prima.
    #[must_use]
    pub fn prendi_l_orecchio(&self) -> Option<Receiver<()>> {
        self.orecchio
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .take()
    }
}

/// Fa partire il filo della sessione.
///
/// Da spento il filo dorme: legge le impostazioni e i fidati, e non apre
/// niente in rete finché l'interruttore non è acceso.
pub fn avvia_filo(app: Nucleo, orecchio: Receiver<()>) {
    let Some(stato) = app.try_state::<StatoInsieme>() else {
        return;
    };
    let Some(cassetta) = stato
        .cassetta
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .take()
    else {
        return;
    };
    let comune = Arc::clone(&stato.comune);
    let posta = stato.posta.clone();
    filo::avvia(app.clone(), comune, posta, cassetta, orecchio);
}

/// Un flusso di «Ascolta insieme» arrivato dal collegamento via internet,
/// da `da`: la rete lo accoglie come una connessione in entrata, se ospita.
/// Senza la rete accesa si chiude. Non aspetta.
pub fn accogli_lontano(app: &Nucleo, da: &str, presa: Box<dyn rymembra_insieme::Presa>) {
    let Some(stato) = app.try_state::<StatoInsieme>() else {
        let _ = presa.shutdown(std::net::Shutdown::Both);
        return;
    };
    // Il filo della sessione parte con la finestra: finché non c'è, nessuno legge la
    // cassetta, e un flusso accolto lì resterebbe aperto per sempre (il nucleo che
    // parte da un servizio non lo avvia, vedi `avvia_il_nucleo`). Si chiude subito,
    // come con la rete spenta: chi vuole sentire insieme riprova.
    if stato
        .cassetta
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .is_some()
    {
        let _ = presa.shutdown(std::net::Shutdown::Both);
        return;
    }
    if let Err(rifiutata) = stato.posta.send(Posta::Accogli {
        presa,
        dove: rymembra_insieme::Dove::Lontano(da.to_owned()),
    }) && let Posta::Accogli { presa, .. } = rifiutata.0
    {
        let _ = presa.shutdown(std::net::Shutdown::Both);
    }
}

/// I PC fidati sono cambiati nella libreria fuori da questo modulo: il
/// collegamento via internet ha scritto in `insieme_pari` la chiave di un
/// dispositivo associato col QR (`lontano::ospite`). Il filo li rilegge. Non
/// aspetta.
pub fn fidati_cambiati(app: &Nucleo) {
    if let Some(stato) = app.try_state::<StatoInsieme>() {
        let _ = stato.posta.send(Posta::Fidati);
    }
}

/// I dispositivi collegati via internet che ospitano una sessione sono
/// cambiati (`lontano::insieme::ospitano`): la scoperta li guarda subito. Non
/// aspetta.
pub fn vicini_cambiati(app: &Nucleo) {
    if let Some(stato) = app.try_state::<StatoInsieme>() {
        let _ = stato.posta.send(Posta::Cerca);
    }
}

/// Rimette la rete com'era all'avvio, se l'interruttore è acceso: si chiama
/// quando un aggiornamento non è riuscito dopo che [`ferma`] l'aveva spenta, e
/// l'applicazione resta viva. Non aspetta.
#[cfg(desktop)]
pub fn riaccendi(app: &impl ComeNucleo) {
    let app = &app.come_nucleo();
    if let Some(stato) = app.try_state::<StatoInsieme>() {
        let _ = stato.posta.send(Posta::Riaccendi);
    }
}

/// Chiude la rete uscendo: si chiama da `spegnimento::spegni`, prima di
/// salvare la coda, e dagli aggiornamenti prima di fermare la musica.
///
/// Chi ospita manda la fine a tutti, chi segue esce; il lettore torna alla
/// coda di questo PC, la rete si ferma. Aspetta al più [`ATTESA_FERMA`] e
/// senza niente in mano: si chiama dal filo principale, e il filo della
/// sessione potrebbe aver bisogno proprio di lui (per mostrare la finestra,
/// per dire) — oltre quel tempo si esce lo stesso. Le impostazioni non si
/// toccano: alla prossima apertura l'interruttore è com'era.
///
/// Ripetibile: la seconda volta trova tutto spento e torna subito.
pub fn ferma(app: &impl ComeNucleo) {
    let app = &app.come_nucleo();
    let Some(stato) = app.try_state::<StatoInsieme>() else {
        return;
    };
    let (risposta, attesa) = channel();
    if stato.posta.send(Posta::Ferma { risposta }).is_err() {
        return;
    }
    let _ = attesa.recv_timeout(ATTESA_FERMA);
}

/// La chiave pubblica di «Ascolta insieme» di questo dispositivo, in testo:
/// la riceve chi si collega col QR (`lontano`), che se ne fida per le
/// sessioni senza il codice a quattro cifre. `None` se il portachiavi non la
/// dà: il collegamento vale lo stesso, e le sessioni chiederanno il codice.
#[must_use]
pub fn chiave_pubblica(dispositivo: &str) -> Option<String> {
    fiducia::identita(&rymembra_oauth::portachiavi::DiSistema, dispositivo)
        .ok()
        .map(|identita| identita.pubblica().in_testo())
}

/// Il ruolo di questo PC, senza lucchetti.
#[must_use]
pub fn ruolo(app: &Nucleo) -> Ruolo {
    filo::ruolo_dal_byte(
        app.try_state::<StatoInsieme>()
            .map_or(0, |stato| stato.comune.ruolo.load(Ordering::Acquire)),
    )
}

/// La strada di un gesto: vedi [`strada`]. Si chiama in testa al corpo del
/// comando, **senza** il lucchetto del lettore in mano.
///
/// Per [`Regola::LocaleConVoci`] i brani di libreria diventano voci della
/// sessione qui, prima che il comando li metta in coda: il comando prosegue
/// con le maniglie al posto degli id. Un brano che sta solo sul dispositivo di
/// un membro lo offre lui, e il gesto aspetta la sua risposta: vedi
/// `offerte`. Per [`Regola::Inoltra`] (fase 2) il
/// gesto diventa una o più azioni per l'host ([`gesti::traduci`]), che il filo
/// della sessione manda: il comando torna subito, senza aspettare l'esito —
/// `pausa` gira sul filo della finestra.
#[must_use]
pub fn instrada(app: &Nucleo, gesto: &Gesto) -> Instradato {
    match strada::regola(ruolo(app), gesto) {
        Regola::Locale => Instradato::Locale,
        Regola::LocaleConVoci => {
            let (ids, suona): (&[i64], Option<usize>) = match gesto {
                Gesto::Suona { ids, da } => (ids, Some(*da)),
                Gesto::Accoda { ids } | Gesto::Dopo { ids } => (ids, None),
                _ => (&[], None),
            };
            match offerte::voci_di_chi_ospita(app, ids, suona) {
                Ok(Some(voci)) => Instradato::ConVoci(voci),
                // Superato mentre aspettava i brani di un membro: il comando
                // torna senza fare niente, come per un gesto fatto altrove.
                Ok(None) => Instradato::Inoltrato,
                Err(err) => Instradato::Rifiutato(err),
            }
        }
        Regola::Inoltra => inoltra(app, gesto),
        Regola::NonConcesso => Instradato::Rifiutato(AppError::new(ErrorCode::InsiemeNonConcesso)),
        Regola::Rifiuta => {
            Instradato::Rifiutato(AppError::new(ErrorCode::InsiemeGestoNonDisponibile {
                gesto: nome_del_gesto(gesto).to_owned(),
            }))
        }
    }
}

/// Chi segue: il gesto tradotto e affidato al filo della sessione.
///
/// Lo specchio si legge qui, senza lucchetti in mano (è la regola di
/// `instrada`), e i brani da aggiungere si descrivono qui:
/// `brani_per_la_sessione` legge il database e il disco, e i comandi che
/// aggiungono girano già in disparte, mentre il filo della sessione deve
/// restare libero per le ancore. Sempre qui si riconoscono i brani di chi
/// ospita fra le righe della libreria unica, con la sua chiave: così un «no»
/// (brani solo di un terzo dispositivo) torna subito alla finestra.
fn inoltra(app: &Nucleo, gesto: &Gesto) -> Instradato {
    let Some(stato) = app.try_state::<StatoInsieme>() else {
        return Instradato::Rifiutato(AppError::new(ErrorCode::InternalAborted {
            what: Some("insieme".to_owned()),
        }));
    };
    // Senza lo specchio (il lettore a metà di un'entrata o di un'uscita) un
    // gesto che nomina una voce non si saprebbe dire per `uid`: vedi
    // `gesti::traduci_senza_specchio`.
    let traduzione = match crate::riproduzione::insieme::istantanea(app) {
        Some(specchio) => gesti::traduci(gesto, &specchio),
        None => gesti::traduci_senza_specchio(gesto),
    };
    match traduzione {
        Err(err) => Instradato::Rifiutato(err),
        Ok(gesti::Traduzione::Azioni(azioni)) => {
            if !azioni.is_empty() {
                let _ = stato.posta.send(Posta::Gesti(azioni));
            }
            Instradato::Inoltrato
        }
        Ok(gesti::Traduzione::Aggiungi { ids, dove, suona }) => {
            let per = *stato
                .comune
                .chi_ospita
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            let chiave = per.map(|chiave| chiave.in_testo());
            match crate::riproduzione::insieme::brani_per_la_sessione(app, &ids, chiave.as_deref())
            {
                // Non è rimasto niente da aggiungere (righe sparite, file che
                // non si leggono): un no, invece di un gesto che non fa niente.
                Ok(brani) if brani.is_empty() => {
                    Instradato::Rifiutato(AppError::new(ErrorCode::LibraryTrackNotFound {
                        track_id: ids.first().copied(),
                    }))
                }
                Ok(brani) => {
                    // Parte solo il brano cliccato: se è lui che manca, gli
                    // altri si aggiungono e basta (vedi `gesti::traduci`). Si
                    // confronta la riga chiesta, non quella che entra: una
                    // riga della libreria unica entra con la copia di qui o
                    // con l'id di chi ospita.
                    let suona =
                        suona && brani.first().map(|(chiesta, _)| *chiesta) == ids.first().copied();
                    let brani = brani.into_iter().map(|(_, brano)| brano).collect();
                    let _ = stato.posta.send(Posta::Aggiungi {
                        brani,
                        dove,
                        suona,
                        per,
                    });
                    Instradato::Inoltrato
                }
                Err(err) => Instradato::Rifiutato(err),
            }
        }
    }
}

/// Il nome stabile di un gesto, per l'errore: senza gli id e le posizioni che
/// porta con sé, che nel diario non servono a nessuno.
#[must_use]
pub const fn nome_del_gesto(gesto: &Gesto) -> &'static str {
    match gesto {
        Gesto::Pausa => "pausa",
        Gesto::Riprendi => "riprendi",
        Gesto::Alterna => "alterna",
        Gesto::Prossimo => "prossimo",
        Gesto::Precedente => "precedente",
        Gesto::VaiA { .. } => "vaiA",
        Gesto::Suona { .. } => "suona",
        Gesto::Radio => "radio",
        Gesto::Accoda { .. } => "accoda",
        Gesto::Dopo { .. } => "dopo",
        Gesto::CodaVai { .. } => "codaVai",
        Gesto::CodaTogli { .. } => "codaTogli",
        Gesto::CodaRiordina { .. } => "codaRiordina",
        Gesto::CodaSvuota => "codaSvuota",
        Gesto::CodaRipristina => "codaRipristina",
        Gesto::Shuffle => "shuffle",
        Gesto::Ripeti => "ripeti",
        Gesto::Autoplay => "autoplay",
        Gesto::Timer => "timer",
    }
}

/// Chi ospita: la coda, la voce corrente o la pausa sono cambiate, e gli altri
/// vanno avvisati. Non blocca: suona il campanello del filo della sessione.
pub fn lettore_cambiato(app: &Nucleo) {
    if let Some(stato) = app.try_state::<StatoInsieme>()
        && stato.comune.ruolo.load(Ordering::Acquire) == filo::ruolo_in_byte(Ruolo::Host)
    {
        let _ = stato.sveglia.send(());
    }
}

/// L'uscita audio di questo PC è cambiata: chi segue rimette il regolatore da
/// capo, perché la deriva che aveva imparato era di quell'altra scheda. Non
/// blocca. Vedi `richieste-sessione.md`: la chiama il lettore dove l'uscita
/// cambia davvero.
pub fn uscita_cambiata(app: &Nucleo) {
    if let Some(stato) = app.try_state::<StatoInsieme>() {
        let _ = stato.posta.send(Posta::UscitaCambiata);
    }
}

/// I byte di una copertina di sessione, per il protocollo `rymembra-cover`.
/// Solo le chiavi `insieme-<uid>`, e solo da chi segue: sono in memoria, mai
/// nell'archivio delle copertine. Per chi vuole un file — le schede del
/// sistema — c'è [`copertina_su_file`].
#[must_use]
pub fn copertina(app: &impl ComeNucleo, chiave: &str) -> Option<Arc<[u8]>> {
    let app = &app.come_nucleo();
    voci::uid_della_chiave(chiave)?;
    let stato = app.try_state::<StatoInsieme>()?;
    stato
        .comune
        .copertine
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .byte(chiave)
}

/// È la chiave di una copertina di sessione (`insieme-<uid>`)? Le schede del
/// sistema la guardano **prima** dello store della libreria, dove una chiave così
/// non è un'impronta e il percorso verrebbe sbagliato.
#[must_use]
pub fn e_una_chiave_di_sessione(chiave: &str) -> bool {
    voci::uid_della_chiave(chiave).is_some()
}

/// La copertina di una chiave `insieme-<uid>` **come file**, per le schede del
/// sistema che non parlano `rymembra-cover`: Android Auto, la notifica, la
/// schermata di blocco, le SMTC di Windows. Vedi [`su_file`].
///
/// I byte stanno in memoria, e la prima volta si scrivono nella cartella
/// riservata della cache delle copertine lontane; le volte dopo c'è già. `None`
/// se la chiave non è di sessione, se i byte non sono ancora arrivati (la voce
/// resta senza copertina finché non arrivano, e quando arrivano la finestra si
/// ridisegna da sola), se la sessione è finita, o se il disco non risponde —
/// e allora lo si scrive nel diario, una volta.
///
/// Non aspetta la rete e non prende il lucchetto del lettore: chi la chiama può
/// avere in mano quello dei controlli multimediali. Il lucchetto delle copertine
/// si prende solo per leggere, mai per scrivere il file: l'handler di
/// `rymembra-cover` lo prende sul filo della finestra, e un disco lento non
/// deve tenerlo fermo.
#[must_use]
pub fn copertina_su_file(app: &impl ComeNucleo, chiave: &str) -> Option<PathBuf> {
    let app = &app.come_nucleo();
    voci::uid_della_chiave(chiave)?;
    let stato = app.try_state::<StatoInsieme>()?;
    let cache = crate::lontano::sfoglia::cartella_copertine(app)?;
    let (gettone, byte) = {
        let copertine = stato
            .comune
            .copertine
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        (copertine.gettone(chiave)?, copertine.byte(chiave)?)
    };
    let file = match su_file::scrivi_se_manca(&cache, &gettone, &byte) {
        Ok(file) => {
            SCRITTURA_FALLITA.store(false, Ordering::Relaxed);
            file
        }
        Err(err) => {
            // Una volta sola: la scheda si ricompone a ogni stato del lettore, e
            // un disco pieno scriverebbe la stessa riga a ogni colpo.
            if !SCRITTURA_FALLITA.swap(true, Ordering::Relaxed) {
                nota!(
                    "[insieme] la copertina di sessione non si scrive su file: {}",
                    err.kind()
                );
            }
            return None;
        }
    };
    // La sessione può essere finita mentre si scriveva (`esci_dal_lettore` toglie
    // le copertine sotto il lucchetto, e la cartella subito dopo): allora il file
    // appena scritto è un avanzo, e se ne va. Se invece la voce è uscita dalla
    // coda ma un'altra usa ancora quella copertina, il gettone c'è e il file resta.
    let ancora = stato
        .comune
        .copertine
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .ha(&gettone);
    if !ancora {
        let _ = std::fs::remove_file(&file);
        return None;
    }
    Some(file)
}

/// L'ultima scrittura di [`copertina_su_file`] è fallita, e si è già detto.
static SCRITTURA_FALLITA: AtomicBool = AtomicBool::new(false);

/// Lo stesso file come lo chiede Android (`lontane/<64 zeri>/<nome>.jpg`), dal
/// percorso di [`copertina_su_file`]. Solo sul telefono.
#[cfg(mobile)]
#[must_use]
pub fn percorso_per_android(file: &std::path::Path) -> Option<String> {
    su_file::per_android(file)
}

/// Il campo `insieme` di `StatoRiproduzione`: una fotografia che il filo
/// della sessione tiene aggiornata. Nessun lucchetto del lettore: lo si legge
/// col suo in mano.
#[must_use]
pub fn nel_lettore(app: &Nucleo) -> Option<InsiemeNelLettore> {
    app.try_state::<StatoInsieme>()?
        .comune
        .nel_lettore
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .clone()
}

/// Un comando al filo della sessione, e la sua risposta.
fn chiedi(app: &Nucleo, richiesta: Richiesta) -> Result<(), AppError> {
    let fermo = || {
        AppError::new(ErrorCode::InternalAborted {
            what: Some("insieme".to_owned()),
        })
    };
    let stato = app.try_state::<StatoInsieme>().ok_or_else(fermo)?;
    let (risposta, attesa) = channel();
    stato
        .posta
        .send(Posta::Comando {
            richiesta,
            risposta,
        })
        .map_err(|_| fermo())?;
    attesa
        .recv_timeout(ATTESA_COMANDO)
        .map_err(|_| fermo())?
        .map_err(senza_causa_di_rete)
}

/// Un errore della sessione senza la sua causa: `errore()` la scrive nel
/// diario, e la causa di un guasto di rete può contenere un indirizzo. Il
/// codice basta alla finestra per la frase, e al diario per capire. Fa
/// eccezione `identitaPersa`, la cui causa la scrive `fiducia` e dice soltanto
/// quale delle tre strade è mancata.
fn senza_causa_di_rete(err: AppError) -> AppError {
    let kind = err.code().kind();
    if kind.domain() == rymembra_domain::errors::Domain::Insieme
        && kind != rymembra_domain::errors::ErrorCodeKind::InsiemeIdentitaPersa
    {
        AppError::new(err.code().clone())
    } else {
        err
    }
}

/// Il pannello com'è adesso nella vetrina.
fn vetrina(app: &Nucleo) -> StatoInsiemeIpc {
    app.try_state::<StatoInsieme>()
        .map_or_else(filo::vetrina_spenta, |stato| {
            stato
                .comune
                .vetrina
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .clone()
        })
}

/// Un comando che risponde col pannello aggiornato.
fn e_poi_il_pannello(app: &Nucleo, richiesta: Richiesta) -> Esito<StatoInsiemeIpc> {
    chiedi(app, richiesta).map_err(errore)?;
    Ok(vetrina(app))
}

/// Un comando della sessione, sul pool bloccante.
///
/// Quasi tutti aspettano la risposta del filo della sessione, fino ai venti
/// secondi di `ATTESA_COMANDO`: un `#[tauri::command(async)]` su una `fn`
/// sincrona lo farebbe su un worker del runtime, uno per processore e prestati
/// a **tutti** i comandi asincroni — pochi clic con una sessione lenta
/// fermavano la libreria e la ricerca. Il pool bloccante esiste per questo:
/// vedi [`crate::disparte`].
async fn in_sessione<T: Send + 'static>(
    lavoro: impl FnOnce() -> Esito<T> + Send + 'static,
) -> Esito<T> {
    crate::disparte::in_disparte("insieme", lavoro)
        .await
        .map_err(errore)?
}

/// La rete di casa prima del gesto che ne ha bisogno: su Android 17 la si
/// chiede adesso, se manca. Altrove passa sempre. Vedi
/// `crate::telefono::rete_locale_o_chiedila`.
fn con_la_rete_di_casa() -> Esito<()> {
    crate::telefono::rete_locale_o_chiedila().map_err(errore)
}

/// Il pannello, adesso.
#[tauri::command]
pub async fn insieme_stato(app: Nucleo) -> Esito<StatoInsiemeIpc> {
    // Legge la vetrina sotto un `Mutex`: sul pool anche lui, come `lontano_stato`
    // — un comando sincrono che «legge solo un lucchetto» è la forma di quello
    // che fermò la pagina del telefono (vedi `disparte.rs`).
    in_sessione(move || Ok(vetrina(&app))).await
}

/// Accende o spegne «Ascolta insieme».
#[tauri::command]
pub async fn insieme_attiva(app: Nucleo, attivo: bool) -> Esito<StatoInsiemeIpc> {
    in_sessione(move || {
        if attivo {
            con_la_rete_di_casa()?;
        }
        let pannello = e_poi_il_pannello(&app, Richiesta::Attiva(attivo))?;
        // I dispositivi collegati via internet lo sanno adesso.
        crate::lontano::presenza_cambiata(&app);
        Ok(pannello)
    })
    .await
}

/// Cambia il nome di questo PC.
#[tauri::command]
pub async fn insieme_nome(app: Nucleo, nome: String) -> Esito<StatoInsiemeIpc> {
    in_sessione(move || e_poi_il_pannello(&app, Richiesta::Nome(nome))).await
}

/// Il dialogo sul firewall è stato visto.
#[tauri::command]
pub async fn insieme_firewall_visto(app: Nucleo) -> Esito<()> {
    in_sessione(move || chiedi(&app, Richiesta::FirewallVisto).map_err(errore)).await
}

/// Comincia a ospitare una sessione.
#[tauri::command]
pub async fn insieme_ospita(app: Nucleo) -> Esito<StatoInsiemeIpc> {
    in_sessione(move || {
        con_la_rete_di_casa()?;
        e_poi_il_pannello(&app, Richiesta::Ospita)
    })
    .await
}

/// Chi ospita: termina la sessione per tutti.
#[tauri::command]
pub async fn insieme_termina(app: Nucleo) -> Esito<StatoInsiemeIpc> {
    in_sessione(move || e_poi_il_pannello(&app, Richiesta::Termina)).await
}

/// Chi segue: esce dalla sessione.
#[tauri::command]
pub async fn insieme_esci(app: Nucleo) -> Esito<StatoInsiemeIpc> {
    in_sessione(move || e_poi_il_pannello(&app, Richiesta::Esci)).await
}

/// Un giro di scoperta adesso: il pannello si è appena aperto. Non aspetta:
/// le risposte arrivano col prossimo `insieme:stato`.
#[tauri::command]
pub fn insieme_cerca(app: Nucleo) -> Esito<()> {
    if let Some(stato) = app.try_state::<StatoInsieme>() {
        let _ = stato.posta.send(Posta::Cerca);
    }
    Ok(())
}

/// Comincia l'associazione con un PC visto in rete.
#[tauri::command]
pub async fn insieme_associa(app: Nucleo, vicino: String) -> Esito<()> {
    in_sessione(move || {
        con_la_rete_di_casa()?;
        chiedi(&app, Richiesta::Associa(vicino)).map_err(errore)
    })
    .await
}

/// La risposta al codice di quattro cifre.
#[tauri::command]
pub async fn insieme_codice(app: Nucleo, associazione: u64, uguale: bool) -> Esito<()> {
    in_sessione(move || {
        chiedi(
            &app,
            Richiesta::Codice {
                associazione,
                uguale,
            },
        )
        .map_err(errore)
    })
    .await
}

/// Chi ospita: invita un PC associato e collegato, con quel che potrà fare.
#[tauri::command]
pub async fn insieme_invita(app: Nucleo, pari: i64, diritti: Diritti) -> Esito<()> {
    in_sessione(move || chiedi(&app, Richiesta::Invita { pari, diritti }).map_err(errore)).await
}

/// La risposta a un invito.
#[tauri::command]
pub async fn insieme_rispondi(app: Nucleo, invito: u64, accetta: bool) -> Esito<()> {
    in_sessione(move || {
        if accetta {
            con_la_rete_di_casa()?;
        }
        chiedi(&app, Richiesta::Rispondi { invito, accetta }).map_err(errore)
    })
    .await
}

/// Chiede a un PC associato che ospita di entrare nella sua sessione.
#[tauri::command]
pub async fn insieme_chiedi(app: Nucleo, pari: i64) -> Esito<()> {
    in_sessione(move || {
        con_la_rete_di_casa()?;
        chiedi(&app, Richiesta::Chiedi(pari)).map_err(errore)
    })
    .await
}

/// Chi ospita: la risposta a una richiesta d'ingresso, con quel che potrà
/// fare chi entra. Per un no, `diritti` non conta.
#[tauri::command]
pub async fn insieme_ammetti(
    app: Nucleo,
    richiesta: u64,
    accetta: bool,
    diritti: Diritti,
) -> Esito<()> {
    in_sessione(move || {
        chiedi(
            &app,
            Richiesta::Ammetti {
                richiesta,
                accetta,
                diritti,
            },
        )
        .map_err(errore)
    })
    .await
}

/// Chi ospita: toglie un membro dalla sessione.
#[tauri::command]
pub async fn insieme_allontana(app: Nucleo, membro: u32) -> Esito<()> {
    in_sessione(move || chiedi(&app, Richiesta::Allontana(membro)).map_err(errore)).await
}

/// Chi ospita: cambia che cosa può fare un membro.
#[tauri::command]
pub async fn insieme_concedi(app: Nucleo, membro: u32, diritti: Diritti) -> Esito<()> {
    in_sessione(move || chiedi(&app, Richiesta::Concedi { membro, diritti }).map_err(errore)).await
}

/// Rinomina un PC associato, per questo PC.
#[tauri::command]
pub async fn insieme_pari_rinomina(app: Nucleo, id: i64, nome: String) -> Esito<StatoInsiemeIpc> {
    in_sessione(move || e_poi_il_pannello(&app, Richiesta::Rinomina { id, nome })).await
}

/// Dimentica un PC associato: la prossima volta si riassocia.
#[tauri::command]
pub async fn insieme_pari_dimentica(app: Nucleo, id: i64) -> Esito<StatoInsiemeIpc> {
    in_sessione(move || e_poi_il_pannello(&app, Richiesta::Dimentica(id))).await
}

/// Blocca o sblocca un PC associato.
#[tauri::command]
pub async fn insieme_pari_blocca(app: Nucleo, id: i64, bloccato: bool) -> Esito<StatoInsiemeIpc> {
    in_sessione(move || e_poi_il_pannello(&app, Richiesta::Blocca { id, bloccato })).await
}

/// Gli indirizzi scritti a mano, `ip:porta`.
#[tauri::command]
pub async fn insieme_indirizzi(app: Nucleo, indirizzi: Vec<String>) -> Esito<StatoInsiemeIpc> {
    in_sessione(move || e_poi_il_pannello(&app, Richiesta::Indirizzi(indirizzi))).await
}

/// Accende o spegne la voce di calibrazione: clic identici su tutti i PC della
/// sessione, nel percorso di sincronia normale.
#[tauri::command]
pub async fn insieme_calibra(app: Nucleo, attiva: bool) -> Esito<()> {
    in_sessione(move || chiedi(&app, Richiesta::Calibra(attiva)).map_err(errore)).await
}

#[cfg(test)]
mod prove {
    use super::*;

    /// Un flusso che arriva dal collegamento mentre il filo della sessione non è
    /// partito — il nucleo che parte da un servizio, prima della finestra — si
    /// chiude subito: nessuno legge la cassetta, e resterebbe aperto per sempre.
    #[test]
    fn un_flusso_accolto_senza_il_filo_si_chiude_invece_di_aspettare() {
        let sorgente = include_str!("mod.rs");
        let da = sorgente
            .find("pub fn accogli_lontano(")
            .expect("accogli_lontano");
        let corpo = &sorgente[da..];
        let corpo = &corpo[..corpo
            .find(
                "
}
",
            )
            .unwrap_or(corpo.len())];
        let controllo = corpo.find(".cassetta");
        let invio = corpo.find("stato.posta.send(");
        assert!(
            controllo.is_some() && controllo < invio,
            "il flusso si accoda prima di sapere se il filo c'è"
        );
        assert!(
            corpo.matches("shutdown(std::net::Shutdown::Both)").count() >= 3,
            "ogni strada che non accoda chiude la presa"
        );
    }

    /// Il file di una copertina di sessione non si scrive sotto il lucchetto
    /// delle copertine (l'handler di `rymembra-cover` lo prende sul filo della
    /// finestra), e a scrittura finita si controlla che la sessione sia ancora
    /// quella: se è finita, l'avanzo si toglie.
    #[test]
    fn la_copertina_su_file_si_scrive_a_lucchetto_lasciato_e_poi_si_ricontrolla() {
        let sorgente = include_str!("mod.rs");
        let sorgente = sorgente
            .split("\n#[cfg(test)]\nmod prove")
            .next()
            .unwrap_or(sorgente);
        let da = sorgente
            .find("pub fn copertina_su_file(")
            .expect("copertina_su_file");
        let corpo = &sorgente[da..];
        let corpo = &corpo[..corpo.find("\n}\n").unwrap_or(corpo.len())];
        let lettura = corpo.find("(copertine.gettone(chiave)?, copertine.byte(chiave)?)");
        let scrittura = corpo.find("su_file::scrivi_se_manca(");
        let ricontrollo = corpo.find(".ha(&gettone)");
        let via = corpo.find("std::fs::remove_file(&file)");
        assert!(
            lettura < scrittura && scrittura < ricontrollo && ricontrollo < via,
            "lettura, scrittura, ricontrollo, rimozione dell'avanzo, in quest'ordine"
        );
        assert!(lettura.is_some() && via.is_some());
        // Il lucchetto della lettura sta in un blocco suo, chiuso prima di scrivere.
        assert!(corpo.contains("let (gettone, byte) = {"));
        let chiusura = corpo
            .find("};\n    let file = match su_file::scrivi_se_manca(")
            .expect("il blocco della lettura si chiude prima di scrivere");
        assert!(lettura < Some(chiusura) && Some(chiusura) < scrittura);
        // Il ricontrollo è la domanda e basta, senza ripieghi: `.ha(..)` dice se
        // qualche voce usa ancora quel gettone, e `!ancora` toglie l'avanzo.
        assert!(
            corpo.contains(".ha(&gettone);\n    if !ancora {\n        let _ = std::fs::remove_file(&file);\n        return None;"),
            "il ricontrollo non è più «ancora = ha(gettone); se no, via»"
        );
    }

    #[test]
    fn il_nome_del_gesto_non_porta_id_ne_posizioni() {
        let gesto = Gesto::Suona {
            ids: vec![12_345],
            da: 7,
        };
        assert_eq!(nome_del_gesto(&gesto), "suona");
        assert!(
            !nome_del_gesto(&Gesto::CodaTogli {
                indici: vec![99],
                attesi: Vec::new()
            })
            .contains("99")
        );
    }
}
