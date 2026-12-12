//! Il profilo: portarsi dietro Rymembra, non solo le sue impostazioni.
//!
//! Fino alla 2.3.0 questo modulo scriveva un JSON di diciassette preferenze e
//! diceva, in testa a sé stesso, che per il resto c'era il backup su Drive. Da
//! questa release porta anche la libreria — cronologia, voti, preferiti,
//! playlist, correzioni, testi, copertine, pacchetti skin — e il file è un
//! archivio `.ryprofile`.
//!
//! # I due si sovrappongono, ed è voluto
//!
//! La frase di prima («per quello c'è il backup su Drive») non è più vera, e
//! sostituirla con «adesso fa tutto questo» sarebbe raccontare male una scelta
//! precisa. I due meccanismi portano quasi le stesse cose e restano due, perché
//! rispondono a due domande diverse:
//!
//! - Il **backup** è automatico e continuo. Gira da solo ogni quarto d'ora,
//!   scrive in una cartella riservata del Drive di chi lo ha collegato, e
//!   risponde a «il portatile è caduto dalle scale». Presuppone un account, una
//!   rete, e un consenso dato mesi prima.
//! - Il **profilo** è un gesto. Lo si chiede, si sceglie dove metterlo, e sta su
//!   una chiavetta. Risponde a «mi hanno dato un computer nuovo e non voglio
//!   collegare niente», e funziona in un ufficio senza rete, su una macchina che
//!   non ha mai visto Google, e per una persona che non vuole che i propri
//!   ascolti passino da un servizio.
//!
//! Un meccanismo che funziona solo se hai un account non è una via di fuga: è
//! una dipendenza in più. Per questo i due si sovrappongono di proposito, e non
//! si è tolto niente all'uno per dare all'altro.
//!
//! # Un elenco di quel che **esce**, non di quel che resta
//!
//! Vale ancora, e vale solo per le **preferenze**. La ragione ha un nome:
//! `nuvola.dispositivo`.
//!
//! Quella chiave è l'identificativo con cui il backup distingue questo computer
//! dagli altri quando fonde le statistiche. Due macchine che dichiarano lo
//! stesso identificativo non danno nessun errore: si sovrascrivono a vicenda nel
//! backup, e il danno si scopre mesi dopo, guardando conteggi d'ascolto che non
//! tornano.
//!
//! Con un elenco di **esclusioni**, una chiave nuova viaggia per difetto — e la
//! prossima `nuvola.dispositivo` uscirebbe in silenzio, scritta da qualcuno che
//! non sapeva che questo file esistesse. Con un elenco di **inclusioni**, una
//! chiave nuova non viaggia finché qualcuno non la mette in [`CATALOGO`]: il
//! guasto peggiore diventa «una preferenza non si è portata dietro», che si nota
//! subito e non rompe niente.
//!
//! Perché «si nota subito» sia vero, l'esportazione **dichiara** cosa ha lasciato
//! fuori e perché. Un elenco di inclusioni silenzioso avrebbe lo stesso difetto
//! dell'altro, spostato di un passo.
//!
//! # I segreti non entrano, e non c'è nemmeno la riga che potrebbe
//!
//! Token, chiavi di sessione e segreti stanno nel portachiavi di sistema
//! (`rymembra_oauth::portachiavi`), e questo modulo non lo vede. Non è una
//! precauzione presa qui: è che non c'è niente da cui prenderli.
//!
//! La chiave dell'applicazione Last.fm è il caso limite che ha fatto scrivere
//! questa riga. Fino alla 2.3.0 stava in `settings`, con un commento che
//! diceva «non è un segreto»: viaggia in chiaro nell'indirizzo del consenso,
//! quindi tecnicamente non lo è. Ma un profilo si manda in giro, e quella è una
//! credenziale **personale** — chi la ottiene manda scrobble a nome di
//! qualcun altro finché non gliela si revoca. La 2.3.1 la travasa nel
//! portachiavi all'avvio (`crate::scrobble::CHIAVE_LFM_API_KEY`) e comunque non
//! sta in [`CATALOGO`]: una prova qui sotto lo tiene vero.
//!
//! # Cosa viaggia oltre le preferenze, e cosa no
//!
//! Il contenuto del profilo **è** quello della sincronia. Non una sua copia
//! riscritta: l'archivio contiene, byte per byte, lo stesso documento che
//! `rymembra_sync::documento::serializza` produrrebbe per questo dispositivo, più
//! un secondo documento per il complemento — vedi [`biblioteca`]. Riusare
//! invece di duplicare non è economia di righe: un secondo serializzatore
//! sarebbe una seconda idea di cosa sia un voto, e le due divergerebbero al
//! primo campo aggiunto da una parte sola.
//!
//! Restano **fuori** affinità, impronte e settimana: sono derivati
//! ricalcolabili, e il perché sta nel `//!` di [`biblioteca`]. Il manifesto li
//! elenca, perché chi apre l'archivio deve poter leggere cosa non c'è senza
//! doverlo dedurre da cosa c'è.
//!
//! # L'identità, e perché una libreria diversa prende solo le preferenze
//!
//! I documenti parlano per `track_key`. Su un'altra libreria quelle chiavi
//! nominano canzoni diverse o nessuna, e riversarci sopra una cronologia
//! d'ascolto vorrebbe dire attribuire a qualcuno ascolti che non ha fatto — in
//! silenzio, e senza modo di distinguerli dai propri.
//!
//! Quindi il manifesto porta un'`identita`: un identificativo che nasce con la
//! libreria e le resta addosso. Chi importa un profilo su una libreria **senza**
//! identità la adotta — è il caso della reinstallazione e del secondo computer
//! della stessa persona, cioè i due casi per cui il profilo esiste. Chi lo
//! importa su una libreria che ne ha già una **diversa** prende preferenze,
//! copertine e pacchetti skin, e la parte di libreria si rifiuta dicendolo.
//!
//! Nessuna terza chiave, e vale la pena scriverlo perché la tentazione c'è: dal
//! 2.3.1 `tracks` ha anche `content_key`, calcolata dai tag grezzi. L'abbinamento
//! resta `track_key`, che è quel che i documenti già in circolazione contengono,
//! e il manifesto lo dichiara nel campo `abbinamento`.
//!
//! # Un profilo è un dono, non un'autorità
//!
//! Niente cancella niente. Nessuna lapide del profilo si applica, nessuna
//! cartella si spegne, nessun cuore e nessun voto si tolgono, nessuna
//! preferenza si cancella, nessuna riga di libreria sparisce. Chi importa
//! aggiunge quel che gli manca; quel che aveva resta. È la differenza fra
//! questa funzione e un ripristino, e va detta dove si vede perché le due si
//! somigliano abbastanza da confondersi. Il documento di sincronia del profilo
//! passa per questo da `in_dono` prima della fusione, che è anche dove le date
//! nel futuro si tagliano ad adesso.
//!
//! # Perché l'importazione ha un piano
//!
//! Come ogni altra operazione irreversibile del programma. Un profilo cambia la
//! skin, il tema, le cartelle sorvegliate e l'equalizzatore tutti insieme, e
//! senza un piano l'unico modo di sapere cosa cambierà è guardare cos'è
//! cambiato. Il piano dice, chiave per chiave, cosa c'è adesso e cosa ci sarebbe
//! — e per i percorsi, quali di quelli che arrivano **non esistono su questo
//! computer**, che è il caso normale quando il profilo viene da una macchina
//! diversa.
//!
//! Il piano non è una previsione scritta altrove: è l'esecuzione, dentro una
//! transazione che viene abbandonata. Vale anche per la parte nuova, ed è
//! l'unica ragione per cui [`crate::sincronia::applica_in`] esiste.
//!
//! **La sola scrittura che il piano fa** è [`crate::sincronia::allinea`], e va
//! detta: mette le tabelle della sincronia in pari con la libreria — e, se un
//! brano nominato da una playlist è arrivato dopo la sua voce (una scansione
//! fatta dopo una lettura precedente), rimette quel brano in `playlist_tracks`
//! al suo posto. Non dipende dal profilo, e la passata automatica la farebbe
//! comunque entro pochi minuti, a sincronia accesa.
//! Sta fuori dalla transazione perché apre la sua, e ci sta di proposito: senza,
//! il piano confronterebbe l'archivio con uno stato che l'esecuzione non
//! userebbe, e i suoi numeri smetterebbero di essere quelli veri.
//!
//! # Il peso
//!
//! Un profilo con le copertine di una libreria vera pesa centinaia di megabyte.
//! Nessuna funzione di questo modulo tiene l'archivio in memoria: la raccolta
//! sotto il lucchetto produce due documenti piccoli, la scrittura copia i file
//! uno alla volta con il buffer di un `BufReader`, e la lettura estrae una voce
//! per volta direttamente sul disco. Vedi [`archivio`].

pub mod archivio;
pub mod biblioteca;
pub mod radici;

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use rusqlite::Connection;
use rymembra_domain::errors::{AppError, ErrorCode};
use serde::{Deserialize, Serialize};

use crate::library::db_error;
use crate::settings;

pub use radici::Rimappatura;

/// Cosa rappresenta una chiave, e quindi come la si tratta.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Genere {
    /// Una scelta: viaggia sempre.
    Preferenza,
    /// Un percorso sul disco: viaggia, ma su un'altra macchina può non esistere.
    Percorso,
}

