//! I dispositivi collegati via internet, nella libreria: chi sono, e gli
//! ascolti dei loro brani da contare da loro. Vedi la migrazione 039.
//!
//! La rete non sta qui: questo crate non dipende da `rymembra-lontano`. Qui
//! ci sono solo le chiavi **pubbliche** degli altri; quella segreta di questo
//! dispositivo sta nel portachiavi.
//!
//! Come per «Ascolta insieme», un errore di questo modulo non porta un nome,
//! un indirizzo o una chiave: finisce nel diario.

use rusqlite::{Connection, OptionalExtension as _};
use rymembra_domain::errors::{AppError, ErrorCode};

use crate::library::db_error;

/// Quanti indirizzi di un dispositivo si ricordano.
pub const MASSIMO_INDIRIZZI: usize = 8;

/// Quanto si ricordano le chiavi degli ascolti già contati: un invio ripetuto
/// arriva entro pochi giorni, non dopo mesi.
pub const MEMORIA_RICEVUTI_MS: i64 = 30 * 24 * 3600 * 1000;

/// Un dispositivo collegato.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Dispositivo {
    /// La riga.
    pub id: i64,
    /// La chiave pubblica, 64 cifre esadecimali.
    pub chiave: String,
    /// Il nome con cui lo si mostra.
    pub nome: String,
    /// `windows`, `android`.
    pub piattaforma: String,
    /// L'identificativo che ha nella sincronia, se l'ha detto.
    pub dispositivo: String,
    /// La sua chiave di «Ascolta insieme», se l'ha data.
    pub chiave_insieme: Option<String>,
    /// Gli ultimi indirizzi visti, `ip:porta`.
    pub indirizzi: Vec<String>,
    /// Quando ci si è associati.
    pub associato_ms: i64,
    /// L'ultima volta che ha risposto.
    pub visto_ms: Option<i64>,
    /// Non ci si fida più: dimenticato dall'altra parte.
    pub revocato: bool,
}

/// Quel che si sa di un dispositivo appena associato.
#[derive(Debug, Clone, Copy)]
pub struct Nuovo<'a> {
    /// La chiave pubblica.
    pub chiave: &'a str,
    /// Il nome che ha dichiarato.
    pub nome: &'a str,
    /// La piattaforma che ha dichiarato.
    pub piattaforma: &'a str,
    /// L'identificativo nella sincronia.
    pub dispositivo: &'a str,
    /// La chiave di «Ascolta insieme».
    pub chiave_insieme: Option<&'a str>,
    /// Gli indirizzi da cui si è presentato.
    pub indirizzi: &'a [String],
}

/// Un ascolto da contare dall'altra parte.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AscoltoLontano {
    /// Il brano, con l'id della libreria dell'altro.
    pub brano: i64,
    /// Quando è cominciato.
    pub quando_ms: i64,
    /// Quanto si è ascoltato.
    pub ascoltato_ms: i64,
    /// La chiave che lo rende innocuo se arriva due volte.
    pub chiave: String,
}

// ── le impostazioni ─────────────────────────────────────────────────────────
//
// Come le `insieme.*`, sono fatti di **questa** macchina: il profilo e il
// backup portano solo le chiavi che elencano, e `lontano.*` non c'è. Un
// profilo portato su un altro computer non deve accendere da solo una porta
// verso internet.

/// L'interruttore «Raggiungibile da internet».
pub const CHIAVE_ATTIVO: &str = "lontano.attivo";

/// Il relay proprio, se ce n'è uno; assente, quelli pubblici di n0.
pub const CHIAVE_RELAY: &str = "lontano.relay";

/// «Download con rete mobile»: vedi [`DatiMobili`].
pub const CHIAVE_DATI_MOBILI: &str = "lontano.dati_mobili";

/// L'interruttore «Qualità originale anche sulle linee lente». Spento di serie:
/// un brano lossless di un altro dispositivo che passa da un relay o dai dati
/// mobili si chiede al proprietario in versione leggera (Opus a 160 kbit/s),
/// che passa dove il FLAC si ferma. Acceso, si chiede sempre l'originale.
///
/// Lo decide chi **ascolta**, quindi vale su ogni piattaforma. Sta sotto
/// `lontano.*`, fuori dal profilo e dal backup: è un fatto delle linee di
/// questa macchina, come `player.tampone_rete`.
pub const CHIAVE_SEMPRE_ORIGINALE: &str = "lontano.sempre_originale";

/// «Qualità in streaming» (dalla 3.3.1): i livelli dei brani degli altri
/// dispositivi, uno per il Wi-Fi e uno per i dati mobili, come su Spotify.
/// Prende il posto di [`CHIAVE_SEMPRE_ORIGINALE`], che si legge ancora quando
/// questa manca e si scrive ancora per una 3.3.0 tornata indietro: vedi
/// [`scegli_qualita`].
///
/// Sotto `lontano.*`, fuori dal profilo e dal backup, per la stessa ragione:
/// è un fatto delle linee di questa macchina.
pub const CHIAVE_QUALITA: &str = "lontano.qualita";

/// L'interruttore «Resta attiva in sottofondo» del telefono: il servizio in
/// primo piano che tiene il nodo acceso anche con l'app chiusa.
///
/// Sta fuori dal profilo e dal backup, come `lontano.*`, e per la stessa
/// ragione ma più forte: è un fatto **di questo telefono** — la batteria che
/// vuole spendere, il produttore che lo lascia o no vivere — e portarlo su un
/// altro accenderebbe da sé un servizio sempre in primo piano.
pub const CHIAVE_SOTTOFONDO: &str = "daemon.attivo";

/// L'interruttore «Parti con l'auto» del telefono: quando l'auto si collega,
/// Rymembra riprende da sola la coda salvata, al posto dell'ultima app usata.
///
/// Fuori dal profilo e dal backup, e più forte di `daemon.attivo`: è un fatto
/// **di questo telefono e dell'auto in cui lo si collega**, e portarlo su un
/// altro farebbe partire la musica da sola in un'auto di un altro. Spenta di
/// serie, funziona solo col sottofondo acceso — è il suo servizio a guardare
/// quando l'auto si collega — e col sottofondo si spegne: vedi [`sottofondo`].
pub const CHIAVE_PARTI_CON_AUTO: &str = "daemon.auto";

/// Le risposte «Lasciali» alla domanda sulle righe che un dispositivo non manda
/// più: un oggetto JSON `{ "<chiave del dispositivo>": <quante righe> }`.
///
/// Quando un dispositivo smette di condividere molte righe (almeno
/// `SOGLIA_RIMOZIONI` e un quinto del catalogo) il nucleo le tiene e aspetta un
/// sì per toglierle (`specchio::archivio`). «Lasciali» non toglie niente, ma il
/// nucleo rifà il conto a ogni giro e la stessa domanda alla stessa cifra
/// tornerebbe — a ogni giro, e a ogni riavvio, finché la finestra la ricordava
/// solo in memoria. Si ricorda **il numero**: la domanda torna quando cambia.
///
/// Fuori dal profilo e dal backup, come `lontano.*`: è la storia di questa
/// macchina con quei dispositivi, e su un altro computer nasconderebbe la
/// domanda per un catalogo che lì nessuno ha mai visto. Una chiave sola e non
/// una per dispositivo: si legge tutta all'apertura, e «Dimentica» la tocca nella
/// stessa transazione che toglie il dispositivo.
pub const CHIAVE_LASCIATI: &str = "lontano.lasciati";

/// Il relay più lungo che si accetta: un indirizzo, non un testo.
pub const MASSIMO_RELAY: usize = 300;

/// «Download con rete mobile»: gli scaricamenti dagli altri dispositivi
/// usano anche i dati mobili, o aspettano il Wi-Fi.
///
/// # Come Spotify, dalla 3.3.1
///
/// Fino alla 3.3.0 era «Chiedi / Sì / Solo Wi-Fi» e valeva per tutto:
/// l'ascolto, gli scaricamenti, le sessioni via internet. Dalla 3.3.1 ascoltare
/// sui dati mobili non chiede più niente — la musica arriva in versione
/// leggera, se non si è acceso «Qualità originale anche sulle linee lente» — e
/// la scelta resta solo per gli scaricamenti, spenta di serie.
///
/// La chiave è la stessa e si legge in un altro modo, senza migrazione: [`Si`]
/// vuol dire acceso — chi aveva detto sì ai dati mobili li aveva detti anche
/// per scaricare —, [`Chiedi`] e [`No`] spento. [`impostazioni`] li converte
/// leggendo, e [`Chiedi`] non esce dal nucleo. Si scrive solo `si` o `no`, che
/// una 3.3.0 tornata indietro rilegge come «Sì» e «Solo Wi-Fi».
///
/// [`Si`]: DatiMobili::Si
/// [`Chiedi`]: DatiMobili::Chiedi
/// [`No`]: DatiMobili::No
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum DatiMobili {
    /// Il valore di serie delle versioni di prima: vale spento.
    #[default]
    Chiedi,
    /// Acceso: si scarica anche sui dati mobili.
    Si,
    /// Spento: gli scaricamenti aspettano il Wi-Fi.
    No,
}

