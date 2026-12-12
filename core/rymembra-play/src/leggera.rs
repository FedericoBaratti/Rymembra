//! La copia leggera di un brano: Ogg Opus a 160 kbit/s, o a un altro dei
//! [`BITRATI_KBPS`] che si sceglie in «Qualità in streaming», per il telefono
//! che lo chiede al PC da lontano.
//!
//! # Perché
//!
//! Perché fuori di casa il telefono arriva al PC attraverso il ripetitore
//! pubblico, che porta più o meno un megabit al secondo — e un FLAC da CD ne
//! pesa altrettanto. Il brano suona a scatti, e non per colpa del telefono né
//! del PC: il filo è largo quanto il file, e ogni ritardo della rete diventa un
//! buco. La copia leggera pesa un sesto, lascia al collegamento il margine per
//! i ritardi e per stare avanti a quel che si sente, e in cuffia sul telefono
//! non si distingue dall'originale.
//!
//! Questo modulo fa solo la copia. Chi decide quando servirla, dove tenerla e
//! come consegnarne i pezzi è il server del PC: qui si scrive un flusso Ogg in
//! un `Write` qualunque, e basta.
//!
//! # Perché Opus, e perché così
//!
//! Perché il telefono lo decodifica già, con la stessa catena di ogni altro
//! formato — `decodifica/opus.rs` — e perché il codificatore è lo stesso
//! crate da cui viene il decodificatore: `opus-pure`, Rust, già nel grafo.
//! Nessuna dipendenza nuova, niente C da compilare per Android.
//!
//! Le scelte, ciascuna nella sua costante:
//!
//! - [`BITRATE_BPS`]: 160 kbit/s per due canali, sopra la soglia a cui Opus,
//!   per quasi tutta la musica, smette di sentirsi;
//! - VBR **vincolato**, quello di serie: il collegamento è stretto, e conta il
//!   picco più della media. Un VBR libero darebbe a un passaggio difficile il
//!   doppio dei bit, proprio dove il filo non li ha;
//! - [`Signal::Music`] imposto, e non lasciato all'analisi: una
//!   presentazione parlata all'inizio di un disco dal vivo non deve far
//!   scegliere al codificatore la strada della voce;
//! - fotogrammi da 20 ms ([`FOTOGRAMMA`]), quelli di sempre: più lunghi
//!   risparmiano poco a questo bitrate, più corti costano bit;
//! - [`COMPLESSITA`]: la ragione della scelta, con le misure, sta lì.
//!
//! # Gapless, esatto
//!
//! La copia ha **esattamente** i campioni dell'originale a 48 kHz: né uno in
//! più né uno in meno. È ciò che tiene d'accordo il cursore, la durata del
//! catalogo e le giunture di un album senza stacchi quando il telefono suona
//! la copia al posto del file. Servono tre cose, e nessuna viene da sé (RFC
//! 7845 § 4):
//!
//! 1. il **pre-skip** è il ritardo vero di questo codificatore
//!    ([`OpusHead::for_encoder`]), non la costante convenzionale;
//! 2. quel ritardo trattiene in fondo gli ultimi campioni del brano: per farli
//!    uscire si codifica altrettanto silenzio, arrotondato al fotogramma
//!    intero, perché Opus fotogrammi a metà non ne ha;
//! 3. quel silenzio però si decodificherebbe come audio: l'ultima pagina
//!    dichiara la posizione `pre-skip + campioni` e nient'altro, e chi legge
//!    taglia lì. L'ultimo pacchetto porta la differenza
//!    ([`OggOpusWriter::write_packet_with_duration`]).
//!
//! # Cosa non c'è dentro
//!
//! - **Il guadagno.** Il campo `output_gain` dell'`OpusHead` resta a zero, e
//!   chi lo cambia guardi prima `decodifica/opus.rs`: RFC 7845 obbliga il
//!   lettore ad applicarlo, e il nostro lo applica. Il ReplayGain del brano
//!   arriva al motore del telefono dal catalogo, come per il file vero:
//!   scriverlo anche qui vorrebbe dire applicarlo due volte. Per la stessa
//!   ragione la [`Sorgente`] si decodifica senza correzioni — il decodificatore
//!   non legge `replaygain_db`, lo legge il motore.
//! - **I tag.** Solo il nome del codificatore, [`VENDOR`]. Il file esce dal PC
//!   e passa per un ripetitore pubblico, e il telefono ha già il catalogo: un
//!   titolo scritto qui non servirebbe a nessuno e direbbe a chi guarda che
//!   cosa si ascolta.
//! - **I canali.** Il decodificatore consegna sempre due canali a 48 kHz: un
//!   mono esce su tutti e due — e Opus, che codifica la somma e la
//!   differenza, non spende quasi niente sulla seconda — un 5.1 esce già
//!   ripiegato in stereo, come lo si sentirebbe dal PC.
//!
//! # Sempre gli stessi byte
//!
//! Lo stesso brano dà lo stesso file, byte per byte: il numero di serie Ogg è
//! derivato dalle intestazioni e non estratto a sorte, e niente di quel che si
//! scrive dipende dall'ora. È ciò che permette al server di tenere la copia
//! sotto un nome stabile — il brano e [`VERSIONE`] — e di consegnarne i pezzi
//! in giorni diversi sapendo che combaciano.
//!
//! Un limite, dichiarato: **sullo stesso PC**. `opus-pure` e il ricampionatore
//! scelgono le istruzioni vettoriali (AVX, AVX2, FMA) quando il programma
//! parte, secondo il processore, e due strade diverse arrotondano diversamente
//! l'ultimo bit di qualche numero. Due PC con processori diversi possono dare
//! byte diversi, entrambi giusti. La copia sta sul disco del PC che l'ha fatta,
//! e per quello basta.
//!
//! # Smettere
//!
//! `fermo` si guarda prima di ogni blocco decodificato e prima di ogni
//! fotogramma codificato: una lettura d'atomica ogni 20 ms di musica è niente
//! accanto a quel che costa codificarli, e così lo stop arriva entro un
//! fotogramma. Interrotta o fallita, la copia è a metà, e chi chiama la deve
//! buttare: per non lasciargli un dubbio, da quel momento l'uscita rifiuta
//! ogni byte, e la pagina di fine flusso — quella che lo scrittore Ogg
//! aggiungerebbe da sé chiudendosi — non arriva. Un file troncato non sembra
//! mai finito.