/// Quel che esce, e cos'è.
///
/// L'unico posto in cui si decide che una chiave può lasciare questo computer.
/// Aggiungerne una qui è una riga; dimenticarsene costa una preferenza che non
/// si porta dietro, ed è per questo che l'omissione è il difetto che si vuole
/// avere invece dell'altro.
const CATALOGO: &[(&str, Genere)] = &[
    // ── l'aspetto ──
    (crate::preferenze::CHIAVE_TEMA, Genere::Preferenza),
    // La lingua viaggia, e su un'altra macchina può nominare un file che di là
    // non c'è: la finestra ripiega sul sistema, che è il comportamento giusto —
    // meglio dell'inglese imposto da un profilo scritto altrove.
    (crate::preferenze::CHIAVE_LINGUA, Genere::Preferenza),
    ("skin.active", Genere::Preferenza),
    ("skin.dynamicAccent", Genere::Preferenza),
    // Viaggia: «la X non spegne» è un'abitudine di chi ascolta, non un fatto di
    // questa macchina — al contrario di `player.output`, che è il nome di una
    // scheda audio. Su un altro computer nomina lo stesso vassoio.
    (crate::preferenze::CHIAVE_SECONDO_PIANO, Genere::Preferenza),
    // Viaggia, e più di ogni altra cosa in questo elenco: una preferenza di
    // accessibilità è esattamente quella che deve ritrovarsi identica su un
    // altro computer. Chi chiede meno movimento non lo chiede a una macchina.
    (
        crate::preferenze::CHIAVE_MOVIMENTO_RIDOTTO,
        Genere::Preferenza,
    ),
    // `ui.zoom` (`crate::preferenze::CHIAVE_ZOOM`) **non** c'è, ed è la sesta
    // omissione deliberata: l'unica in questa sezione, e sta proprio accanto
    // alla riga di sopra perché il confronto fra le due è la ragione.
    // «Meno movimento» vuol dire la stessa cosa su qualunque computer — è una
    // frase su chi guarda. «Tutto una volta e mezza» vuol dire una cosa sola su
    // **questo** monitor, a **questa** risoluzione, e per giunta **con la
    // scalatura di Windows già applicata sotto**: lo zoom di Rymembra è la
    // correzione che resta dopo quella del sistema operativo, quindi il numero
    // giusto qui dipende da entrambe. Portato altrove, dove almeno una delle
    // due è diversa, non descrive più niente. È la famiglia di `player.output`.
    //
    // A differenza di `player.spectrum.quality`, però, il danno **si vede**:
    // chi arriva su un portatile con la scalatura a 1,75 se ne accorge al primo
    // fotogramma e preme `Ctrl+0`, che è un tasto e non una caccia. L'omissione
    // pesa quindi meno delle altre — ma è un'omissione, e un elenco di
    // inclusioni si difende scrivendo perché una riga manca, non contando su
    // chi la ritroverà.
    // `ui.window.geometry` (`crate::preferenze::CHIAVE_GEOMETRIA_FINESTRA`)
    // **non** c'è, per la stessa ragione di `ui.zoom` ma senza la sua attenuante:
    // sono i pixel fisici di **questa** macchina — i suoi monitor, la loro
    // scalatura, dove l'utente ha appoggiato la finestra — e su un altro
    // computer descrivono uno schermo che non c'è. Il desktop la riporterebbe su
    // un monitor che esiste, ma una finestra che compare dove nessuno l'ha messa
    // è una sorpresa che non serve a niente. La prova la tiene fuori per
    // prefisso (`ui.window.`).
    // ── la riproduzione ──
    // `player.queue` **non** c'è, ed è la seconda ragione per cui questo elenco
    // è di inclusioni: contiene identificativi di righe di `tracks`, che su
    // un'altra libreria nominano canzoni diverse o nessuna. Le playlist invece
    // adesso viaggiano, e non è una contraddizione: quelle si fondono per
    // `track_key`, che è l'identità del brano, mentre la coda è un elenco di
    // `id`, che è l'identità di una **riga**.
    ("player.volume", Genere::Preferenza),
    ("player.eq", Genere::Preferenza),
    ("player.eq.presets", Genere::Preferenza),
    ("player.replaygain", Genere::Preferenza),
    // Viaggia, al contrario del timer di spegnimento: «continua quando la coda
    // finisce» è come uno vuole che il lettore si comporti, e vale su ogni
    // macchina. Il timer invece è una decisione di stasera, e ritrovarlo su un
    // altro computer sarebbe una musica che si spegne da sola senza motivo.
    ("player.autoplay", Genere::Preferenza),
    // Viaggia per la stessa ragione: quanto si vuole che due brani si
    // sovrappongano è un gusto d'ascolto, non un fatto di questa macchina.
    ("player.crossfade", Genere::Preferenza),
    // Viaggiano tutte e due: quante barre si vogliono vedere e se la scena
    // parte accesa sono gusti di chi guarda, e restano veri su qualunque
    // computer. Le barre erano una promessa che il codice faceva senza
    // mantenerla — la carta di `CHIAVE_SPETTRO_BANDE` diceva che la scelta non
    // sparisce cambiando dispositivo, e l'unico meccanismo che la può portare
    // altrove è questo elenco, dove non c'era.
    (crate::playback::CHIAVE_SPETTRO_BANDE, Genere::Preferenza),
    (crate::playback::CHIAVE_SPETTRO_VISIBILE, Genere::Preferenza),
    // Viaggia, e sta fra i gusti e non fra i fatti di questa macchina: «voglio
    // leggere com'è fatto il file che sto sentendo» è un'abitudine di chi
    // ascolta, e resta vera su qualunque computer. Al contrario della qualità
    // dello spettro qui sotto, questa riga non descrive nessun hardware — dice
    // se una riga di testo si disegna, e quella riga costa uguale su un fisso e
    // su un portatile.
    (crate::playback::CHIAVE_FORMATO_VISIBILE, Genere::Preferenza),
    // `player.output` **non** c'è, ed è l'altra faccia di `player.queue`: è il
    // nome di una scheda audio, cioè il fatto di questa macchina per
    // eccellenza. Portarlo altrove vorrebbe dire arrivare su un computer con
    // scritto «FiiO K11» in una preferenza che là non nomina niente — non
    // rotto, perché `dispositivi::scegli` ripiega sul predefinito, ma una
    // riga di impostazioni che indica un oggetto inesistente. L'omissione qui
    // è deliberata: la prova che la tiene tale sta in fondo al file.
    // `player.spectrum.quality` **non** c'è, ed è la terza omissione
    // deliberata di questo elenco. La ragione è quella di `player.output`: è un
    // fatto di questa macchina, non un gusto di chi ascolta — «alta» vuol dire
    // «quel che questa scheda video regge», e portata da un fisso a un
    // portatile descrive un hardware che di là non esiste.
    //
    // A differenza delle altre due, però, il danno sarebbe **invisibile**. Una
    // coda che nomina righe sbagliate si vede subito; un'uscita audio che non
    // c'è ripiega sul predefinito e si nota. Qui la scena continua a
    // disegnarsi: solo peggio, e più calda, su una macchina che nessuno ha
    // misurato. Un difetto che non si manifesta è un difetto che non si
    // corregge, ed è la ragione per cui l'omissione qui conta più delle altre.
    // `audio.latenza_ms` **non** c'è, ed è la quarta omissione deliberata,
    // sorella di `player.output`: è il ritardo misurato — e poi ritoccato a
    // mano — fra quel che il lettore crede di aver suonato e quel che esce
    // dalle casse **di questa catena**. Cambia con la scheda, col driver e con
    // le cuffie; portarlo su un altro computer vorrebbe dire spostare i testi
    // di un decimo di secondo dalla parte sbagliata, in silenzio e senza che
    // nessuno colleghi le due cose. Vale la stessa nota di
    // `player.spectrum.quality`: il danno sarebbe invisibile.
    // `audio.latenza_per_uscita` **non** c'è nemmeno lei, ed è la stessa
    // omissione detta per ogni uscita: un numero per scheda, con il nome della
    // scheda come chiave. Fuori di qui le ragioni sono due invece di una — i
    // numeri descrivono catene che di là non esistono, e i nomi sono quelli di
    // `player.output`, che non nominano niente. Tutto `audio.` è fatto di
    // questa macchina, e la prova in fondo al file lo tiene vero per prefisso.
    // `player.tampone_rete` **non** c'è, ed è un'altra omissione deliberata:
    // quanta musica tenere davanti al cursore per i brani in rete dipende
    // dalla linea di questa macchina — il telefono sui dati mobili, il
    // computer sulla fibra — e non dal gusto di chi ascolta. Portarla altrove
    // vorrebbe dire correggere una rete con i numeri di un'altra.
    // ── la tastiera ──
    (crate::preferenze::CHIAVE_SCORCIATOIE, Genere::Preferenza),
    // ── gli automatismi ──
    ("enrich.auto", Genere::Preferenza),
    ("scrobble.attivo", Genere::Preferenza),
    ("nuvola.attivo", Genere::Preferenza),
    // Le due scelte su cosa esce verso la rete, e mancavano. Tutte e due sono
    // decisioni di chi usa il programma — «non dire a LRCLIB cosa ascolto»,
    // «non chiedere a GitHub se c'è una versione nuova» — e una scelta di
    // riservatezza che non si porta dietro è la peggiore da perdere: sul
    // computer nuovo si riaccende da sola, e nessuno se ne accorge finché le
    // richieste non sono già partite.
    ("testi.rete", Genere::Preferenza),
    ("aggiornamenti.attivo", Genere::Preferenza),
    // ── la prima volta ──
    // Il giro guidato già visto: è la persona ad averlo visto, non il computer.
    // Senza, reinstallare o cambiare macchina lo riproponeva da capo a chi
    // l'aveva già chiuso.
    (crate::preferenze::CHIAVE_GIRO_VISTO, Genere::Preferenza),
    // `scrobble.lastfm.api_key` **non** c'è, ed è la quinta omissione
    // deliberata — la sola che riguardi una credenziale. Non è un segreto nel
    // senso stretto: viaggia in chiaro nell'indirizzo del consenso, e chiunque
    // guardi quella barra la vede. È però **personale**, cioè legata a un
    // account di sviluppatore che una persona ha registrato a suo nome; chi la
    // prende manda scrobble come lei finché non gliela si revoca. Un profilo è
    // fatto per essere passato in giro, e una credenziale personale dentro un
    // file che si passa in giro è la definizione del guasto. Dalla 2.3.1 sta nel
    // portachiavi, che è il posto dove questo modulo non arriva.
    // ── «Ascolta insieme» ──
    // `insieme.*` **non** c'è, nessuna delle quattro, ed è la settima
    // omissione deliberata. L'interruttore, il nome del PC, gli indirizzi
    // scritti a mano e il dialogo del firewall già visto sono tutti fatti di
    // **questa** macchina e di **questa** rete: un profilo portato in ufficio
    // accenderebbe da solo una porta in ascolto su un PC che non l'ha chiesto,
    // col nome di un altro computer, a cercare indirizzi della rete di casa.
    // Di tutte le omissioni è quella con il danno peggiore, perché tocca il
    // firewall di qualcun altro. La prova lo tiene vero per prefisso, e
    // l'importazione lo tiene vero anche per un profilo scritto a mano: una
    // chiave fuori da questo elenco finisce fra le sconosciute e non si scrive.
    //
    // Fuori anche la tabella `insieme_pari`, i PC associati, e non serve una
    // riga per dirlo: la biblioteca porta solo le tabelle che nomina. Una
    // fiducia data da questo PC a una chiave, ritrovata su un altro, direbbe
    // che si fida di qualcuno a cui nessuno di là ha mai confermato un codice.
    // ── i percorsi ──
    // Viaggiano, e il piano dice quali non esistono di qua. L'alternativa —
    // lasciarli fuori — renderebbe inutile il caso più comune di tutti: la
    // reinstallazione sulla stessa macchina.
    ("library.roots", Genere::Percorso),
    ("download.folder", Genere::Percorso),
];

/// Come si riconosce un file di profilo.
pub use archivio::FIRMA;

/// La versione del formato v1: un JSON, che si legge ancora e non si scrive più.
const VERSIONE_V1: u32 = 1;

/// Quante cartelle diverse il piano di un profilo chiede al disco, al massimo.
///
/// Il numero delle radici lo decide il file, non chi lo importa, e una sonda
/// verso un'unità di rete che non risponde costa secondi sotto il lucchetto
/// della libreria. Oltre il tetto i percorsi valgono «da verificare» come
/// quelli di rete sconosciuti: si propongono da rimappare, non spariscono.
const MAX_SONDE: usize = 16;

/// La chiave sotto cui sta l'identità di questa libreria.
///
/// Non sta in [`CATALOGO`] e non ci deve stare: è la cosa che distingue questa
/// libreria dalle altre, e portarla in giro come preferenza farebbe di due
/// librerie diverse una sola — cioè esattamente il guasto che esiste per
/// impedire. Viaggia nel **manifesto**, che è un posto in cui si legge e non si
/// scrive.
pub const CHIAVE_IDENTITA: &str = "profilo.identita";

/// Cosa il profilo lascia fuori di proposito, come lo dichiara il manifesto.
///
/// Testo e non codici: è un elenco che si legge aprendo l'archivio con un
/// gestore di file qualunque, e chi lo apre non ha il nostro schema sotto mano.
const FUORI: &[&str] = &[
    "i file musicali",
    "i token e le credenziali (stanno nel portachiavi di sistema)",
    "l'identificativo di dispositivo del backup (nuvola.dispositivo)",
    "la coda di riproduzione (nomina righe di questa libreria)",
    "l'uscita audio, la qualità dello spettro e le latenze d'uscita (fatti di questa macchina)",
    "i nodi aperti del pannello Cartelle (percorsi di questa macchina)",
    "l'affinità, le impronte sonore e la settimana (derivati ricalcolabili)",
    "l'arricchimento in database (ri-derivabile da una passata)",
    "«Ascolta insieme»: i PC associati, il nome di questo PC e gli indirizzi (fatti di questa macchina)",
    "le cartelle dal cloud: gli account collegati, le app registrate presso Google, Microsoft e Dropbox, e lo specchio dei servizi (fatti di questa macchina; le cartelle scelte viaggiano)",
    "il sottofondo del telefono: «Resta attiva in sottofondo» e «Parti con l'auto» (fatti di questo telefono: la sua batteria, il produttore che lo lascia vivere o no, e l'auto in cui lo si collega: su un altro telefono farebbero partire la musica da sola)",
    "il sottofondo del computer: le etichette del vassoio e la risposta alla proposta di partire con Windows (fatti di questa macchina e di questa installazione; «Avvia con Windows» sta nel registro di Windows, non nella libreria)",
    "la posizione e la misura della finestra (fatte dei pixel dei monitor di questa macchina e della loro scalatura: portate su un altro computer aprirebbero la finestra dove lì non c'è uno schermo)",
    "le Novità già viste: la versione di cui si è letta la finestra delle Novità (la storia di questa installazione: portata su un altro computer nasconderebbe le novità che lì sono nuove)",
    "le risposte «Lasciali» alle righe che un dispositivo collegato non manda più (la storia di questa macchina con quei dispositivi: su un altro computer nasconderebbero la domanda per cataloghi che lì nessuno ha mai visto)",
];

/// Il file v1, come sta sul disco.
///
/// Resta **leggibile** e non si scrive più. La struttura è quella di sempre,
/// intatta, e nell'archivio v2 questo stesso documento è `preferenze.json`: chi
/// apre un `.ryprofile` con un gestore di archivi trova dentro il file che
/// prima stava fuori.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct SuDisco {
    /// La firma, per non provare a leggere un JSON qualunque. Si scrive
    /// [`FIRMA`]; si legge anche quella di prima, e il campo dei file di prima si
    /// chiamava `aether`.
    #[serde(alias = "aether")]
    rymembra: String,
    /// La versione del formato.
    versione: u32,
    /// Quando è stato scritto, in millisecondi.
    creato_ms: i64,
    /// Le chiavi e i loro valori.
    voci: BTreeMap<String, String>,
}

// ── l'identità della libreria ───────────────────────────────────────────────

/// L'identità di questa libreria, creandola se non c'è.
///
/// `genera` produce un identificativo nuovo. Gliela si passa invece di
/// generarlo qui per la stessa ragione per cui si passa `esiste`: la casualità
/// del sistema operativo sta in `rymembra-oauth`, e questo crate non la vede — e
/// così le prove girano deterministiche.
///
/// # Errori
///
/// `db.queryFailed` se la lettura o la scrittura falliscono, più quelli di
/// `genera`.
pub fn identita(
    connection: &Connection,
    genera: &dyn Fn() -> Result<String, AppError>,
) -> Result<String, AppError> {
    if let Some(id) =
        settings::read(connection, CHIAVE_IDENTITA)?.filter(|id| !id.trim().is_empty())
    {
        return Ok(id);
    }
    let id = genera()?;
    settings::write(connection, CHIAVE_IDENTITA, &id)?;
    Ok(id)
}

// ── esportare: la raccolta, sotto il lucchetto ──────────────────────────────

/// Tutto ciò che serve a scrivere un archivio, letto in una finestra sola.
///
/// La divisione in due fasi è la disciplina dei lucchetti scritta nei tipi:
/// [`raccogli`] gira **sotto** il lucchetto della libreria e costa
/// millisecondi, [`scrivi`] gira **fuori** da ogni lucchetto e può costare
/// minuti perché legge migliaia di jpeg dal disco. Se fossero una funzione
/// sola, esportare un profilo terrebbe ferma la riproduzione per tutto il
/// tempo del salvataggio.
#[derive(Debug, Clone)]
pub struct Raccolto {
    /// Le preferenze, nel formato v1 intatto.
    pub preferenze: SuDisco,
    /// Quali chiavi presenti nel database sono rimaste qui.
    pub lasciate: Vec<String>,
    /// Le chiavi del catalogo che in questa libreria non ci sono: vanno nel
    /// manifesto, vedi [`archivio::Manifesto::assenti`].
    pub assenti: Vec<String>,
    /// Il documento di sincronia, già serializzato e compresso.
    ///
    /// Byte per byte quello che `rymembra_sync::documento::serializza`
    /// produrrebbe: è il riuso, e non una copia.
    pub sincronia: Vec<u8>,
    /// Quel che il documento di sincronia non copre.
    pub biblioteca: biblioteca::Biblioteca,
    /// L'identità di questa libreria.
    pub identita: String,
    /// Come si chiama questo dispositivo.
    pub dispositivo: String,
    /// Quando si è raccolto, in millisecondi.
    pub creato_ms: i64,
}

