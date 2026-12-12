//! Quel che la riproduzione lascia sul database.
//!
//! Il motore in `rymembra-play` non sa cos'è una libreria: riceve dei byte e li fa
//! uscire dalle casse. Questo modulo è il ponte fra le due cose — trova i byte
//! di un brano, e scrive quel che è successo dopo che è stato ascoltato.
//!
//! # Le tre scritture, e perché stanno in una transazione sola
//!
//! Un ascolto finito tocca `play_count`, `last_played_at` e `play_history`. Sono
//! tre fatti sullo stesso evento, e mezzo evento è peggio di nessun evento: una
//! riga di cronologia senza il conteggio corrispondente rende i due numeri
//! discordi per sempre, e non c'è nessun posto da cui riconciliarli — la
//! cronologia d'ascolto è, con voti e preferiti, l'unica cosa in tutta la
//! libreria che una scansione non può ricostruire.

use rusqlite::Connection;
use rymembra_domain::errors::{AppError, ErrorCode};
use rymembra_domain::listen::Listen;
use rymembra_domain::queue::{Origine, QueueSnapshot, RepeatMode};

use crate::library::db_error;

mod impostazioni;
mod sorgente;

pub use impostazioni::{
    BERSAGLIO_ALTO_DB, BERSAGLIO_BASSO_DB, BERSAGLIO_PREDEFINITO_DB, CHIAVE_AUTOPLAY,
    CHIAVE_CROSSFADE, CHIAVE_LATENZA, CHIAVE_LATENZA_PER_USCITA, CHIAVE_MONO, CHIAVE_USCITA,
    CROSSFADE_MASSIMO_S, Equalizzazione, FonteLatenza, LATENZA_MASSIMA_MS, LatenzaUscita,
    LatenzeLette, LatenzePerUscita, Normalizzazione, PresetEq, Qualita, Volume, cancella_preset,
    dichiara_latenza, latenza_effettiva, load_autoplay, load_crossfade, load_eq,
    load_formato_visibile, load_latenza, load_latenze_per_uscita, load_mono, load_preset_eq,
    load_replaygain, load_spettro_bande, load_spettro_qualita, load_spettro_visibile, load_uscita,
    load_volume, normalizza, salva_preset, save_autoplay, save_crossfade, save_eq,
    save_formato_visibile, save_latenza, save_latenza_per_uscita, save_mono, save_preset_eq,
    save_replaygain, save_spettro_bande, save_spettro_qualita, save_spettro_visibile, save_uscita,
    save_volume,
};
pub use impostazioni::{
    TAMPONE_DI_SERIE_S, TAMPONE_MASSIMO_S, TAMPONE_MINIMO_S, TamponeRete, load_tampone_rete,
    save_tampone_rete,
};
pub(crate) use sorgente::collocazione_su_disco;
pub use sorgente::{
    Collocazione, Intorno, ModoLivello, SchedaSorgente, scheda_da_suonare, scheda_sorgente,
    sorgente, sorgente_con, sorgente_da_scheda,
};

/// La chiave con cui la coda sta in `settings`.
pub const CHIAVE_CODA: &str = "player.queue";

/// La chiave con cui volume e silenziamento stanno in `settings`.
pub const CHIAVE_VOLUME: &str = "player.volume";

/// La chiave con cui la curva dell'equalizzatore sta in `settings`.
pub const CHIAVE_EQ: &str = "player.eq";

/// La chiave con cui stanno le curve salvate dall'utente.
///
/// Separata da [`CHIAVE_EQ`] perché sono due cose con due vite diverse: la curva
/// corrente cambia a ogni trascinamento di un cursore, l'elenco dei preset una
/// volta ogni tanto. Tenerle nello stesso valore vorrebbe dire riscrivere
/// l'elenco intero sedici volte al secondo.
pub const CHIAVE_EQ_PRESET: &str = "player.eq.presets";

/// La chiave con cui la normalizzazione ReplayGain sta in `settings`.
pub const CHIAVE_REPLAYGAIN: &str = "player.replaygain";

/// La chiave con cui sta quante barre disegna lo spettro.
///
/// In `settings` e non in `localStorage`, come tutto il resto delle preferenze
/// da quando il tema si è spostato qui: `localStorage` non sopravvive a una
/// reinstallazione, e una scelta che sparisce cambiando computer è una scelta
/// che va rifatta ogni volta.
///
/// Qui c'era scritto che le preferenze «viaggiano con il backup e con la
/// sincronia»: non era vero per questa chiave, e non lo è per quasi nessuna. Il
/// backup su Drive copia **due** righe di `settings` (le cartelle sorvegliate e
/// la skin attiva) e la sincronia **tre**. L'unico meccanismo che porta una
/// preferenza da un computer a un altro è il [profilo](crate::profilo), che è
/// un elenco di inclusioni — e fino a oggi questa chiave in quell'elenco non
/// c'era. Adesso c'è, insieme a [`CHIAVE_SPETTRO_VISIBILE`].
pub const CHIAVE_SPETTRO_BANDE: &str = "player.spectrum.bands";

/// La chiave con cui sta se la scena dello spettro parte accesa.
///
/// Di serie **spenta** — chi apre «In riproduzione» è venuto a guardare la
/// copertina — ma la scelta si ricorda, e viaggia nel profilo: «voglio vedere
/// lo spettro» è un gusto di chi ascolta, non un fatto di questa macchina, e
/// resta vero su qualunque computer.
pub const CHIAVE_SPETTRO_VISIBILE: &str = "player.spectrum.visible";

/// La chiave con cui sta il tetto di qualità della scena dello spettro.
///
/// **Non** viaggia nel profilo, ed è deliberato: è la terza omissione di
/// `crate::profilo`, dopo la coda e l'uscita audio, e per la stessa ragione —
/// «alta» descrive quel che *questa* scheda video regge. La prova che tiene
/// deliberata l'omissione sta in fondo a quel file.
pub const CHIAVE_SPETTRO_QUALITA: &str = "player.spectrum.quality";

/// La chiave con cui sta se i dati tecnici del file si mostrano.
///
/// Di serie **accesa**, al contrario dello spettro: quella riga non costa né
/// una GPU né un filo — è una query su una riga sola, fatta quando il brano
/// cambia — e chi apre «In riproduzione» ha il diritto di sapere cosa sta
/// sentendo senza prima scoprire che esiste un interruttore. Assente vuol dire
/// accesa, come per `aggiornamenti.attivo`: scrivere `true` al primo avvio
/// vorrebbe dire una riga in `settings` per non dire niente di nuovo.
///
/// Viaggia nel profilo, accanto a [`CHIAVE_SPETTRO_VISIBILE`] e per la stessa
/// ragione: «voglio leggere com'è fatto il file» è un gusto di chi ascolta, non
/// un fatto di questa macchina, e resta vero su qualunque computer.
pub const CHIAVE_FORMATO_VISIBILE: &str = "player.fileFormat.visible";

