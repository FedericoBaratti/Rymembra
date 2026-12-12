//! Il banco di prova dello streaming: un brano vero, attraverso una rete finta,
//! dentro il motore vero.
//!
//! # A cosa serve
//!
//! A rispondere con dei numeri a «va a scatti» e «i comandi arrivano tardi», e
//! a rispondere allo stesso modo prima e dopo ogni modifica. Una prova su una
//! rete vera dice com'era la rete quel giorno; qui la rete è un profilo
//! ([`Profilo`]) e due corse sullo stesso profilo attraversano gli stessi
//! ostacoli.
//!
//! # Che cosa è vero e che cosa è finto
//!
//! Vero: la sorgente a blocchi di una riga di un altro dispositivo
//! (`lontano::sfoglia::DaLontano`), quella di «Ascolta insieme»
//! (`insieme::flusso::DaPari`), la finestra scorrevole (`FlussoHttp`), gli
//! involucri di questo modulo, il decodificatore, il filo della decodifica,
//! l'anello e la callback. Finto: chi consegna i byte — un file in memoria
//! dietro una [`Linea`] — e chi chiama la callback, che è un metronomo al
//! posto della scheda audio (`Motore::avvia_senza_scheda`).
//!
//! # Come si usa
//!
//! Le corse durano quanto la musica che suonano, quindi stanno dietro
//! `#[ignore]`:
//!
//! ```text
//! cargo test -p rymembra-desktop --offline banco -- --ignored --nocapture
//! ```
//!
//! Ogni corsa stampa una riga `BANCO;…` con i suoi numeri. `RYMEMBRA_BANCO_SECONDI`
//! accorcia la corsa (di serie cinque minuti), per provare il banco stesso.
//!
//! **A macchina ferma.** Il metronomo è a tempo reale e la compilazione di
//! prova non è ottimizzata: una compilazione lanciata accanto alle corse
//! toglie il processore al filo che decodifica, e quei millisecondi finiscono
//! fra i vuoti come se fossero della rete. Le corse insieme (`--test-threads`)
//! vanno bene finché restano sotto il numero dei processori.
//!
//! I due campioni — un MP3 a 320 kbps e un FLAC da CD, sette minuti l'uno —
//! li genera `ffmpeg` da un brano del sito, la prima volta, dentro
//! `target/banco/`. Senza `ffmpeg` la corsa lo dice e non misura niente: un
//! banco che inventasse un file suonerebbe del rumore, e il rumore in FLAC
//! pesa il doppio della musica.
//!
//! I FLAC sono due, e la differenza conta. Quello che `ffmpeg` scrive di serie
//! (`flac`) ha blocchi da una cinquantina di campioni e nessuna tavola di
//! salto: per cercarci un punto il decodificatore biseca il file intero. È il
//! caso peggiore, ed è il file su cui sono stati presi i numeri di prima di
//! ogni modifica. Quello «da CD» (`flac-cd`) è fatto come lo fa un estrattore
//! di CD: blocchi da 4096 campioni e una tavola di salto con un punto ogni
//! dieci secondi, come scrive `flac`. È il file che una libreria vera contiene
//! quasi sempre, ed è su quello che i salti vanno giudicati.

use std::path::PathBuf;
use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{Duration, Instant};

use rymembra_app::playback::{Collocazione, SchedaSorgente};
use rymembra_domain::errors::{AppError, ErrorCode};
use rymembra_domain::esterno::Fonte;
use rymembra_insieme::Gettone;
use rymembra_net::FlussoHttp;
use rymembra_net::flusso::Sorgente;
use rymembra_net::flusso::banco::{Linea, Profilo, SuLinea};
use rymembra_net::flusso::misure::{Misure, Riassunto};
use rymembra_net::http::Pezzo;
use rymembra_play::{BranoAperto, Evento, FormatoUscita, Motore};

use super::flusso::{FlussoDiPari, sorgente_da_flusso};

/// Quanto dura un campione: sette minuti, perché una corsa di cinque con un
/// salto in avanti di novanta secondi non arrivi in fondo al brano.
const DURATA_CAMPIONE: Duration = Duration::from_secs(420);

/// Quanto dura una corsa, se nessuno dice altro.
const CORSA_DI_SERIE: Duration = Duration::from_secs(300);

/// La forma dell'uscita: quella di una scheda qualunque. Il campione è a
/// 44,1 kHz, quindi il ricampionatore lavora, come quasi sempre.
const FORMATO: FormatoUscita = FormatoUscita {
    frequenza: 48_000,
    canali: 2,
};

/// Di quanto si salta «dentro il buffer»: cinque secondi avanti.
const SALTO_CORTO: u64 = 5_000;

/// Di quanto si salta «fuori dal buffer»: novanta secondi avanti, più di
/// quanto qualunque politica tenga davanti.
const SALTO_LUNGO: u64 = 90_000;

/// Quanto si lascia suonare oltre il bersaglio prima di dire che il salto è
/// arrivato: la posizione che supera il bersaglio di tanto vuol dire musica
/// che esce, non un cursore spostato.
const OLTRE_IL_BERSAGLIO_MS: u64 = 120;