/// Legge dal database tutto quel che un profilo da portare altrove porta.
///
/// **Sotto il lucchetto**, e in una finestra sola: `allinea`, `contenuto` e la
/// raccolta della biblioteca devono descrivere la stessa libreria, non tre
/// istanti diversi.
///
/// `skin` e `bozze` sono le impronte dei pacchetti su disco, e arrivano da
/// fuori come già fa `sincronia::contenuto`: i pacchetti stanno in una cartella
/// e questo crate non la apre.
///
/// **Scrive l'identità** della libreria se non ne ha una: è il momento in cui
/// nasce, perché un profilo che esce deve poter dire di quale libreria è. Una
/// copia di sicurezza non è un profilo che esce, e passa da
/// [`raccogli_copia`].
///
/// # Errori
///
/// `db.queryFailed` se una lettura o l'allineamento falliscono; quelli di
/// `genera_identita`.
pub fn raccogli(
    connection: &mut Connection,
    dispositivo: &str,
    skin: BTreeMap<String, String>,
    bozze: BTreeMap<String, String>,
    adesso_ms: i64,
    genera_identita: &dyn Fn() -> Result<String, AppError>,
) -> Result<Raccolto, AppError> {
    let identita = identita(connection, genera_identita)?;
    raccogli_con(connection, dispositivo, skin, bozze, adesso_ms, identita)
}

/// Legge dal database quel che serve a una **copia di sicurezza**.
///
/// Una copia è una fotografia, e una fotografia non cambia quel che fotografa:
/// l'identità non si crea. Una libreria che non ne ha — la reinstallazione, il
/// secondo computer — la ritrova nel profilo che sta per leggere (vedi
/// [`esegui`]); se la copia gliene scrivesse una a caso, subito prima, quel
/// profilo vedrebbe «un'altra libreria» e ne rifiuterebbe la parte di libreria
/// (T3-1). Il manifesto della copia porta allora un'identità vuota, che è la
/// verità: quella libreria non ne aveva. [`annulla`] non se ne accorge, perché
/// butta via la parte di libreria prima di confrontarla.
///
/// Per il resto è [`raccogli`]: `allinea` mette le tabelle della sincronia in
/// pari, ed è la stessa scrittura che l'importazione fa un attimo dopo.
///
/// # Errori
///
/// `db.queryFailed` se una lettura o l'allineamento falliscono.
pub fn raccogli_copia(
    connection: &mut Connection,
    dispositivo: &str,
    skin: BTreeMap<String, String>,
    bozze: BTreeMap<String, String>,
    adesso_ms: i64,
) -> Result<Raccolto, AppError> {
    let identita = settings::read(connection, CHIAVE_IDENTITA)?
        .filter(|id| !id.trim().is_empty())
        .unwrap_or_default();
    raccogli_con(connection, dispositivo, skin, bozze, adesso_ms, identita)
}

/// Il corpo di [`raccogli`] e [`raccogli_copia`], con l'identità già decisa.
fn raccogli_con(
    connection: &mut Connection,
    dispositivo: &str,
    skin: BTreeMap<String, String>,
    bozze: BTreeMap<String, String>,
    adesso_ms: i64,
    identita: String,
) -> Result<Raccolto, AppError> {
    crate::sincronia::allinea(connection, dispositivo, adesso_ms)?;

    let contenuto = crate::sincronia::contenuto(connection, dispositivo, skin, bozze)?;
    let documento = rymembra_sync::Documento::nuovo(dispositivo, contenuto, adesso_ms);
    let sincronia = rymembra_sync::documento::serializza(&documento)?;

    let mut biblioteca = biblioteca::raccogli(connection)?;
    biblioteca.ascolti_altrui = biblioteca::ascolti_altrui(connection, dispositivo)?;

    let mut voci = BTreeMap::new();
    for (chiave, _) in CATALOGO {
        if let Some(valore) = settings::read(connection, chiave)? {
            voci.insert((*chiave).to_owned(), valore);
        }
    }
    let lasciate = lasciate(connection, &voci)?;
    let assenti = CATALOGO
        .iter()
        .map(|(chiave, _)| *chiave)
        .filter(|chiave| !voci.contains_key(*chiave))
        .map(str::to_owned)
        .collect();

    Ok(Raccolto {
        preferenze: SuDisco {
            rymembra: FIRMA.to_owned(),
            versione: VERSIONE_V1,
            creato_ms: adesso_ms,
            voci,
        },
        lasciate,
        assenti,
        sincronia,
        biblioteca,
        identita,
        dispositivo: dispositivo.to_owned(),
        creato_ms: adesso_ms,
    })
}

/// Le chiavi che stanno nel database e che il catalogo non porta via.
fn lasciate(
    connection: &Connection,
    portate: &BTreeMap<String, String>,
) -> Result<Vec<String>, AppError> {
    let mut istruzione = connection
        .prepare("SELECT key FROM settings ORDER BY key")
        .map_err(|err| db_error("elenco delle impostazioni", &err))?;
    let righe = istruzione
        .query_map([], |riga| riga.get::<_, String>(0))
        .map_err(|err| db_error("lettura delle impostazioni", &err))?;

    let mut fuori = Vec::new();
    for riga in righe {
        let chiave = riga.map_err(|err| db_error("lettura di una impostazione", &err))?;
        if !portate.contains_key(&chiave) {
            fuori.push(chiave);
        }
    }
    Ok(fuori)
}

// ── esportare: la scrittura, fuori da ogni lucchetto ────────────────────────

/// Dove stanno i file che l'archivio deve inghiottire.
pub struct Sorgenti<'a> {
    /// Lo store delle copertine. `Stato::copertine()` non chiede il lucchetto,
    /// ed è la ragione per cui questa fase può stare fuori.
    pub copertine: &'a crate::covers::CoverStore,
    /// I pacchetti skin installati: identificativo → file `.ryskin`.
    pub skin: BTreeMap<String, PathBuf>,
    /// Le bozze dello Studio: identificativo → file `skin.json`.
    pub bozze: BTreeMap<String, PathBuf>,
}

/// Cos'è uscito.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Esportazione {
    /// Dove è finito.
    pub percorso: String,
    /// Quante preferenze ha portato via.
    pub voci: usize,
    /// Quali chiavi presenti nel database sono rimaste qui.
    ///
    /// Dichiarate e non taciute: un elenco di inclusioni silenzioso avrebbe lo
    /// stesso difetto di uno di esclusioni, spostato di un passo.
    pub lasciate: Vec<String>,
    /// Quante righe di cronologia.
    pub cronologia: usize,
    /// Quante copertine distinte.
    pub copertine: usize,
    /// Quanti pacchetti skin.
    pub skin: usize,
    /// Quante bozze dello Studio.
    pub bozze: usize,
    /// Quanto pesa il file.
    pub byte: u64,
    /// Pesa più di mezzo gigabyte.
    ///
    /// Si dice invece di scriverlo in silenzio: mezzo gigabyte è il punto in
    /// cui un file smette di essere una cosa che si mette su una chiavetta
    /// senza pensarci, e chi lo scopre dopo lo scopre mentre non c'è più posto.
    pub pesante: bool,
}

/// A che punto è un'esportazione o un'importazione.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Passo {
    /// Quante voci sono state fatte.
    pub fatti: usize,
    /// Quante ne sono in tutto.
    pub totale: usize,
}

/// Scrive l'archivio, una voce alla volta.
///
/// **Fuori da ogni lucchetto.** Legge migliaia di jpeg dal disco e li copia
/// dentro lo zip senza tenerne in memoria più di uno alla volta.
///
/// # Errori
///
/// `profile.tooLarge` se il profilo supera i limiti che la lettura ammette,
/// prima di aprire il file (mai per la copia di sicurezza: vedi
/// [`controlla_limiti`]); `fs.writeFailed` se la scrittura fallisce;
/// `internal.unexpected` se la serializzazione dei due documenti fallisce.
pub fn scrivi(
    raccolto: &Raccolto,
    sorgenti: &Sorgenti<'_>,
    destinazione: &Path,
    avanza: &dyn Fn(Passo),
) -> Result<Esportazione, AppError> {
    let impronte = raccolto.biblioteca.impronte();
    let totale = 3 + impronte.len() + sorgenti.skin.len() + sorgenti.bozze.len();
    let mut fatti = 0;
    let annota = |fatti: &mut usize| {
        *fatti += 1;
        avanza(Passo {
            fatti: *fatti,
            totale,
        });
    };

    let manifesto = archivio::Manifesto {
        rymembra: FIRMA.to_owned(),
        versione: archivio::VERSIONE,
        creato_ms: raccolto.creato_ms,
        identita: raccolto.identita.clone(),
        dispositivo: raccolto.dispositivo.clone(),
        applicazione: env!("CARGO_PKG_VERSION").to_owned(),
        abbinamento: "track_key".to_owned(),
        contiene: archivio::Contiene {
            preferenze: raccolto.preferenze.voci.len(),
            sincronia: true,
            biblioteca: true,
            copertine: impronte.len(),
            skin: sorgenti.skin.len(),
            bozze: sorgenti.bozze.len(),
        },
        fuori: FUORI.iter().map(|riga| (*riga).to_owned()).collect(),
        assenti: raccolto.assenti.clone(),
    };

    // Le quattro voci che stanno in memoria si preparano **prima** di aprire
    // il file: servono al controllo dei limiti qui sotto.
    let testo_manifesto = testo_json(&manifesto)?;
    let testo_preferenze = testo_json(&raccolto.preferenze)?;
    let nome_sincronia = archivio::nome_sincronia(&raccolto.dispositivo);
    let testo_biblioteca = biblioteca::serializza(&raccolto.biblioteca)?;

    if !e_copia_di_sicurezza(destinazione) {
        controlla_limiti(
            destinazione,
            &[
                (archivio::NOME_MANIFESTO, testo_manifesto.len()),
                (archivio::NOME_PREFERENZE, testo_preferenze.len()),
                (nome_sincronia.as_str(), raccolto.sincronia.len()),
                (archivio::NOME_BIBLIOTECA, testo_biblioteca.len()),
            ],
            impronte.len(),
            sorgenti,
        )?;
    }

    let mut scrittore = archivio::Scrittore::crea(destinazione)?;

    scrittore.aggiungi_testo(archivio::NOME_MANIFESTO, &testo_manifesto)?;
    annota(&mut fatti);
    scrittore.aggiungi_testo(archivio::NOME_PREFERENZE, &testo_preferenze)?;
    annota(&mut fatti);
    scrittore.aggiungi_byte(&nome_sincronia, &raccolto.sincronia)?;
    scrittore.aggiungi_testo(archivio::NOME_BIBLIOTECA, &testo_biblioteca)?;
    annota(&mut fatti);

    let mut copertine = 0;
    for hash in &impronte {
        // La piena e la miniatura. La miniatura non è un lusso: è quel che
        // l'elenco disegna, ed è sedici volte meno pixel — un profilo senza
        // miniature costringerebbe l'altro computer a ricodificarle tutte alla
        // prima apertura della libreria.
        if scrittore.aggiungi_file(
            &archivio::nome_copertina(hash, false),
            &sorgenti.copertine.path_for(hash),
        )? {
            copertine += 1;
        }
        scrittore.aggiungi_file(
            &archivio::nome_copertina(hash, true),
            &sorgenti.copertine.thumbnail_path_for(hash),
        )?;
        annota(&mut fatti);
    }

    let mut skin = 0;
    for (id, percorso) in &sorgenti.skin {
        if archivio::id_sicuro(id) && scrittore.aggiungi_file(&archivio::nome_skin(id), percorso)? {
            skin += 1;
        }
        annota(&mut fatti);
    }
    let mut bozze = 0;
    for (id, percorso) in &sorgenti.bozze {
        if archivio::id_sicuro(id)
            && scrittore.aggiungi_file(&archivio::nome_bozza(id), percorso)?
        {
            bozze += 1;
        }
        annota(&mut fatti);
    }

    let byte = scrittore.chiudi()?;

    Ok(Esportazione {
        percorso: destinazione.display().to_string(),
        voci: raccolto.preferenze.voci.len(),
        lasciate: raccolto.lasciate.clone(),
        cronologia: raccolto.biblioteca.cronologia.len(),
        copertine,
        skin,
        bozze,
        byte,
        pesante: byte > archivio::limiti::AVVISO,
    })
}