impl DatiMobili {
    /// Si scarica anche sui dati mobili.
    #[must_use]
    pub const fn scarica_con_rete_mobile(self) -> bool {
        matches!(self, Self::Si)
    }
}

/// Un livello di qualità in streaming per i brani degli altri dispositivi.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Livello {
    /// Lo sceglie la linea, all'apertura del brano: l'originale in diretta,
    /// la copia a 160 kbit/s di un file pesante attraverso il relay o sui
    /// dati mobili. È quel che faceva la 3.3.0.
    #[default]
    Automatica,
    /// Una copia a 64 kbit/s.
    Bassa,
    /// Una copia a 96 kbit/s.
    Normale,
    /// Una copia a 160 kbit/s.
    Alta,
    /// Una copia a 256 kbit/s.
    Altissima,
    /// Il file com'è, su ogni linea.
    Originale,
}

impl Livello {
    /// I kbit/s della copia di un livello fisso; `None` per
    /// [`Livello::Automatica`] e [`Livello::Originale`]. Sono i livelli di
    /// `rymembra_play::leggera::BITRATI_KBPS`, che chi fa la copia conosce.
    #[must_use]
    pub const fn kbps(self) -> Option<u32> {
        match self {
            Self::Bassa => Some(64),
            Self::Normale => Some(96),
            Self::Alta => Some(160),
            Self::Altissima => Some(256),
            Self::Automatica | Self::Originale => None,
        }
    }
}

/// «Qualità in streaming»: il livello sul Wi-Fi (o sul cavo) e quello sui
/// dati mobili. Vedi [`CHIAVE_QUALITA`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct Qualita {
    /// Su una rete libera.
    pub wifi: Livello,
    /// Su una rete a consumo.
    pub mobile: Livello,
}

impl Qualita {
    /// L'originale su ogni linea: quel che voleva dire «Qualità originale
    /// anche sulle linee lente» accesa.
    pub const SEMPRE_ORIGINALE: Self = Self {
        wifi: Livello::Originale,
        mobile: Livello::Originale,
    };

    /// Il livello che vale su questa rete.
    #[must_use]
    pub const fn per(self, a_consumo: bool) -> Livello {
        if a_consumo { self.mobile } else { self.wifi }
    }
}

/// Le impostazioni del collegamento via internet.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Impostazioni {
    /// «Raggiungibile da internet». Spento di serie.
    pub attivo: bool,
    /// Il relay proprio (`https://…`), se ce n'è uno.
    pub relay: Option<String>,
    /// «Download con rete mobile»: solo [`DatiMobili::Si`] o
    /// [`DatiMobili::No`], mai [`DatiMobili::Chiedi`].
    pub dati_mobili: DatiMobili,
    /// «Qualità in streaming»: vedi [`Qualita`].
    pub qualita: Qualita,
    /// «Resta attiva in sottofondo» (solo sul telefono): il nodo non va più a
    /// dormire. Spento di serie, e **indipendente** da `attivo`: non
    /// accende la porta verso internet, che è un sì a parte.
    pub sottofondo: bool,
    /// «Parti con l'auto» (solo sul telefono): spenta di serie, vera solo
    /// insieme al sottofondo.
    pub parti_con_auto: bool,
}

/// Le impostazioni. Un valore illeggibile vale quello di serie: è
/// un'impostazione, non un dato da difendere.
///
/// # Errori
///
/// Quelli del database.
pub fn impostazioni(connection: &Connection) -> Result<Impostazioni, AppError> {
    let attivo = crate::settings::read_json::<bool>(connection, CHIAVE_ATTIVO)
        .ok()
        .flatten()
        .unwrap_or(false);
    let relay = crate::settings::read(connection, CHIAVE_RELAY)?
        .and_then(|grezzo| relay_valido(&grezzo).ok());
    // Il valore delle versioni di prima si converte qui, leggendo: «Chiedi»
    // non esce dal nucleo. Vedi [`DatiMobili`].
    let letta = crate::settings::read_json::<DatiMobili>(connection, CHIAVE_DATI_MOBILI)
        .ok()
        .flatten()
        .unwrap_or_default();
    let dati_mobili = if letta.scarica_con_rete_mobile() {
        DatiMobili::Si
    } else {
        DatiMobili::No
    };
    // La scelta della 3.3.0 si converte qui, leggendo: «Qualità originale
    // anche sulle linee lente» accesa è l'originale su ogni linea, spenta è
    // «Automatica», che fa quel che faceva lei.
    let qualita = match crate::settings::read_json::<Qualita>(connection, CHIAVE_QUALITA)
        .ok()
        .flatten()
    {
        Some(qualita) => qualita,
        None => {
            let di_prima = crate::settings::read_json::<bool>(connection, CHIAVE_SEMPRE_ORIGINALE)
                .ok()
                .flatten()
                .unwrap_or(false);
            if di_prima {
                Qualita::SEMPRE_ORIGINALE
            } else {
                Qualita::default()
            }
        }
    };
    let sottofondo = crate::settings::read_json::<bool>(connection, CHIAVE_SOTTOFONDO)
        .ok()
        .flatten()
        .unwrap_or(false);
    let parti_con_auto = crate::settings::read_json::<bool>(connection, CHIAVE_PARTI_CON_AUTO)
        .ok()
        .flatten()
        .unwrap_or(false);
    Ok(Impostazioni {
        attivo,
        relay,
        dati_mobili,
        qualita,
        sottofondo,
        parti_con_auto,
    })
}

/// Accende o spegne «Resta attiva in sottofondo».
///
/// Spegnerlo spegne anche «Parti con l'auto», e riaccenderlo non la
/// riaccende: era un sì per un servizio che c'era, e far partire la musica da
/// sola all'auto è una scelta che si rifà. Prima si scrive lei, poi lui: se la
/// seconda scrittura cade, il sottofondo resta acceso e la partenza spenta, che
/// è la direzione prudente.
///
/// # Errori
///
/// Quelli del database.
pub fn sottofondo(connection: &Connection, acceso: bool) -> Result<(), AppError> {
    if !acceso {
        crate::settings::write_json(connection, CHIAVE_PARTI_CON_AUTO, &false)?;
    }
    crate::settings::write_json(connection, CHIAVE_SOTTOFONDO, &acceso)
}

/// Accende o spegne «Parti con l'auto».
///
/// Accenderla vuole il sottofondo acceso: senza il suo servizio nessuno guarda
/// quando l'auto si collega, e un «sì» muto direbbe una cosa non vera. Spegnerla
/// si può sempre.
///
/// # Errori
///
/// `internal.aborted` se si accende col sottofondo spento — la finestra non lo
/// permette, e arrivarci vuol dire che il sottofondo si è spento un istante
/// prima —; quelli del database.
pub fn parti_con_auto(connection: &Connection, acceso: bool) -> Result<(), AppError> {
    if acceso && !impostazioni(connection)?.sottofondo {
        return Err(AppError::new(ErrorCode::InternalAborted {
            what: Some("«Parti con l'auto» senza il sottofondo".to_owned()),
        }));
    }
    crate::settings::write_json(connection, CHIAVE_PARTI_CON_AUTO, &acceso)
}

/// Accende o spegne «Raggiungibile da internet».
///
/// # Errori
///
/// Quelli del database.
pub fn attiva(connection: &Connection, attivo: bool) -> Result<(), AppError> {
    crate::settings::write_json(connection, CHIAVE_ATTIVO, &attivo)
}

/// Il relay proprio, o `None` per tornare a quelli di n0.
///
/// # Errori
///
/// `net.badSchema` per un indirizzo che non è `https://` o è troppo lungo;
/// quelli del database.
pub fn scegli_relay(connection: &Connection, relay: Option<&str>) -> Result<(), AppError> {
    match relay.map(str::trim).filter(|r| !r.is_empty()) {
        Some(grezzo) => {
            let buono = relay_valido(grezzo)?;
            crate::settings::write(connection, CHIAVE_RELAY, &buono)
        }
        None => crate::settings::forget(connection, CHIAVE_RELAY).map(|_| ()),
    }
}

/// «Download con rete mobile». Si scrive solo `si` o `no`: vedi
/// [`DatiMobili`].
///
/// # Errori
///
/// Quelli del database.
pub fn scegli_dati_mobili(connection: &Connection, scelta: DatiMobili) -> Result<(), AppError> {
    let scelta = if scelta.scarica_con_rete_mobile() {
        DatiMobili::Si
    } else {
        DatiMobili::No
    };
    crate::settings::write_json(connection, CHIAVE_DATI_MOBILI, &scelta)
}