/// I due formati che si misurano.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Formato {
    Mp3,
    /// Lo stesso MP3 con davanti un tag ID3v2 e una copertina da 800 KiB, come
    /// un MP3 comprato o estratto con l'immagine dentro: chi lo apre deve
    /// leggere il tag intero prima del primo fotogramma.
    Mp3Copertina,
    /// Un FLAC come lo scrive `ffmpeg` di serie: blocchi minuscoli e nessuna
    /// tavola di salto. Il caso peggiore per chi cerca un punto, e il file
    /// delle misure di prima.
    Flac,
    /// Un FLAC fatto come quello di un estrattore di CD: blocchi da 4096
    /// campioni e la tavola di salto.
    FlacCd,
    /// La copia leggera del FLAC da CD (`rymembra_play::leggera`, Ogg Opus a
    /// 160 kbit/s): quella che chi ascolta da lontano riceve al posto del file.
    Leggera,
}

impl Formato {
    const fn estensione(self) -> &'static str {
        match self {
            Self::Mp3 | Self::Mp3Copertina => "mp3",
            Self::Flac | Self::FlacCd => "flac",
            Self::Leggera => "opus",
        }
    }

    /// Il nome nelle righe del banco e nel file del campione.
    const fn nome(self) -> &'static str {
        match self {
            Self::Mp3 => "mp3",
            Self::Mp3Copertina => "mp3-copertina",
            Self::Flac => "flac",
            Self::FlacCd => "flac-cd",
            Self::Leggera => "leggera",
        }
    }
}

/// Da dove arrivano i byte.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Percorso {
    /// Una riga della libreria unica che sta su un altro dispositivo.
    Dispositivo,
    /// Una voce di una sessione di «Ascolta insieme».
    Insieme,
    /// Un brano di catalogo: una richiesta `Range` alla volta, coi byte che si
    /// usano mentre arrivano.
    Catalogo,
    /// Un brano di una cartella cloud: due richieste `Range` insieme, coi
    /// byte che si usano mentre arrivano.
    Nuvola,
    /// Un file sul disco, senza rete: il controllo.
    File,
}

// ── i campioni ──────────────────────────────────────────────────────────────

/// La cartella dei campioni, `target/banco/` del workspace.
fn cartella() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../target/banco")
}

/// Il file di un campione, generandolo se manca. `None` senza `ffmpeg`.
fn campione(formato: Formato) -> Option<PathBuf> {
    // La copia leggera non è un file: la fa `byte_del_campione`, in memoria.
    if formato == Formato::Leggera {
        return None;
    }
    // Uno alla volta: venti corse insieme non devono lanciare venti ffmpeg
    // sullo stesso file.
    static UNO_ALLA_VOLTA: Mutex<()> = Mutex::new(());
    let _turno = UNO_ALLA_VOLTA
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    let cartella = cartella();
    std::fs::create_dir_all(&cartella).ok()?;
    let file = cartella.join(format!(
        "campione-{}.{}",
        formato.nome(),
        formato.estensione()
    ));
    if file.metadata().is_ok_and(|m| m.len() > 1024 * 1024) {
        return Some(file);
    }
    let origine = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../site/audio/machina.mp3");
    let provvisorio = cartella.join(format!(
        "campione-in-corso-{}.{}",
        formato.nome(),
        formato.estensione()
    ));
    let durata = DURATA_CAMPIONE.as_secs().to_string();
    let mut comando = std::process::Command::new("ffmpeg");
    comando
        .args([
            "-hide_banner",
            "-loglevel",
            "error",
            "-y",
            "-stream_loop",
            "-1",
            "-i",
        ])
        .arg(&origine);
    if formato == Formato::FlacCd {
        // Il brano del sito è un MP3 leggero, e in FLAC a blocchi normali
        // peserebbe un terzo di megabit al secondo: un filo di rumore, diverso
        // sui due canali, lo porta al megabit di un CD di musica vera.
        for seme in ["7", "11"] {
            comando.args(["-f", "lavfi", "-i"]).arg(format!(
                "anoisesrc=color=white:amplitude=0.05:sample_rate=44100:seed={seme}"
            ));
        }
        comando.args([
            "-filter_complex",
            "[1:a][2:a]amerge=inputs=2[n];[0:a]aresample=44100,aformat=channel_layouts=stereo[m];             [m][n]amix=inputs=2:duration=first:normalize=0[o]",
            "-map",
            "[o]",
        ]);
    } else {
        comando.args(["-ar", "44100", "-ac", "2"]);
    }
    comando.args(["-t", &durata, "-map_metadata", "-1"]);
    match formato {
        Formato::Mp3 | Formato::Mp3Copertina => {
            comando.args(["-c:a", "libmp3lame", "-b:a", "320k"])
        }
        Formato::Leggera => return None,
        // Così com'è uscito dalla prima misura: lo stesso file, byte per byte.
        Formato::Flac => comando.args(["-af", "volume=0.35", "-c:a", "flac", "-sample_fmt", "s16"]),
        Formato::FlacCd => {
            comando.args(["-c:a", "flac", "-sample_fmt", "s16", "-frame_size", "4096"])
        }
    };
    let riuscito = comando
        .arg(&provvisorio)
        .status()
        .is_ok_and(|s| s.success());
    if !riuscito {
        let _ = std::fs::remove_file(&provvisorio);
        return None;
    }
    if formato == Formato::FlacCd {
        let mut byte = std::fs::read(&provvisorio).ok()?;
        assert!(
            tavola::aggiungi(&mut byte),
            "il FLAC di ffmpeg non ha il posto per la tavola di salto"
        );
        std::fs::write(&provvisorio, byte).ok()?;
    }
    if formato == Formato::Mp3Copertina {
        let mut byte = tag_con_copertina(800 * 1024);
        byte.extend(std::fs::read(&provvisorio).ok()?);
        std::fs::write(&provvisorio, byte).ok()?;
    }
    std::fs::rename(&provvisorio, &file).ok()?;
    Some(file)
}