/// Quanta musica tenere in memoria davanti al cursore, per i brani che
/// arrivano dalla rete e sono di chi ascolta: quelli di un altro suo
/// dispositivo, e delle sue cartelle cloud. Vedi [`TamponeRete`].
///
/// **Non** viaggia nel profilo: dice di una linea, non di un gusto. Il
/// telefono sui dati mobili e il computer sulla fibra hanno ragione di volere
/// due numeri diversi, e portare quello dell'uno sull'altro vorrebbe dire
/// correggere una rete con i numeri di un'altra.
pub const CHIAVE_TAMPONE_RETE: &str = "player.tampone_rete";

/// Registra un ascolto finito.
///
/// **Non scrive niente se l'ascolto non conta.** La decisione l'ha già presa
/// `rymembra_domain::listen::counts_as_play`, e questa funzione la rispetta invece
/// di riprenderla: nel vecchio albero il conteggio si incrementava all'avvio del
/// brano, e scorrere cinquanta canzoni saltandole dopo un secondo ne
/// incrementava cinquanta.
///
/// Restituisce `true` se ha scritto.
///
/// # A nome di chi
///
/// `dispositivo` è l'identificativo di **questa** macchina, e non è un dettaglio
/// contabile: il conteggio non è più un numero in una colonna ma una somma di
/// numeri, uno per dispositivo, e chi non dice il proprio nome non può
/// contribuire. Vedi [`crate::sincronia::conta_ascolto`] sul perché la somma
/// è l'unica forma che regge fra due macchine — con un numero solo, fondere può
/// solo raddoppiare la storia o perderne metà.
///
/// # Errori
///
/// `library.trackNotFound` per un identificativo ≤ 0, senza aprire nessuna
/// transazione: vedi [`riga_della_libreria`].
pub fn record_play(
    connection: &mut Connection,
    ascolto: &Listen,
    dispositivo: &str,
) -> Result<bool, AppError> {
    // Prima di tutto, anche prima di `counts`: l'invariante è «mai un id ≤ 0
    // sul database», e una guardia che dipende da un'altra condizione è una
    // guardia che un giorno qualcuno sposta senza accorgersene.
    riga_della_libreria(ascolto.track_id)?;
    if !ascolto.counts {
        return Ok(false);
    }
    let ms_played = i64::try_from(ascolto.listened_ms).unwrap_or(i64::MAX);
    let tx = crate::library::transazione_di_scrittura(connection)
        .map_err(|err| db_error("apertura della transazione d'ascolto", &err))?;

    // `stats_updated_at` insieme agli altri: è ciò su cui `merge_stats` decide
    // chi vince quando due dispositivi si allineano. Scrivere il conteggio senza
    // di lui vorrebbe dire che l'ascolto di stasera perde contro quello di ieri
    // fatto sul telefono.
    //
    // `play_count` non si incrementa più qui: lo ricalcola `conta_ascolto` come
    // somma dei contatori, subito sotto e nella stessa transazione. Farlo in due
    // posti darebbe due volte lo stesso ascolto.
    //
    // I due orologi non tornano mai indietro: un ascolto fatto lunedì su un
    // altro dispositivo e arrivato giovedì conta, e va in cronologia col suo
    // orario, ma non fa dire «ascoltato lunedì» a un brano suonato mercoledì —
    // né fa perdere a questa riga, in `merge_stats`, il voto contro una copia
    // più vecchia. `COALESCE` perché il `MAX` di SQLite con un NULL è NULL: il
    // primo ascolto di un brano non scriverebbe niente.
    tx.execute(
        "UPDATE tracks
            SET last_played_at = MAX(COALESCE(last_played_at, ?2), ?2),
                stats_updated_at = MAX(COALESCE(stats_updated_at, ?2), ?2)
          WHERE id = ?1",
        rusqlite::params![ascolto.track_id, ascolto.started_at],
    )
    .map_err(|err| db_error("conteggio d'ascolto", &err))?;

    crate::sincronia::conta_ascolto(&tx, ascolto.track_id, dispositivo)?;

    tx.execute(
        "INSERT INTO play_history (track_id, played_at, ms_played) VALUES (?1, ?2, ?3)",
        rusqlite::params![ascolto.track_id, ascolto.started_at, ms_played],
    )
    .map_err(|err| db_error("cronologia d'ascolto", &err))?;

    tx.commit()
        .map_err(|err| db_error("chiusura della transazione d'ascolto", &err))?;
    Ok(true)
}

/// Un ascolto dello stesso brano con lo stesso inizio è già in cronologia?
///
/// La cronologia non ne vuole due: l'indice unico `(track_id, played_at)` fa
/// fallire il secondo di [`record_play`], dopo che ha già mosso `tracks` e i
/// contatori dentro la sua transazione. Chi riceve ascolti da un altro
/// dispositivo lo guarda **prima**, e un ascolto già contato non lo riconta
/// (reperto S1-6).
///
/// # Errori
///
/// `db.*` dalla lettura.
pub fn gia_in_cronologia(
    connection: &Connection,
    track_id: i64,
    started_at: i64,
) -> Result<bool, AppError> {
    connection
        .query_row(
            "SELECT EXISTS (SELECT 1 FROM play_history WHERE track_id = ?1 AND played_at = ?2)",
            rusqlite::params![track_id, started_at],
            |riga| riga.get::<_, bool>(0),
        )
        .map_err(|err| db_error("ascolto già in cronologia", &err))
}

/// Un ascolto di una riga della libreria unica — un brano di un altro
/// dispositivo — fatto qui: va in cronologia, per la Home, e **basta**.
///
/// Gli ascolti di quel brano li conta il proprietario (`Domanda::Ascoltato`,
/// che parte dalla posta in uscita) e li scrobbla lui: qui non cresce
/// `play_count`, non si muove `last_played_at` né `stats_updated_at` — sono una
/// copia delle sue — e niente va nei contatori della sincronia. `true` se
/// l'ascolto contava ed è entrato in cronologia.
///
/// # Errori
///
/// `library.trackNotFound` per un identificativo ≤ 0, come [`record_play`].
pub fn record_play_specchio(connection: &Connection, ascolto: &Listen) -> Result<bool, AppError> {
    riga_della_libreria(ascolto.track_id)?;
    if !ascolto.counts {
        return Ok(false);
    }
    let ms_played = i64::try_from(ascolto.listened_ms).unwrap_or(i64::MAX);
    connection
        .execute(
            "INSERT OR IGNORE INTO play_history (track_id, played_at, ms_played) VALUES (?1, ?2, ?3)",
            rusqlite::params![ascolto.track_id, ascolto.started_at, ms_played],
        )
        .map_err(|err| db_error("cronologia d'ascolto di una riga lontana", &err))?;
    Ok(true)
}