/// «Qualità in streaming». Scrive anche [`CHIAVE_SEMPRE_ORIGINALE`] — accesa
/// se è l'originale su ogni linea —, perché una 3.3.0 tornata indietro trovi
/// la cosa più vicina a quel che si è scelto.
///
/// # Errori
///
/// Quelli del database.
pub fn scegli_qualita(connection: &Connection, qualita: Qualita) -> Result<(), AppError> {
    crate::settings::write_json(connection, CHIAVE_QUALITA, &qualita)?;
    crate::settings::write_json(
        connection,
        CHIAVE_SEMPRE_ORIGINALE,
        &(qualita == Qualita::SEMPRE_ORIGINALE),
    )
}

/// Di quante righe la persona ha detto «Lasciali», per dispositivo
/// ([`CHIAVE_LASCIATI`]). Un valore illeggibile vale nessun ricordo: è
/// un'impostazione, e al peggio la domanda torna una volta.
///
/// # Errori
///
/// Quelli del database.
pub fn righe_lasciate(
    connection: &Connection,
) -> Result<std::collections::BTreeMap<String, usize>, AppError> {
    Ok(
        crate::settings::read_json::<std::collections::BTreeMap<String, usize>>(
            connection,
            CHIAVE_LASCIATI,
        )?
        .unwrap_or_default(),
    )
}

/// Ricorda che la persona ha detto «Lasciali» a `quante` righe di `chiave`, o —
/// con `None` — dimentica la sua risposta («Togli»: le righe non ci sono più, e
/// se un giorno ne aspetteranno altrettante è un'altra domanda).
///
/// Legge e riscrive la chiave intera: chi chiama lo fa sotto il lucchetto della
/// libreria, come per ogni scrittura di un comando.
///
/// # Errori
///
/// `lontano.protocollo` per una chiave che non è di 64 cifre esadecimali; quelli
/// del database.
pub fn ricorda_lasciati(
    connection: &Connection,
    chiave: &str,
    quante: Option<usize>,
) -> Result<(), AppError> {
    let chiave = chiave_valida(chiave)?;
    let mut lasciate = righe_lasciate(connection)?;
    match quante {
        Some(quante) => {
            lasciate.insert(chiave, quante);
        }
        None => {
            lasciate.remove(&chiave);
        }
    }
    salva_lasciati(connection, &lasciate)
}

/// Scrive le risposte «Lasciali»; senza nessuna, toglie la chiave invece di
/// lasciarci un oggetto vuoto.
fn salva_lasciati(
    connection: &Connection,
    lasciate: &std::collections::BTreeMap<String, usize>,
) -> Result<(), AppError> {
    if lasciate.is_empty() {
        return crate::settings::forget(connection, CHIAVE_LASCIATI).map(|_| ());
    }
    crate::settings::write_json(connection, CHIAVE_LASCIATI, lasciate)
}

/// Un relay è un indirizzo `https://` con un host, senza spazi. Il resto lo
/// controlla iroh quando lo usa.
fn relay_valido(grezzo: &str) -> Result<String, AppError> {
    let relay = grezzo.trim();
    let host = relay
        .strip_prefix("https://")
        .map(|resto| resto.split(['/', '?', '#']).next().unwrap_or(""))
        .unwrap_or("");
    if host.is_empty()
        || relay.len() > MASSIMO_RELAY
        || relay.chars().any(|c| c.is_whitespace() || c.is_control())
    {
        return Err(AppError::new(ErrorCode::NetBadSchema {
            service: Some("lontano".to_owned()),
            detail: Some("il relay dev'essere un indirizzo https://".to_owned()),
        }));
    }
    Ok(relay.to_owned())
}

// ── i dispositivi ───────────────────────────────────────────────────────────

/// Tutti i dispositivi collegati, i più recenti prima.
///
/// # Errori
///
/// Quelli del database.
pub fn tutti(connection: &Connection) -> Result<Vec<Dispositivo>, AppError> {
    let guasto = |err: rusqlite::Error| db_error("elenco dei dispositivi", &err);
    let mut istruzione = connection
        .prepare(&format!(
            "SELECT {CAMPI} FROM dispositivi ORDER BY associato_ms DESC, id DESC"
        ))
        .map_err(guasto)?;
    let righe = istruzione.query_map([], riga).map_err(guasto)?;
    righe.collect::<Result<Vec<_>, _>>().map_err(guasto)
}

/// Un dispositivo, dalla sua chiave.
///
/// # Errori
///
/// Quelli del database.
pub fn uno(connection: &Connection, chiave: &str) -> Result<Option<Dispositivo>, AppError> {
    connection
        .query_row(
            &format!("SELECT {CAMPI} FROM dispositivi WHERE chiave = ?1"),
            [chiave.trim().to_ascii_lowercase()],
            riga,
        )
        .optional()
        .map_err(|err| db_error("un dispositivo", &err))
}

/// È un dispositivo collegato e di cui ci si fida?
///
/// # Errori
///
/// Quelli del database.
pub fn associato(connection: &Connection, chiave: &str) -> Result<bool, AppError> {
    Ok(uno(connection, chiave)?.is_some_and(|d| !d.revocato))
}

/// Ricorda un dispositivo appena associato. Se c'era già, lo aggiorna e torna
/// fidato: riassociarsi col QR è la prova che lo si vuole.
///
/// # Errori
///
/// `lontano.protocollo` per una chiave che non è di 64 cifre esadecimali.
/// Poi quelli del database.
pub fn associa(connection: &Connection, nuovo: Nuovo<'_>, adesso_ms: i64) -> Result<i64, AppError> {
    let chiave = chiave_valida(nuovo.chiave)?;
    let mut nome = crate::insieme::ripulisci_nome(nuovo.nome);
    if nome.is_empty() {
        nome = chiave.chars().take(8).collect();
    }
    let piattaforma: String = nuovo
        .piattaforma
        .chars()
        .filter(char::is_ascii_alphanumeric)
        .take(16)
        .collect();
    let dispositivo: String = nuovo
        .dispositivo
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == '-')
        .take(64)
        .collect();
    let chiave_insieme = nuovo
        .chiave_insieme
        .map(|c| c.trim().to_ascii_lowercase())
        .filter(|c| c.len() == 64 && c.bytes().all(|b| b.is_ascii_hexdigit()));
    connection
        .query_row(
            "INSERT INTO dispositivi
               (chiave, nome, piattaforma, dispositivo, chiave_insieme, indirizzi,
                associato_ms, visto_ms, revocato)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?7, 0)
             ON CONFLICT(chiave) DO UPDATE SET
               nome = excluded.nome,
               piattaforma = excluded.piattaforma,
               dispositivo = excluded.dispositivo,
               chiave_insieme = excluded.chiave_insieme,
               indirizzi = excluded.indirizzi,
               associato_ms = excluded.associato_ms,
               visto_ms = excluded.visto_ms,
               revocato = 0
             RETURNING id",
            rusqlite::params![
                chiave,
                nome,
                piattaforma,
                dispositivo,
                chiave_insieme,
                indirizzi_in_json(nuovo.indirizzi),
                adesso_ms
            ],
            |r| r.get(0),
        )
        .map_err(|err| db_error("associazione di un dispositivo", &err))
}

/// Rinomina un dispositivo.
///
/// # Errori
///
/// `ipc.payloadInvalid` per un nome vuoto; `lontano.nonAssociato` se il
/// dispositivo non c'è. Poi quelli del database.
pub fn rinomina(connection: &Connection, chiave: &str, nome: &str) -> Result<(), AppError> {
    let nome = crate::insieme::ripulisci_nome(nome);
    if nome.is_empty() {
        return Err(AppError::new(ErrorCode::IpcPayloadInvalid {
            channel: "lontano_rinomina".to_owned(),
            detail: Some("il nome è vuoto".to_owned()),
        }));
    }
    let toccate = connection
        .execute(
            "UPDATE dispositivi SET nome = ?2 WHERE chiave = ?1",
            rusqlite::params![chiave.trim().to_ascii_lowercase(), nome],
        )
        .map_err(|err| db_error("nome di un dispositivo", &err))?;
    c_era(toccate)
}

/// Non ci si fida più del dispositivo (ha chiesto di essere dimenticato), ma
/// la riga resta, perché lo si veda e lo si possa togliere.
///
/// La fiducia di «Ascolta insieme» resta com'è, a differenza di
/// [`dimentica`]: qui decide l'**altro**, e la chiave di «Ascolta insieme»
/// che aveva dato col QR l'aveva solo dichiarata. Un dispositivo collegato che
/// avesse dichiarato quella di un altro PC fidato potrebbe, con un
/// «dimenticami», togliergli la fiducia. La toglie la persona, con «Dimentica».
///
/// # Errori
///
/// Quelli del database.
pub fn revoca(connection: &Connection, chiave: &str) -> Result<(), AppError> {
    connection
        .execute(
            "UPDATE dispositivi SET revocato = 1 WHERE chiave = ?1",
            [chiave.trim().to_ascii_lowercase()],
        )
        .map(|_| ())
        .map_err(|err| db_error("revoca di un dispositivo", &err))
}