/// Un tag ID3v2.3 con una copertina di `quanti` byte: un fotogramma `APIC` di
/// byte a caso, che come un JPEG non si comprimono.
fn tag_con_copertina(quanti: usize) -> Vec<u8> {
    let mut seme: u32 = 0x1234_5678;
    let mut corpo = vec![0];
    corpo.extend_from_slice(b"image/jpeg\0");
    corpo.extend_from_slice(&[3, 0]);
    corpo.extend((0..quanti).map(|_| {
        seme ^= seme << 13;
        seme ^= seme >> 17;
        seme ^= seme << 5;
        seme.to_le_bytes()[0]
    }));
    let mut cornice = b"APIC".to_vec();
    cornice.extend_from_slice(&u32::try_from(corpo.len()).unwrap().to_be_bytes());
    cornice.extend_from_slice(&[0, 0]);
    cornice.extend_from_slice(&corpo);
    // La lunghezza del tag in quattro gruppi da sette bit («syncsafe»).
    let n = u32::try_from(cornice.len()).unwrap();
    let sette = |spostamento: u32| (n >> spostamento).to_le_bytes()[0] & 0x7f;
    let mut tag = b"ID3\x03\x00\x00".to_vec();
    tag.extend_from_slice(&[sette(21), sette(14), sette(7), sette(0)]);
    tag.extend_from_slice(&cornice);
    tag
}

/// La tavola di salto di un FLAC, scritta al posto di un pezzo del suo blocco
/// di riempimento: il file resta lungo uguale, e l'audio dov'era.
mod tavola {
    /// Ogni quanti secondi un punto: quel che fa `flac` di serie.
    const SECONDI_FRA_DUE_PUNTI: u64 = 10;

    /// Il CRC a otto bit dell'intestazione di un fotogramma FLAC.
    fn crc8(byte: &[u8]) -> u8 {
        let mut crc = 0_u8;
        for b in byte {
            crc ^= b;
            for _ in 0..8 {
                crc = if crc & 0x80 != 0 {
                    (crc << 1) ^ 0x07
                } else {
                    crc << 1
                };
            }
        }
        crc
    }

    /// Se a `qui` comincia un fotogramma a blocchi fissi, il suo numero e i
    /// suoi campioni.
    fn fotogramma(byte: &[u8], qui: usize, campioni_di_serie: u64) -> Option<(u64, u64)> {
        let testa = byte.get(qui..qui + 16)?;
        if testa[0] != 0xFF || testa[1] != 0xF8 {
            return None;
        }
        let codice_blocco = testa[2] >> 4;
        let codice_frequenza = testa[2] & 0x0F;
        // Il numero del fotogramma, scritto come un carattere UTF-8.
        let primo = testa[4];
        let in_piu = match primo {
            b if b & 0x80 == 0 => 0,
            b if b & 0xE0 == 0xC0 => 1,
            b if b & 0xF0 == 0xE0 => 2,
            b if b & 0xF8 == 0xF0 => 3,
            _ => return None,
        };
        let mut numero = u64::from(match in_piu {
            0 => primo,
            1 => primo & 0x1F,
            2 => primo & 0x0F,
            _ => primo & 0x07,
        });
        for seguente in &testa[5..5 + in_piu] {
            if seguente & 0xC0 != 0x80 {
                return None;
            }
            numero = (numero << 6) | u64::from(seguente & 0x3F);
        }
        let mut lunga = 5 + in_piu;
        let campioni = match codice_blocco {
            6 => {
                lunga += 1;
                u64::from(testa[lunga - 1]) + 1
            }
            7 => {
                lunga += 2;
                u64::from(u16::from_be_bytes([testa[lunga - 2], testa[lunga - 1]])) + 1
            }
            _ => campioni_di_serie,
        };
        lunga += match codice_frequenza {
            12 => 1,
            13 | 14 => 2,
            _ => 0,
        };
        (crc8(&testa[..lunga]) == testa[lunga]).then_some((numero, campioni))
    }