/// L'esportazione rispetta i limiti che la lettura impone?
///
/// [`archivio::Lettore::apri`] rifiuta l'archivio **intero** se le voci sono più
/// di [`archivio::limiti::MAX_VOCI`] o se una voce dichiara più di
/// [`archivio::limiti::MAX_VOCE`]; la scrittura non guardava né l'uno né
/// l'altro. Una libreria grande — anni di cronologia importata, tutti i testi,
/// centomila copertine — produceva un profilo che diceva «fatto» e che sul
/// computer nuovo nessuna versione sapeva riaprire. Qui ci si ferma prima di
/// aprire il file, e il profilo di prima, se c'era, resta com'è.
///
/// Le voci si contano per eccesso: ogni copertina con la sua miniatura, ogni
/// pacchetto, anche se al momento di scriverli qualche file mancasse. Le
/// copertine non si misurano una per una: lo store le salva già ridotte (vedi
/// `covers::MAX_LATO`), molto sotto il tetto. Pacchetti e bozze sì, che sono
/// pochi.
///
/// **Non** per la copia di sicurezza: è la decisione presa per questo difetto.
/// Senza copia l'importazione non parte, e un controllo lì toglierebbe a chi ha
/// una libreria oltre il limite anche l'importazione di un profilo di sole
/// preferenze, che oggi riesce. Vedi [`e_copia_di_sicurezza`].
///
/// # Errori
///
/// `profile.tooLarge` con la voce troppo grande, i suoi byte e il limite
/// (o, per troppe voci, la voce vuota e i due conteggi); la causa ripete il
/// tutto per esteso con la destinazione. Non `fs.writeFailed`: il disco non
/// c'entra, e la sua frase manderebbe a cercare spazio libero e permessi.
fn controlla_limiti(
    destinazione: &Path,
    in_memoria: &[(&str, usize)],
    copertine: usize,
    sorgenti: &Sorgenti<'_>,
) -> Result<(), AppError> {
    let oltre = |voce: &str, quanto: u64, limite: u64, dettaglio: String| {
        AppError::new(ErrorCode::ProfileTooLarge {
            voce: voce.to_owned(),
            byte: quanto,
            limite,
        })
        .with_cause(format!("{}: {dettaglio}", destinazione.display()))
    };
    let voci = in_memoria
        .len()
        .saturating_add(copertine.saturating_mul(2))
        .saturating_add(sorgenti.skin.len())
        .saturating_add(sorgenti.bozze.len());
    if voci > archivio::limiti::MAX_VOCI {
        return Err(oltre(
            "",
            u64::try_from(voci).unwrap_or(u64::MAX),
            u64::try_from(archivio::limiti::MAX_VOCI).unwrap_or(u64::MAX),
            format!(
                "sarebbero {voci} voci, oltre il limite di {}",
                archivio::limiti::MAX_VOCI
            ),
        ));
    }
    for (nome, byte) in in_memoria {
        let byte = u64::try_from(*byte).unwrap_or(u64::MAX);
        if byte > archivio::limiti::MAX_VOCE {
            return Err(oltre(
                nome,
                byte,
                archivio::limiti::MAX_VOCE,
                format!(
                    "«{nome}» sarebbe di {byte} byte, oltre il limite di {}",
                    archivio::limiti::MAX_VOCE
                ),
            ));
        }
    }
    for percorso in sorgenti.skin.values().chain(sorgenti.bozze.values()) {
        let byte = std::fs::metadata(percorso).map_or(0, |meta| meta.len());
        if byte > archivio::limiti::MAX_VOCE {
            return Err(oltre(
                &percorso.display().to_string(),
                byte,
                archivio::limiti::MAX_VOCE,
                format!(
                    "«{}» è di {byte} byte, oltre il limite di {}",
                    percorso.display(),
                    archivio::limiti::MAX_VOCE
                ),
            ));
        }
    }
    Ok(())
}

/// Un documento come testo indentato.
///
/// Indentato e non compatto: il manifesto e le preferenze sono le due voci che
/// una persona apre per guardarci dentro, e lo zip le comprime comunque —
/// l'indentazione costa qualche decina di byte dopo `deflate`.
fn testo_json<T: Serialize>(valore: &T) -> Result<String, AppError> {
    serde_json::to_string_pretty(valore).map_err(|err| {
        AppError::new(ErrorCode::InternalUnexpected {
            detail: Some("il profilo non si è serializzato".to_owned()),
        })
        .with_cause(err.to_string())
    })
}

// ── importare: leggere ──────────────────────────────────────────────────────

/// Un profilo letto, in tutte e due le versioni del formato.
#[derive(Debug, Clone)]
pub struct Letto {
    /// Il manifesto. Per un v1 è sintetico: quel formato non ne aveva uno.
    pub manifesto: archivio::Manifesto,
    /// Le preferenze.
    pub preferenze: SuDisco,
    /// Il documento di sincronia, se c'è.
    pub sincronia: Option<rymembra_sync::Documento>,
    /// Quel che il documento non copre.
    pub biblioteca: biblioteca::Biblioteca,
    /// Le copertine dentro l'archivio, per sapere quante ne mancherebbero qui.
    pub copertine: Vec<archivio::Ammessa>,
    /// Da dove viene.
    pub percorso: PathBuf,
}

impl Letto {
    /// Porta qualcosa oltre alle preferenze?
    #[must_use]
    pub fn ha_libreria(&self) -> bool {
        self.sincronia.is_some()
            || !self.biblioteca.cronologia.is_empty()
            || !self.biblioteca.correzioni.is_empty()
            || !self.biblioteca.testi.is_empty()
            || !self.biblioteca.desiderati.is_empty()
            || !self.biblioteca.copertine.is_empty()
    }

    /// Le skin che il profilo renderebbe attive qui: quella delle preferenze
    /// (`skin.active`) e quella che porta il documento di sincronia, che
    /// [`importa`] applica anche lei se è più recente della scelta di qui.
    ///
    /// Servono a chi deve farle passare dall'esame prima di indossarle
    /// (decisione 21): questo modulo non apre pacchetti.
    #[must_use]
    pub fn skin_da_indossare(&self) -> Vec<&str> {
        let mut skin: Vec<&str> = self
            .preferenze
            .voci
            .get(settings::CHIAVE_SKIN)
            .map(String::as_str)
            .into_iter()
            .chain(
                self.sincronia
                    .as_ref()
                    .and_then(|documento| documento.content.skin_attiva.as_ref())
                    .map(|scelta| scelta.id.as_str()),
            )
            .filter(|id| !id.trim().is_empty())
            .collect();
        skin.dedup();
        skin
    }

    /// Il profilo non cambia la skin di qui: né con la preferenza né col
    /// documento di sincronia. Il resto si applica com'è.
    ///
    /// È quel che si fa di una skin che non passa l'esame: resta installata,
    /// non si indossa, e chi importa lo legge (decisione 21).
    pub fn lascia_la_skin_di_qui(&mut self) {
        self.preferenze.voci.remove(settings::CHIAVE_SKIN);
        if let Some(documento) = self.sincronia.as_mut() {
            documento.content.skin_attiva = None;
        }
    }
}

/// Apre un profilo, riconoscendo da sé quale dei due formati è.
///
/// Il riconoscimento passa dal **primo byte** e non dall'estensione, che
/// chiunque può cambiare: `PK\x03\x04` è un archivio, tutto il resto si prova a
/// leggere come il JSON del v1.
///
/// # Errori
///
/// `fs.readFailed` se il file non si apre; `settings.corrupt` se non è un
/// profilo, o se è di una versione che questa build non sa leggere.
pub fn leggi(percorso: &Path) -> Result<Letto, AppError> {
    if !archivio::e_un_archivio(percorso)? {
        let json = std::fs::read_to_string(percorso).map_err(|err| {
            AppError::new(ErrorCode::FsReadFailed {
                path: percorso.display().to_string(),
                detail: Some(err.kind().to_string()),
            })
            .with_cause(err.to_string())
        })?;
        return leggi_v1(&json, percorso);
    }

    let mut lettore = archivio::Lettore::apri(percorso)?;
    let manifesto = lettore.manifesto.clone();

    let preferenze = match lettore.voce_di(|voce| *voce == archivio::Voce::Preferenze) {
        Some(voce) => {
            let byte = lettore.byte(&voce)?;
            let documento: SuDisco = serde_json::from_slice(&byte).map_err(|err| {
                corrotto(format!("le preferenze del profilo non si leggono: {err}"))
            })?;
            controlla_firma(&documento)?;
            documento
        }
        // Un archivio senza preferenze non è un guasto: è un profilo di una
        // libreria che non ne aveva nessuna da portare. Le altre parti si
        // leggono lo stesso.
        None => SuDisco {
            rymembra: FIRMA.to_owned(),
            versione: VERSIONE_V1,
            creato_ms: manifesto.creato_ms,
            voci: BTreeMap::new(),
        },
    };

    let sincronia = match lettore.voce_di(|voce| matches!(voce, archivio::Voce::Sincronia(_))) {
        Some(voce) => {
            let byte = lettore.byte(&voce)?;
            Some(rymembra_sync::documento::interpreta(&byte)?)
        }
        None => None,
    };

    let biblioteca = match lettore.voce_di(|voce| *voce == archivio::Voce::Biblioteca) {
        Some(voce) => {
            let byte = lettore.byte(&voce)?;
            biblioteca::interpreta(&byte)?
        }
        None => biblioteca::Biblioteca::default(),
    };

    let copertine = lettore.voci_di(|voce| {
        matches!(
            voce,
            archivio::Voce::Copertina {
                miniatura: false,
                ..
            }
        )
    });

    Ok(Letto {
        manifesto,
        preferenze,
        sincronia,
        biblioteca,
        copertine,
        percorso: percorso.to_owned(),
    })
}

/// Legge il formato v1: un JSON, e nient'altro dentro.
///
/// Si legge ancora e non si scrive più. Non è compatibilità per abitudine: un
/// profilo v1 è un file che qualcuno ha su una chiavetta da prima di questo
/// aggiornamento, e la cosa peggiore che una versione nuova possa fare a un
/// file vecchio è non aprirlo.
fn leggi_v1(json: &str, percorso: &Path) -> Result<Letto, AppError> {
    let documento: SuDisco = serde_json::from_str(json)
        .map_err(|err| corrotto(format!("il file non è un profilo di Rymembra: {err}")))?;
    controlla_firma(&documento)?;
    if documento.versione > VERSIONE_V1 {
        return Err(corrotto(format!(
            "profilo di formato {} scritto da una versione più recente: questa legge fino al {VERSIONE_V1}",
            documento.versione
        )));
    }
    Ok(Letto {
        manifesto: archivio::Manifesto {
            rymembra: FIRMA.to_owned(),
            versione: documento.versione,
            creato_ms: documento.creato_ms,
            // Un v1 non porta libreria, quindi non ha niente da riattaccare e
            // l'identità non gli serve. Vuota, e il confronto la salta: un
            // profilo che porta solo preferenze le porta a chiunque.
            identita: String::new(),
            dispositivo: String::new(),
            applicazione: String::new(),
            abbinamento: "track_key".to_owned(),
            contiene: archivio::Contiene {
                preferenze: documento.voci.len(),
                ..archivio::Contiene::default()
            },
            fuori: Vec::new(),
            assenti: Vec::new(),
        },
        preferenze: documento,
        sincronia: None,
        biblioteca: biblioteca::Biblioteca::default(),
        copertine: Vec::new(),
        percorso: percorso.to_owned(),
    })
}

/// La firma dice che è un profilo di Rymembra?
fn controlla_firma(documento: &SuDisco) -> Result<(), AppError> {
    if archivio::firma_riconosciuta(&documento.rymembra) {
        return Ok(());
    }
    Err(corrotto(format!(
        "il file dice di essere «{}», non un profilo di Rymembra",
        documento.rymembra
    )))
}

/// Il file non è un profilo leggibile.
fn corrotto(causa: String) -> AppError {
    AppError::new(ErrorCode::SettingsCorrupt {
        quarantined_as: None,
    })
    .with_cause(causa)
}

// ── importare: il piano, e l'esecuzione ─────────────────────────────────────

/// Una chiave che l'importazione cambierebbe.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Cambio {
    /// Quale chiave.
    pub chiave: String,
    /// Cos'è.
    pub genere: Genere,
    /// Cosa c'è adesso. `None` se la chiave non c'è.
    pub prima: Option<String>,
    /// Cosa ci sarebbe.
    pub dopo: String,
}

/// Quante cose la parte di libreria porterebbe.
///
/// Una struttura piatta e non i due tipi che stanno sotto — `Cambiamenti` della
/// sincronia e `Portato` della biblioteca — perché è quel che la finestra
/// legge, e due oggetti annidati con due convenzioni di nome diverse sono due
/// modi di sbagliare a scrivere un campo.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Portati {
    /// Brani il cui conteggio d'ascolto cambierebbe.
    pub ascolti: usize,
    /// Voti che arriverebbero.
    pub voti: usize,
    /// Cuoricini messi. Mai tolti: un profilo non toglie niente (vedi
    /// `in_dono`).
    pub preferiti: usize,
    /// Posizioni di riascolto aggiornate.
    pub posizioni: usize,
    /// Playlist create o rifatte.
    pub playlist: usize,
    /// Cartelle sorvegliate aggiunte.
    pub cartelle: usize,
    /// Righe di cronologia nuove.
    pub cronologia: usize,
    /// Correzioni ai metadati.
    pub correzioni: usize,
    /// Testi.
    pub testi: usize,
    /// Brani aggiunti all'elenco di quelli che mancano.
    pub desiderati: usize,
    /// Brani che guadagnerebbero una copertina.
    pub copertine: usize,
    /// File di copertina che qui non ci sono e si scriverebbero.
    pub file_copertine: usize,
}

impl Portati {
    /// La parte di libreria non porterebbe niente.
    #[must_use]
    pub const fn e_vuoto(&self) -> bool {
        self.ascolti == 0
            && self.voti == 0
            && self.preferiti == 0
            && self.posizioni == 0
            && self.playlist == 0
            && self.cartelle == 0
            && self.cronologia == 0
            && self.correzioni == 0
            && self.testi == 0
            && self.desiderati == 0
            && self.copertine == 0
            && self.file_copertine == 0
    }
}