/// Dimentica un dispositivo, gli ascolti che aspettavano di arrivargli, il suo
/// «Lasciali» ([`CHIAVE_LASCIATI`]), e la
/// fiducia che il QR aveva dato in «Ascolta insieme» alla chiave che il
/// dispositivo aveva portato: un telefono perso e dimenticato non deve poter
/// entrare nelle sessioni di casa senza codice. Un PC che la persona aveva
/// **bloccato** resta com'è: tolto, alla prossima associazione — sua, non
/// nostra — tornerebbe fidato.
///
/// La chiave l'aveva dichiarata il dispositivo, e niente provava che fosse
/// sua: se era quella di un altro PC fidato, anche quello torna a chiedere il
/// codice. È la persona a dimenticare, e il prezzo è un codice a quattro
/// cifre; il contrario — un dispositivo dimenticato che resta fidato — no.
///
/// Dimenticare due volte è dimenticare una volta. `true` se la fiducia di
/// «Ascolta insieme» è cambiata: chi chiama la fa rileggere alla sua rete, che
/// chiude le connessioni di quella chiave.
///
/// # Errori
///
/// Quelli del database.
pub fn dimentica(connection: &Connection, chiave: &str) -> Result<bool, AppError> {
    let chiave = chiave.trim().to_ascii_lowercase();
    let guasto = |err: rusqlite::Error| db_error("dispositivo da dimenticare", &err);
    let tx = connection.unchecked_transaction().map_err(guasto)?;
    let insieme = chiave_insieme_di(&tx, &chiave).map_err(guasto)?;
    tx.execute("DELETE FROM dispositivi WHERE chiave = ?1", [&chiave])
        .map_err(guasto)?;
    tx.execute(
        "DELETE FROM dispositivi_ascolti WHERE dispositivo = ?1",
        [&chiave],
    )
    .map_err(guasto)?;
    // E la posta che aspettava di partire (un voto, un testo): a un dispositivo
    // dimenticato non si scrive più niente.
    tx.execute(
        "DELETE FROM dispositivi_posta WHERE dispositivo = ?1",
        [&chiave],
    )
    .map_err(guasto)?;
    let cambiata = senza_fiducia_insieme(&tx, insieme.as_deref()).map_err(guasto)?;
    // E la sua risposta «Lasciali»: un dispositivo dimenticato che si riassocia è
    // un dispositivo nuovo, e la domanda torna da capo. Senza controllare la
    // forma della chiave, come il resto di qui: dimenticare non deve fallire.
    let mut lasciate = righe_lasciate(&tx)?;
    if lasciate.remove(&chiave).is_some() {
        salva_lasciati(&tx, &lasciate)?;
    }
    tx.commit().map_err(guasto)?;
    Ok(cambiata)
}

/// La chiave di «Ascolta insieme» che il dispositivo aveva dato, se c'è.
fn chiave_insieme_di(connection: &Connection, chiave: &str) -> rusqlite::Result<Option<String>> {
    connection
        .query_row(
            "SELECT chiave_insieme FROM dispositivi WHERE chiave = ?1",
            [chiave],
            |r| r.get::<_, Option<String>>(0),
        )
        .optional()
        .map(Option::flatten)
}

/// Toglie dai PC fidati di «Ascolta insieme» la chiave `insieme`, col suo
/// indirizzo ricordato, se c'è e non è bloccata. `true` se l'ha tolta.
fn senza_fiducia_insieme(connection: &Connection, insieme: Option<&str>) -> rusqlite::Result<bool> {
    let Some(insieme) = insieme.map(|k| k.trim().to_ascii_lowercase()) else {
        return Ok(false);
    };
    connection.execute(
        "DELETE FROM insieme_indirizzi
          WHERE chiave = ?1
            AND EXISTS (SELECT 1 FROM insieme_pari WHERE chiave = ?1 AND bloccato = 0)",
        [&insieme],
    )?;
    let tolti = connection.execute(
        "DELETE FROM insieme_pari WHERE chiave = ?1 AND bloccato = 0",
        [&insieme],
    )?;
    Ok(tolti > 0)
}

/// Il dispositivo ha risposto adesso, da questi indirizzi (vuoti: quelli di
/// prima restano).
///
/// # Errori
///
/// Quelli del database.
pub fn visto(
    connection: &Connection,
    chiave: &str,
    adesso_ms: i64,
    indirizzi: &[String],
) -> Result<(), AppError> {
    let chiave = chiave.trim().to_ascii_lowercase();
    let esito = if indirizzi.is_empty() {
        connection.execute(
            "UPDATE dispositivi SET visto_ms = ?2 WHERE chiave = ?1",
            rusqlite::params![chiave, adesso_ms],
        )
    } else {
        connection.execute(
            "UPDATE dispositivi SET visto_ms = ?2, indirizzi = ?3 WHERE chiave = ?1",
            rusqlite::params![chiave, adesso_ms, indirizzi_in_json(indirizzi)],
        )
    };
    esito
        .map(|_| ())
        .map_err(|err| db_error("dispositivo visto", &err))
}

/// Un ascolto fatto qui di un brano di `dispositivo`, da mandargli. Lo stesso
/// due volte (la stessa `chiave`) è uno solo.
///
/// # Errori
///
/// Quelli del database.
pub fn ricorda_ascolto(
    connection: &Connection,
    dispositivo: &str,
    ascolto: &AscoltoLontano,
) -> Result<(), AppError> {
    connection
        .execute(
            "INSERT OR IGNORE INTO dispositivi_ascolti
               (dispositivo, brano, quando_ms, ascoltato_ms, chiave, inviato)
             VALUES (?1, ?2, ?3, ?4, ?5, 0)",
            rusqlite::params![
                dispositivo.trim().to_ascii_lowercase(),
                ascolto.brano,
                ascolto.quando_ms,
                ascolto.ascoltato_ms,
                ascolto.chiave
            ],
        )
        .map(|_| ())
        .map_err(|err| db_error("ascolto di un brano di un altro dispositivo", &err))
}

/// Gli ascolti che `dispositivo` non ha ancora ricevuto, dal più vecchio.
///
/// # Errori
///
/// Quelli del database.
pub fn ascolti_da_mandare(
    connection: &Connection,
    dispositivo: &str,
) -> Result<Vec<AscoltoLontano>, AppError> {
    let guasto = |err: rusqlite::Error| db_error("ascolti da mandare", &err);
    let mut istruzione = connection
        .prepare(
            "SELECT brano, quando_ms, ascoltato_ms, chiave FROM dispositivi_ascolti
              WHERE dispositivo = ?1 AND inviato = 0
              ORDER BY quando_ms, id",
        )
        .map_err(guasto)?;
    let righe = istruzione
        .query_map([dispositivo.trim().to_ascii_lowercase()], |r| {
            Ok(AscoltoLontano {
                brano: r.get(0)?,
                quando_ms: r.get(1)?,
                ascoltato_ms: r.get(2)?,
                chiave: r.get(3)?,
            })
        })
        .map_err(guasto)?;
    righe.collect::<Result<Vec<_>, _>>().map_err(guasto)
}

/// L'ascolto è arrivato: si toglie.
///
/// # Errori
///
/// Quelli del database.
pub fn ascolto_arrivato(connection: &Connection, chiave: &str) -> Result<(), AppError> {
    connection
        .execute(
            "DELETE FROM dispositivi_ascolti WHERE chiave = ?1",
            [chiave],
        )
        .map(|_| ())
        .map_err(|err| db_error("ascolto arrivato", &err))
}

/// Dall'altra parte: questo ascolto è nuovo? `true` la prima volta, e da lì
/// la chiave si ricorda per [`MEMORIA_RICEVUTI_MS`].
///
/// # Errori
///
/// Quelli del database.
pub fn ascolto_nuovo(
    connection: &Connection,
    chiave: &str,
    adesso_ms: i64,
) -> Result<bool, AppError> {
    let guasto = |err: rusqlite::Error| db_error("ascolto ricevuto", &err);
    connection
        .execute(
            "DELETE FROM dispositivi_ricevuti WHERE ricevuto_ms < ?1",
            [adesso_ms.saturating_sub(MEMORIA_RICEVUTI_MS)],
        )
        .map_err(guasto)?;
    let inseriti = connection
        .execute(
            "INSERT OR IGNORE INTO dispositivi_ricevuti (chiave, ricevuto_ms) VALUES (?1, ?2)",
            rusqlite::params![chiave, adesso_ms],
        )
        .map_err(guasto)?;
    Ok(inseriti > 0)
}