    /// Aggiunge la tavola. `false` se il file non è un FLAC a blocchi fissi
    /// col suo riempimento.
    pub(super) fn aggiungi(byte: &mut [u8]) -> bool {
        if byte.get(..4) != Some(b"fLaC") {
            return false;
        }
        // I blocchi dei metadati: l'informazione sul flusso, e il riempimento.
        let (mut qui, mut riempimento, mut blocco, mut frequenza) = (4, None, 0_u64, 0_u64);
        loop {
            let Some(testa) = byte.get(qui..qui + 4) else {
                return false;
            };
            let (ultimo, tipo) = (testa[0] & 0x80 != 0, testa[0] & 0x7F);
            let lungo =
                usize::from(testa[1]) << 16 | usize::from(testa[2]) << 8 | usize::from(testa[3]);
            let corpo = qui + 4;
            if tipo == 0 {
                let info = &byte[corpo..corpo + 18];
                let (minimo, massimo) = (
                    u16::from_be_bytes([info[0], info[1]]),
                    u16::from_be_bytes([info[2], info[3]]),
                );
                if minimo != massimo {
                    return false;
                }
                blocco = u64::from(minimo);
                frequenza =
                    u64::from(info[10]) << 12 | u64::from(info[11]) << 4 | u64::from(info[12] >> 4);
            }
            if tipo == 1 {
                riempimento = Some((qui, lungo, ultimo));
            }
            qui = corpo + lungo;
            if ultimo {
                break;
            }
        }
        let audio = qui;
        let Some((del_riempimento, lungo, ultimo)) = riempimento else {
            return false;
        };
        if blocco == 0 || frequenza == 0 {
            return false;
        }
        // I fotogrammi, uno dopo l'altro: ognuno deve avere il numero che
        // segue quello di prima, e così una sincronia trovata per caso dentro
        // i dati non passa.
        let passo = SECONDI_FRA_DUE_PUNTI * frequenza;
        let (mut punti, mut atteso, mut prossimo_punto) = (Vec::new(), 0_u64, 0_u64);
        let mut qui = audio;
        while qui + 16 < byte.len() {
            match fotogramma(byte, qui, blocco) {
                Some((numero, campioni)) if numero == atteso => {
                    let campione = numero * blocco;
                    if campione >= prossimo_punto {
                        punti.push((
                            campione,
                            (qui - audio) as u64,
                            u16::try_from(campioni).unwrap_or(u16::MAX),
                        ));
                        prossimo_punto = campione + passo;
                    }
                    atteso += 1;
                    // Un fotogramma non è mai più corto della sua intestazione.
                    qui += 16;
                }
                _ => qui += 1,
            }
        }
        // La tavola e il riempimento che resta, al posto del riempimento.
        let tavola = punti.len() * 18;
        if punti.len() < 2 || tavola + 8 > lungo {
            return false;
        }
        let resto = lungo - tavola - 4;
        let mut nuovo = Vec::with_capacity(lungo + 4);
        nuovo.push(3);
        nuovo.extend_from_slice(&u32::try_from(tavola).unwrap_or(u32::MAX).to_be_bytes()[1..]);
        for (campione, scostamento, campioni) in punti {
            nuovo.extend_from_slice(&campione.to_be_bytes());
            nuovo.extend_from_slice(&scostamento.to_be_bytes());
            nuovo.extend_from_slice(&campioni.to_be_bytes());
        }
        nuovo.push(if ultimo { 0x81 } else { 1 });
        nuovo.extend_from_slice(&u32::try_from(resto).unwrap_or(u32::MAX).to_be_bytes()[1..]);
        nuovo.resize(lungo + 4, 0);
        byte[del_riempimento..del_riempimento + lungo + 4].copy_from_slice(&nuovo);
        true
    }
}

/// I byte di un campione, letti una volta per tutte le corse.
fn byte_del_campione(formato: Formato) -> Option<Arc<Vec<u8>>> {
    static MP3: OnceLock<Option<Arc<Vec<u8>>>> = OnceLock::new();
    static FLAC: OnceLock<Option<Arc<Vec<u8>>>> = OnceLock::new();
    static FLAC_CD: OnceLock<Option<Arc<Vec<u8>>>> = OnceLock::new();
    static MP3_COPERTINA: OnceLock<Option<Arc<Vec<u8>>>> = OnceLock::new();
    static LEGGERA: OnceLock<Option<Arc<Vec<u8>>>> = OnceLock::new();
    if formato == Formato::Leggera {
        return LEGGERA
            .get_or_init(|| {
                let file = std::fs::File::open(campione(Formato::FlacCd)?).ok()?;
                let mut copia = Vec::new();
                rymembra_play::leggera::trascodifica(
                    rymembra_play::Sorgente {
                        track_id: 1,
                        media: Box::new(file),
                        estensione: Some("flac".to_owned()),
                        durata_ms: u64::try_from(DURATA_CAMPIONE.as_millis()).ok()?,
                        replaygain_db: None,
                        picco: None,
                        segmento: None,
                    },
                    &mut copia,
                    &AtomicBool::new(false),
                    rymembra_play::leggera::BITRATE_BPS,
                )
                .ok()?;
                Some(Arc::new(copia))
            })
            .clone();
    }
    let casella = match formato {
        Formato::Mp3 => &MP3,
        Formato::Mp3Copertina => &MP3_COPERTINA,
        Formato::Leggera => unreachable!("fatta qui sopra"),
        Formato::Flac => &FLAC,
        Formato::FlacCd => &FLAC_CD,
    };
    casella
        .get_or_init(|| {
            let file = campione(formato)?;
            std::fs::read(file).ok().map(Arc::new)
        })
        .clone()
}

// ── le sorgenti finte ───────────────────────────────────────────────────────

/// Una fetta di un file in memoria.
fn fetta(byte: &[u8], da: u64, quanti: u64) -> Vec<u8> {
    let inizio = usize::try_from(da).unwrap_or(usize::MAX).min(byte.len());
    let fine = inizio
        .saturating_add(usize::try_from(quanti).unwrap_or(usize::MAX))
        .min(byte.len());
    byte[inizio..fine].to_vec()
}

/// L'errore di una lettura lasciata a metà.
fn lasciata() -> AppError {
    AppError::new(ErrorCode::InternalAborted {
        what: Some("lettura sulla linea finta".to_owned()),
    })
}

/// Un file in memoria che consegna subito: sta sotto [`SuLinea`], che ci mette
/// il tempo.
#[derive(Debug)]
struct InMemoria(Arc<Vec<u8>>);

impl Sorgente for InMemoria {
    fn pezzo(&self, da: u64, quanti: u64) -> Result<Pezzo, AppError> {
        Ok(Pezzo {
            byte: fetta(&self.0, da, quanti),
            totale: Some(self.0.len() as u64),
            url_finale: None,
        })
    }
}