/// Quel che il profilo porta e che questa libreria non può attaccare **adesso**,
/// perché non ha i brani a cui appartiene (T3-3).
///
/// Il caso normale è «leggi il profilo, poi scansiona»: a libreria vuota non
/// c'è un brano a cui dare un voto, un cuore o una riga di cronologia. Il piano
/// lo dice **prima** di «Applica», col numero, perché dopo — con il file ancora
/// lì, su una chiavetta — basta scansionare le cartelle e leggere di nuovo il
/// profilo: i dati ci sono ancora, e lo stesso file li completa.
///
/// Contati sul profilo come l'importazione lo leggerebbe — dopo `in_dono`, e
/// dopo le correzioni, che cambiano la chiave di un brano — e sugli stessi
/// brani che l'importazione cerca. Sono numeri di **cose**, non di brani:
/// righe di cronologia, voci di playlist.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct NonAttaccati {
    /// Brani, che qui non ci sono, con conteggi d'ascolto.
    pub ascolti: usize,
    /// Voti di brani che qui non ci sono.
    pub voti: usize,
    /// Preferiti di brani che qui non ci sono.
    pub preferiti: usize,
    /// Righe di cronologia di brani che qui non ci sono.
    pub cronologia: usize,
    /// Correzioni ai metadati di brani che qui non ci sono.
    pub correzioni: usize,
    /// Voci di playlist che nominano brani che qui non ci sono: si lasciano
    /// fuori, e la lettura dopo la scansione le accoda nell'ordine del profilo.
    pub playlist: usize,
}

impl NonAttaccati {
    /// Il profilo non porta niente che qui manchi di un brano.
    #[must_use]
    pub const fn e_vuoto(&self) -> bool {
        self.ascolti == 0
            && self.voti == 0
            && self.preferiti == 0
            && self.cronologia == 0
            && self.correzioni == 0
            && self.playlist == 0
    }
}

/// Cosa farebbe l'importazione.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Piano {
    /// Quando il profilo è stato scritto.
    pub creato_ms: i64,
    /// Quale formato è: 1 il JSON di prima, 2 l'archivio.
    pub versione: u32,
    /// Il profilo viene da un'altra libreria, o porta una libreria senza dire
    /// di quale.
    ///
    /// Quando è vero la parte di libreria **non** si applica: le chiavi di
    /// brano di là nominano canzoni che qui non ci sono. Preferenze, copertine
    /// e pacchetti skin passano lo stesso, perché non parlano di brani.
    pub identita_diversa: bool,
    /// La parte di libreria del profilo **non** si è applicata: porta una
    /// libreria, e il confronto delle identità l'ha rifiutata senza che chi
    /// importa abbia detto «è la mia» (`unisci_comunque`).
    ///
    /// È `identita_diversa` e non è la stessa domanda: quella dice che il
    /// confronto ha trovato due identità, questa che a causa sua qualcosa non è
    /// entrato. Serve all'**esito** dell'applicazione: il piano, che gira senza
    /// copia di sicurezza, può aver promesso il contrario (T3-1), e un esito
    /// che dice solo «3 impostazioni applicate» nasconde il rifiuto.
    pub libreria_rifiutata: bool,
    /// Le chiavi che cambierebbero.
    pub cambi: Vec<Cambio>,
    /// Le chiavi del file che questa versione non porta.
    ///
    /// Non è un guasto: è un profilo scritto da una versione che ne conosceva
    /// una in più, o una chiave tolta dal catalogo. Si dice, e si tira dritto.
    pub sconosciute: Vec<String>,
    /// I percorsi che arrivano e che su questo computer non esistono.
    pub percorsi_mancanti: Vec<String>,
    /// Quante chiavi sono già uguali a quel che c'è.
    pub invariate: usize,
    /// Le radici da rimappare, con quanti brani di qui stanno sotto ciascuna.
    pub rimappature: Vec<Rimappatura>,
    /// Percorsi di brani riscritti dalla rimappatura.
    pub percorsi_riscritti: usize,
    /// Brani il cui file, sotto il prefisso nuovo, non si trova.
    pub brani_irrintracciabili: usize,
    /// Brani il cui percorso nuovo è già di un'altra riga.
    pub brani_gia_presenti: usize,
    /// Quante cose la parte di libreria porterebbe.
    pub portati: Portati,
    /// Quel che il profilo porta e che qui non ha un brano a cui attaccarsi.
    pub non_attaccati: NonAttaccati,
    /// Le playlist del profilo entrate **accanto** a una di qui con lo stesso
    /// nome, che è un'altra playlist e non si è toccata (D-11). Contate anche
    /// in [`Portati::playlist`]; qui per nome, perché il piano lo dica.
    pub playlist_accanto: Vec<crate::playlists::PlaylistBeside>,
}

impl Piano {
    /// L'importazione non cambierebbe niente.
    #[must_use]
    pub fn e_vuoto(&self) -> bool {
        self.cambi.is_empty() && self.portati.e_vuoto() && self.percorsi_riscritti == 0
    }
}

/// Quel che il profilo ha bisogno di sapere di questo computer.
pub struct Ambiente<'a> {
    /// Questo percorso c'è su questo computer?
    ///
    /// Gliela si passa invece di guardare il disco da qui, così le prove
    /// girano senza avere le cartelle di nessuno.
    pub esiste: &'a dyn Fn(&str) -> bool,
    /// Adesso, in millisecondi.
    pub adesso_ms: i64,
    /// Come si chiama questo dispositivo.
    pub dispositivo: &'a str,
    /// Le rimappature che chi importa ha scelto. Vuote alla prima lettura.
    pub rimappature: &'a [Rimappatura],
    /// Lo store delle copertine, per contare quante ne mancano davvero.
    pub copertine: Option<&'a crate::covers::CoverStore>,
    /// Chi importa ha detto che la libreria del profilo **è** la sua, anche se
    /// le due identità non si riconoscono.
    ///
    /// # Perché serve una via d'uscita
    ///
    /// Perché l'identità nasce alla prima esportazione, e chi su un computer
    /// nuovo esporta un profilo **prima** di importare quello vecchio ha due
    /// identità diverse per la stessa musica: il rifiuto, che protegge dal
    /// riversare ascolti su canzoni di un altro, lì non protegge niente e toglie
    /// l'unico modo di riavere la propria storia. Il piano continua a dire che
    /// le identità sono diverse; questo dice soltanto che si è letto, e che si
    /// procede lo stesso. L'identità di questa libreria resta la sua.
    pub unisci_comunque: bool,
}

/// Cosa cambierebbe importare questo profilo. Non applica niente.
///
/// Esegue davvero, dentro una transazione che viene abbandonata: i numeri che
/// si leggono non sono una previsione fatta da un'altra parte del codice, sono
/// il risultato. L'unica scrittura che resta è
/// [`crate::sincronia::allinea`] — vedi il `//!`.
///
/// # Errori
///
/// `db.queryFailed` se una lettura o l'allineamento falliscono.
pub fn piano(
    connection: &mut Connection,
    letto: &Letto,
    ambiente: &Ambiente<'_>,
) -> Result<Piano, AppError> {
    esegui(connection, letto, ambiente, Modo::Piano)
}

/// Applica il profilo, e restituisce lo stesso piano di [`piano`].
///
/// # Errori
///
/// Come [`piano`], più `db.queryFailed` se la scrittura non riesce.
pub fn importa(
    connection: &mut Connection,
    letto: &Letto,
    ambiente: &Ambiente<'_>,
) -> Result<Piano, AppError> {
    esegui(connection, letto, ambiente, Modo::Importa)
}

/// Chi chiama [`esegui`], e quindi come si trattano le preferenze.
#[derive(Debug, Clone, Copy)]
enum Modo<'a> {
    /// Il piano: si esegue, e si butta.
    Piano,
    /// L'importazione di un profilo: un dono, che aggiunge.
    Importa,
    /// «Torna com'era prima» da una copia di sicurezza: le preferenze della
    /// copia si rimettono **come sono** — `library.roots` compresa, che non si
    /// unisce — e le chiavi che la copia dice assenti si tolgono.
    Annulla {
        /// Vedi [`archivio::Manifesto::assenti`].
        assenti: &'a [String],
    },
}