/// Quanti ascolti di `dispositivo` sono stati ricevuti da `dal_ms` in poi.
///
/// Le chiavi degli ascolti ricevuti cominciano con la chiave pubblica di chi
/// li ha mandati e `:` (le compone chi li riceve): il conto è un intervallo
/// della chiave primaria, `[<chiave>:, <chiave>;)`.
///
/// # Errori
///
/// Quelli del database.
pub fn ricevuti_da(
    connection: &Connection,
    dispositivo: &str,
    dal_ms: i64,
) -> Result<usize, AppError> {
    let chiave = dispositivo.trim().to_ascii_lowercase();
    connection
        .query_row(
            "SELECT COUNT(*) FROM dispositivi_ricevuti
              WHERE chiave >= ?1 AND chiave < ?2 AND ricevuto_ms >= ?3",
            rusqlite::params![format!("{chiave}:"), format!("{chiave};"), dal_ms],
            |r| r.get::<_, i64>(0),
        )
        .map(|quanti| usize::try_from(quanti).unwrap_or(usize::MAX))
        .map_err(|err| db_error("ascolti ricevuti da un dispositivo", &err))
}

/// Un ascolto ricevuto che non si è potuto contare: la sua chiave non lo
/// deve dire contato, o il prossimo invio lo scarterebbe.
///
/// # Errori
///
/// Quelli del database.
pub fn ascolto_da_ricontare(connection: &Connection, chiave: &str) -> Result<(), AppError> {
    connection
        .execute(
            "DELETE FROM dispositivi_ricevuti WHERE chiave = ?1",
            [chiave],
        )
        .map(|_| ())
        .map_err(|err| db_error("ascolto da ricontare", &err))
}

// ── il tetto totale dei testi che un dispositivo può scrivere ───────────────

/// Quanti testi, al più, un dispositivo collegato può scrivere nella libreria di
/// chi li possiede in [`FINESTRA_TESTI_MS`]: cento.
///
/// Il tetto di sessanta scritture al minuto è un tetto sul **ritmo**, e in un
/// giorno ne lascia passare ottantaseimila: ogni brano della libreria, più volte,
/// con un testo di quarantottomila byte. Questo è il tetto sul **totale**. Chi
/// sincronizza a mano un testo ci mette minuti, e cento in un giorno sono già più
/// di quanto un utente faccia; chi torna dopo giorni senza rete con una posta
/// lunga la vede arrivare in qualche giorno, perché oltre il tetto sente
/// `lontano.irraggiungibile`, la tiene e riprova. Cento testi sono al più
/// quattro mebibyte e mezzo al giorno.
pub const TESTI_AL_GIORNO: usize = 100;

/// La finestra di [`TESTI_AL_GIORNO`]: ventiquattr'ore, scorrevole.
pub const FINESTRA_TESTI_MS: i64 = 24 * 3600 * 1000;

/// Un dispositivo può scrivere un testo in più? `true` se sì, e lo segna.
///
/// Il testo si riconosce per (dispositivo, brano, orologio): la stessa
/// correzione consegnata due volte — una consegna interrotta si rifà per intero —
/// è una sola. Sta nella tabella degli ascolti ricevuti, con un prefisso
/// (`testo:`) fuori dall'intervallo di [`ricevuti_da`], quindi non conta contro il
/// tetto degli ascolti e non ne è contata.
///
/// # Errori
///
/// Quelli del database.
pub fn testo_ammesso(
    connection: &Connection,
    dispositivo: &str,
    brano: i64,
    quando_ms: i64,
    adesso_ms: i64,
) -> Result<bool, AppError> {
    let guasto = |err: rusqlite::Error| db_error("testi scritti da un dispositivo", &err);
    let chi = dispositivo.trim().to_ascii_lowercase();
    let (da, a) = (format!("testo:{chi}:"), format!("testo:{chi};"));
    let dal_ms = adesso_ms.saturating_sub(FINESTRA_TESTI_MS);
    // Si potano solo le sue: le altre chiavi le pota `ascolto_nuovo`.
    connection
        .execute(
            "DELETE FROM dispositivi_ricevuti
              WHERE chiave >= ?1 AND chiave < ?2 AND ricevuto_ms < ?3",
            rusqlite::params![da, a, dal_ms],
        )
        .map_err(guasto)?;
    let chiave = format!("testo:{chi}:{brano}:{quando_ms}");
    let gia = connection
        .query_row(
            "SELECT 1 FROM dispositivi_ricevuti WHERE chiave = ?1",
            [&chiave],
            |_| Ok(()),
        )
        .optional()
        .map_err(guasto)?
        .is_some();
    if gia {
        return Ok(true);
    }
    let scritti: i64 = connection
        .query_row(
            "SELECT COUNT(*) FROM dispositivi_ricevuti WHERE chiave >= ?1 AND chiave < ?2",
            rusqlite::params![da, a],
            |r| r.get(0),
        )
        .map_err(guasto)?;
    if usize::try_from(scritti).unwrap_or(usize::MAX) >= TESTI_AL_GIORNO {
        return Ok(false);
    }
    connection
        .execute(
            "INSERT INTO dispositivi_ricevuti (chiave, ricevuto_ms) VALUES (?1, ?2)",
            rusqlite::params![chiave, adesso_ms],
        )
        .map_err(guasto)?;
    Ok(true)
}

// ── la posta in uscita ──────────────────────────────────────────────────────
//
// Quel che si decide qui di un brano di un altro dispositivo e che lui deve
// sapere — un voto o un mi piace (`valuta`), un testo corretto (`testo`) — e
// che aspetta se lui non risponde. Una voce sola per (dispositivo, tipo,
// chiave): la scrittura più nuova prende il posto di quella che aspettava. Come
// gli ascolti, non viaggia nel profilo né nel backup: è un fatto di questa
// macchina. Vedi la migrazione 043.

/// Il tipo della posta per un voto o un mi piace.
pub const POSTA_VALUTA: &str = "valuta";

/// Il tipo della posta per una correzione al testo di un brano: lo scarto, il
/// testo sincronizzato a mano, la voce scelta dal catalogo, il rifiuto. La
/// chiave è l'id del brano nella libreria del proprietario; il corpo, una
/// [`crate::testi::condiviso::Correzione`].
pub const POSTA_TESTO: &str = "testo";

/// Quanto aspetta in posta una voce che il dispositivo rifiuta sempre (una
/// versione che non la capisce): oltre, si lascia.
pub const SCADENZA_POSTA_MS: i64 = 30 * 24 * 3600 * 1000;

/// Una voce della posta in uscita.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VocePosta {
    /// La riga.
    pub id: i64,
    /// Il tipo.
    pub tipo: String,
    /// Quel che la distingue dalle altre dello stesso tipo.
    pub chiave: String,
    /// Il contenuto, in JSON.
    pub corpo: String,
    /// Quando è stata decisa, ms.
    pub quando_ms: i64,
}

/// Mette in posta una voce per `dispositivo`, al posto di quella che c'era per
/// lo stesso (tipo, chiave).
///
/// # Errori
///
/// Quelli del database.
pub fn metti_in_posta(
    connection: &Connection,
    dispositivo: &str,
    tipo: &str,
    chiave: &str,
    corpo: &str,
    quando_ms: i64,
) -> Result<(), AppError> {
    connection
        .execute(
            "INSERT INTO dispositivi_posta (dispositivo, tipo, chiave, corpo, quando_ms)
             VALUES (?1, ?2, ?3, ?4, ?5)
             ON CONFLICT(dispositivo, tipo, chiave) DO UPDATE SET
               corpo = excluded.corpo, quando_ms = excluded.quando_ms",
            rusqlite::params![
                dispositivo.trim().to_ascii_lowercase(),
                tipo,
                chiave,
                corpo,
                quando_ms
            ],
        )
        .map(|_| ())
        .map_err(|err| db_error("posta in uscita", &err))
}

/// Una voce in posta, se c'è.
///
/// # Errori
///
/// Quelli del database.
pub fn in_posta(
    connection: &Connection,
    dispositivo: &str,
    tipo: &str,
    chiave: &str,
) -> Result<Option<VocePosta>, AppError> {
    connection
        .query_row(
            "SELECT id, tipo, chiave, corpo, quando_ms FROM dispositivi_posta
              WHERE dispositivo = ?1 AND tipo = ?2 AND chiave = ?3",
            rusqlite::params![dispositivo.trim().to_ascii_lowercase(), tipo, chiave],
            voce_di_posta,
        )
        .optional()
        .map_err(|err| db_error("posta in uscita", &err))
}

/// La posta che `dispositivo` non ha ancora ricevuto, dalla più vecchia.
///
/// # Errori
///
/// Quelli del database.
pub fn posta_da_mandare(
    connection: &Connection,
    dispositivo: &str,
) -> Result<Vec<VocePosta>, AppError> {
    let guasto = |err: rusqlite::Error| db_error("posta da mandare", &err);
    let mut istruzione = connection
        .prepare(
            "SELECT id, tipo, chiave, corpo, quando_ms FROM dispositivi_posta
              WHERE dispositivo = ?1 ORDER BY quando_ms, id",
        )
        .map_err(guasto)?;
    let righe = istruzione
        .query_map([dispositivo.trim().to_ascii_lowercase()], voce_di_posta)
        .map_err(guasto)?;
    righe.collect::<Result<Vec<_>, _>>().map_err(guasto)
}