/// Un ascolto di una riga della libreria unica, **in una presa sola**: la
/// cronologia di qui ([`record_play_specchio`]) e la fila degli ascolti da
/// mandare al proprietario (`dispositivi_ascolti`), nella stessa transazione.
///
/// Prima erano due prese: la seconda aveva due secondi di pazienza, e se in
/// quei due secondi la libreria era tenuta da un lotto lungo (un «Dimentica»,
/// una conferma di centomila righe, i doppioni) l'ascolto restava in
/// cronologia ma non partiva mai verso il proprietario, che non lo contava e
/// non lo scrobblava (S11-2). Qui o c'è tutto o non c'è niente, e un ascolto
/// non si conta due volte: la cronologia ignora lo stesso inizio e la fila lo
/// stesso `chiave` (`INSERT OR IGNORE`).
///
/// `proprietario` e `brano` dicono di chi è la riga e con che id sta nella sua
/// libreria. `true` se l'ascolto contava ed è entrato.
///
/// # Errori
///
/// Quelli di [`record_play_specchio`] e del database.
pub fn record_play_specchio_e_in_fila(
    connection: &mut Connection,
    ascolto: &Listen,
    proprietario: &str,
    brano: i64,
) -> Result<bool, AppError> {
    riga_della_libreria(ascolto.track_id)?;
    if !ascolto.counts {
        return Ok(false);
    }
    let tx = crate::library::transazione_di_scrittura(connection).map_err(|err| {
        db_error(
            "apertura della transazione d'ascolto di una riga lontana",
            &err,
        )
    })?;
    record_play_specchio(&tx, ascolto)?;
    let ms_ascoltati = i64::try_from(ascolto.listened_ms).unwrap_or(i64::MAX);
    crate::dispositivi::ricorda_ascolto(
        &tx,
        proprietario,
        &crate::dispositivi::AscoltoLontano {
            brano,
            quando_ms: ascolto.started_at,
            ascoltato_ms: ms_ascoltati,
            // Un brano non comincia due volte nello stesso millisecondo: l'inizio
            // e il brano bastano a distinguere ogni ascolto di qui, e chi lo
            // riceve ci mette davanti la chiave di questo dispositivo.
            chiave: format!("{}-{brano}", ascolto.started_at),
        },
    )?;
    tx.commit()
        .map_err(|err| db_error("conferma dell'ascolto di una riga lontana", &err))?;
    Ok(true)
}

/// La coda, nella forma che va sul disco.
///
/// Un tipo a parte invece di serializzare `QueueSnapshot` direttamente: il
/// dominio non ha serde fra le dipendenze, e non deve averlo. Il formato con cui
/// una cosa si scrive è una decisione di chi la scrive, non della cosa.
///
/// `origini` e `smart` sono della 3.3.1, e opzionali nei due versi: una coda
/// scritta prima non li ha, e vale tutta contesto; una versione di prima che
/// legge questa li ignora — `serde` salta i campi che non conosce — e ritrova
/// la stessa coda, piatta.
#[derive(Debug, serde::Serialize, serde::Deserialize)]
struct CodaSuDisco {
    tracks: Vec<i64>,
    order: Vec<usize>,
    order_pos: Option<usize>,
    shuffle: bool,
    repeat: String,
    /// Una lettera per brano, allineata a `tracks`: vedi [`Origine::lettera`].
    #[serde(default, skip_serializing_if = "String::is_empty")]
    origini: String,
    #[serde(default)]
    smart: bool,
}

/// Le origini in una stringa: una lettera per brano. Vuota se sono tutte del
/// contesto — la coda di prima, e la più comune —, così non si scrive niente
/// di più.
fn origini_in_lettere(origini: &[Origine]) -> String {
    if origini.iter().all(|o| *o == Origine::Contesto) {
        return String::new();
    }
    origini.iter().map(|o| o.lettera()).collect()
}

/// Il contrario di [`origini_in_lettere`]. Una lettera sconosciuta vale
/// tutta la stringa illeggibile, e la coda torna piatta: vedi
/// `Queue::restore`, che lo fa anche per una lunghezza sbagliata.
fn origini_da_lettere(lettere: &str) -> Vec<Origine> {
    lettere
        .chars()
        .map(Origine::da_lettera)
        .collect::<Option<Vec<_>>>()
        .unwrap_or_default()
}

const fn nome_ripetizione(repeat: RepeatMode) -> &'static str {
    match repeat {
        RepeatMode::Off => "off",
        RepeatMode::One => "one",
        RepeatMode::All => "all",
    }
}

fn ripetizione_da_nome(nome: &str) -> RepeatMode {
    match nome {
        "one" => RepeatMode::One,
        "all" => RepeatMode::All,
        _ => RepeatMode::Off,
    }
}