/// Il corpo di [`piano`], [`importa`] e [`annulla`]: la stessa cosa, e il
/// piano la butta.
fn esegui(
    connection: &mut Connection,
    letto: &Letto,
    ambiente: &Ambiente<'_>,
    modo: Modo<'_>,
) -> Result<Piano, AppError> {
    let conferma = !matches!(modo, Modo::Piano);
    let (annullamento, da_dimenticare) = match modo {
        Modo::Annulla { assenti } => (true, assenti),
        Modo::Piano | Modo::Importa => (false, &[][..]),
    };
    // Fuori dalla transazione, e per una ragione tecnica prima che di
    // disciplina: `allinea` apre la propria. Vedi il `//!` sul perché sta anche
    // nel piano invece che solo nell'esecuzione.
    crate::sincronia::allinea(connection, ambiente.dispositivo, ambiente.adesso_ms)?;

    let mia = settings::read(connection, CHIAVE_IDENTITA)?.filter(|id| !id.trim().is_empty());
    let sua = letto.manifesto.identita.trim();
    // Un profilo che non porta libreria non ha un'identità da confrontare, e
    // chiedergliela vorrebbe dire rifiutare le preferenze di un v1. Uno che la
    // porta e non dice di quale libreria sia, invece, non si riconosce: ogni
    // archivio scritto da Rymembra ha un'identità, e uno con l'identità vuota è
    // stato scritto a mano — «compatibile con tutti» lo faceva applicare a
    // qualunque libreria. Vale «diversa» anche dove questa non ne ha ancora
    // una, e chi dice che è la sua lo dice con `unisci_comunque`.
    let identita_diversa =
        letto.ha_libreria() && (sua.is_empty() || mia.is_some_and(|id| id != sua));

    let tx = crate::library::transazione_di_scrittura(connection)
        .map_err(|err| db_error("apertura della transazione del profilo", &err))?;

    let mut piano = Piano {
        creato_ms: letto.manifesto.creato_ms,
        versione: letto.manifesto.versione,
        identita_diversa,
        // Lo stesso confronto che decide, più sotto, se la parte di libreria
        // entra: scritto una volta sola, perché l'esito non dica una cosa e la
        // scrittura ne faccia un'altra.
        libreria_rifiutata: identita_diversa && !ambiente.unisci_comunque,
        ..Piano::default()
    };

    // ── quali percorsi **del file** si possono chiedere al disco ──
    //
    // Un profilo arriva da fuori, e chi lo apre non ha ancora detto sì a niente:
    // il piano parte appena il file è scelto. Chiedere al disco se esiste
    // `\\host\share` vuol dire, su Windows, aprire una sessione SMB (o WebDAV,
    // con `@SSL`) verso l'host scritto nel file e presentargli le credenziali di
    // chi importa. Quindi del file si sondano solo i percorsi su un'unità con
    // lettera e quelli di rete di un host che questo computer usa già — letto
    // **prima** che le preferenze del profilo si scrivano — e al massimo
    // [`MAX_SONDE`] cartelle. Gli altri valgono «non trovati»: si propongono da
    // rimappare e si dicono fra i mancanti, e la scansione li toccherà solo se
    // chi importa li tiene. Vale nel piano e nell'esecuzione, perché il piano
    // resti l'esecuzione annullata. Le destinazioni delle rimappature no: le
    // ha scritte chi importa, e `radici::applica_in` le sonda come prima.
    let host_noti = host_di_questo_pc(&tx)?;
    let sondate = std::cell::RefCell::new(BTreeMap::<String, bool>::new());
    let esiste_dal_file = |percorso: &str| -> bool {
        let sondabile = su_un_unita(percorso)
            || host_di_rete(percorso).is_some_and(|host| host_noti.contains(&host));
        if !sondabile {
            return false;
        }
        if let Some(&gia) = sondate.borrow().get(percorso) {
            return gia;
        }
        if sondate.borrow().len() >= MAX_SONDE {
            return false;
        }
        let c_e = (ambiente.esiste)(percorso);
        sondate.borrow_mut().insert(percorso.to_owned(), c_e);
        c_e
    };

    // ── le rimappature, prima di tutto: cambiano i valori che si scrivono ──
    let radici_del_profilo = letto
        .preferenze
        .voci
        .get("library.roots")
        .map(|valore| percorsi_di(valore))
        .unwrap_or_default();
    piano.rimappature = radici::proposte(&tx, &radici_del_profilo, &esiste_dal_file)?;

    let riscritti = radici::applica_in(&tx, ambiente.rimappature, ambiente.esiste)?;
    piano.percorsi_riscritti = riscritti.percorsi;
    piano.brani_irrintracciabili = riscritti.irrintracciabili;
    piano.brani_gia_presenti = riscritti.gia_presenti;

    // ── le preferenze ──
    for (chiave, valore) in &letto.preferenze.voci {
        let Some((_, genere)) = CATALOGO.iter().find(|(nome, _)| nome == chiave) else {
            piano.sconosciute.push(chiave.clone());
            continue;
        };
        let valore = if *genere == Genere::Percorso {
            radici::rimappa_valore(valore, ambiente.rimappature)
        } else {
            valore.clone()
        };
        let prima = settings::read(&tx, chiave)?;
        // Le cartelle sorvegliate si **aggiungono**, non si sostituiscono: un
        // profilo è un dono, e un elenco che sostituisce toglieva le cartelle
        // di qui — la sincronia poi propagava la rimozione agli altri
        // dispositivi. Il ramo della libreria le unisce già dalla mappa della
        // sincronia, ma non gira per un v1 (non ha documento) né per un'altra
        // libreria. Di un'altra libreria — un profilo per tema ed
        // equalizzatore — le cartelle non si scrivono affatto: sono percorsi di
        // un'altra macchina, e uniti qui la sincronia li accenderebbe su tutti
        // i dispositivi. L'annullamento invece rimette l'elenco della copia
        // com'è: deve poter togliere quel che il profilo ha aggiunto.
        let (valore, nuovi) = if chiave == settings::CHIAVE_CARTELLE && !annullamento {
            if identita_diversa && !ambiente.unisci_comunque {
                continue;
            }
            unisci_radici(prima.as_deref(), &valore)
        } else {
            let tutti = percorsi_di(&valore);
            (valore, tutti)
        };
        if prima.as_ref() == Some(&valore) {
            piano.invariate += 1;
            continue;
        }
        if *genere == Genere::Percorso {
            // Una cartella del cloud non «manca»: il disco non la conosce, e
            // non è lui a doverla trovare. Vedi `radici`.
            piano.percorsi_mancanti.extend(
                nuovi
                    .into_iter()
                    .filter(|p| rymembra_domain::nuvola::Radice::da(p).locale().is_some())
                    .filter(|p| !esiste_dal_file(p)),
            );
        }
        settings::write(&tx, chiave, &valore)?;
        piano.cambi.push(Cambio {
            chiave: chiave.clone(),
            genere: *genere,
            prima,
            dopo: valore,
        });
    }

    // ── le preferenze che prima non c'erano: solo nell'annullamento ──
    //
    // La copia porta le chiavi che c'erano; quelle che il profilo ha aggiunto
    // su una libreria che non le aveva si tolgono qui, o «com'era prima»
    // lascerebbe skin, equalizzatore e tema del profilo. Solo chiavi del
    // catalogo, e solo se la copia non le porta.
    for chiave in da_dimenticare {
        let Some((_, genere)) = CATALOGO.iter().find(|(nome, _)| nome == chiave) else {
            continue;
        };
        if letto.preferenze.voci.contains_key(chiave) {
            continue;
        }
        let Some(prima) = settings::read(&tx, chiave)? else {
            continue;
        };
        settings::forget(&tx, chiave)?;
        piano.cambi.push(Cambio {
            chiave: chiave.clone(),
            genere: *genere,
            prima: Some(prima),
            // Vuoto: la chiave non c'è più, e torna il valore di serie.
            dopo: String::new(),
        });
    }

    // ── la libreria, se le due identità si riconoscono — o se chi importa ha
    // detto di procedere lo stesso: vedi `Ambiente::unisci_comunque` ──
    if !piano.libreria_rifiutata {
        // Un dono: niente dal futuro, niente fuori scala. Qui, nel corpo che il
        // piano e l'importazione condividono, perché il piano resti quel che
        // l'importazione fa. Vedi [`biblioteca::Biblioteca::in_dono`].
        let biblioteca = letto.biblioteca.clone().in_dono(ambiente.adesso_ms);

        // Le correzioni prima di tutto: cuori, voti, playlist, cronologia e
        // testi di un brano corretto stanno sotto la chiave corretta, e su un
        // computer nuovo nessun brano la porta finché la correzione non è
        // scritta. Vedi il `//!` di `biblioteca`.
        let corrette = biblioteca::applica_correzioni_in(&tx, &biblioteca)?;
        piano.portati.correzioni = corrette.brani;

        // Quel che qui non ha un brano a cui attaccarsi, contato **dopo** le
        // correzioni — che cambiano la chiave di un brano — e sugli stessi
        // brani che le scritture qui sotto cercheranno (T3-3).
        // Solo se il profilo porta una libreria: un v1, o l'annullamento che la
        // butta via prima di applicare, non hanno niente da cercare.
        let brani_di_qui = if letto.ha_libreria() {
            chiavi_dei_brani(&tx)?
        } else {
            std::collections::HashSet::new()
        };
        piano.non_attaccati.correzioni = corrette.senza_brano;
        piano.non_attaccati.cronologia = biblioteca
            .cronologia
            .iter()
            .filter(|riga| !brani_di_qui.contains(riga.chiave.as_str()))
            .count();

        if let Some(originale) = &letto.sincronia {
            // Le cartelle sorvegliate del documento sono percorsi di quella
            // macchina, e vanno rimappate **prima** della fusione. Senza,
            // `applica_cartelle` riscriverebbe `library.roots` dalla mappa
            // fusa e rimetterebbe dentro il prefisso vecchio subito dopo che
            // la preferenza l'aveva sostituito — cioè la rimappatura
            // funzionerebbe sui brani e non sulle radici, che è il modo più
            // confuso possibile di non funzionare.
            let mut suo = originale.clone();
            suo.content = in_dono(suo.content, ambiente.adesso_ms);
            // Quel che il documento porta di brani che qui non ci sono: si
            // conta per il piano. Le playlist entrano **intere**, con le voci
            // di quei brani e le identità del profilo: una voce di un brano
            // assente è invisibile qui, non tolta (vedi
            // `sincronia::allinea_sequenze`), resta nella sequenza ed entra in
            // `playlist_tracks` quando il brano arriva.
            conta_i_non_attaccati(
                &suo.content,
                &biblioteca,
                &brani_di_qui,
                &mut piano.non_attaccati,
            );
            if !ambiente.rimappature.is_empty() {
                suo.content.cartelle = std::mem::take(&mut suo.content.cartelle)
                    .into_iter()
                    .map(|(percorso, stato)| {
                        (
                            radici::rimappa_percorso(&percorso, ambiente.rimappature),
                            stato,
                        )
                    })
                    .collect();
            }
            let mio = rymembra_sync::Documento::nuovo(
                ambiente.dispositivo,
                // Le impronte di skin e bozze si passano vuote: `applica_in`
                // non le scrive nel database — servono al motore della
                // sincronia per decidere cosa caricare, e qui non si carica
                // niente. Riempirle vorrebbe dire aprire una cartella da un
                // crate che non deve aprirla.
                crate::sincronia::contenuto(
                    &tx,
                    ambiente.dispositivo,
                    BTreeMap::new(),
                    BTreeMap::new(),
                )?,
                ambiente.adesso_ms,
            );
            // Le omonime **diverse** prima del dono: una playlist del profilo
            // con il nome di una di qui ma nata in un altro momento è un'altra
            // playlist, e le va accanto invece di versarle dentro i suoi brani
            // (D-11). Le condivise restano al dono (D-10).
            let accanto = accanto_le_omonime(&tx, &mut suo.content, &mio.content)?;
            dono_nelle_playlist(
                &mut suo.content,
                &mio.content,
                ambiente.dispositivo,
                ambiente.adesso_ms,
            );
            let mut fuso = rymembra_sync::fondi(&[mio, suo]);
            // Gli ascolti degli altri dispositivi di là entrano nello stesso
            // contatore, sotto il loro nome e per massimo (`segna`): li scrive
            // `applica_in` con gli altri, e li conta una volta sola fra i brani
            // il cui conteggio cambia. Mai sotto `importazione`: vedi
            // [`biblioteca::Biblioteca::ascolti_altrui`].
            for (chiave, per_dispositivo) in &biblioteca.ascolti_altrui {
                for (chi, quanti) in per_dispositivo {
                    if chi.is_empty() || chi == rymembra_sync::contatore::IMPORTAZIONE {
                        continue;
                    }
                    fuso.ascolti
                        .entry(chiave.clone())
                        .or_insert_with(rymembra_sync::Contatore::nuovo)
                        .segna(chi, *quanti);
                }
            }
            let cambiamenti = crate::sincronia::applica_in(&tx, &fuso, ambiente.adesso_ms)?;
            piano.playlist_accanto = arrivate_accanto(&tx, accanto)?;
            piano.portati.ascolti = cambiamenti.ascolti;
            piano.portati.voti = cambiamenti.voti;
            piano.portati.preferiti = cambiamenti.preferiti;
            piano.portati.posizioni = cambiamenti.posizioni;
            piano.portati.playlist = cambiamenti.playlist;
            piano.portati.cartelle = cambiamenti.cartelle;
        }

        let portato = biblioteca::applica_in(&tx, &biblioteca, ambiente.adesso_ms)?;
        piano.portati.cronologia = portato.cronologia;
        piano.portati.testi = portato.testi;
        piano.portati.desiderati = portato.desiderati;
        piano.portati.copertine = portato.copertine;

        // Una libreria senza identità adotta quella del profilo: è la
        // reinstallazione e il secondo computer, cioè i due casi per cui il
        // profilo esiste. Senza questa riga un reimport successivo si vedrebbe
        // rifiutare la parte di libreria che aveva appena scritto lui.
        if !sua.is_empty() && settings::read(&tx, CHIAVE_IDENTITA)?.is_none() {
            settings::write(&tx, CHIAVE_IDENTITA, sua)?;
        }
    }

    // ── e i percorsi si rileggono, perché la sincronia ha l'ultima parola ──
    //
    // `applica_cartelle` riscrive `library.roots` dalla mappa datata delle
    // cartelle, che è l'**unione** di quelle di qui e di quelle del profilo, e
    // gira dopo il ciclo delle preferenze. È giusto che sia lui a decidere: la
    // preferenza sostituirebbe l'elenco, la mappa lo unisce, e un profilo non
    // deve poter togliere una cartella sorvegliata.
    //
    // Ma allora quel che il ciclo ha scritto in `Cambio::dopo` non è più il
    // valore finale, e un piano che mostra un valore diverso da quello che
    // resta non è «l'esecuzione annullata»: è una previsione, cioè la cosa che
    // questo modulo ha sempre rifiutato di essere. Quindi si rilegge, e chi era
    // un cambiamento e non lo è più torna fra le invariate.
    let mut invariate_in_piu = 0;
    piano.cambi.retain_mut(|cambio| {
        if cambio.genere != Genere::Percorso {
            return true;
        }
        if let Ok(Some(adesso)) = settings::read(&tx, &cambio.chiave) {
            cambio.dopo = adesso;
        }
        if cambio.prima.as_ref() == Some(&cambio.dopo) {
            invariate_in_piu += 1;
            return false;
        }
        true
    });
    piano.invariate += invariate_in_piu;

    // I file di copertina che mancano si contano guardando il disco, che è
    // l'unico posto che lo sa. Non si estrae niente: estrarre nel piano
    // vorrebbe dire scrivere durante una funzione che promette di non farlo.
    piano.portati.file_copertine = ambiente.copertine.map_or(0, |store| {
        letto
            .copertine
            .iter()
            .filter(|voce| match &voce.voce {
                archivio::Voce::Copertina { hash, .. } => !store.path_for(hash).exists(),
                _ => false,
            })
            .count()
    });

    if conferma {
        tx.commit()
            .map_err(|err| db_error("chiusura della transazione del profilo", &err))?;
    } else {
        tx.rollback()
            .map_err(|err| db_error("abbandono della transazione del profilo", &err))?;
    }
    Ok(piano)
}

/// Il documento di sincronia di un profilo, ridotto a quel che un dono porta.
///
/// Il ramo della libreria riusa la fusione e le scritture della sincronia, che
/// per costruzione applicano anche le **rimozioni**: le lapidi delle playlist e
/// dei brani, le cartelle spente, i cuori tolti, i voti tolti (lo zero). Fra
/// due dispositivi è giusto; da un profilo no — è la promessa del `//!`, e la
/// faceva mancare proprio il riuso. Un profilo esportato dall'altro computer
/// della stessa persona porta le **sue** lapidi vere: una playlist di qui con
/// lo stesso nome spariva, una cartella sorvegliata usciva da `library.roots`,
/// un cuore si spegneva, e il piano non lo diceva. Una lapide datata molto
/// avanti restava poi in `sync_tombstones` e, ripubblicata dalla sincronia,
/// impediva di ricreare quella playlist su ogni dispositivo collegato.
///
/// Quindi le rimozioni e gli spegnimenti non partono dal profilo: restano
/// fuori prima della fusione, e il piano — che è l'esecuzione annullata — conta
/// solo quel che arriva. Poi il dominio dei valori, con gli istanti nel futuro
/// **tagliati** ad adesso: vedi [`rymembra_sync::dominio`].
///
/// Le playlist che le due librerie condividono le riduce a un dono
/// [`dono_nelle_playlist`], che ha bisogno anche del documento di qui.
fn in_dono(contenuto: rymembra_sync::Contenuto, adesso_ms: i64) -> rymembra_sync::Contenuto {
    let mut contenuto = rymembra_sync::dominio::nel_dominio(
        contenuto,
        adesso_ms,
        rymembra_sync::dominio::Futuro::Taglia,
    );
    contenuto.lapidi = rymembra_sync::Lapidi::default();
    contenuto.cartelle.retain(|_, stato| stato.on);
    contenuto.preferiti.retain(|_, stato| stato.on);
    contenuto.voti.retain(|_, voto| voto.v > 0);
    contenuto
}

/// Le chiavi di tutti i brani di questa libreria.
///
/// Una volta per piano o per importazione, **dopo** le correzioni: una
/// correzione cambia la `track_key` di un brano, e quel che il profilo porta
/// sta sotto la chiave corretta. È l'unico posto che dice «qui questo brano
/// c'è» — per contare quel che non si può attaccare (T3-3). Le playlist non lo
/// usano più per tenere fuori i brani che mancano: una voce di un brano assente
/// resta nella sequenza, invisibile (FSYNC).
fn chiavi_dei_brani(
    tx: &rusqlite::Transaction<'_>,
) -> Result<std::collections::HashSet<String>, AppError> {
    let mut istruzione = tx
        .prepare("SELECT DISTINCT track_key FROM tracks")
        .map_err(|err| db_error("chiavi dei brani di qui", &err))?;
    let righe = istruzione
        .query_map([], |riga| riga.get::<_, String>(0))
        .map_err(|err| db_error("chiavi dei brani di qui", &err))?;
    righe
        .collect::<Result<_, _>>()
        .map_err(|err| db_error("chiavi dei brani di qui", &err))
}