use std::io::Write;
use std::sync::atomic::{AtomicBool, Ordering};

use opus_pure::{
    Application, MAX_PACKET_BYTES, OggOpusWriter, OpusEncoder, OpusHead, OpusTags, Signal,
};
use rymembra_domain::errors::{AppError, ErrorCode};

use crate::decodifica::{Decodificatore, Sorgente};

/// La versione della copia, come la ricorda chi la conserva.
///
/// Si alza quando cambia qualcosa che sposta i byte — una delle costanti qui
/// sotto, la catena di decodifica, la versione di `opus-pure` — e allora le
/// copie vecchie vanno rifatte: una copia della versione prima non è sbagliata,
/// ma non è più quella che questo codice scriverebbe.
pub const VERSIONE: u32 = 1;

/// La frequenza della copia: quella interna di Opus, e quella a cui il
/// decodificatore consegna. Nessun ricampionamento dentro il codificatore.
pub const FREQUENZA: u32 = 48_000;

/// I canali della copia. Vedi «Cosa non c'è dentro» in testa al modulo.
pub const CANALI: u16 = 2;

/// Il bitrate di riferimento, per tutti e due i canali insieme.
///
/// 160 kbit/s: sopra la soglia a cui Opus, per quasi tutta la musica, non si
/// distingue dall'originale, e un sesto del megabit al secondo di un FLAC da
/// CD. Su un ripetitore che porta più o meno un megabit resta il margine per i
/// ritardi della rete e per stare avanti a quel che si sente.
pub const BITRATE_BPS: i32 = 160_000;

/// I bitrate a cui si fanno le copie, in kbit/s per tutti e due i canali: i
/// livelli «Bassa», «Normale», «Alta» e «Altissima» di chi ascolta (dalla
/// 3.3.1). Il 160 è [`BITRATE_BPS`], quello di prima.
pub const BITRATI_KBPS: [u32; 4] = [64, 96, 160, 256];

/// Il bitrate di [`BITRATI_KBPS`] più vicino a `kbps`, in bit/s: chi chiede un
/// numero che non è un livello riceve il livello più vicino, a parità il più
/// basso.
#[must_use]
pub fn bitrate_ammesso(kbps: u32) -> i32 {
    let vicino = BITRATI_KBPS
        .iter()
        .copied()
        .min_by_key(|ammesso| ammesso.abs_diff(kbps))
        .unwrap_or(160);
    i32::try_from(vicino.saturating_mul(1000)).unwrap_or(BITRATE_BPS)
}

/// Quanto lavoro concedere al codificatore, da 0 a 10: il 9, quello di serie.
///
/// # Perché il 9
///
/// Perché a questo bitrate, in `opus-pure` 0.2.1, sopra l'8 non cambia più
/// niente. Le soglie della codifica CELT — l'unica che si usa a 160 kbit/s —
/// si fermano lì: l'analisi del contenuto dal 7; la scelta per tentativi
/// dell'angolo fra i due canali (la «theta RDO») e la seconda trasformata sui
/// transienti dall'8. Misurato su quattro minuti di musica sintetica
/// (`misura_la_velocita`, qui sotto): 8, 9 e 10 scrivono **gli stessi byte**,
/// nello stesso tempo. Il 10 non compra niente; il 9 è quello di serie, e il
/// giorno che una versione nuova desse un senso al 10 si rimisura — e si alza
/// [`VERSIONE`] comunque.
///
/// Scendere non vale la pena: il 5 toglie quelle tre cose per un decimo del
/// tempo di codifica, cioè un decimo di secondo su un brano da quattro minuti.
///
/// Le misure, quattro minuti di musica su un Ryzen 5 220:
///
/// | | codifica sola | copia intera da un WAV a 44,1 kHz |
/// |---|---|---|
/// | rilascio, complessità 9 | 1,2 s (190× il tempo reale) | 1,7 s (140×) |
/// | rilascio, complessità 5 | 1,1 s (215×) | 1,7 s (145×) |
/// | sviluppo, complessità 9 | 1,4 s (170×) | 12 s (20×) |
///
/// Nel profilo di sviluppo la copia è lenta per la decodifica, non per Opus:
/// lì le dipendenze sono ottimizzate e il codice di Rymembra no, e la
/// decodifica con il ricampionamento da sola fa 11 s, contro 0,4 in rilascio.
pub const COMPLESSITA: i32 = 9;

/// I campioni per canale di un fotogramma: 20 ms a 48 kHz.
pub const FOTOGRAMMA: usize = 960;

/// [`FOTOGRAMMA`] nell'unità della posizione Ogg, che conta campioni a 48 kHz
/// come un `u64`: lo stesso numero.
const FOTOGRAMMA_48K: u64 = 960;

/// I campioni interlacciati di un fotogramma: due canali.
const CAMPIONI_PER_FOTOGRAMMA: usize = 2 * FOTOGRAMMA;

/// Il nome del codificatore, l'unica cosa scritta nell'`OpusTags`.
pub const VENDOR: &str = "Rymembra";