/// L'altro dispositivo, dietro la linea: ogni domanda `Leggi` paga il suo giro
/// e i suoi byte.
#[derive(Debug)]
struct DispositivoFinto {
    byte: Arc<Vec<u8>>,
    linea: Arc<Linea>,
}

impl crate::lontano::sfoglia::Pezzi for DispositivoFinto {
    fn pezzo(
        &self,
        _brano: i64,
        da: u64,
        quanti: u64,
        avanti: &dyn Fn() -> bool,
    ) -> Result<(Vec<u8>, u64, String), AppError> {
        let byte = fetta(&self.byte, da, quanti);
        if !self.linea.trasporta(byte.len() as u64, avanti, &mut |_| {}) {
            return Err(lasciata());
        }
        Ok((byte, self.byte.len() as u64, "v1".to_owned()))
    }

    /// Come il nodo vero: la testa dopo un giro, e poi i byte mentre passano.
    fn pezzo_a_tratti(
        &self,
        _brano: i64,
        da: u64,
        quanti: u64,
        avanti: &dyn Fn() -> bool,
        testa: &mut dyn FnMut(u64, &str) -> Result<(), AppError>,
        arriva: &mut dyn FnMut(&[u8]),
    ) -> Result<u64, AppError> {
        let byte = fetta(&self.byte, da, quanti);
        let mut consegnati = 0_usize;
        let mut della_testa = None;
        let passati = self
            .linea
            .trasporta(byte.len() as u64, avanti, &mut |passati| {
                if della_testa.is_none() {
                    della_testa = Some(testa(self.byte.len() as u64, "v1"));
                }
                if matches!(della_testa, Some(Ok(()))) {
                    let fino = consegnati
                        .saturating_add(usize::try_from(passati).unwrap_or(usize::MAX))
                        .min(byte.len());
                    arriva(&byte[consegnati..fino]);
                    consegnati = fino;
                }
            });
        if let Some(Err(err)) = della_testa {
            return Err(err);
        }
        if !passati {
            return Err(lasciata());
        }
        if della_testa.is_none() {
            // Una fetta vuota: la testa arriva lo stesso.
            testa(self.byte.len() as u64, "v1")?;
        }
        Ok(consegnati as u64)
    }
}

/// Chi ospita una sessione, dietro la linea.
#[derive(Debug)]
struct OspiteFinto {
    byte: Arc<Vec<u8>>,
    linea: Arc<Linea>,
}

impl crate::insieme::flusso::Pezzi for OspiteFinto {
    fn pezzo(
        &self,
        _gettone: &Gettone,
        da: u64,
        quanti: u64,
        _leggera: bool,
        annullata: &dyn Fn() -> bool,
    ) -> Result<(Vec<u8>, u64, bool), AppError> {
        // La copia leggera, sul banco, è un campione a sé (`Formato::Leggera`):
        // l'ospite manda i byte che ha.
        let byte = fetta(&self.byte, da, quanti);
        if !self
            .linea
            .trasporta(byte.len() as u64, &|| !annullata(), &mut |_| {})
        {
            return Err(lasciata());
        }
        Ok((byte, self.byte.len() as u64, false))
    }
}

// ── l'apertura ──────────────────────────────────────────────────────────────

/// Un brano aperto per il banco, con le misure del suo flusso (un file non ne
/// ha).
struct Aperto {
    brano: BranoAperto,
    misure: Option<Arc<Misure>>,
}