/// Conta, nel documento di sincronia del profilo, quel che nomina brani che
/// qui non ci sono: ascolti (per brano, di qualunque dispositivo), voti,
/// preferiti e voci di playlist. Cronologia e correzioni sono della biblioteca
/// e le conta il chiamante.
///
/// Il documento è già passato da [`in_dono`]: vale quel che l'importazione
/// scriverebbe — un voto cancellato o un cuore tolto non sono «dati non
/// attaccabili», perché non sono dati.
fn conta_i_non_attaccati(
    contenuto: &rymembra_sync::Contenuto,
    biblioteca: &biblioteca::Biblioteca,
    brani_di_qui: &std::collections::HashSet<String>,
    conti: &mut NonAttaccati,
) {
    let manca = |chiave: &str| !brani_di_qui.contains(chiave);

    // Per brano e non per riga: «3 brani con conteggi d'ascolto», come dice il
    // piano per quelli che arrivano.
    let mut con_ascolti: std::collections::BTreeSet<&str> = std::collections::BTreeSet::new();
    for (chiave, quanti) in contenuto.ascolti.iter().chain(&contenuto.ereditati) {
        if *quanti > 0 && manca(chiave) {
            con_ascolti.insert(chiave);
        }
    }
    for (chiave, per_dispositivo) in &biblioteca.ascolti_altrui {
        let di_un_altro = per_dispositivo.iter().any(|(chi, quanti)| {
            *quanti > 0 && !chi.is_empty() && chi != rymembra_sync::contatore::IMPORTAZIONE
        });
        if di_un_altro && manca(chiave) {
            con_ascolti.insert(chiave);
        }
    }
    conti.ascolti = con_ascolti.len();
    conti.voti = contenuto.voti.keys().filter(|chiave| manca(chiave)).count();
    conti.preferiti = contenuto
        .preferiti
        .keys()
        .filter(|chiave| manca(chiave))
        .count();
    conti.playlist = contenuto
        .playlist
        .values()
        .filter(|playlist| !playlist.smart)
        .map(|playlist| {
            playlist
                .sequenza
                .ordine()
                .into_iter()
                .filter(|brano| manca(brano))
                .count()
        })
        .sum();
}

/// Le playlist che il profilo e questa libreria hanno tutte e due, ridotte a
/// quel che un dono porta: i brani che qui mancano, in coda.
///
/// Fondere le due sequenze, come fa la sincronia, portava qui anche quel che
/// di là si era tolto o spostato: un brano usciva dalla playlist di qui e
/// l'ordine diventava quello dell'altro computer, senza che il piano lo
/// dicesse (R02-2). E la testata — nome, descrizione, «automatica» e regole —
/// vinceva per data: una playlist fatta a mano diventava automatica con le
/// regole di là. Quindi, per ogni playlist che c'è già, il documento del
/// profilo porta **quella di qui**, con in coda i brani della sua che qui non
/// ci sono, nell'ordine in cui stanno di là e una volta sola. Mai tolto, mai
/// spostato, nessun doppione; la fusione poi non ha niente da decidere.
///
/// Un brano che qui si è **tolto** da quella playlist non torna: la sequenza
/// di qui lo ricorda come lapide, e il dono rispetta la scelta fatta qui come
/// [`in_dono`] rispetta i cuori tolti. Nemmeno si accoda una seconda volta un
/// brano che la sequenza di qui nomina e che questa libreria non ha: la voce
/// c'è, viva e invisibile, e rientra in `playlist_tracks` quando il file
/// arriva (vedi `sincronia::allinea_sequenze`), per questo il confronto è con
/// le voci della sequenza e non con la sola appartenenza. Una playlist
/// automatica di qui resta com'è: la sua appartenenza la decidono le regole.
///
/// # Con l'identità che il brano ha nel profilo
///
/// I brani che si accolgono entrano **con l'identità della sequenza del
/// profilo** ([`rymembra_sync::Sequenza::accogli_in_coda`]) e non con una di
/// questo dispositivo. Il profilo di un computer che poi si sincronizza con
/// questo porta le stesse voci che il computer pubblica: se qui avessero
/// un'identità diversa, alla prima fusione la playlist avrebbe il brano due
/// volte, sia che il brano qui ci sia sia che manchi (FSYNC2). Con la stessa
/// identità è lo stesso elemento, e se ne tiene uno. È il solo pezzo del
/// profilo che entra nella sequenza: le lapidi e le posizioni di là non
/// passano, come prima.
///
/// Se qualcosa si accoglie la playlist è cambiata adesso, su questo computer, e
/// la data lo dice: è quel che fa vedere la modifica al backup e agli altri
/// dispositivi. Le playlist che qui non ci sono arrivano come sono.
fn dono_nelle_playlist(
    suo: &mut rymembra_sync::Contenuto,
    mio: &rymembra_sync::Contenuto,
    dispositivo: &str,
    adesso_ms: i64,
) {
    let nome = crate::sincronia::nome_delle_aggiunte(dispositivo);
    for (chiave, sua) in &mut suo.playlist {
        let Some(qui) = mio.playlist.get(chiave) else {
            continue;
        };
        let mut tenuta = qui.clone();
        if !qui.smart {
            let gia: std::collections::BTreeSet<&str> = qui
                .sequenza
                .elementi()
                .map(|(_, elemento)| elemento.brano.as_str())
                .collect();
            let accolti = tenuta
                .sequenza
                .accogli_in_coda(&sua.sequenza, nome, adesso_ms, &gia);
            if accolti > 0 {
                tenuta.at = tenuta.at.max(adesso_ms);
            }
        }
        *sua = tenuta;
    }
}

/// Il servizio scritto sulle playlist che un profilo mette accanto a una di
/// qui (vedi [`accanto_le_omonime`]).
const SERVIZIO_PROFILO: &str = "profilo";

/// Come si chiama il profilo nel nome di una playlist messa accanto: «Chill
/// (.ryprofile)». L'estensione del file che si è appena aperto, che si legge
/// uguale in ogni lingua: il nome finisce nel database e sopravvive a un
/// cambio di lingua.
const ETICHETTA_PROFILO: &str = ".ryprofile";

/// Una playlist del profilo spostata accanto: la chiave nuova nel documento,
/// il nome con cui entra, quella di qui lasciata stare, e la provenienza da
/// scrivere quando la riga c'è.
struct Spostata {
    chiave: String,
    nome: String,
    qui: String,
    identita: String,
    nata_il: i64,
}

/// La provenienza di una playlist che un profilo mette accanto.
fn provenienza_del_profilo(identita: &str, nata_il: i64) -> crate::playlists::Provenienza<'_> {
    crate::playlists::Provenienza {
        servizio: SERVIZIO_PROFILO,
        id: identita,
        stabile: false,
        etichetta: ETICHETTA_PROFILO,
        nata_il: Some(nata_il),
    }
}

/// Le playlist del profilo che hanno il nome di una di qui ma **non sono la
/// stessa**: spostate, nel documento del profilo, sotto un nome accanto (D-11).
///
/// «La stessa» la dice la data di nascita ([`rymembra_domain::omonime::stessa_nascita`]):
/// fra due copie della stessa playlist — sincronizzate, o portate da un
/// profilo di prima — la sincronia tiene la più antica, quindi coincide. Una
/// «Chill» fatta qui e una «Chill» fatta sull'altro computer no: prima il dono
/// versava i brani dell'una nell'altra, un ibrido che nessuno aveva chiesto.
/// Adesso quella del profilo entra come «Chill (.ryprofile)», e la fusione la
/// scrive come una playlist nuova. Il nome lo sceglie
/// [`crate::playlists::destinazione_con`], la funzione di tutte le
/// importazioni: se la copia accanto c'è già da un profilo di prima, il posto
/// è quello, e [`dono_nelle_playlist`] le accoda soltanto quel che le manca.
/// Un nome accanto non prende mai quello di un'altra playlist dello stesso
/// profilo.
///
/// Quando il posto non si trova — un nome che non identifica niente, cento
/// copie, o la copia accanto già occupata da un'altra playlist del profilo —
/// la playlist resta dov'era, e vale il dono di sempre.
fn accanto_le_omonime(
    tx: &rusqlite::Transaction<'_>,
    suo: &mut rymembra_sync::Contenuto,
    mio: &rymembra_sync::Contenuto,
) -> Result<Vec<Spostata>, AppError> {
    let mut spostate = Vec::new();
    let chiavi: Vec<String> = suo.playlist.keys().cloned().collect();
    for chiave in chiavi {
        let (Some(qui), Some(sua)) = (mio.playlist.get(&chiave), suo.playlist.get(&chiave)) else {
            continue;
        };
        if rymembra_domain::omonime::stessa_nascita(qui.creata_at, sua.creata_at) {
            continue;
        }
        // Le omonime si cercano per nome, con la chiave che il nome dà. Una
        // chiave che dal nome non viene — scritta a mano, o da chissà chi — non
        // dice dove guardare: vale il dono di sempre.
        if rymembra_domain::keys::PlaylistKey::compute(Some(&sua.nome)).as_str() != chiave {
            continue;
        }
        let identita = format!(
            "rymembra:profilo:{}",
            rymembra_domain::keys::PlaylistKey::compute(Some(&sua.nome))
        );
        let nata_il = sua.creata_at;
        let posto = crate::playlists::destinazione_con(
            tx,
            &sua.nome,
            provenienza_del_profilo(&identita, nata_il),
            &std::collections::HashSet::new(),
            |altra| altra.as_str() != chiave && suo.playlist.contains_key(altra.as_str()),
        );
        let (nuova, nome, qui_resta) = match posto {
            Ok(crate::playlists::Destinazione::Nuova { nome, accanto_a }) => {
                let nuova = rymembra_domain::keys::PlaylistKey::compute(Some(&nome)).into_string();
                (nuova, nome, accanto_a.unwrap_or_else(|| qui.nome.clone()))
            }
            Ok(crate::playlists::Destinazione::Sua { id, .. }) => {
                let (nuova, nome): (String, String) = tx
                    .query_row(
                        "SELECT playlist_key, name FROM playlists WHERE id = ?1",
                        [id],
                        |r| Ok((r.get(0)?, r.get(1)?)),
                    )
                    .map_err(|err| db_error("copia accanto di un profilo di prima", &err))?;
                (nuova, nome, qui.nome.clone())
            }
            Err(_) => continue,
        };
        if nuova == chiave || suo.playlist.contains_key(&nuova) {
            continue;
        }
        let Some(mut spostata) = suo.playlist.remove(&chiave) else {
            continue;
        };
        spostata.nome.clone_from(&nome);
        suo.playlist.insert(nuova.clone(), spostata);
        spostate.push(Spostata {
            chiave: nuova,
            nome,
            qui: qui_resta,
            identita,
            nata_il,
        });
    }
    Ok(spostate)
}

/// Dopo la scrittura: la provenienza sulle playlist entrate accanto, e il loro
/// elenco per il piano.
///
/// Solo quelle che ci sono davvero: una lapide di qui sul nome accanto (una
/// copia di un profilo di prima, cancellata a mano) la tiene fuori nella
/// fusione, e il piano non deve promettere una playlist che non arriva.
fn arrivate_accanto(
    tx: &rusqlite::Transaction<'_>,
    spostate: Vec<Spostata>,
) -> Result<Vec<crate::playlists::PlaylistBeside>, AppError> {
    let mut arrivate = Vec::new();
    for spostata in spostate {
        let id: Option<i64> = rusqlite::OptionalExtension::optional(tx.query_row(
            "SELECT id FROM playlists WHERE playlist_key = ?1",
            [&spostata.chiave],
            |r| r.get(0),
        ))
        .map_err(|err| db_error("playlist entrata accanto", &err))?;
        let Some(id) = id else {
            continue;
        };
        crate::playlists::segna_provenienza(
            tx,
            id,
            provenienza_del_profilo(&spostata.identita, spostata.nata_il),
        )?;
        arrivate.push(crate::playlists::PlaylistBeside {
            name: spostata.qui,
            imported_as: spostata.nome,
        });
    }
    Ok(arrivate)
}

/// L'elenco di qui più le cartelle del profilo che qui non ci sono già.
///
/// Restituisce il valore da scrivere e le cartelle aggiunte. Il confronto è per
/// `path_key`, come la scansione: `c:\musica\` e `C:/Musica` sono la stessa
/// cartella e non si ripetono. Un valore di qui illeggibile vale vuoto, e
/// allora vince l'elenco del profilo, che è quel che succedeva prima.
fn unisci_radici(prima: Option<&str>, del_profilo: &str) -> (String, Vec<String>) {
    let regole = rymembra_domain::paths::PathRules::for_current_platform();
    let mut elenco: Vec<String> = prima
        .and_then(|valore| serde_json::from_str::<Vec<String>>(valore).ok())
        .unwrap_or_default();
    let mut viste: std::collections::BTreeSet<String> = elenco
        .iter()
        .map(|p| rymembra_domain::paths::path_key(p, regole))
        .collect();
    let mut nuovi = Vec::new();
    for percorso in percorsi_di(del_profilo) {
        if viste.insert(rymembra_domain::paths::path_key(&percorso, regole)) {
            elenco.push(percorso.clone());
            nuovi.push(percorso);
        }
    }
    let valore = serde_json::to_string(&elenco).unwrap_or_else(|_| del_profilo.to_owned());
    (valore, nuovi)
}