/// Com'è andata una copia.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Trascritta {
    /// I campioni per canale a 48 kHz che la copia suona, pre-skip escluso: gli
    /// stessi che il decodificatore ha consegnato dall'originale. Diviso per
    /// 48 000 è la durata, in secondi.
    pub campioni_48k: u64,
    /// I byte scritti nell'uscita, intestazioni comprese: la lunghezza del
    /// file.
    pub byte: u64,
}

/// Fa la copia leggera di un brano, dall'inizio alla fine, e la scrive in
/// `uscita` come flusso Ogg Opus completo.
///
/// `uscita` si prende per valore: chi vuole riaverla dopo passa `&mut` del
/// suo scrittore. Le pagine escono a pezzi di qualche kilobyte, scritte
/// intere: un `BufWriter` attorno non serve.
///
/// # Errori
///
/// - `internal.aborted` se `fermo` si alza: non è un guasto del brano, e chi
///   lo riceve non deve segnare niente;
/// - quelli del decodificatore, **inalterati**, come per
///   [`crate::intensita::misura`]: un file rotto e una cartella di rete
///   caduta devono restare distinguibili;
/// - `fs.diskFull` o `fs.writeFailed` se `uscita` rifiuta i byte. Il percorso
///   in `fs.writeFailed` è vuoto: lo conosce chi chiama, non questo modulo;
/// - `internal.unexpected` se il codificatore fallisce, che su campioni veri
///   non capita.
///
/// Con un errore qualunque quel che è stato scritto è una copia a metà, e va
/// buttato. Se l'errore arriva a copia avviata l'uscita viene anche sigillata,
/// e la pagina di fine flusso non c'è: vedi «Smettere» in testa al modulo.
pub fn trascodifica<W: Write>(
    sorgente: Sorgente,
    uscita: W,
    fermo: &AtomicBool,
    bitrate_bps: i32,
) -> Result<Trascritta, AppError> {
    trascodifica_con(sorgente, uscita, fermo, COMPLESSITA, bitrate_bps)
}

/// [`trascodifica`] con la complessità data: la usa la misura della velocità
/// per confrontarne più d'una sullo stesso brano.
fn trascodifica_con<W: Write>(
    sorgente: Sorgente,
    uscita: W,
    fermo: &AtomicBool,
    complessita: i32,
    bitrate_bps: i32,
) -> Result<Trascritta, AppError> {
    // Prima di aprire, che su una cartella di rete è già una lettura.
    if fermo.load(Ordering::Relaxed) {
        return Err(interrotta());
    }
    let mut decodificatore = Decodificatore::apri(sorgente, FREQUENZA, CANALI)?;

    let mut codificatore =
        OpusEncoder::new(48_000, usize::from(CANALI), Application::Audio).map_err(guasto_opus)?;
    codificatore.bitrate_bps = bitrate_bps;
    codificatore.complexity = complessita;
    codificatore.signal_type = Some(Signal::Music);

    let mut testa = OpusHead::for_encoder(&codificatore, FREQUENZA);
    // Già zero di serie: scritto lo stesso, perché è una decisione e non un
    // caso. Vedi «Cosa non c'è dentro» in testa al modulo.
    testa.output_gain_q8 = 0;
    let pre_skip = testa.pre_skip;
    let etichette = OpusTags {
        vendor: VENDOR.to_owned(),
        comments: Vec::new(),
    };

    let mut scrittore =
        OggOpusWriter::with_tags(Contata::new(uscita), testa, etichette).map_err(guasto_opus)?;
    match codifica(
        &mut decodificatore,
        &mut codificatore,
        &mut scrittore,
        fermo,
        pre_skip,
    ) {
        Ok(campioni_48k) => {
            let contata = scrittore.finish().map_err(guasto_opus)?;
            Ok(Trascritta {
                campioni_48k,
                byte: contata.byte,
            })
        }
        Err(err) => {
            // Lo scrittore, buttato, chiuderebbe il flusso da sé con la pagina
            // di fine: l'uscita sigillata la rifiuta. Vedi «Smettere».
            if let Some(contata) = scrittore.get_mut() {
                contata.sigillata = true;
            }
            Err(err)
        }
    }
}