/// Apre il campione per il percorso chiesto, come fa l'applicazione: la
/// sorgente, la finestra scorrevole, l'involucro, il riconoscimento del
/// contenitore.
fn apri(
    percorso: Percorso,
    formato: Formato,
    byte: &Arc<Vec<u8>>,
    linea: &Arc<Linea>,
) -> Result<Aperto, AppError> {
    let durata_ms = u64::try_from(DURATA_CAMPIONE.as_millis()).unwrap();
    let estensione = Some(formato.estensione().to_owned());
    let sorgente_di = |media: Box<dyn rymembra_play::Flusso>| rymembra_play::Sorgente {
        track_id: 1,
        media,
        estensione: estensione.clone(),
        durata_ms,
        replaygain_db: None,
        picco: None,
        segmento: None,
    };
    let (sorgente, misure) = match percorso {
        Percorso::File => {
            let file = std::fs::File::open(campione(formato).expect("il campione c'è"))
                .expect("il campione si apre");
            (sorgente_di(Box::new(file)), None)
        }
        Percorso::Dispositivo => {
            let pezzi = DispositivoFinto {
                byte: Arc::clone(byte),
                linea: Arc::clone(linea),
            };
            let flusso = FlussoHttp::da_con(
                crate::lontano::sfoglia::sorgente_di_prova(pezzi, 1),
                super::tampone::politica(super::misure::Percorso::Dispositivo, durata_ms, false),
            )?;
            let misure = flusso.misure();
            // Una riga della libreria unica: `remoto`, cioè salti a grandi linee.
            (
                sorgente_di(Box::new(FlussoDiPari::nuovo(flusso, true))),
                Some(misure),
            )
        }
        Percorso::Insieme => {
            let pezzi = OspiteFinto {
                byte: Arc::clone(byte),
                linea: Arc::clone(linea),
            };
            let sorgente = crate::insieme::flusso::DaPari::nuovo(
                pezzi,
                Gettone([7; 16]),
                Arc::new(AtomicBool::new(false)),
            );
            let flusso = FlussoHttp::da_con(
                Box::new(sorgente),
                super::tampone::politica(super::misure::Percorso::Insieme, durata_ms, false),
            )?;
            let misure = flusso.misure();
            // Una voce di sessione: salti esatti.
            (
                sorgente_di(Box::new(FlussoDiPari::nuovo(flusso, false))),
                Some(misure),
            )
        }
        Percorso::Catalogo => {
            let sorgente = SuLinea::nuova(InMemoria(Arc::clone(byte)), Arc::clone(linea));
            let flusso = FlussoHttp::da(Box::new(sorgente))?;
            let misure = flusso.misure();
            let url = format!(
                "https://archive.org/download/banco/campione.{}",
                formato.estensione()
            );
            let scheda = SchedaSorgente {
                track_id: 1,
                collocazione: Collocazione::Catalogo {
                    fonte: Fonte::InternetArchive,
                    url: url.clone(),
                },
                durata_ms: i64::try_from(durata_ms).unwrap(),
                replaygain_db: None,
                picco: None,
            };
            (sorgente_da_flusso(&scheda, &url, flusso), Some(misure))
        }
        Percorso::Nuvola => {
            let sorgente = SuLinea::nuova(InMemoria(Arc::clone(byte)), Arc::clone(linea));
            let flusso = FlussoHttp::da_con(
                Box::new(sorgente),
                super::tampone::politica(super::misure::Percorso::Nuvola, durata_ms, false),
            )?;
            let misure = flusso.misure();
            // Come `sorgente_dal_cloud`: un flusso di rete, coi salti a grandi
            // linee.
            (
                sorgente_di(Box::new(FlussoDiPari::nuovo(flusso, true))),
                Some(misure),
            )
        }
    };
    let brano = BranoAperto::apri(sorgente, FORMATO)?;
    Ok(Aperto { brano, misure })
}

// ── la corsa ────────────────────────────────────────────────────────────────

/// I campioni a vuoto, divisi per quando sono caduti.
#[derive(Debug, Default, Clone, Copy)]
struct Vuoti {
    /// Nei primi due secondi dopo il primo suono: l'anello che si riempie.
    avvio: u64,
    /// A regime, fuori dai salti.
    regime: u64,
    /// A regime, dopo i primi quindici secondi.
    dopo_quindici: u64,
    /// Fra un salto e due secondi dopo il suo arrivo.
    salti: u64,
    /// A regime, le finestre di cinquanta millisecondi con dentro **e**
    /// musica **e** silenzio: il balbettio. Una pausa netta ne fa due, una
    /// quando comincia e una quando finisce; cento buchi da pochi millisecondi
    /// ne fanno quasi una per finestra.
    miste: u64,
}

/// I numeri di una corsa.
#[derive(Debug, Default)]
struct Esito {
    apertura_ms: u128,
    primo_suono_ms: Option<u128>,
    vuoti: Vuoti,
    salto_corto_ms: Option<u128>,
    salto_lungo_ms: Option<u128>,
    ritardo_comandi_ms: u64,
    giro_ms: u64,
    lettura_ms: u64,
    errori: usize,
    flusso: Option<Riassunto>,
}

/// I campioni a vuoto in millisecondi di silenzio.
fn ms_di_vuoto(campioni: u64) -> u64 {
    (campioni * 1000)
        .checked_div(u64::from(FORMATO.frequenza) * u64::from(FORMATO.canali))
        .unwrap_or(0)
}

/// Da microsecondi a millisecondi.
fn in_ms(us: u64) -> u64 {
    us.checked_div(1000).unwrap_or(0)
}