/// Il percorso sta su un'unità con lettera: `X:\…`, `X:/…`, `X:` o `\\?\X:\…`.
///
/// Un elenco di forme **ammesse** e non di forme vietate: `\\host\share`,
/// `//host/share`, `\\?\UNC\…`, `\\.\…` e qualunque grafia che verrà restano
/// fuori senza doverle conoscere. Lessicale, senza chiedere niente al disco.
fn su_un_unita(percorso: &str) -> bool {
    let percorso = percorso.trim();
    let percorso = percorso.strip_prefix(r"\\?\").unwrap_or(percorso);
    let byte = percorso.as_bytes();
    byte.first().is_some_and(u8::is_ascii_alphabetic)
        && byte.get(1) == Some(&b':')
        && byte.get(2).is_none_or(|c| *c == b'\\' || *c == b'/')
}

/// Quel che segue i due separatori in testa di una forma UNC, in **qualunque**
/// grafia: `\\`, `//`, `/\` o `\/`.
///
/// Win32 tratta come UNC ogni coppia di separatori iniziali, anche mista:
/// riconoscere solo `\\` e `//` lasciava passare `/\host\m` come se fosse un
/// percorso locale (R02-1).
fn dopo_due_separatori(percorso: &str) -> Option<&str> {
    let separatore = |c: Option<&u8>| matches!(c, Some(b'\\' | b'/'));
    let byte = percorso.as_bytes();
    if separatore(byte.first()) && separatore(byte.get(1)) {
        percorso.get(2..)
    } else {
        None
    }
}

/// Il percorso parla della rete, o di qualcosa che non si sa dire locale.
///
/// Una sola risposta per tutti quelli che la chiedono — l'host, la guardia
/// della sincronia, il piano del profilo e quello del ripristino — costruita
/// per **forma**: due separatori in testa in qualunque grafia (vedi
/// [`dopo_due_separatori`]), oppure lo spazio dei nomi NT `\??\`, che Win32
/// passa così com'è e che con `\??\UNC\host\…` arriva allo stesso share.
/// `\\?\X:\…` è un'unità con lettera ([`su_un_unita`]), non la rete; un
/// percorso con una sola barra in testa (`/storage/…` di un telefono) e
/// `nuvola://…` non lo sono.
fn di_rete(percorso: &str) -> bool {
    let percorso = percorso.trim();
    if su_un_unita(percorso) {
        return false;
    }
    dopo_due_separatori(percorso).is_some() || percorso.starts_with(r"\??\")
}

/// L'host di un percorso di rete `\\host\share` (in qualunque grafia dei due
/// separatori), minuscolo e con l'eventuale `@SSL@porta`; `None` per tutto il
/// resto, percorsi di dispositivo (`\\?\`, `\\.\`, `\??\`) compresi.
fn host_di_rete(percorso: &str) -> Option<String> {
    let resto = dopo_due_separatori(percorso.trim())?;
    let host = resto.split(['\\', '/']).next()?;
    if host.is_empty() || host == "?" || host == "." {
        return None;
    }
    Some(host.to_lowercase())
}

/// Il percorso è di rete e il suo host non è fra quelli che questo computer usa
/// già ([`host_di_questo_pc`]).
///
/// Lessicale, come le tre sopra: non chiede niente al disco. Una forma di rete
/// di cui non si legge l'host (`\\?\UNC\…`, `\\.\…`, `\??\UNC\…`) vale
/// «sconosciuta». Lo usano la sincronia per le cartelle che un documento porta
/// (`sincronia::applica_cartelle`) e il ripristino da Drive per quelle che
/// chiede al disco (`backup::sondabili`).
pub(crate) fn verso_un_host_ignoto(percorso: &str, noti: &[String]) -> bool {
    di_rete(percorso) && host_di_rete(percorso).is_none_or(|host| !noti.contains(&host))
}

/// Gli host di rete che questo computer usa già: quelli delle sue cartelle
/// sorvegliate e della cartella dei download.
pub(crate) fn host_di_questo_pc(connection: &Connection) -> Result<Vec<String>, AppError> {
    let mut host = Vec::new();
    for chiave in ["library.roots", "download.folder"] {
        if let Some(valore) = settings::read(connection, chiave)? {
            host.extend(percorsi_di(&valore).iter().filter_map(|p| host_di_rete(p)));
        }
    }
    Ok(host)
}

/// I percorsi dentro un valore.
///
/// Due forme, perché nel database ce ne sono due: `library.roots` è un elenco
/// JSON, `download.folder` è un percorso e basta. Distinguerle guardando la
/// chiave sarebbe una terza tabella da tenere allineata; guardare il valore
/// funziona e non ha niente da allineare.
fn percorsi_di(valore: &str) -> Vec<String> {
    serde_json::from_str::<Vec<String>>(valore)
        .ok()
        .unwrap_or_else(|| vec![valore.to_owned()])
        .into_iter()
        .filter(|p| !p.trim().is_empty())
        .collect()
}

// ── importare: gli allegati, fuori da ogni lucchetto ────────────────────────

/// Estrae le copertine nello store, **solo quelle che qui non ci sono**.
///
/// Fuori da ogni lucchetto: `Stato::copertine()` non lo chiede, e questa è la
/// fase che può durare minuti su una libreria grande.
///
/// # Errori
///
/// `settings.corrupt` se l'archivio non si legge, `fs.writeFailed` se una
/// scrittura fallisce.
pub fn estrai_copertine(
    percorso: &Path,
    store: &crate::covers::CoverStore,
    avanza: &dyn Fn(Passo),
) -> Result<usize, AppError> {
    if !archivio::e_un_archivio(percorso)? {
        return Ok(0);
    }
    let mut lettore = archivio::Lettore::apri(percorso)?;
    let voci = lettore.voci_di(|voce| matches!(voce, archivio::Voce::Copertina { .. }));
    let totale = voci.len();
    let mut scritte = 0;
    for (fatti, voce) in voci.iter().enumerate() {
        let archivio::Voce::Copertina { hash, miniatura } = &voce.voce else {
            continue;
        };
        let destinazione = if *miniatura {
            store.thumbnail_path_for(hash)
        } else {
            store.path_for(hash)
        };
        if lettore.estrai(voce, &destinazione)? && !*miniatura {
            scritte += 1;
        }
        avanza(Passo {
            fatti: fatti + 1,
            totale,
        });
    }
    Ok(scritte)
}

/// Chiama `azione` per ogni pacchetto skin e ogni bozza dell'archivio.
///
/// Uno alla volta, mai tutti insieme: un `.ryskin` può pesare venti megabyte, e
/// una manciata di skin tenute in memoria insieme sarebbe la stessa quantità di
/// RAM che questa release si è impegnata a non consumare.
///
/// `azione` riceve l'identificativo, se è una bozza, e i byte; restituisce
/// `true` se ha scritto. **La validazione non sta qui**: un `.ryskin` si valida
/// con `rymembra_skin::read_skin_package`, e chi lo fa è chi lo installa —
/// `rymembra_cloud::pacchetti`, che porta già le tre guardie e la regola «non si
/// sovrascrive mai».
///
/// # Errori
///
/// `settings.corrupt` se l'archivio non si legge, più quelli di `azione`.
pub fn per_ogni_pacchetto(
    percorso: &Path,
    mut azione: impl FnMut(&str, bool, &[u8]) -> Result<bool, AppError>,
) -> Result<(usize, usize), AppError> {
    if !archivio::e_un_archivio(percorso)? {
        return Ok((0, 0));
    }
    let mut lettore = archivio::Lettore::apri(percorso)?;
    let voci =
        lettore.voci_di(|voce| matches!(voce, archivio::Voce::Skin(_) | archivio::Voce::Bozza(_)));
    let mut skin = 0;
    let mut bozze = 0;
    for voce in &voci {
        let (id, bozza) = match &voce.voce {
            archivio::Voce::Skin(id) => (id.clone(), false),
            archivio::Voce::Bozza(id) => (id.clone(), true),
            _ => continue,
        };
        let byte = lettore.byte(voce)?;
        if azione(&id, bozza, &byte)? {
            if bozza {
                bozze += 1;
            } else {
                skin += 1;
            }
        }
    }
    Ok((skin, bozze))
}

// ── la copia di sicurezza ───────────────────────────────────────────────────

/// Il nome della cartella, dentro i dati, in cui stanno le copie di sicurezza.
pub const CARTELLA_COPIE: &str = "profilo";

/// Quante copie si tengono.
///
/// Tre. Non una: chi importa un profilo sbagliato spesso se ne accorge dopo
/// averne importato un secondo per rimediare, e con una sola copia il rimedio
/// avrebbe cancellato l'unico modo di tornare indietro. Non dieci: sono
/// archivi che possono pesare centinaia di megabyte l'uno, e riempire il disco
/// di chi importa è un modo di aiutarlo che non aiuta.
pub const COPIE_TENUTE: usize = 3;

/// Il percorso della copia di sicurezza da scrivere adesso.
#[must_use]
pub fn copia_di_sicurezza(data_dir: &Path, adesso_ms: i64) -> PathBuf {
    data_dir
        .join(CARTELLA_COPIE)
        .join(format!("prima-{adesso_ms}.{}", archivio::ESTENSIONE))
}

/// Il nome di un file è quello di una copia di sicurezza: `prima-….ryprofile`.
///
/// Un posto solo per la regola che [`copia_di_sicurezza`] scrive e che
/// [`ruota_le_copie`], [`ultima_copia`] e [`scrivi`] rileggono.
fn nome_di_copia(nome: &str) -> bool {
    nome.starts_with("prima-") && nome.ends_with(archivio::ESTENSIONE)
}

/// La destinazione è una copia di sicurezza: un nome di copia dentro la
/// cartella delle copie. Chi la scrive è solo l'importazione, prima di
/// toccare niente; vedi [`controlla_limiti`] sul perché conta saperlo.
fn e_copia_di_sicurezza(destinazione: &Path) -> bool {
    let nella_cartella = destinazione
        .parent()
        .and_then(Path::file_name)
        .is_some_and(|cartella| cartella == CARTELLA_COPIE);
    let col_nome = destinazione
        .file_name()
        .and_then(|nome| nome.to_str())
        .is_some_and(nome_di_copia);
    nella_cartella && col_nome
}

/// Tiene le [`COPIE_TENUTE`] più recenti e butta le altre.
///
/// Restituisce quante ne ha tolte. Un file che non si cancella non è un guasto
/// dell'importazione: al peggio resta una copia in più, che è il verso giusto
/// dell'errore.
pub fn ruota_le_copie(data_dir: &Path) -> usize {
    let cartella = data_dir.join(CARTELLA_COPIE);
    let Ok(voci) = std::fs::read_dir(&cartella) else {
        return 0;
    };
    let mut copie: Vec<PathBuf> = voci
        .flatten()
        .map(|voce| voce.path())
        .filter(|percorso| {
            percorso
                .file_name()
                .and_then(|nome| nome.to_str())
                .is_some_and(nome_di_copia)
        })
        .collect();
    // Per nome e non per data di modifica: il nome porta il millisecondo in cui
    // la copia è stata scritta, e un `mtime` si può cambiare copiando la
    // cartella da un'altra parte.
    copie.sort();
    let mut tolte = 0;
    while copie.len() > COPIE_TENUTE {
        let vecchia = copie.remove(0);
        if std::fs::remove_file(&vecchia).is_ok() {
            tolte += 1;
        }
    }
    tolte
}

/// L'ultima copia di sicurezza scritta, se ce n'è una.
#[must_use]
pub fn ultima_copia(data_dir: &Path) -> Option<PathBuf> {
    let cartella = data_dir.join(CARTELLA_COPIE);
    let mut copie: Vec<PathBuf> = std::fs::read_dir(&cartella)
        .ok()?
        .flatten()
        .map(|voce| voce.path())
        .filter(|percorso| {
            percorso
                .file_name()
                .and_then(|nome| nome.to_str())
                .is_some_and(nome_di_copia)
        })
        .collect();
    copie.sort();
    copie.pop()
}

/// Rimette **solo** le preferenze di una copia di sicurezza.
///
/// È tutto quel che un annullamento può fare, e il nome della funzione lo dice
/// invece di prometterlo e basta: la parte di libreria è **additiva** — ascolti
/// sommati, playlist fuse, testi scritti — e disfarla vorrebbe dire sapere
/// quali righe c'erano prima, cioè conservare un giornale grande quanto
/// l'importazione. Non lo si conserva, e chi preme «annulla» deve leggere che
/// torna indietro la configurazione e non la storia.
///
/// La configurazione **intera**, però: le preferenze della copia tornano come
/// erano — l'elenco delle cartelle compreso, che qui si sostituisce e non si
/// unisce — e quelle che il profilo aveva aggiunto dove prima non c'era niente
/// si tolgono, se la copia dice quali mancavano. Vedi
/// [`archivio::Manifesto::assenti`].
///
/// # Errori
///
/// Quelli di [`leggi`], più `db.queryFailed` se la scrittura fallisce.
pub fn annulla(
    connection: &mut Connection,
    copia: &Path,
    ambiente: &Ambiente<'_>,
) -> Result<Piano, AppError> {
    let mut letto = leggi(copia)?;
    // Si butta via tutto il resto **prima** di applicare: così non c'è nessun
    // ramo dell'esecuzione in cui l'annullamento possa scrivere una riga di
    // libreria, e non è una promessa nel commento ma una struttura vuota.
    letto.sincronia = None;
    letto.biblioteca = biblioteca::Biblioteca::default();
    letto.copertine = Vec::new();
    // E le chiavi che la copia dice assenti si tolgono: vedi
    // [`archivio::Manifesto::assenti`]. Una copia di prima non le dice, e
    // allora non si toglie niente.
    let assenti = std::mem::take(&mut letto.manifesto.assenti);
    esegui(
        connection,
        &letto,
        ambiente,
        Modo::Annulla { assenti: &assenti },
    )
}

#[cfg(test)]
mod prove;