/// La voce è arrivata: si toglie — se è ancora quella che si era mandata. Una
/// scrittura più nuova per lo stesso brano, arrivata mentre questa partiva,
/// resta in posta. `true` se l'ha tolta.
///
/// # Errori
///
/// Quelli del database.
pub fn posta_consegnata(
    connection: &Connection,
    id: i64,
    quando_ms: i64,
) -> Result<bool, AppError> {
    connection
        .execute(
            "DELETE FROM dispositivi_posta WHERE id = ?1 AND quando_ms = ?2",
            rusqlite::params![id, quando_ms],
        )
        .map(|toccate| toccate > 0)
        .map_err(|err| db_error("posta consegnata", &err))
}

/// I dispositivi che hanno posta in attesa.
///
/// # Errori
///
/// Quelli del database.
pub fn con_posta_in_attesa(connection: &Connection) -> Result<Vec<String>, AppError> {
    let guasto = |err: rusqlite::Error| db_error("dispositivi con posta", &err);
    let mut istruzione = connection
        .prepare("SELECT DISTINCT dispositivo FROM dispositivi_posta")
        .map_err(guasto)?;
    let righe = istruzione
        .query_map([], |r| r.get::<_, String>(0))
        .map_err(guasto)?;
    righe.collect::<Result<Vec<_>, _>>().map_err(guasto)
}

fn voce_di_posta(r: &rusqlite::Row<'_>) -> rusqlite::Result<VocePosta> {
    Ok(VocePosta {
        id: r.get(0)?,
        tipo: r.get(1)?,
        chiave: r.get(2)?,
        corpo: r.get(3)?,
        quando_ms: r.get(4)?,
    })
}

const CAMPI: &str = "id, chiave, nome, piattaforma, dispositivo, chiave_insieme, indirizzi, \
                     associato_ms, visto_ms, revocato";

fn riga(r: &rusqlite::Row<'_>) -> rusqlite::Result<Dispositivo> {
    let indirizzi: String = r.get(6)?;
    Ok(Dispositivo {
        id: r.get(0)?,
        chiave: r.get(1)?,
        nome: r.get(2)?,
        piattaforma: r.get(3)?,
        dispositivo: r.get(4)?,
        chiave_insieme: r.get(5)?,
        indirizzi: serde_json::from_str(&indirizzi).unwrap_or_default(),
        associato_ms: r.get(7)?,
        visto_ms: r.get(8)?,
        revocato: r.get::<_, i64>(9)? != 0,
    })
}

fn indirizzi_in_json(indirizzi: &[String]) -> String {
    let tenuti: Vec<&String> = indirizzi
        .iter()
        .filter(|a| a.parse::<std::net::SocketAddr>().is_ok())
        .take(MASSIMO_INDIRIZZI)
        .collect();
    serde_json::to_string(&tenuti).unwrap_or_else(|_| "[]".to_owned())
}

fn chiave_valida(chiave: &str) -> Result<String, AppError> {
    let chiave = chiave.trim().to_ascii_lowercase();
    if chiave.len() == 64 && chiave.bytes().all(|c| c.is_ascii_hexdigit()) {
        return Ok(chiave);
    }
    Err(
        AppError::new(ErrorCode::LontanoProtocollo).with_cause(format!(
            "chiave pubblica di {} caratteri, non 64 cifre esadecimali",
            chiave.chars().count()
        )),
    )
}

fn c_era(toccate: usize) -> Result<(), AppError> {
    if toccate > 0 {
        Ok(())
    } else {
        Err(AppError::new(ErrorCode::LontanoNonAssociato))
    }
}

#[cfg(test)]
mod prove {
    use super::*;
    use crate::db::open_in_memory;

    const INSIEME: &str = "ABABABABABABABABABABABABABABABABABABABABABABABABABABABABABABABAB";

    fn nuovo<'a>(chiave: &'a str, indirizzi: &'a [String]) -> Nuovo<'a> {
        Nuovo {
            chiave,
            nome: " Telefono\u{202E} di Anna ",
            piattaforma: "android",
            dispositivo: "d-123",
            chiave_insieme: Some(INSIEME),
            indirizzi,
        }
    }

    #[test]
    fn le_impostazioni_hanno_un_valore_di_serie_e_il_relay_si_controlla() {
        let db = open_in_memory().unwrap();
        let c = &db.connection;
        assert_eq!(
            impostazioni(c).unwrap(),
            Impostazioni {
                dati_mobili: DatiMobili::No,
                ..Impostazioni::default()
            },
            "«Download con rete mobile» è spento di serie"
        );
        attiva(c, true).unwrap();
        scegli_dati_mobili(c, DatiMobili::No).unwrap();
        scegli_relay(c, Some(" https://relay.example.org/ ")).unwrap();
        let lette = impostazioni(c).unwrap();
        assert!(lette.attivo);
        assert_eq!(lette.dati_mobili, DatiMobili::No);
        assert_eq!(lette.relay.as_deref(), Some("https://relay.example.org/"));
        for cattivo in [
            "http://relay.example.org",
            "https://",
            "https:// spazio",
            "relay",
        ] {
            assert!(scegli_relay(c, Some(cattivo)).is_err(), "{cattivo}");
        }
        assert_eq!(
            impostazioni(c).unwrap().relay,
            lette.relay,
            "un no non tocca quello di prima"
        );
        scegli_relay(c, Some("  ")).unwrap();
        assert_eq!(impostazioni(c).unwrap().relay, None, "vuoto torna a n0");
        crate::settings::write(c, CHIAVE_DATI_MOBILI, "forse").unwrap();
        crate::settings::write(c, CHIAVE_ATTIVO, "{").unwrap();
        let rotte = impostazioni(c).unwrap();
        assert_eq!(
            rotte.dati_mobili,
            DatiMobili::No,
            "un valore rotto vale spento"
        );
        assert!(!rotte.attivo);
    }

    /// Dalla 3.3.1 «Chiedi / Sì / Solo Wi-Fi» diventa «Download con rete
    /// mobile», senza migrazione: «Sì» resta acceso, «Chiedi» e «Solo Wi-Fi»
    /// valgono spento, e si scrive solo `si` o `no` — che una 3.3.0 rilegge.
    #[test]
    fn la_scelta_di_prima_sui_dati_mobili_si_converte_leggendo() {
        let db = open_in_memory().unwrap();
        let c = &db.connection;
        for (scritto, letto) in [
            ("\"si\"", DatiMobili::Si),
            ("\"no\"", DatiMobili::No),
            ("\"chiedi\"", DatiMobili::No),
        ] {
            crate::settings::write(c, CHIAVE_DATI_MOBILI, scritto).unwrap();
            assert_eq!(impostazioni(c).unwrap().dati_mobili, letto, "{scritto}");
        }
        for (scelta, scritto) in [
            (DatiMobili::Si, "\"si\""),
            (DatiMobili::No, "\"no\""),
            (DatiMobili::Chiedi, "\"no\""),
        ] {
            scegli_dati_mobili(c, scelta).unwrap();
            assert_eq!(
                crate::settings::read(c, CHIAVE_DATI_MOBILI)
                    .unwrap()
                    .as_deref(),
                Some(scritto),
                "{scelta:?}"
            );
        }
    }

    #[test]
    fn il_sottofondo_e_spento_di_serie_e_un_valore_rotto_vale_spento() {
        let db = open_in_memory().unwrap();
        let c = &db.connection;
        assert!(!impostazioni(c).unwrap().sottofondo, "spento di serie");
        sottofondo(c, true).unwrap();
        let acceso = impostazioni(c).unwrap();
        assert!(acceso.sottofondo);
        assert!(
            !acceso.attivo,
            "il sottofondo non accende «Raggiungibile da internet»: è un sì a parte"
        );
        attiva(c, true).unwrap();
        sottofondo(c, false).unwrap();
        let spento = impostazioni(c).unwrap();
        assert!(!spento.sottofondo);
        assert!(spento.attivo, "spegnere il sottofondo non tocca il resto");
        // Un valore illeggibile vale spento: è la scelta prudente, un servizio
        // in primo piano non si accende per un'impostazione che non si legge.
        crate::settings::write(c, CHIAVE_SOTTOFONDO, "{").unwrap();
        assert!(!impostazioni(c).unwrap().sottofondo);
    }