/// Il brano è una riga della libreria di questo computer?
///
/// # La regola, e da dove viene
///
/// **id > 0 è una riga di `tracks`, id ≤ 0 non lo è mai.** Gli identificativi
/// che SQLite assegna partono da 1, e da «Ascolta insieme» in poi i numeri
/// negativi sono le voci di una sessione: maniglie che esistono solo in
/// memoria, e che su un altro computer — o su questo, a sessione finita — non
/// nominano niente. Lo zero non è di nessuno dei due, e si rifiuta con loro.
///
/// Le tre scritture della riproduzione — [`record_play`], [`save_posizione`] e
/// [`save_queue`] — passano di qui **prima** di toccare il database. È l'ultima
/// difesa e non la prima: chi sta in una sessione non dovrebbe nemmeno
/// chiamarle. Se un giorno un comando nuovo salta quella strada, il danno si
/// ferma qui invece di arrivare a una cronologia o a una coda salvata.
///
/// # Perché un errore e non un `Ok` muto
///
/// Perché un rifiuto qui vuol dire che qualcuno, più su, ha sbagliato strada, e
/// la finestra lo deve poter scrivere nel diario. È sicuro farlo: nessuno dei
/// chiamanti ripete la scrittura su un `Err` — la coda abbassa la sua bandiera e
/// annota una riga, l'ascolto annota una riga e non fa scrobble, la posizione
/// scarta l'esito — quindi un rifiuto costa al più una riga per gesto, non un
/// ciclo. La causa porta il numero e basta: un identificativo non dice niente
/// di chi ascolta.
///
/// # Chi altro passa di qui
///
/// `pub(crate)` e non copiata: l'audit delle guardie della 3.1.0 l'ha messa in
/// testa a ogni altra strada di questo crate in cui un id ≤ 0 farebbe nascere
/// una riga o entrerebbe in una coda — l'aggiunta a una playlist
/// (`playlists::accoda`), le scritture dei testi che ricevono un
/// `BranoDaTestare` già in mano, l'autoplay e la radio seminati da un brano —
/// e nelle due letture di questo modulo che darebbero a una voce qualcosa che
/// non è suo: il segno di posizione di prima ([`load_posizione`]) e una coda
/// sul disco che non dovrebbe esserci ([`load_queue`]). Una regola sola detta
/// in un posto solo: una seconda copia sarebbe la prima a dimenticarsi dello
/// zero.
///
/// # Errori
///
/// `library.trackNotFound` se `track_id` ≤ 0.
pub(crate) fn riga_della_libreria(track_id: i64) -> Result<(), AppError> {
    if track_id > 0 {
        return Ok(());
    }
    Err(AppError::new(ErrorCode::LibraryTrackNotFound {
        track_id: Some(track_id),
    })
    .with_cause(format!(
        "id {track_id}: non è una riga della libreria, non si scrive"
    )))
}

/// Scrive la durata di un brano che non ne aveva una, al primo ascolto.
///
/// # A chi serve
///
/// Alle righe provvisorie del cloud: entrano in libreria dall'elenco del
/// servizio, prima che si legga un byte (`library`, la prima delle due
/// passate), e la durata la sa solo chi l'ha già detta — OneDrive sì, gli
/// altri no. E il lettore dei tag a intervalli, su un file con le proprietà
/// troppo lontane, rilegge senza proprietà: anche lì la durata resta zero. Chi
/// suona il brano la conosce dal decodificatore, ed è un peccato buttarla.
///
/// # Solo sopra lo zero
///
/// Mai sopra una durata che c'è: quella viene dal file o da chi l'ha corretta,
/// e un decodificatore che si ferma prima della fine — un brano saltato, un
/// flusso caduto — direbbe un numero più piccolo del vero. Un brano a zero
/// invece non ha niente da perdere. Con zero (o meno) non si scrive niente:
/// non dice niente.
///
/// La rilettura vera dei tag, quando arriva, riscrive la durata del file come
/// per ogni altro campo. Gli aggregati non c'entrano: `albums` e `artists` non
/// tengono durate, si sommano quando si chiedono.
///
/// Restituisce se ha scritto.
///
/// # Errori
///
/// `library.trackNotFound` se `track_id` ≤ 0 (vedi [`riga_della_libreria`]);
/// `db.queryFailed` se il database non risponde.
pub fn ricorda_durata(
    connection: &Connection,
    track_id: i64,
    durata_ms: u64,
) -> Result<bool, AppError> {
    riga_della_libreria(track_id)?;
    let Ok(durata) = i64::try_from(durata_ms) else {
        return Ok(false);
    };
    if durata <= 0 {
        return Ok(false);
    }
    connection
        .execute(
            "UPDATE tracks SET duration_ms = ?2 WHERE id = ?1 AND duration_ms = 0",
            rusqlite::params![track_id, durata],
        )
        .map(|scritte| scritte > 0)
        .map_err(|err| db_error("durata di un brano al primo ascolto", &err))
}

/// Conserva la coda perché sopravviva alla chiusura.
///
/// # Una voce che non è della libreria, e la coda non si scrive affatto
///
/// Basta **un** identificativo ≤ 0, in qualunque punto, e la scrittura si
/// rifiuta tutta: sul database resta l'ultima coda fatta solo di righe della
/// libreria. Le due alternative avevano ciascuna un buco.
///
/// - **Rifiutare solo se il corrente è ≤ 0, e filtrare il resto.** Una coda di
///   sessione è fatta tutta di maniglie, e può non avere un corrente — finita,
///   o appena svuotata del brano che suonava. Lì il corrente è `None`, la
///   guardia non scatta, il filtro toglie tutto, e sul disco finisce una coda
///   **vuota** al posto di quella dell'utente: chiusa l'applicazione a metà
///   sessione, la sua coda di prima non c'è più.
/// - **Filtrare.** Togliere delle voci vuol dire rinumerare `order` e
///   spostare `order_pos`: codice nuovo che riscrive una permutazione, con
///   `Queue::restore` a scoprirne gli errori solo al prossimo avvio. E quel che
///   resta è una coda che l'utente non ha mai avuto davanti.
///
/// Rifiutare tutto non inventa niente: o si scrive la coda com'è, o resta
/// quella di prima. Una coda mista — righe e maniglie insieme — secondo il
/// piano non esiste; se esistesse, sarebbe un errore di chi l'ha costruita, e
/// il diario lo dice. Vedi [`riga_della_libreria`].
///
/// # Errori
///
/// `library.trackNotFound` se una voce ha id ≤ 0, senza scrivere niente;
/// `db.queryFailed` se il database non risponde.
pub fn save_queue(connection: &Connection, coda: &QueueSnapshot) -> Result<(), AppError> {
    for id in &coda.tracks {
        riga_della_libreria(*id)?;
    }
    let su_disco = CodaSuDisco {
        tracks: coda.tracks.clone(),
        order: coda.order.clone(),
        order_pos: coda.order_pos,
        shuffle: coda.shuffle,
        repeat: nome_ripetizione(coda.repeat).to_owned(),
        origini: origini_in_lettere(&coda.origini),
        smart: coda.smart,
    };
    let json = serde_json::to_string(&su_disco).unwrap_or_else(|_| "{}".to_owned());
    crate::settings::write(connection, CHIAVE_CODA, &json)
}