/// Il giro: decodifica, raccoglie i fotogrammi, li codifica e li scrive, poi
/// chiude il brano esatto. Restituisce i campioni per canale del brano.
fn codifica<W: Write>(
    decodificatore: &mut Decodificatore,
    codificatore: &mut OpusEncoder,
    scrittore: &mut OggOpusWriter<W>,
    fermo: &AtomicBool,
    pre_skip: u16,
) -> Result<u64, AppError> {
    let mut blocco: Vec<f32> = Vec::with_capacity(8192);
    // Il fotogramma che si sta riempiendo: i blocchi del decodificatore non
    // sono lunghi un numero intero di fotogrammi.
    let mut fotogramma: Vec<f32> = Vec::with_capacity(CAMPIONI_PER_FOTOGRAMMA);
    let mut pacchetto = vec![0_u8; MAX_PACKET_BYTES];
    // Campioni interlacciati ricevuti, e campioni per canale già scritti.
    let mut ricevuti: u64 = 0;
    let mut scritti: u64 = 0;

    loop {
        if fermo.load(Ordering::Relaxed) {
            return Err(interrotta());
        }
        // `prossimo`, e non `prossimo_lasciando_la_coda`: alla fine consegna
        // anche la coda del ricampionatore, gli ultimi millisecondi del brano.
        if !decodificatore.prossimo(&mut blocco)? {
            break;
        }
        ricevuti = ricevuti.saturating_add(u64::try_from(blocco.len()).unwrap_or(u64::MAX));
        let mut resto = blocco.as_slice();
        while !resto.is_empty() {
            let manca = CAMPIONI_PER_FOTOGRAMMA.saturating_sub(fotogramma.len());
            let (presi, dopo) = resto.split_at(manca.min(resto.len()));
            fotogramma.extend_from_slice(presi);
            resto = dopo;
            if fotogramma.len() == CAMPIONI_PER_FOTOGRAMMA {
                if fermo.load(Ordering::Relaxed) {
                    return Err(interrotta());
                }
                let n = codificatore
                    .encode(&fotogramma, FOTOGRAMMA, &mut pacchetto)
                    .map_err(guasto_opus)?;
                scrittore
                    .write_packet(primi(&pacchetto, n)?)
                    .map_err(guasto_opus)?;
                scritti = scritti.saturating_add(FOTOGRAMMA_48K);
                fotogramma.clear();
            }
        }
    }
    // `false` vuol dire «finito» e non «la rete non ha ancora consegnato»:
    // quello lo dice solo un contenitore messo su un filo suo
    // (`Decodificatore::su_un_filo_suo`), e questo non lo è. Se un giorno lo
    // diventasse, qui uscirebbe una copia corta con l'aria di una intera — e
    // resterebbe in cache: meglio un errore.
    if decodificatore.affamato() {
        return Err(AppError::new(ErrorCode::InternalUnexpected {
            detail: Some("copia leggera: il decodificatore aspetta la rete".to_owned()),
        }));
    }

    let campioni = ricevuti.checked_div(u64::from(CANALI)).unwrap_or(0);
    // Dove il brano finisce, nella posizione Ogg: il pre-skip più l'audio, e
    // niente del silenzio che segue.
    let fine = u64::from(pre_skip).saturating_add(campioni);
    // In fondo al codificatore restano `pre_skip` campioni, più quel che è nel
    // fotogramma a metà: si spingono fuori con il silenzio, un fotogramma
    // intero alla volta, finché la posizione arriva alla fine. Con un pre-skip
    // di 312 sono uno o due fotogrammi.
    while scritti < fine {
        fotogramma.resize(CAMPIONI_PER_FOTOGRAMMA, 0.0);
        let n = codificatore
            .encode(&fotogramma, FOTOGRAMMA, &mut pacchetto)
            .map_err(guasto_opus)?;
        let questo = primi(&pacchetto, n)?;
        let manca = fine.saturating_sub(scritti);
        if manca > FOTOGRAMMA_48K {
            scrittore.write_packet(questo).map_err(guasto_opus)?;
            scritti = scritti.saturating_add(FOTOGRAMMA_48K);
        } else {
            // L'ultimo: dichiara solo quel che resta del brano, fra 1 e un
            // fotogramma, e chi legge taglia il resto.
            let durata = u32::try_from(manca).unwrap_or(0);
            scrittore
                .write_packet_with_duration(questo, durata)
                .map_err(guasto_opus)?;
            scritti = fine;
        }
        fotogramma.clear();
    }
    Ok(campioni)
}

/// I primi `n` byte del pacchetto, quelli che il codificatore ha scritto.
fn primi(pacchetto: &[u8], n: usize) -> Result<&[u8], AppError> {
    pacchetto.get(..n).ok_or_else(|| {
        AppError::new(ErrorCode::InternalUnexpected {
            detail: Some("copia leggera: pacchetto Opus più lungo del suo buffer".to_owned()),
        })
    })
}

fn interrotta() -> AppError {
    AppError::new(ErrorCode::InternalAborted {
        what: Some("copia leggera".to_owned()),
    })
}

/// Da un errore di `opus-pure` a uno del catalogo.
///
/// `Io` viene dall'uscita, perché il codificatore non legge niente; tutto il
/// resto è il codificatore che non accetta qualcosa, e su campioni che escono
/// dal nostro decodificatore non capita.
fn guasto_opus(err: opus_pure::Error) -> AppError {
    match err {
        opus_pure::Error::Io(io) => {
            let codice = match io.kind() {
                std::io::ErrorKind::StorageFull | std::io::ErrorKind::QuotaExceeded => {
                    ErrorCode::FsDiskFull { path: None }
                }
                genere => ErrorCode::FsWriteFailed {
                    path: String::new(),
                    detail: Some(genere.to_string()),
                },
            };
            AppError::new(codice).with_cause(io.to_string())
        }
        altro => AppError::new(ErrorCode::InternalUnexpected {
            detail: Some("copia leggera: codifica Opus".to_owned()),
        })
        .with_cause(altro.to_string()),
    }
}

/// L'uscita di chi chiama, con il conto dei byte e un sigillo.
struct Contata<W> {
    dentro: W,
    byte: u64,
    /// Alzato quando la copia è fallita: da lì ogni scrittura è rifiutata.
    /// Vedi «Smettere» in testa al modulo.
    sigillata: bool,
}

impl<W> Contata<W> {
    const fn new(dentro: W) -> Self {
        Self {
            dentro,
            byte: 0,
            sigillata: false,
        }
    }
}

impl<W: Write> Write for Contata<W> {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        if self.sigillata {
            return Err(std::io::Error::other(
                "copia leggera interrotta: l'uscita non accetta altro",
            ));
        }
        let n = self.dentro.write(buf)?;
        self.byte = self
            .byte
            .saturating_add(u64::try_from(n).unwrap_or(u64::MAX));
        Ok(n)
    }

    fn flush(&mut self) -> std::io::Result<()> {
        self.dentro.flush()
    }
}

#[cfg(test)]
mod prove {
    use std::sync::atomic::AtomicBool;

    use rymembra_domain::errors::ErrorCodeKind;