    #[test]
    fn la_qualita_e_automatica_di_serie_e_quella_di_prima_si_converte_leggendo() {
        let db = open_in_memory().unwrap();
        let c = &db.connection;
        assert_eq!(
            impostazioni(c).unwrap().qualita,
            Qualita::default(),
            "«Automatica» di serie: quel che faceva la 3.3.0"
        );
        // Una 3.3.0 con «Qualità originale anche sulle linee lente» accesa.
        crate::settings::write_json(c, CHIAVE_SEMPRE_ORIGINALE, &true).unwrap();
        assert_eq!(impostazioni(c).unwrap().qualita, Qualita::SEMPRE_ORIGINALE);
        // La scelta nuova vince, e lascia a una 3.3.0 la cosa più vicina.
        let scelta = Qualita {
            wifi: Livello::Originale,
            mobile: Livello::Normale,
        };
        scegli_qualita(c, scelta).unwrap();
        let lette = impostazioni(c).unwrap();
        assert_eq!(lette.qualita, scelta);
        assert_eq!(lette.qualita.per(false), Livello::Originale);
        assert_eq!(lette.qualita.per(true), Livello::Normale);
        assert_eq!(
            crate::settings::read(c, CHIAVE_SEMPRE_ORIGINALE)
                .unwrap()
                .as_deref(),
            Some("false")
        );
        scegli_qualita(c, Qualita::SEMPRE_ORIGINALE).unwrap();
        assert_eq!(
            crate::settings::read(c, CHIAVE_SEMPRE_ORIGINALE)
                .unwrap()
                .as_deref(),
            Some("true")
        );
        assert!(!lette.attivo, "non tocca «Raggiungibile da internet»");
        // Un valore illeggibile vale quella di prima, e poi quella di serie.
        crate::settings::write(c, CHIAVE_QUALITA, "{\"wifi\":\"perfetta\"}").unwrap();
        assert_eq!(impostazioni(c).unwrap().qualita, Qualita::SEMPRE_ORIGINALE);
        crate::settings::write(c, CHIAVE_SEMPRE_ORIGINALE, "{").unwrap();
        assert_eq!(impostazioni(c).unwrap().qualita, Qualita::default());
        // Fatti di questa macchina: sotto `lontano.`, che il profilo lascia qui.
        assert!(CHIAVE_QUALITA.starts_with("lontano."));
        assert!(CHIAVE_SEMPRE_ORIGINALE.starts_with("lontano."));
        // I kbit/s dei livelli fissi sono quelli che chi fa la copia conosce.
        assert_eq!(Livello::Bassa.kbps(), Some(64));
        assert_eq!(Livello::Altissima.kbps(), Some(256));
        assert_eq!(Livello::Automatica.kbps(), None);
        assert_eq!(Livello::Originale.kbps(), None);
    }

    #[test]
    fn parti_con_l_auto_e_spento_di_serie_serve_il_sottofondo_e_con_lui_si_spegne() {
        let db = open_in_memory().unwrap();
        let c = &db.connection;
        assert!(!impostazioni(c).unwrap().parti_con_auto, "spenta di serie");

        // Senza il sottofondo non si accende, e lo si dice: nessuno guarderebbe
        // l'auto, e un «sì» muto direbbe una cosa che non è vera.
        assert!(parti_con_auto(c, true).is_err());
        assert!(!impostazioni(c).unwrap().parti_con_auto);

        sottofondo(c, true).unwrap();
        parti_con_auto(c, true).unwrap();
        let accesa = impostazioni(c).unwrap();
        assert!(accesa.parti_con_auto && accesa.sottofondo);

        // Spenta da sola, il sottofondo resta com'è.
        parti_con_auto(c, false).unwrap();
        let sola = impostazioni(c).unwrap();
        assert!(!sola.parti_con_auto && sola.sottofondo);

        // Col sottofondo si spegne anche lei, e riaccenderlo non la riaccende:
        // il sì era per un servizio che c'era, e ripartire con l'auto da soli
        // è una scelta che si rifà.
        parti_con_auto(c, true).unwrap();
        sottofondo(c, false).unwrap();
        assert!(!impostazioni(c).unwrap().parti_con_auto);
        sottofondo(c, true).unwrap();
        assert!(!impostazioni(c).unwrap().parti_con_auto);

        // Un valore illeggibile vale spento: la scelta prudente.
        crate::settings::write(c, CHIAVE_PARTI_CON_AUTO, "{").unwrap();
        assert!(!impostazioni(c).unwrap().parti_con_auto);
    }

    #[test]
    fn un_dispositivo_si_associa_si_rinomina_si_revoca_e_si_dimentica() {
        let db = open_in_memory().unwrap();
        let c = &db.connection;
        let chiave = "0f".repeat(32);
        let indirizzi = vec!["192.168.1.5:4000".to_owned(), "non un indirizzo".to_owned()];
        let id = associa(c, nuovo(&chiave, &indirizzi), 1000).unwrap();
        let letto = uno(c, &chiave.to_ascii_uppercase()).unwrap().unwrap();
        assert_eq!(letto.id, id);
        assert_eq!(
            letto.nome, "Telefono di Anna",
            "ripulito come gli altri nomi"
        );
        assert_eq!(
            letto.chiave_insieme.as_deref(),
            Some("ab".repeat(32).as_str())
        );
        assert_eq!(letto.indirizzi, vec!["192.168.1.5:4000".to_owned()]);
        assert_eq!(letto.visto_ms, Some(1000));
        assert!(associato(c, &chiave).unwrap());

        rinomina(c, &chiave, "Telefono").unwrap();
        assert!(rinomina(c, &chiave, "   ").is_err());
        assert!(rinomina(c, &"aa".repeat(32), "x").is_err());

        visto(c, &chiave, 2000, &[]).unwrap();
        let letto = uno(c, &chiave).unwrap().unwrap();
        assert_eq!(
            (letto.nome.as_str(), letto.visto_ms),
            ("Telefono", Some(2000))
        );
        assert_eq!(letto.indirizzi.len(), 1, "visto senza indirizzi: restano");

        revoca(c, &chiave).unwrap();
        assert!(!associato(c, &chiave).unwrap());
        // Riassociarsi col QR lo rende di nuovo fidato, con la stessa riga.
        assert_eq!(associa(c, nuovo(&chiave, &[]), 3000).unwrap(), id);
        assert!(associato(c, &chiave).unwrap());

        dimentica(c, &chiave).unwrap();
        dimentica(c, &chiave).unwrap();
        assert!(tutti(c).unwrap().is_empty());
        assert!(associa(c, nuovo("corta", &[]), 1).is_err());
    }

    /// Le chiavi fidate di «Ascolta insieme», e se sono bloccate.
    fn fidati(c: &Connection) -> Vec<(String, bool)> {
        crate::insieme::pari(c)
            .unwrap()
            .into_iter()
            .map(|p| (p.chiave, p.bloccato))
            .collect()
    }

    #[test]
    fn dimenticare_un_dispositivo_toglie_la_fiducia_che_il_qr_gli_aveva_dato() {
        let db = open_in_memory().unwrap();
        let c = &db.connection;
        let insieme = INSIEME.to_ascii_lowercase();
        // Il QR: il dispositivo, e la sua chiave di «Ascolta insieme» fidata.
        let telefono = "0f".repeat(32);
        associa(c, nuovo(&telefono, &[]), 1000).unwrap();
        crate::insieme::fidato_dal_qr(c, INSIEME, "Telefono", 1000).unwrap();
        crate::insieme::ricorda_indirizzo(c, &insieme, "192.168.1.5:47811", 1000).unwrap();
        // Un PC di «Ascolta insieme» che col dispositivo non c'entra.
        let estraneo = "cd".repeat(32);
        crate::insieme::associa(c, &estraneo, "Altro PC", 1000).unwrap();

        dimentica(c, &telefono).unwrap();
        assert_eq!(fidati(c), vec![(estraneo.clone(), false)]);
        assert!(
            crate::insieme::indirizzi_ricordati(c).unwrap().is_empty(),
            "nemmeno il suo indirizzo"
        );
        dimentica(c, &telefono).unwrap();

        // Un PC che la persona aveva bloccato resta bloccato: tolto, alla
        // prossima associazione tornerebbe fidato.
        let pc = "1f".repeat(32);
        let mut col_bloccato = nuovo(&pc, &[]);
        col_bloccato.chiave_insieme = Some(&estraneo);
        associa(c, col_bloccato, 2000).unwrap();
        let id = fidati_id(c, &estraneo);
        crate::insieme::blocca(c, id, true).unwrap();
        dimentica(c, &pc).unwrap();
        assert_eq!(fidati(c), vec![(estraneo, true)]);
    }

    fn fidati_id(c: &Connection, chiave: &str) -> i64 {
        crate::insieme::pari(c)
            .unwrap()
            .into_iter()
            .find(|p| p.chiave == chiave)
            .unwrap()
            .id
    }