/// Rilegge la coda conservata.
///
/// Una coda illeggibile vale **coda vuota, non errore**: è la stessa scelta che
/// `comandi.rs` fa per le cartelle sorvegliate, e per la stessa ragione. Un
/// avvio che fallisce per un valore d'impostazione corrotto non lascia
/// all'utente nessun modo di correggerlo; una coda vuota sì, ne fa un'altra.
///
/// Gli invarianti — che l'ordine sia davvero una permutazione — li verifica
/// `Queue::restore`, che è dove stanno le regole della coda.
///
/// Una coda con un id ≤ 0 è illeggibile come una storta, ed è lo specchio di
/// [`save_queue`], che non la scrive mai: se c'è, l'ha messa qualcun altro, e
/// all'avvio quelle voci finirebbero nella coda del lettore come voci di
/// «Ascolta insieme» di una sessione che non c'è. Toglierle una per una non
/// si può — `order` e `order_pos` sono indici, e cambierebbero significato —
/// quindi vale la regola di tutta la funzione: coda vuota.
pub fn load_queue(connection: &Connection) -> Result<QueueSnapshot, AppError> {
    let Some(json) = crate::settings::read(connection, CHIAVE_CODA)? else {
        return Ok(QueueSnapshot::default());
    };
    let Ok(su_disco) = serde_json::from_str::<CodaSuDisco>(&json) else {
        return Ok(QueueSnapshot::default());
    };
    if su_disco
        .tracks
        .iter()
        .any(|id| riga_della_libreria(*id).is_err())
    {
        return Ok(QueueSnapshot::default());
    }
    Ok(QueueSnapshot {
        tracks: su_disco.tracks,
        order: su_disco.order,
        order_pos: su_disco.order_pos,
        shuffle: su_disco.shuffle,
        repeat: ripetizione_da_nome(&su_disco.repeat),
        origini: origini_da_lettere(&su_disco.origini),
        smart: su_disco.smart,
    })
}

/// Il contesto della coda: da dove viene quel che suona dopo la fila
/// dell'utente — «Prossimi da: Kind of Blue». Accanto a [`CHIAVE_CODA`], ma
/// in una chiave sua: la coda è del dominio e non sa che un disco ha un nome.
///
/// Fuori dai profili e dai backup come la coda: l'elenco delle preferenze che
/// viaggiano (`profilo`) non la nomina.
pub const CHIAVE_CONTESTO_CODA: &str = "player.queue.context";

/// Quanto può essere lungo un nome o una chiave di contesto, in caratteri: un
/// titolo vero ci sta, un errore di chi chiama no.
const LUNGHEZZA_DEL_CONTESTO: usize = 512;

/// Da dove viene il contesto che suona, e come si chiama.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ContestoCoda {
    /// Uno di [`crate::raccolta::TIPI_DI_CONTESTO`], o `radio`.
    pub tipo: String,
    /// Chi è, nel suo tipo: la chiave dell'album, l'id della playlist, il nome.
    pub chiave: String,
    /// Il nome da mostrare. Vuoto per «Brani preferiti», che la finestra
    /// traduce da sé.
    pub nome: String,
}

impl ContestoCoda {
    /// Il contesto, se è uno che la coda conosce: un tipo sconosciuto non è un
    /// contesto, e un nome troppo lungo si accorcia.
    #[must_use]
    pub fn ripulito(self) -> Option<Self> {
        let tipo = self.tipo.as_str();
        if !(crate::raccolta::TIPI_DI_CONTESTO.contains(&tipo) || tipo == "radio")
            || self.chiave.chars().count() > LUNGHEZZA_DEL_CONTESTO
        {
            return None;
        }
        let nome = self.nome.chars().take(LUNGHEZZA_DEL_CONTESTO).collect();
        Some(Self { nome, ..self })
    }
}

/// Conserva il contesto della coda, o la sua assenza.
///
/// # Errori
///
/// `db.queryFailed` se il database non risponde.
pub fn save_queue_context(
    connection: &Connection,
    contesto: Option<&ContestoCoda>,
) -> Result<(), AppError> {
    let json = serde_json::to_string(&contesto).unwrap_or_else(|_| "null".to_owned());
    crate::settings::write(connection, CHIAVE_CONTESTO_CODA, &json)
}

/// Rilegge il contesto della coda. Illeggibile, o di un tipo che la coda non
/// conosce, vale «nessuno»: si perde un nome sopra la coda, non la coda.
///
/// # Errori
///
/// `db.queryFailed` se il database non risponde.
pub fn load_queue_context(connection: &Connection) -> Result<Option<ContestoCoda>, AppError> {
    let Some(json) = crate::settings::read(connection, CHIAVE_CONTESTO_CODA)? else {
        return Ok(None);
    };
    Ok(serde_json::from_str::<Option<ContestoCoda>>(&json)
        .ok()
        .flatten()
        .and_then(ContestoCoda::ripulito))
}

/// Toglie dalla coda **salvata**, e dal segno di «dov'eri rimasto», le righe che
/// stanno per non esserci più. Quante voci della coda ha tolto.
///
/// # Perché sta nella stessa transazione che le cancella
///
/// Perché la coda è un JSON di identificativi dentro `settings` e nessuna chiave
/// esterna la ripulisce, e `tracks.id` non è `AUTOINCREMENT`: SQLite assegna
/// `max(rowid) + 1`, quindi l'identificativo di una riga appena tolta — di norma
/// l'ultima arrivata, cioè una riga specchio — lo prende il primo brano nuovo.
/// Una coda che ancora lo nomina, alla riapertura, suona **un altro brano**
/// senza dire niente (S11-1). Lo stesso per il segno, che col brano accanto
/// vale «a 0:42 di quello»: quel numero, riferito al brano nuovo, lo farebbe
/// partire dal mezzo.
///
/// Se il lettore ha già la coda in memoria — la rilegge solo all'avvio — resta
/// da sgomberare anche quella: lo fa `sgombra_dalla_coda`, dopo la scrittura,
/// nello strato che possiede il lettore. Questa è la metà che non dipende da
/// lui, e che regge anche quando il lettore non c'è ancora: all'avvio, prima che
/// la coda di ieri sia stata ripresa.
///
/// Si fida di `Queue::remove_tracks`, la stessa regola del lettore: il cursore
/// scivola sul brano seguente, e l'ordine resta una permutazione.
///
/// # Errori
///
/// `db.queryFailed` se il database non risponde.
pub fn sgombra_il_salvato(connection: &Connection, brani: &[i64]) -> Result<usize, AppError> {
    if brani.is_empty() {
        return Ok(0);
    }
    let mut coda = rymembra_domain::queue::Queue::restore(load_queue(connection)?);
    let tolti = coda.remove_tracks(brani);
    if tolti.quante > 0 {
        save_queue(connection, &coda.snapshot())?;
    }
    dimentica_la_posizione_di(connection, brani)?;
    Ok(tolti.quante)
}