    use super::*;

    /// Byte in memoria che si comportano come un file.
    struct Byte(std::io::Cursor<Vec<u8>>);

    impl std::io::Read for Byte {
        fn read(&mut self, dove: &mut [u8]) -> std::io::Result<usize> {
            std::io::Read::read(&mut self.0, dove)
        }
    }

    impl std::io::Seek for Byte {
        fn seek(&mut self, da: std::io::SeekFrom) -> std::io::Result<u64> {
            std::io::Seek::seek(&mut self.0, da)
        }
    }

    impl crate::decodifica::Flusso for Byte {
        fn lunghezza(&self) -> Option<u64> {
            u64::try_from(self.0.get_ref().len()).ok()
        }
    }

    fn sorgente(byte: Vec<u8>, estensione: &str) -> Sorgente {
        Sorgente {
            track_id: 1,
            media: Box::new(Byte(std::io::Cursor::new(byte))),
            estensione: Some(estensione.to_owned()),
            durata_ms: 0,
            replaygain_db: None,
            picco: None,
            segmento: None,
        }
    }

    /// Il FLAC di prova di `decodifica/prove.rs`: mezzo secondo mono a
    /// 44,1 kHz, cioè 24 000 campioni a 48 kHz.
    const FLAC_COSTANTE: &[u8] = include_bytes!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/campioni/costante.flac"
    ));

    /// Un WAV stereo a 16 bit da campioni interlacciati fra -1 e 1.
    #[expect(
        clippy::cast_possible_truncation,
        reason = "il campione è limitato a ±1 prima di moltiplicare: il prodotto \
                  sta in un i16"
    )]
    fn wav(frequenza: u32, campioni: &[f32]) -> Vec<u8> {
        let dati = u32::try_from(campioni.len() * 2).expect("un WAV di prova sta in 4 GB");
        let mut byte = Vec::with_capacity(44 + campioni.len() * 2);
        byte.extend_from_slice(b"RIFF");
        byte.extend_from_slice(&(36 + dati).to_le_bytes());
        byte.extend_from_slice(b"WAVEfmt ");
        byte.extend_from_slice(&16u32.to_le_bytes());
        byte.extend_from_slice(&1u16.to_le_bytes()); // PCM
        byte.extend_from_slice(&2u16.to_le_bytes());
        byte.extend_from_slice(&frequenza.to_le_bytes());
        byte.extend_from_slice(&(frequenza * 4).to_le_bytes());
        byte.extend_from_slice(&4u16.to_le_bytes());
        byte.extend_from_slice(&16u16.to_le_bytes());
        byte.extend_from_slice(b"data");
        byte.extend_from_slice(&dati.to_le_bytes());
        for c in campioni {
            let v = (c.clamp(-1.0, 1.0) * 32_767.0).round() as i16;
            byte.extend_from_slice(&v.to_le_bytes());
        }
        byte
    }

    /// Due seni, uno per canale, a frequenze diverse: 1 kHz a sinistra e
    /// 1,5 kHz a destra, così che due canali scambiati non passino.
    #[expect(
        clippy::cast_possible_truncation,
        reason = "i campioni stanno fra -1 e 1: in f32 perdono solo precisione"
    )]
    fn seni(frequenza: u32, fotogrammi: usize) -> Vec<f32> {
        let f = f64::from(frequenza);
        let mut fuori = Vec::with_capacity(fotogrammi * 2);
        for i in 0..fotogrammi {
            let t = i as f64 / f;
            fuori.push((0.5 * (std::f64::consts::TAU * 1_000.0 * t).sin()) as f32);
            fuori.push((0.4 * (std::f64::consts::TAU * 1_500.0 * t).sin()) as f32);
        }
        fuori
    }

    /// Qualcosa che somiglia alla musica quanto basta al codificatore: accordi
    /// di quattro armoniche che cambiano ogni due secondi, un colpo di rumore
    /// ogni mezzo secondo che si spegne in fretta, e un fondo di rumore. Il
    /// rumore viene da un generatore congruenziale con il seme fisso: lo
    /// stesso segnale a ogni giro.
    #[expect(
        clippy::cast_possible_truncation,
        clippy::integer_division,
        reason = "i campioni stanno attorno a ±1: in f32 perdono solo precisione; e \
                  l'accordo cambia a ogni due secondi interi"
    )]
    fn musica(frequenza: u32, secondi: u32) -> Vec<f32> {
        const ACCORDI: [[f64; 3]; 4] = [
            [220.0, 277.18, 329.63],
            [196.0, 246.94, 293.66],
            [174.61, 220.0, 261.63],
            [164.81, 207.65, 246.94],
        ];
        let f = f64::from(frequenza);
        let fotogrammi = usize::try_from(frequenza * secondi).expect("sta in un usize");
        let per_accordo = usize::try_from(2 * frequenza).expect("sta in un usize");
        let mut seme: u32 = 0x1234_5678;
        let mut rumore = move || {
            seme = seme.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            f64::from(seme >> 8) / f64::from(1_u32 << 24) * 2.0 - 1.0
        };
        let mut fuori = Vec::with_capacity(fotogrammi * 2);
        for i in 0..fotogrammi {
            let t = i as f64 / f;
            let accordo = ACCORDI[(i / per_accordo) % ACCORDI.len()];
            let mut tono = 0.0;
            for (n, nota) in accordo.iter().enumerate() {
                for armonica in 1..=4_u32 {
                    let a = f64::from(armonica);
                    tono += (std::f64::consts::TAU * nota * a * t + n as f64).sin() / (a * 8.0);
                }
            }
            let dal_colpo = t % 0.5;
            let colpo = rumore() * 0.4 * (-dal_colpo * 30.0).exp();
            let fondo = rumore() * 0.01;
            let sinistra = tono + colpo + fondo;
            let destra = 0.8 * tono + 0.6 * colpo + rumore() * 0.01;
            fuori.push(sinistra as f32);
            fuori.push(destra as f32);
        }
        fuori
    }

    /// Tutto quel che il decodificatore consegna, a 48 kHz stereo.
    fn decodifica(sorgente: Sorgente) -> Vec<f32> {
        let mut d = Decodificatore::apri(sorgente, FREQUENZA, CANALI).expect("si apre");
        let mut fuori = Vec::new();
        let mut blocco = Vec::new();
        while d.prossimo(&mut blocco).expect("si decodifica") {
            fuori.extend_from_slice(&blocco);
        }
        fuori
    }

    fn copia(sorgente: Sorgente) -> (Vec<u8>, Trascritta) {
        let mut byte = Vec::new();
        let fermo = AtomicBool::new(false);
        let esito =
            trascodifica(sorgente, &mut byte, &fermo, BITRATE_BPS).expect("la copia riesce");
        (byte, esito)
    }

    /// Il rapporto segnale/errore di un canale, in decibel.
    #[test]
    fn il_bitrate_chiesto_diventa_il_livello_piu_vicino() {
        assert_eq!(bitrate_ammesso(160), BITRATE_BPS);
        assert_eq!(bitrate_ammesso(64), 64_000);
        assert_eq!(bitrate_ammesso(100), 96_000);
        assert_eq!(bitrate_ammesso(1), 64_000);
        assert_eq!(bitrate_ammesso(10_000), 256_000);
        assert_eq!(bitrate_ammesso(128), 96_000, "a parità, il più basso");
    }

    fn snr_db(originale: &[f32], copia: &[f32], canale: usize) -> f64 {
        let (mut segnale, mut errore) = (0.0_f64, 0.0_f64);
        for (o, c) in originale
            .iter()
            .skip(canale)
            .step_by(2)
            .zip(copia.iter().skip(canale).step_by(2))
        {
            segnale += f64::from(*o) * f64::from(*o);
            errore += (f64::from(*o) - f64::from(*c)).powi(2);
        }
        10.0 * (segnale / errore).log10()
    }

    #[test]
    fn la_copia_suona_come_l_originale_campione_per_campione() {
        // A 44,1 kHz, per passare dal ricampionatore come quasi ogni FLAC, e
        // lungo un numero di campioni che non è niente di tondo.
        let originale = wav(44_100, &seni(44_100, 101_431));
        let attesi = decodifica(sorgente(originale.clone(), "wav"));
        let (byte, esito) = copia(sorgente(originale, "wav"));
        let riletti = decodifica(sorgente(byte.clone(), "opus"));

        assert_eq!(esito.byte, u64::try_from(byte.len()).unwrap());
        assert_eq!(2 * esito.campioni_48k, u64::try_from(attesi.len()).unwrap());
        assert_eq!(
            riletti.len(),
            attesi.len(),
            "la copia deve avere esattamente i campioni dell'originale"
        );
        // Allineati al campione. Misurati qui: 48 dB a sinistra e 43 a destra.
        // La soglia sta a metà strada fra quelli e quel che dà uno
        // sfasamento di un campione solo — sotto i 18 dB, controllato qui
        // sotto perché la soglia dimostri qualcosa. Un pre-skip sbagliato
        // (312 campioni, sei periodi e mezzo a 1 kHz) rovescia la fase, e
        // starebbe sotto lo zero.
        let sinistra = snr_db(&attesi, &riletti, 0);
        let destra = snr_db(&attesi, &riletti, 1);
        assert!(sinistra > 30.0, "sinistra: {sinistra:.1} dB");
        assert!(destra > 30.0, "destra: {destra:.1} dB");
        let spostato = snr_db(&attesi[2..], &riletti, 0);
        assert!(spostato < 30.0, "un campione più in là: {spostato:.1} dB");
    }

    /// Mezzo secondo da `ms` in poi, dopo un salto.
    fn dopo_il_salto(sorgente: Sorgente, ms: u64) -> Vec<f32> {
        let mut d = Decodificatore::apri(sorgente, FREQUENZA, CANALI).expect("si apre");
        d.cerca(ms).expect("si salta");
        let mut fuori = Vec::new();
        let mut blocco = Vec::new();
        while fuori.len() < 48_000 && d.prossimo(&mut blocco).expect("si decodifica") {
            fuori.extend_from_slice(&blocco);
        }
        fuori.truncate(48_000);
        fuori
    }

    /// Di quanti fotogrammi `x` è spostato rispetto a `rif`, fra -`raggio` e
    /// `raggio`: dove il rapporto segnale/errore del canale sinistro è più
    /// alto, da 10 a 400 ms.
    fn spostamento(rif: &[f32], x: &[f32], raggio: i64) -> i64 {
        let (da, a) = (480, 19_200);
        let mut migliore = (0, f64::MIN);
        for scarto in -raggio..=raggio {
            let salto = usize::try_from(scarto.unsigned_abs() * 2).expect("piccolo");
            let (r, y) = if scarto >= 0 {
                (&rif[salto..], x)
            } else {
                (rif, &x[salto..])
            };
            let fino = r.len().min(y.len()).min(2 * a);
            let valore = snr_db(&r[2 * da..fino], &y[2 * da..fino], 0);
            if valore > migliore.1 {
                migliore = (scarto, valore);
            }
        }
        migliore.0
    }

    #[test]
    fn dopo_un_salto_la_copia_e_allineata_all_originale() {
        // «Ascolta insieme» via internet: chi ospita suona il file, chi segue
        // la copia, e ci arrivano tutti e due con un salto. Quello della copia
        // (Ogg, a bisezione, con la rincorsa) deve finire sullo stesso
        // campione dell'originale, non solo all'inizio del brano.
        //
        // Il riferimento è l'originale decodificato tutto, e non saltato: a
        // 44,1 kHz il salto dell'originale cade sul suo campione più vicino,
        // fino a mezzo campione a 48 kHz dalla griglia — ventitré microsecondi
        // che non contano per la sincronia, ma che un confronto al campione
        // vedrebbe. E il segnale è `musica`, non due seni: un seno si ripete
        // ogni 48 campioni, e uno spostamento di un periodo non si vedrebbe.
        let originale = wav(44_100, &musica(44_100, 20));
        let (byte, _) = copia(sorgente(originale.clone(), "wav"));
        let tutto = decodifica(sorgente(originale, "wav"));
        for ms in [1_234_u64, 7_777, 15_001, 19_000] {
            let da = usize::try_from(ms * 48 * 2).expect("sta in un usize");
            // Con l'estensione dell'originale: chi segue apre la copia sotto
            // quella della voce, e il riconoscitore va per contenuto.
            let riletti = dopo_il_salto(sorgente(byte.clone(), "wav"), ms);
            assert_eq!(riletti.len(), 48_000, "a {ms} ms");
            assert_eq!(spostamento(&tutto[da..], &riletti, 500), 0, "a {ms} ms");
        }
    }

    #[test]
    fn la_copia_di_un_flac_mono_ha_i_suoi_campioni() {
        // Il FLAC vero, mono e a 44,1 kHz: ricampionato e aperto su due
        // canali, mezzo secondo esatto.
        let (byte, esito) = copia(sorgente(FLAC_COSTANTE.to_vec(), "flac"));
        assert_eq!(esito.campioni_48k, 24_000);
        assert_eq!(decodifica(sorgente(byte, "opus")).len(), 2 * 24_000);
    }

    #[test]
    fn la_fine_e_esatta_a_ogni_resto_di_fotogramma() {
        // A 48 kHz il decodificatore consegna i campioni del WAV tali e quali,
        // e la coda della copia cade in ogni posizione che conta rispetto ai
        // fotogrammi: fotogrammi interi, la coda che chiude esatta un
        // fotogramma, la coda che ne vuole due, un campione solo.
        let pre_skip = 312;
        for fotogrammi in [
            3 * FOTOGRAMMA,
            3 * FOTOGRAMMA - pre_skip,
            3 * FOTOGRAMMA + 700,
            1,
        ] {
            let (byte, esito) = copia(sorgente(wav(48_000, &seni(48_000, fotogrammi)), "wav"));
            assert_eq!(esito.campioni_48k, u64::try_from(fotogrammi).unwrap());
            assert_eq!(
                decodifica(sorgente(byte, "opus")).len(),
                2 * fotogrammi,
                "con {fotogrammi} campioni"
            );
        }
    }

    #[test]
    fn la_stessa_musica_da_gli_stessi_byte() {
        let originale = wav(44_100, &musica(44_100, 3));
        let (primo, _) = copia(sorgente(originale.clone(), "wav"));
        let (secondo, _) = copia(sorgente(originale, "wav"));
        assert!(primo.len() > 10_000, "{} byte", primo.len());
        assert!(
            primo == secondo,
            "due copie della stessa musica differiscono"
        );
    }

    #[test]
    fn la_testa_non_ha_guadagno_e_salta_il_ritardo_vero() {
        let (byte, esito) = copia(sorgente(wav(48_000, &musica(48_000, 1)), "wav"));
        let mut lettore = opus_pure::OggOpusReader::new(std::io::Cursor::new(byte)).unwrap();

        let testa = lettore.head().clone();
        let codificatore = OpusEncoder::new(48_000, 2, Application::Audio).unwrap();
        assert_eq!(testa.output_gain_q8, 0);
        assert_eq!(usize::from(testa.pre_skip), codificatore.lookahead());
        assert_eq!((testa.channel_count, testa.mapping_family), (2, 0));
        assert_eq!(testa.input_sample_rate, 48_000);

        // Il nome del codificatore e nient'altro.
        assert_eq!(lettore.tags().vendor, VENDOR);
        assert!(lettore.tags().comments.is_empty());

        // L'ultima pagina chiude il flusso alla fine esatta del brano.
        let mut ultimo = None;
        while let Some(pacchetto) = lettore.read_packet().unwrap() {
            ultimo = Some(pacchetto);
        }
        let ultimo = ultimo.expect("c'è almeno un pacchetto");
        assert!(ultimo.end_of_stream);
        assert_eq!(
            u64::try_from(ultimo.page_granule).unwrap(),
            u64::from(testa.pre_skip) + esito.campioni_48k
        );
    }

    #[test]
    fn fermata_prima_di_cominciare_non_scrive_niente() {
        let fermo = AtomicBool::new(true);
        let mut byte = Vec::new();
        let err = trascodifica(
            sorgente(wav(48_000, &seni(48_000, 48_000)), "wav"),
            &mut byte,
            &fermo,
            BITRATE_BPS,
        )
        .unwrap_err();
        assert_eq!(err.code().kind(), ErrorCodeKind::InternalAborted);
        assert!(byte.is_empty());
    }

    /// Un'uscita che alza `fermo` quando ha ricevuto `soglia` byte: lo stop
    /// arriva a copia avviata, in un punto che non dipende dall'orologio.
    struct Fermante<'a> {
        byte: Vec<u8>,
        soglia: usize,
        fermo: &'a AtomicBool,
    }

    impl Write for Fermante<'_> {
        fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
            self.byte.extend_from_slice(buf);
            if self.byte.len() >= self.soglia {
                self.fermo.store(true, Ordering::Relaxed);
            }
            Ok(buf.len())
        }

        fn flush(&mut self) -> std::io::Result<()> {
            Ok(())
        }
    }

    #[test]
    fn fermata_a_meta_smette_subito_e_non_chiude_il_flusso() {
        // Trenta secondi sono circa seicento kilobyte di copia; lo stop
        // arriva dopo venti. Da lì può uscire al più il resto della pagina
        // che si stava scrivendo — qualche kilobyte — e mai la pagina di fine.
        let fermo = AtomicBool::new(false);
        let mut uscita = Fermante {
            byte: Vec::new(),
            soglia: 20_000,
            fermo: &fermo,
        };
        let err = trascodifica(
            sorgente(wav(48_000, &musica(48_000, 30)), "wav"),
            &mut uscita,
            &fermo,
            BITRATE_BPS,
        )
        .unwrap_err();
        assert_eq!(err.code().kind(), ErrorCodeKind::InternalAborted);
        let scritti = uscita.byte.len();
        assert!(
            (20_000..20_000 + 8_192).contains(&scritti),
            "{scritti} byte scritti"
        );

        // Le pagine Ogg una per una: nessuna ha il segno di fine flusso.
        let mut resto = uscita.byte.as_slice();
        let mut pagine = 0;
        while resto.len() >= 27 {
            assert_eq!(&resto[..4], b"OggS");
            assert_eq!(resto[5] & 0x04, 0, "la pagina {pagine} chiude il flusso");
            let segmenti = usize::from(resto[26]);
            let corpo: usize = resto[27..27 + segmenti]
                .iter()
                .map(|&s| usize::from(s))
                .sum();
            resto = &resto[(27 + segmenti + corpo).min(resto.len())..];
            pagine += 1;
        }
        assert!(pagine > 2, "{pagine} pagine");
    }

    /// La velocità della copia, da lanciare a mano:
    ///
    /// `cargo test -p rymembra-play --offline leggera::prove::misura_la_velocita -- --ignored --nocapture`
    ///
    /// Due misure per ogni complessità. La codifica sola, su campioni già a
    /// 48 kHz e direttamente su `opus-pure`: è il prezzo di Opus. E la copia
    /// intera da un WAV a 44,1 kHz, con la decodifica e il ricampionamento: è
    /// quel che aspetta il server. Nel profilo di sviluppo le dipendenze sono
    /// ottimizzate e il codice di Rymembra no, quindi la seconda lì pesa più
    /// che in rilascio.
    #[test]
    #[ignore = "una misura, non una prova: si lancia a mano"]
    fn misura_la_velocita() {
        const SECONDI: u32 = 240;
        let durata = f64::from(SECONDI);

        let a_48k = musica(48_000, SECONDI);
        let a_44k = wav(44_100, &musica(44_100, SECONDI));

        let inizio = std::time::Instant::now();
        let decodificati = decodifica(sorgente(a_44k.clone(), "wav"));
        let sola_decodifica = inizio.elapsed().as_secs_f64();
        println!(
            "decodifica e ricampionamento soli: {sola_decodifica:.2} s, {:.0}× tempo reale ({:.1} s di musica)",
            durata / sola_decodifica,
            decodificati.len() as f64 / 96_000.0
        );

        for complessita in [5, 8, 9, 10] {
            // La codifica sola, la migliore di tre: è la parte che cambia con
            // la complessità, e su un PC che fa anche altro la prima volta
            // può capitare in un momento storto. L'impronta dei pacchetti
            // dice se due complessità scrivono davvero cose diverse.
            let mut sola_codifica = f64::MAX;
            let (mut byte, mut impronta) = (0_usize, 0_u64);
            for _ in 0..3 {
                let mut codificatore = OpusEncoder::new(48_000, 2, Application::Audio).unwrap();
                codificatore.bitrate_bps = BITRATE_BPS;
                codificatore.complexity = complessita;
                codificatore.signal_type = Some(Signal::Music);
                let mut pacchetto = vec![0_u8; MAX_PACKET_BYTES];
                (byte, impronta) = (0, 0xcbf2_9ce4_8422_2325);
                let inizio = std::time::Instant::now();
                for fotogramma in a_48k.as_chunks::<CAMPIONI_PER_FOTOGRAMMA>().0 {
                    let n = codificatore
                        .encode(fotogramma, FOTOGRAMMA, &mut pacchetto)
                        .unwrap();
                    byte += n;
                    for b in &pacchetto[..n] {
                        impronta = (impronta ^ u64::from(*b)).wrapping_mul(0x0100_0000_01b3);
                    }
                }
                sola_codifica = sola_codifica.min(inizio.elapsed().as_secs_f64());
            }

            let fermo = AtomicBool::new(false);
            let mut uscita = Vec::new();
            let inizio = std::time::Instant::now();
            let esito = trascodifica_con(
                sorgente(a_44k.clone(), "wav"),
                &mut uscita,
                &fermo,
                complessita,
                BITRATE_BPS,
            )
            .unwrap();
            let intera = inizio.elapsed().as_secs_f64();

            println!(
                "complessità {complessita:>2}: codifica sola {sola_codifica:.2} s ({:.0}× tempo \
                 reale, {:.0} kbit/s, impronta {impronta:016x}) · copia intera {intera:.2} s \
                 ({:.0}× tempo reale, {:.0} kbit/s, {} byte)",
                durata / sola_codifica,
                byte as f64 * 8.0 / durata / 1_000.0,
                durata / intera,
                esito.byte as f64 * 8.0 / durata / 1_000.0,
                esito.byte,
            );
        }
    }
}