    #[test]
    fn un_dimenticami_dall_altra_parte_non_tocca_ascolta_insieme() {
        // La chiave di «Ascolta insieme» l'aveva dichiarata lui: con un
        // «dimenticami» non deve poter togliere la fiducia a un altro PC.
        let db = open_in_memory().unwrap();
        let c = &db.connection;
        let telefono = "0f".repeat(32);
        associa(c, nuovo(&telefono, &[]), 1000).unwrap();
        crate::insieme::fidato_dal_qr(c, INSIEME, "Telefono", 1000).unwrap();
        revoca(c, &telefono).unwrap();
        assert_eq!(fidati(c), vec![(INSIEME.to_ascii_lowercase(), false)]);
        assert!(
            uno(c, &telefono).unwrap().unwrap().revocato,
            "la riga resta"
        );
    }

    #[test]
    fn un_ascolto_si_manda_una_volta_e_si_conta_una_volta() {
        let db = open_in_memory().unwrap();
        let c = &db.connection;
        let pc = "1a".repeat(32);
        let ascolto = AscoltoLontano {
            brano: 42,
            quando_ms: 10,
            ascoltato_ms: 200_000,
            chiave: "k1".to_owned(),
        };
        ricorda_ascolto(c, &pc, &ascolto).unwrap();
        ricorda_ascolto(c, &pc, &ascolto).unwrap();
        assert_eq!(ascolti_da_mandare(c, &pc).unwrap(), vec![ascolto.clone()]);
        ascolto_arrivato(c, "k1").unwrap();
        assert!(ascolti_da_mandare(c, &pc).unwrap().is_empty());

        // Dall'altra parte.
        assert!(ascolto_nuovo(c, "k1", 1_000).unwrap());
        assert!(!ascolto_nuovo(c, "k1", 2_000).unwrap(), "già contato");
        assert!(
            ascolto_nuovo(c, "k1", 1_000 + MEMORIA_RICEVUTI_MS + 1).unwrap(),
            "dopo un mese la chiave si dimentica"
        );
    }

    #[test]
    fn gli_ascolti_ricevuti_si_contano_per_dispositivo() {
        let db = open_in_memory().unwrap();
        let c = &db.connection;
        let uno = "1a".repeat(32);
        let altro = "1b".repeat(32);
        for (chiave, quando) in [
            (format!("{uno}:a"), 100),
            (format!("{uno}:b"), 200),
            (format!("{altro}:a"), 200),
        ] {
            assert!(ascolto_nuovo(c, &chiave, quando).unwrap());
        }
        assert_eq!(ricevuti_da(c, &uno.to_ascii_uppercase(), 0).unwrap(), 2);
        assert_eq!(ricevuti_da(c, &uno, 150).unwrap(), 1, "solo da allora");
        assert_eq!(ricevuti_da(c, &altro, 0).unwrap(), 1);
        assert_eq!(ricevuti_da(c, &"1c".repeat(32), 0).unwrap(), 0);
    }

    #[test]
    fn i_testi_si_contano_per_dispositivo_e_per_correzione() {
        let db = open_in_memory().unwrap();
        let c = &db.connection;
        let uno = "1a".repeat(32);
        let altro = "1b".repeat(32);
        let adesso = 10 * FINESTRA_TESTI_MS;
        // Cento correzioni diverse passano, la centunesima no.
        for brano in 1..=i64::try_from(TESTI_AL_GIORNO).unwrap() {
            assert!(testo_ammesso(c, &uno, brano, adesso - 5, adesso).unwrap());
        }
        assert!(!testo_ammesso(c, &uno, 1_000, adesso - 5, adesso).unwrap());
        // La stessa correzione consegnata ancora (stesso brano, stesso orologio)
        // è la stessa: passa anche a tetto raggiunto, e non conta due volte.
        assert!(testo_ammesso(c, &uno.to_ascii_uppercase(), 1, adesso - 5, adesso).unwrap());
        assert!(!testo_ammesso(c, &uno, 1_001, adesso - 5, adesso).unwrap());
        // Un altro dispositivo ha il suo tetto, e il tetto degli ascolti non lo
        // vede: i due contano chiavi con prefissi diversi.
        assert!(testo_ammesso(c, &altro, 1, adesso - 5, adesso).unwrap());
        assert_eq!(ricevuti_da(c, &uno, 0).unwrap(), 0);
        // Passate le ventiquattr'ore le chiavi si potano e si può di nuovo.
        let dopo = adesso + FINESTRA_TESTI_MS + 1;
        assert!(testo_ammesso(c, &uno, 1_000, dopo - 5, dopo).unwrap());
    }
}

#[cfg(test)]
mod prove_dei_lasciali {
    //! «Lasciali» ricordato dopo un riavvio (FR2): per dispositivo, col numero di
    //! righe che la persona ha lasciato.

    use super::*;
    use crate::db::open_in_memory;

    #[test]
    fn i_lasciali_si_ricordano_per_dispositivo_col_numero_lasciato() {
        let db = open_in_memory().unwrap();
        let c = &db.connection;
        let (pc, portatile) = ("aa".repeat(32), "bb".repeat(32));
        assert!(righe_lasciate(c).unwrap().is_empty(), "niente di serie");

        ricorda_lasciati(c, &pc, Some(120)).unwrap();
        ricorda_lasciati(c, &portatile, Some(7000)).unwrap();
        let lasciate = righe_lasciate(c).unwrap();
        assert_eq!(lasciate.get(&pc), Some(&120));
        assert_eq!(lasciate.get(&portatile), Some(&7000));

        // La chiave scritta in maiuscolo è la stessa, e il numero nuovo prende il posto.
        ricorda_lasciati(c, &pc.to_ascii_uppercase(), Some(130)).unwrap();
        let lasciate = righe_lasciate(c).unwrap();
        assert_eq!(lasciate.len(), 2, "non una chiave in più");
        assert_eq!(lasciate.get(&pc), Some(&130));

        // `None` dimentica quello di un dispositivo e lascia stare gli altri.
        ricorda_lasciati(c, &pc, None).unwrap();
        ricorda_lasciati(c, &pc, None).unwrap();
        let lasciate = righe_lasciate(c).unwrap();
        assert_eq!(lasciate.get(&pc), None);
        assert_eq!(lasciate.get(&portatile), Some(&7000));
    }

    #[test]
    fn una_chiave_che_non_e_di_un_dispositivo_non_si_scrive() {
        let db = open_in_memory().unwrap();
        let c = &db.connection;
        let (non_esadecimale, troppo_lunga) = ("g".repeat(64), "a".repeat(65));
        for cattiva in ["", "corta", non_esadecimale.as_str(), troppo_lunga.as_str()] {
            let errore = ricorda_lasciati(c, cattiva, Some(1)).expect_err(cattiva);
            assert_eq!(
                errore.code().kind().code(),
                "lontano.protocollo",
                "{cattiva}"
            );
        }
        assert!(righe_lasciate(c).unwrap().is_empty());
    }

    #[test]
    fn un_valore_illeggibile_vale_nessun_lasciali_e_si_riscrive() {
        // È un'impostazione, non un dato da difendere: al peggio la domanda
        // torna una volta, che è il comportamento di prima.
        let db = open_in_memory().unwrap();
        let c = &db.connection;
        crate::settings::write(c, CHIAVE_LASCIATI, "{ non json").unwrap();
        assert!(righe_lasciate(c).unwrap().is_empty());
        let pc = "aa".repeat(32);
        ricorda_lasciati(c, &pc, Some(5)).unwrap();
        assert_eq!(righe_lasciate(c).unwrap().get(&pc), Some(&5));
    }

    #[test]
    fn dimenticare_un_dispositivo_toglie_il_suo_lasciali_e_non_quello_degli_altri() {
        let db = open_in_memory().unwrap();
        let c = &db.connection;
        let (pc, portatile) = ("aa".repeat(32), "bb".repeat(32));
        for chiave in [&pc, &portatile] {
            associa(
                c,
                Nuovo {
                    chiave,
                    nome: "Dispositivo",
                    piattaforma: "windows",
                    dispositivo: "d-1",
                    chiave_insieme: None,
                    indirizzi: &[],
                },
                1000,
            )
            .unwrap();
        }
        ricorda_lasciati(c, &pc, Some(120)).unwrap();
        ricorda_lasciati(c, &portatile, Some(60)).unwrap();

        dimentica(c, &pc).unwrap();
        let lasciate = righe_lasciate(c).unwrap();
        assert_eq!(
            lasciate.get(&pc),
            None,
            "un dispositivo dimenticato non lascia ricordi"
        );
        assert_eq!(lasciate.get(&portatile), Some(&60));

        // Riassociarsi dopo è un dispositivo nuovo: la domanda torna da capo.
        associa(
            c,
            Nuovo {
                chiave: &pc,
                nome: "Dispositivo",
                piattaforma: "windows",
                dispositivo: "d-1",
                chiave_insieme: None,
                indirizzi: &[],
            },
            2000,
        )
        .unwrap();
        assert_eq!(righe_lasciate(c).unwrap().get(&pc), None);
    }
}