/// Il segno di «dov'eri rimasto» smette di valere se è dentro uno di questi brani:
/// l'identificativo, riusato da un brano nuovo, lo farebbe partire dal mezzo.
/// `true` se l'ha tolto. Vedi [`sgombra_il_salvato`].
///
/// # Errori
///
/// `db.queryFailed` se il database non risponde.
pub fn dimentica_la_posizione_di(connection: &Connection, brani: &[i64]) -> Result<bool, AppError> {
    if let Some(SegnoPosizione::DelBrano { brano, .. }) =
        crate::settings::read_json::<SegnoPosizione>(connection, CHIAVE_POSIZIONE)?
        && brani.contains(&brano)
    {
        return crate::settings::forget(connection, CHIAVE_POSIZIONE);
    }
    Ok(false)
}

// ── la coda con i brani degli altri dispositivi ─────────────────────────────

/// La chiave con cui stava la coda **intera**, quando aveva anche brani di un
/// altro dispositivo collegato via internet: li metteva in coda «Sfoglia»,
/// come maniglie che al prossimo avvio non volevano dire niente.
///
/// Non si scrive più: con la libreria unica un brano di un altro dispositivo è
/// una riga di `tracks`, e sta in [`CHIAVE_CODA`] come ogni altra. Si **legge**
/// ancora una volta, per chi aggiorna: [`migra_coda_lontana`] porta quelle voci
/// sulle righe specchio e toglie la chiave. Come `player.queue`, non andava nei
/// profili né nei backup.
pub const CHIAVE_CODA_LONTANA: &str = "player.queue.remote";

/// Una voce della coda intera di prima: una riga della libreria, o un brano di
/// un altro dispositivo con il suo descrittore (di chi è, e la sua scheda).
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum VoceSalvata {
    /// Una riga della libreria.
    Riga(i64),
    /// Un brano di un altro dispositivo.
    Lontana(serde_json::Value),
}

/// La coda intera: vedi [`CHIAVE_CODA_LONTANA`].
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CodaIntera {
    /// Le voci, nell'ordine della coda.
    pub voci: Vec<VoceSalvata>,
    /// La permutazione.
    pub order: Vec<usize>,
    /// La posizione dentro la permutazione.
    pub order_pos: Option<usize>,
    /// Lo shuffle era acceso.
    pub shuffle: bool,
    /// Come si ripeteva: `off`, `one`, `all`.
    pub repeat: String,
}

impl CodaIntera {
    /// Quel che la coda intera tiene, con `tieni` che sceglie le voci.
    ///
    /// La permutazione si rinumera, e la posizione va sulla prima voce tenuta
    /// da lì in avanti — quella che sarebbe suonata dopo — o, se dopo non
    /// resta niente, sull'ultima tenuta prima. Le regole sono quelle di chi
    /// toglie le voci lontane prima di scrivere [`CHIAVE_CODA`].
    #[must_use]
    pub fn tenendo<T>(
        &self,
        mut tieni: impl FnMut(&VoceSalvata) -> Option<T>,
    ) -> (Vec<T>, Vec<usize>, Option<usize>) {
        let mut nuovo_indice = Vec::with_capacity(self.voci.len());
        let mut tenute = Vec::with_capacity(self.voci.len());
        for voce in &self.voci {
            match tieni(voce) {
                Some(tenuta) => {
                    nuovo_indice.push(Some(tenute.len()));
                    tenute.push(tenuta);
                }
                None => nuovo_indice.push(None),
            }
        }
        let mut order = Vec::with_capacity(tenute.len());
        let mut da_li: Option<usize> = None;
        let mut prima: Option<usize> = None;
        for (passo, indice) in self.order.iter().enumerate() {
            let Some(nuovo) = nuovo_indice.get(*indice).copied().flatten() else {
                continue;
            };
            if let Some(pos) = self.order_pos {
                if passo >= pos {
                    da_li = da_li.or(Some(order.len()));
                } else {
                    prima = Some(order.len());
                }
            }
            order.push(nuovo);
        }
        let order_pos = self.order_pos.and(da_li.or(prima));
        (tenute, order, order_pos)
    }

    /// La parte di righe, come la scrive [`save_queue`].
    #[must_use]
    pub fn righe(&self) -> QueueSnapshot {
        let (tracks, order, order_pos) = self.tenendo(|voce| match voce {
            VoceSalvata::Riga(id) => Some(*id),
            VoceSalvata::Lontana(_) => None,
        });
        QueueSnapshot {
            tracks,
            order,
            order_pos,
            shuffle: self.shuffle,
            repeat: ripetizione_da_nome(&self.repeat),
            ..Default::default()
        }
    }

    /// La coda con questi id al posto delle voci, già scelti da
    /// [`CodaIntera::tenendo`].
    #[must_use]
    pub fn snapshot(
        &self,
        tracks: Vec<i64>,
        order: Vec<usize>,
        order_pos: Option<usize>,
    ) -> QueueSnapshot {
        QueueSnapshot {
            tracks,
            order,
            order_pos,
            shuffle: self.shuffle,
            repeat: ripetizione_da_nome(&self.repeat),
            ..Default::default()
        }
    }
}

/// La coda intera, se c'è e se la sua parte di righe è `righe` — la coda di
/// [`CHIAVE_CODA`] appena letta. Illeggibile, o rimasta indietro, vale «non
/// c'è»: resta la coda di sole righe.
///
/// # Errori
///
/// `db.queryFailed` se il database non risponde.
pub fn load_queue_remote(
    connection: &Connection,
    righe: &QueueSnapshot,
) -> Result<Option<CodaIntera>, AppError> {
    let Some(json) = crate::settings::read(connection, CHIAVE_CODA_LONTANA)? else {
        return Ok(None);
    };
    let Ok(intera) = serde_json::from_str::<CodaIntera>(&json) else {
        return Ok(None);
    };
    let sue = intera.righe();
    let coincide = sue.tracks == righe.tracks
        && sue.order == righe.order
        && sue.order_pos == righe.order_pos
        && intera.voci.len() == intera.order.len();
    Ok(coincide.then_some(intera))
}