/// Salta a `bersaglio` e misura quanto passa prima che la musica esca da lì.
fn salta(motore: &Motore, bersaglio: u64) -> Option<u128> {
    let inizio = Instant::now();
    motore.vai_a(bersaglio);
    while inizio.elapsed() < Duration::from_secs(60) {
        let ms = motore.posizione().ms;
        // Solo dentro una finestra dopo il bersaglio: prima del salto la
        // posizione è quella vecchia, e non deve passare per un arrivo.
        if ms >= bersaglio + OLTRE_IL_BERSAGLIO_MS && ms < bersaglio + 20_000 {
            return Some(
                inizio
                    .elapsed()
                    .as_millis()
                    .saturating_sub(u128::from(OLTRE_IL_BERSAGLIO_MS)),
            );
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    None
}

/// Una corsa intera: apre, suona, comanda, salta, e conta.
fn corsa(
    percorso: Percorso,
    profilo: Profilo,
    formato: Formato,
    quanto: Duration,
) -> Option<Esito> {
    let byte = byte_del_campione(formato)?;
    let linea = Linea::nuova(profilo, 0x5EED);
    let (annuncia, annunci) = std::sync::mpsc::channel();
    let motore = Motore::avvia_senza_scheda(
        move |evento| {
            let _ = annuncia.send((Instant::now(), evento));
        },
        FORMATO,
    )
    .expect("il motore senza scheda parte");
    let mut esito = Esito::default();

    let partenza = Instant::now();
    let aperto = match apri(percorso, formato, &byte, &linea) {
        Ok(aperto) => aperto,
        Err(err) => {
            println!("BANCO;errore all'apertura: {}", err.code().kind().code());
            esito.errori = 1;
            return Some(esito);
        }
    };
    esito.apertura_ms = partenza.elapsed().as_millis();
    let misure = aperto.misure;
    motore.suona(aperto.brano);

    // Il primo suono: l'annuncio `Iniziato` esce quando il primo fotogramma
    // arriva all'orecchio.
    let mut suona_da = None;
    while suona_da.is_none() && partenza.elapsed() < Duration::from_secs(60) {
        match annunci.recv_timeout(Duration::from_millis(50)) {
            Ok((quando, Evento::Iniziato { .. })) => suona_da = Some(quando),
            Ok((_, Evento::Errore(_))) => esito.errori += 1,
            _ => {}
        }
    }
    let Some(suona_da) = suona_da else {
        return Some(esito);
    };
    esito.primo_suono_ms = Some(suona_da.duration_since(partenza).as_millis());
    // I tempi dell'apertura non contano fra quelli del regime.
    let _ = motore.ritira_i_tempi();

    let mut vuoti_prima = motore.vuoti();
    let mut dove_prima = motore.posizione().ms;
    let mut fine_del_salto: Option<Instant> = None;
    let mut salto_corto_fatto = false;
    let mut salto_lungo_fatto = false;
    let mut ultimo_volume = Instant::now();
    let mut alto = false;
    while suona_da.elapsed() < quanto {
        std::thread::sleep(Duration::from_millis(50));
        let passato = suona_da.elapsed();

        // Un comando ogni mezzo secondo, per tutta la corsa: il ritardo più
        // lungo fra tutti dice quanto il filo è rimasto fermo, qualunque cosa
        // stesse facendo la rete in quel momento.
        if ultimo_volume.elapsed() >= Duration::from_millis(500) {
            alto = !alto;
            motore.volume(if alto { 0.9 } else { 0.8 }, false);
            ultimo_volume = Instant::now();
        }

        if !salto_corto_fatto && passato >= quanto.mul_f32(0.3) {
            salto_corto_fatto = true;
            let bersaglio = motore.posizione().ms + SALTO_CORTO;
            esito.salto_corto_ms = salta(&motore, bersaglio);
            fine_del_salto = Some(Instant::now() + Duration::from_secs(2));
        }
        if !salto_lungo_fatto && passato >= quanto.mul_f32(0.5) {
            salto_lungo_fatto = true;
            let bersaglio = motore.posizione().ms + SALTO_LUNGO;
            esito.salto_lungo_ms = salta(&motore, bersaglio);
            fine_del_salto = Some(Instant::now() + Duration::from_secs(2));
        }

        let vuoti = motore.vuoti();
        let nuovi = vuoti - vuoti_prima;
        vuoti_prima = vuoti;
        let dove = motore.posizione().ms;
        let avanzata = dove.saturating_sub(dove_prima);
        dove_prima = dove;
        if fine_del_salto.is_some_and(|fine| Instant::now() < fine) {
            esito.vuoti.salti += nuovi;
        } else if passato < Duration::from_secs(2) {
            esito.vuoti.avvio += nuovi;
        } else {
            esito.vuoti.regime += nuovi;
            // Musica e silenzio nella stessa finestra: almeno dieci
            // millisecondi dell'una e dell'altro.
            if ms_di_vuoto(nuovi) >= 10 && avanzata >= 10 {
                esito.vuoti.miste += 1;
            }
            if passato >= Duration::from_secs(15) {
                esito.vuoti.dopo_quindici += nuovi;
            }
        }
        while let Ok((_, evento)) = annunci.try_recv() {
            if matches!(evento, Evento::Errore(_)) {
                esito.errori += 1;
            }
        }
    }
    let tempi = motore.ritira_i_tempi();
    esito.ritardo_comandi_ms = in_ms(tempi.ritardo_massimo_us);
    esito.giro_ms = in_ms(tempi.giro_massimo_us);
    esito.lettura_ms = in_ms(tempi.lettura_massima_us);
    esito.flusso = misure.map(|m| m.riassunto());
    motore.ferma();
    Some(esito)
}

/// Fa una corsa e ne stampa la riga.
fn misura(
    nome_percorso: &str,
    percorso: Percorso,
    nome_profilo: &str,
    profilo: Profilo,
    formato: Formato,
) {
    let quanto = std::env::var("RYMEMBRA_BANCO_SECONDI")
        .ok()
        .and_then(|s| s.parse::<u64>().ok())
        .map_or(CORSA_DI_SERIE, Duration::from_secs);
    let Some(esito) = corsa(percorso, profilo, formato, quanto) else {
        println!("BANCO;saltata: senza ffmpeg non ci sono i campioni");
        return;
    };
    let opzionale = |v: Option<u128>| v.map_or_else(|| "mai".to_owned(), |v| v.to_string());
    let flusso = esito.flusso.clone().unwrap_or_default();
    println!(
        "BANCO;{nome_percorso};{nome_profilo};{};corsa_s={};apertura_ms={};primo_suono_ms={};\
         vuoto_avvio_ms={};vuoto_regime_ms={};vuoto_dopo_15s_ms={};vuoto_salti_ms={};\
         salto_corto_ms={};salto_lungo_ms={};ritardo_comandi_ms={};giro_ms={};lettura_ms={};\
         errori={};richieste={};lasciate={};cadute={};in_volo={};byte={};primo_byte_medio_ms={};\
         primo_byte_max_ms={};attese={};attesa_somma_ms={};attesa_max_ms={};salti_flusso={};finestre_miste={}",
        formato.nome(),
        quanto.as_secs(),
        esito.apertura_ms,
        opzionale(esito.primo_suono_ms),
        ms_di_vuoto(esito.vuoti.avvio),
        ms_di_vuoto(esito.vuoti.regime),
        ms_di_vuoto(esito.vuoti.dopo_quindici),
        ms_di_vuoto(esito.vuoti.salti),
        opzionale(esito.salto_corto_ms),
        opzionale(esito.salto_lungo_ms),
        esito.ritardo_comandi_ms,
        esito.giro_ms,
        esito.lettura_ms,
        esito.errori,
        flusso.richieste,
        flusso.lasciate,
        flusso.cadute,
        flusso.in_volo_massimo,
        flusso.byte,
        flusso.primo_byte.media_ms(),
        flusso.primo_byte.massimo_ms,
        flusso.attese.quanti,
        flusso.attese.somma_ms,
        flusso.attese.massimo_ms,
        flusso.salti,
        esito.vuoti.miste,
    );
    let passi = |passi: &[rymembra_net::flusso::misure::Passo]| {
        passi
            .iter()
            .map(|p| format!("{}+{}@{}ms/{}ms", p.da, p.byte, p.partita_ms, p.durata_ms))
            .collect::<Vec<_>>()
            .join(" ")
    };
    println!(
        "BANCO-APERTURA;{nome_percorso};{nome_profilo};{};{}",
        formato.nome(),
        passi(&flusso.apertura)
    );
    println!(
        "BANCO-SALTO;{nome_percorso};{nome_profilo};{};{}",
        formato.nome(),
        passi(&flusso.ultimo_salto)
    );
}

/// Una prova per ogni corsa: `cargo test` le fa girare insieme, e cinque
/// minuti di musica restano cinque minuti d'orologio invece di un'ora e mezza.
macro_rules! corse {
    ($($nome:ident: $percorso:ident, $profilo:ident, $formato:ident;)*) => {
        $(
            #[test]
            #[ignore = "dura quanto la musica che suona: vedi il `//!`"]
            fn $nome() {
                misura(
                    stringify!($percorso),
                    Percorso::$percorso,
                    stringify!($profilo),
                    Profilo::$profilo,
                    Formato::$formato,
                );
            }
        )*
    };
}

corse! {
    banco_dispositivo_a_mp3: Dispositivo, A, Mp3;
    banco_dispositivo_a_flac: Dispositivo, A, Flac;
    banco_dispositivo_b_mp3: Dispositivo, B, Mp3;
    banco_dispositivo_b_flac: Dispositivo, B, Flac;
    banco_dispositivo_c_mp3: Dispositivo, C, Mp3;
    banco_dispositivo_c_flac: Dispositivo, C, Flac;
    banco_insieme_a_mp3: Insieme, A, Mp3;
    banco_insieme_a_flac: Insieme, A, Flac;
    banco_insieme_b_mp3: Insieme, B, Mp3;
    banco_insieme_b_flac: Insieme, B, Flac;
    banco_insieme_c_mp3: Insieme, C, Mp3;
    banco_insieme_c_flac: Insieme, C, Flac;
    banco_catalogo_a_mp3: Catalogo, A, Mp3;
    banco_catalogo_a_flac: Catalogo, A, Flac;
    banco_catalogo_b_mp3: Catalogo, B, Mp3;
    banco_catalogo_b_flac: Catalogo, B, Flac;
    banco_catalogo_c_mp3: Catalogo, C, Mp3;
    banco_catalogo_c_flac: Catalogo, C, Flac;
    banco_nuvola_a_mp3: Nuvola, A, Mp3;
    banco_nuvola_a_flac: Nuvola, A, Flac;
    banco_nuvola_b_mp3: Nuvola, B, Mp3;
    banco_nuvola_b_flac: Nuvola, B, Flac;
    banco_nuvola_c_mp3: Nuvola, C, Mp3;
    banco_nuvola_c_flac: Nuvola, C, Flac;
    banco_dispositivo_a_flac_cd: Dispositivo, A, FlacCd;
    banco_dispositivo_b_flac_cd: Dispositivo, B, FlacCd;
    banco_dispositivo_c_flac_cd: Dispositivo, C, FlacCd;
    banco_insieme_a_flac_cd: Insieme, A, FlacCd;
    banco_insieme_b_flac_cd: Insieme, B, FlacCd;
    banco_insieme_c_flac_cd: Insieme, C, FlacCd;
    banco_catalogo_a_flac_cd: Catalogo, A, FlacCd;
    banco_catalogo_b_flac_cd: Catalogo, B, FlacCd;
    banco_catalogo_c_flac_cd: Catalogo, C, FlacCd;
    banco_nuvola_a_flac_cd: Nuvola, A, FlacCd;
    banco_nuvola_b_flac_cd: Nuvola, B, FlacCd;
    banco_nuvola_c_flac_cd: Nuvola, C, FlacCd;
    banco_file_flac_cd: File, C, FlacCd;
    banco_file_mp3: File, C, Mp3;
    banco_file_flac: File, C, Flac;
    banco_relay_mp3: Dispositivo, R, Mp3;
    banco_relay_flac_cd: Dispositivo, R, FlacCd;
    banco_insieme_r_mp3: Insieme, R, Mp3;
    banco_insieme_r_mp3_copertina: Insieme, R, Mp3Copertina;
    banco_insieme_r_flac_cd: Insieme, R, FlacCd;
    banco_insieme_r_leggera: Insieme, R, Leggera;
}