/// La coda salvata da chi aveva «Sfoglia», portata sulle righe della libreria
/// unica; si fa una volta, all'avvio.
///
/// Le voci lontane (`VoceSalvata::Lontana`) si mappano sulla riga specchio con
/// lo stesso (dispositivo, id nella sua libreria); quelle che una riga specchio
/// non ce l'hanno — il dispositivo non c'è più, o non manda più quel brano —
/// si scartano **senza errore**, con la permutazione rinumerata e la posizione
/// sulla voce che veniva dopo (vedi [`CodaIntera::tenendo`]). La coda che ne
/// esce si scrive in [`CHIAVE_CODA`], e la chiave vecchia si toglie: la volta
/// dopo non c'è niente da fare.
///
/// Una coda intera rimasta indietro rispetto a quella di righe, o illeggibile,
/// non si usa — resta `righe` com'è — ma la chiave si toglie lo stesso: non ha
/// più chi la legga.
///
/// Questa è la forma **senza attesa** di [`porta_la_coda_lontana`]: porta quel
/// che c'è adesso.
///
/// # Errori
///
/// `db.queryFailed` se il database non risponde.
pub fn migra_coda_lontana(
    connection: &Connection,
    righe: QueueSnapshot,
) -> Result<QueueSnapshot, AppError> {
    Ok(
        match porta_la_coda_lontana(connection, righe.clone(), false)? {
            CodaLontana::Niente(coda) | CodaLontana::Fatta(coda) => coda,
            // Senza attesa non si rimanda mai; per non decidere qui, resta com'era.
            CodaLontana::Rimandata => righe,
        },
    )
}

/// Com'è andata la mappatura della coda di «Sfoglia» ([`porta_la_coda_lontana`]).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CodaLontana {
    /// Non c'era niente da portare — la chiave non c'era, era illeggibile o
    /// rimasta indietro rispetto alla coda di righe, che è cambiata —: la chiave
    /// è tolta, e la coda è quella di righe com'era.
    Niente(QueueSnapshot),
    /// Portata: le voci con una riga specchio sono in coda, le altre scartate; la
    /// coda è scritta in [`CHIAVE_CODA`] e la chiave vecchia tolta.
    Fatta(QueueSnapshot),
    /// Qualche voce è di un dispositivo collegato il cui catalogo non è ancora
    /// arrivato per intero: non si è fatto niente — la chiave e la coda di righe
    /// restano — e si riprova quando il catalogo c'è.
    Rimandata,
}

/// [`migra_coda_lontana`], con l'attesa del catalogo (D6 del collaudo del 18/11).
///
/// # Il difetto che toglie
///
/// La migrazione gira all'avvio, e dopo un aggiornamento da 3.2.1 l'archivio
/// specchio è ancora vuoto: il catalogo di un dispositivo arriva una decina di
/// secondi dopo, e nel frattempo ogni voce lontana trovava «nessuna riga» e veniva
/// scartata. La coda migrata era vuota, e la chiave se n'era andata.
///
/// # La regola
///
/// Con `aspetta`, una voce lontana senza riga che sta su un dispositivo ancora
/// collegato **e** il cui catalogo non è stato letto per intero
/// (`lontano_cataloghi.completo`) si aspetta: si ritorna [`CodaLontana::Rimandata`]
/// senza scrivere niente. Quando il catalogo è completo la riga che non c'è è un
/// brano che l'altro non ha più, e un dispositivo che non è più collegato non ne
/// avrà: nessuno dei due si aspetta. Senza `aspetta` — il tempo è scaduto — si
/// porta quel che c'è, e la coda non resta mai sospesa. Se la persona cambia la
/// coda nel frattempo, la coda intera «rimane indietro» e la chiave si toglie da
/// sola: è il limite di chi non ha toccato niente.
///
/// # Errori
///
/// `db.queryFailed` se il database non risponde.
pub fn porta_la_coda_lontana(
    connection: &Connection,
    righe: QueueSnapshot,
    aspetta: bool,
) -> Result<CodaLontana, AppError> {
    let Some(intera) = load_queue_remote(connection, &righe)? else {
        crate::settings::forget(connection, CHIAVE_CODA_LONTANA)?;
        return Ok(CodaLontana::Niente(righe));
    };
    if aspetta
        && intera.voci.iter().any(|voce| match voce {
            VoceSalvata::Lontana(descrittore) => aspetta_il_catalogo(connection, descrittore),
            VoceSalvata::Riga(_) => false,
        })
    {
        return Ok(CodaLontana::Rimandata);
    }
    let (tracks, order, order_pos) = intera.tenendo(|voce| match voce {
        VoceSalvata::Riga(id) => Some(*id),
        VoceSalvata::Lontana(descrittore) => riga_specchio_di(connection, descrittore),
    });
    let migrata = intera.snapshot(tracks, order, order_pos);
    save_queue(connection, &migrata)?;
    crate::settings::forget(connection, CHIAVE_CODA_LONTANA)?;
    Ok(CodaLontana::Fatta(migrata))
}

/// Una voce lontana che oggi non ha la sua riga **e** potrebbe averla fra poco:
/// il dispositivo è ancora collegato, e il suo catalogo non è stato letto per
/// intero.
fn aspetta_il_catalogo(connection: &Connection, descrittore: &serde_json::Value) -> bool {
    let Ok(suo) = serde_json::from_value::<Descrittore>(descrittore.clone()) else {
        return false;
    };
    if riga_specchio_di(connection, descrittore).is_some() {
        return false;
    }
    connection
        .query_row(
            "SELECT EXISTS (SELECT 1 FROM dispositivi WHERE chiave = ?1 AND revocato = 0)
                AND NOT EXISTS (SELECT 1 FROM lontano_cataloghi
                                 WHERE dispositivo = ?1 AND completo = 1)",
            [&suo.dispositivo],
            |riga| riga.get(0),
        )
        .unwrap_or(false)
}

/// Come «Sfoglia» descriveva un brano nella coda intera: del dispositivo
/// `dispositivo`, con la scheda `brano` (di cui qui basta l'id).
#[derive(serde::Deserialize)]
struct Descrittore {
    dispositivo: String,
    brano: DescrittoreBrano,
}

#[derive(serde::Deserialize)]
struct DescrittoreBrano {
    id: i64,
}

/// La riga specchio di un brano che «Sfoglia» aveva in coda, se c'è: quella con
/// lo stesso dispositivo e lo stesso id nella sua libreria, e che il
/// proprietario non ha tolto.
fn riga_specchio_di(connection: &Connection, descrittore: &serde_json::Value) -> Option<i64> {
    let suo = serde_json::from_value::<Descrittore>(descrittore.clone()).ok()?;
    riga_specchio(connection, &suo.dispositivo, suo.brano.id)
        .ok()
        .flatten()
}

/// La riga specchio del brano `id_remoto` di `dispositivo`, se il proprietario
/// non l'ha tolta.
fn riga_specchio(
    connection: &Connection,
    dispositivo: &str,
    id_remoto: i64,
) -> rusqlite::Result<Option<i64>> {
    use rusqlite::OptionalExtension as _;
    connection
        .prepare_cached(
            "SELECT track_id FROM lontano_brani
              WHERE dispositivo = ?1 AND id_remoto = ?2 AND sparito_ms IS NULL",
        )?
        .query_row(rusqlite::params![dispositivo, id_remoto], |riga| {
            riga.get(0)
        })
        .optional()
}

// ── Connect ─────────────────────────────────────────────────────────────────

/// Come Connect nomina la riga `id` a un altro dispositivo: la chiave di chi ha
/// il file e l'id del brano nella sua libreria. È la coppia delle righe
/// specchio, letta nei due versi da [`riga_da_connect`].
///
/// - Una riga specchio dice il suo proprietario e l'id che ha da lui.
/// - Una riga di qui che la libreria condivide dice `mia_chiave` e il suo id.
/// - Le altre — del cloud, fuori dalle cartelle condivise, specchio di un brano
///   che il proprietario ha tolto — `None`: l'altro non le saprebbe suonare.
///
/// # Errori
///
/// `db.queryFailed` se il database non risponde.
pub fn brano_per_connect(
    connection: &Connection,
    mia_chiave: &str,
    id: i64,
) -> Result<Option<(String, i64)>, AppError> {
    use rusqlite::OptionalExtension as _;
    let specchio: Option<(String, i64, bool)> = connection
        .prepare_cached(
            "SELECT dispositivo, id_remoto, sparito_ms IS NOT NULL
               FROM lontano_brani WHERE track_id = ?1",
        )
        .and_then(|mut domanda| {
            domanda
                .query_row([id], |riga| Ok((riga.get(0)?, riga.get(1)?, riga.get(2)?)))
                .optional()
        })
        .map_err(|err| db_error("il proprietario di un brano per Connect", &err))?;
    match specchio {
        Some((dispositivo, id_remoto, false)) => Ok(Some((dispositivo, id_remoto))),
        Some((_, _, true)) => Ok(None),
        None => {
            Ok(crate::library::condivisa::brano(connection, id)?
                .map(|_| (mia_chiave.to_owned(), id)))
        }
    }
}

/// La riga di qui per un brano nominato da Connect ([`brano_per_connect`]):
/// la propria, se è di questo dispositivo e la libreria la condivide ancora; la
/// specchio, se è di un altro e il proprietario non l'ha tolta. `None` per
/// quel che qui non c'è.
///
/// Un id di qui fuori dalle cartelle condivise non si suona: è la stessa porta
/// delle altre domande di un dispositivo associato.
///
/// # Errori
///
/// `db.queryFailed` se il database non risponde.
pub fn riga_da_connect(
    connection: &Connection,
    mia_chiave: &str,
    dispositivo: &str,
    id: i64,
) -> Result<Option<i64>, AppError> {
    if dispositivo == mia_chiave {
        return Ok(crate::library::condivisa::brano(connection, id)?.map(|_| id));
    }
    riga_specchio(connection, dispositivo, id)
        .map_err(|err| db_error("la riga di un brano di Connect", &err))
}

// ── dov'eri rimasto ─────────────────────────────────────────────────────────

/// A che punto del brano corrente si era arrivati.
pub const CHIAVE_POSIZIONE: &str = "player.position";

/// Conserva la posizione dentro il brano.
///
/// # Perché una chiave sua e non un campo di `QueueSnapshot`
///
/// Perché `QueueSnapshot` è un tipo del **dominio**, e descrive la struttura
/// di una coda: quali brani, in che ordine, dove siamo dentro l'ordine.
/// Quanti millisecondi sono passati dentro una traccia non è una proprietà
/// della coda — è una proprietà del motore, che il dominio non conosce e non
/// deve conoscere. Infilarcelo dentro vorrebbe dire che
/// `rymembra_domain::queue`, che oggi non sa nemmeno cosa sia il tempo, si
/// ritrova un campo che solo `rymembra-play` sa produrre.
///
/// # Perché con il brano accanto
///
/// Perché il segno si scrive ogni cinque secondi e la coda a ogni cambio di
/// brano, e fra le due scritture i conti non tornano: per i primi cinque secondi
/// di un brano nuovo il numero sul database era ancora quello del brano di
/// prima. La Home diceva «Riprendi» su un brano di 0:22 «a 0:29», e il clic
/// saltava lì. Il numero da solo non sa di chi è; con l'identificativo accanto
/// chi lo legge può chiedere se parla del brano che ha in mano.
///
/// # Errori
///
/// `library.trackNotFound` se `track_id` ≤ 0, senza scrivere niente — il segno
/// che c'era resta quello di prima: vedi [`riga_della_libreria`].
/// `db.queryFailed` se il database non risponde.
pub fn save_posizione(connection: &Connection, track_id: i64, ms: u64) -> Result<(), AppError> {
    riga_della_libreria(track_id)?;
    crate::settings::write_json(
        connection,
        CHIAVE_POSIZIONE,
        &SegnoPosizione::DelBrano {
            brano: track_id,
            ms,
        },
    )
}

/// Legge dove si era arrivati **dentro `track_id`**. Assente, o di un altro
/// brano, vale l'inizio.
///
/// Il numero nudo di prima di questa versione vale per il brano che si chiede:
/// è l'unica lettura che quel formato ha sempre avuto, ed è giusta nel caso di
/// gran lunga più comune — chi aggiorna a metà di una canzone e riapre.
///
/// Un id ≤ 0 vale l'inizio senza nemmeno leggere. Il numero nudo vale per
/// «il brano che si chiede», e una voce di «Ascolta insieme» non è mai stata
/// quel brano: senza questa riga, la prima voce di una sessione partirebbe al
/// secondo in cui l'utente aveva lasciato una canzone sua, prima
/// dell'aggiornamento. Un segno `DelBrano` con un id ≤ 0 invece non può
/// esserci, perché [`save_posizione`] non lo scrive.
///
/// # Errori
///
/// `db.queryFailed` se il database non risponde.
pub fn load_posizione(connection: &Connection, track_id: i64) -> Result<u64, AppError> {
    if riga_della_libreria(track_id).is_err() {
        return Ok(0);
    }
    Ok(
        match crate::settings::read_json::<SegnoPosizione>(connection, CHIAVE_POSIZIONE)? {
            Some(SegnoPosizione::DelBrano { brano, ms }) if brano == track_id => ms,
            Some(SegnoPosizione::Vecchio(ms)) => ms,
            _ => 0,
        },
    )
}

/// Come sta sul database il segno di [`save_posizione`].
#[derive(serde::Serialize, serde::Deserialize)]
#[serde(untagged)]
enum SegnoPosizione {
    /// Brano e millisecondo.
    DelBrano { brano: i64, ms: u64 },
    /// Il numero nudo che si scriveva prima.
    Vecchio(u64),
}

#[cfg(test)]
mod prove;
