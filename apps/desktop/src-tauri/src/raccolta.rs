//! I comandi della libreria del telefono: la raccolta a lista unica, le
//! cartelle di playlist, le voci fissate, i contesti ascoltati, la ricerca a
//! gruppi e i generi.
//!
//! Involucri, come quelli di [`crate::playlist`]: ogni funzione traduce gli
//! argomenti, chiama `rymembra_app` e traduce l'errore. Le regole — quante voci
//! fissate, che cosa è una cartella valida, come si fonde con la sincronia —
//! stanno nel nucleo, uguali sul telefono e sul PC.
//!
//! Le scritture che viaggiano con la sincronia (cartelle e voci fissate) passano
//! da [`crate::nuvola::se_riuscito`]; i contesti ascoltati e le preferenze della
//! vista no: sono fatti di questa macchina.

use rymembra_app::library::{self, Genere, RicercaRaggruppata, TrackSummary};
use rymembra_app::playlists::PlaylistSummary;
use rymembra_app::raccolta::{self, CartellaDiPlaylist, Fissato, Raccolta};
use rymembra_app::specchio::Origine;

use crate::comandi::pagina;
use crate::corsia::LIBRERIA;
use crate::disparte::{leggi_a_parte, leggi_la_libreria, stato_di};
use crate::errore::{Esito, errore};
use crate::stato::{Stato, con_libreria};

/// Le playlist, le cartelle, le voci fissate e i contesti ascoltati: quel che
/// la libreria a lista unica mette insieme ad album e artisti.
#[tauri::command]
pub async fn raccolta_voci(app: tauri::AppHandle) -> Esito<Raccolta> {
    leggi_la_libreria(app, "raccolta", |libreria| {
        raccolta::raccolta(&libreria.connection)
    })
    .await
    .map_err(errore)
}

/// Le voci fissate e le cartelle, senza il resto della raccolta.
#[derive(serde::Serialize)]
pub struct FissatiECartelle {
    fissati: Vec<Fissato>,
    cartelle: Vec<CartellaDiPlaylist>,
}

/// Quel che serve al ⋮ di una playlist aperta fuori dalla Libreria: se è
/// fissata, e dove la si può spostare. Due letture piccole, senza le date
/// d'ingresso di album e artisti che [`raccolta_voci`] cerca fra tutti i brani.
#[tauri::command]
pub async fn raccolta_fissati(app: tauri::AppHandle) -> Esito<FissatiECartelle> {
    leggi_la_libreria(app, "voci fissate", |libreria| {
        Ok(FissatiECartelle {
            fissati: raccolta::fissati(&libreria.connection)?,
            cartelle: raccolta::cartelle(&libreria.connection)?,
        })
    })
    .await
    .map_err(errore)
}

/// Fissa una voce in cima alla libreria, e restituisce le voci fissate.
#[tauri::command]
pub async fn raccolta_fissa(
    app: tauri::AppHandle,
    tipo: String,
    chiave: String,
) -> Esito<Vec<Fissato>> {
    LIBRERIA
        .comanda("fissa una voce", move || {
            let stato = stato_di::<Stato>(&app)?;
            let esito = con_libreria(&stato, |libreria| {
                raccolta::fissa(&mut libreria.connection, &tipo, &chiave)?;
                raccolta::fissati(&libreria.connection)
            })
            .map_err(errore);
            crate::nuvola::se_riuscito(&app, esito)
        })
        .await
}

/// Toglie una voce dalla cima della libreria, e restituisce le voci fissate.
#[tauri::command]
pub async fn raccolta_sfissa(
    app: tauri::AppHandle,
    tipo: String,
    chiave: String,
) -> Esito<Vec<Fissato>> {
    LIBRERIA
        .comanda("sfissa una voce", move || {
            let stato = stato_di::<Stato>(&app)?;
            let esito = con_libreria(&stato, |libreria| {
                raccolta::sfissa(&libreria.connection, &tipo, &chiave)?;
                raccolta::fissati(&libreria.connection)
            })
            .map_err(errore);
            crate::nuvola::se_riuscito(&app, esito)
        })
        .await
}

/// Ricorda che la musica è partita da questo contesto: i recenti della Home e
/// l'ordine «Recenti» della libreria. Non viaggia, come la cronologia.
#[tauri::command]
pub async fn contesto_ascoltato(app: tauri::AppHandle, tipo: String, chiave: String) -> Esito<()> {
    // Prima della fila della libreria: il nome che si troverà è di questa coda,
    // non di una partita mentre si aspettava. Vedi `riproduzione::CONTESTI`.
    let numero = crate::riproduzione::numero_del_contesto();
    LIBRERIA
        .comanda("contesto ascoltato", move || {
            let stato = stato_di::<Stato>(&app)?;
            let contesto = con_libreria(&stato, |libreria| {
                raccolta::ricorda_contesto(&libreria.connection, &tipo, &chiave)?;
                raccolta::contesto_della_coda(&libreria.connection, &tipo, &chiave)
            })
            .map_err(errore)?;
            // «Prossimi da: …» sopra la coda.
            crate::riproduzione::metti_il_contesto(
                &crate::nucleo::Nucleo::del_processo(),
                numero,
                contesto,
            );
            // L'ultima playlist e l'ultimo artista sono le scorciatoie dell'icona.
            #[cfg(target_os = "android")]
            crate::telefono::rifai_le_scorciatoie(&stato);
            Ok(())
        })
        .await
}

/// Crea una cartella di playlist, vuota.
///
/// La chiave è casuale e la sceglie questo comando: il nucleo non ha una
/// sorgente di casualità sua, e due dispositivi che creano «Estate» nello
/// stesso minuto devono avere due cartelle, non una.
#[tauri::command]
pub async fn playlist_cartella_crea(
    app: tauri::AppHandle,
    nome: String,
) -> Esito<CartellaDiPlaylist> {
    LIBRERIA
        .comanda("nuova cartella di playlist", move || {
            let stato = stato_di::<Stato>(&app)?;
            let chiave = rymembra_cloud::oauth::identificativo().map_err(errore)?;
            let esito = con_libreria(&stato, |libreria| {
                raccolta::crea_cartella(&libreria.connection, &chiave, &nome)
            })
            .map_err(errore);
            crate::nuvola::se_riuscito(&app, esito)
        })
        .await
}

/// Rinomina una cartella di playlist.
#[tauri::command]
pub async fn playlist_cartella_rinomina(
    app: tauri::AppHandle,
    chiave: String,
    nome: String,
) -> Esito<CartellaDiPlaylist> {
    LIBRERIA
        .comanda("rinomina di una cartella di playlist", move || {
            let stato = stato_di::<Stato>(&app)?;
            let esito = con_libreria(&stato, |libreria| {
                raccolta::rinomina_cartella(&libreria.connection, &chiave, &nome)
            })
            .map_err(errore);
            crate::nuvola::se_riuscito(&app, esito)
        })
        .await
}

/// Toglie una cartella di playlist: le sue playlist tornano alla radice, e
/// nessuna si cancella.
#[tauri::command]
pub async fn playlist_cartella_cancella(app: tauri::AppHandle, chiave: String) -> Esito<()> {
    LIBRERIA
        .comanda("cancellazione di una cartella di playlist", move || {
            let stato = stato_di::<Stato>(&app)?;
            let esito = con_libreria(&stato, |libreria| {
                raccolta::cancella_cartella(&mut libreria.connection, &chiave)
            })
            .map_err(errore);
            crate::nuvola::se_riuscito(&app, esito)
        })
        .await
}

/// Mette una playlist in una cartella, o alla radice con `None`.
#[tauri::command]
pub async fn playlist_in_cartella(
    app: tauri::AppHandle,
    id: i64,
    cartella: Option<String>,
) -> Esito<PlaylistSummary> {
    LIBRERIA
        .comanda("playlist in una cartella", move || {
            let stato = stato_di::<Stato>(&app)?;
            let esito = con_libreria(&stato, |libreria| {
                raccolta::sposta_playlist(&libreria.connection, id, cartella.as_deref())
            })
            .map_err(errore);
            crate::nuvola::se_riuscito(&app, esito)
        })
        .await
}

/// Come si guarda la libreria del telefono, o `null` se mai scelto.
#[tauri::command]
pub async fn raccolta_ui(app: tauri::AppHandle) -> Esito<Option<String>> {
    leggi_la_libreria(app, "vista della libreria", |libreria| {
        rymembra_app::preferenze::raccolta_ui(&libreria.connection)
    })
    .await
    .map_err(errore)
}

/// Scrive come si guarda la libreria del telefono.
#[tauri::command]
pub async fn raccolta_ui_scrivi(app: tauri::AppHandle, json: String) -> Esito<()> {
    LIBRERIA
        .comanda("vista della libreria", move || {
            let stato = stato_di::<Stato>(&app)?;
            con_libreria(&stato, |libreria| {
                rymembra_app::preferenze::imposta_raccolta_ui(&libreria.connection, &json)
            })
            .map_err(errore)
        })
        .await
}

/// Le ricerche recenti, dalla più recente.
#[tauri::command]
pub async fn ricerche_recenti(app: tauri::AppHandle) -> Esito<Vec<String>> {
    leggi_la_libreria(app, "ricerche recenti", |libreria| {
        rymembra_app::preferenze::ricerche_recenti(&libreria.connection)
    })
    .await
    .map_err(errore)
}

/// Scrive le ricerche recenti, e restituisce come sono rimaste.
#[tauri::command]
pub async fn ricerche_recenti_scrivi(
    app: tauri::AppHandle,
    voci: Vec<String>,
) -> Esito<Vec<String>> {
    LIBRERIA
        .comanda("ricerche recenti", move || {
            let stato = stato_di::<Stato>(&app)?;
            con_libreria(&stato, |libreria| {
                rymembra_app::preferenze::imposta_ricerche_recenti(&libreria.connection, &voci)?;
                rymembra_app::preferenze::ricerche_recenti(&libreria.connection)
            })
            .map_err(errore)
        })
        .await
}

/// La ricerca a gruppi del telefono: il risultato principale, i brani, gli
/// artisti, gli album e le playlist.
///
/// A parte dal lucchetto, come la ricerca di sempre: si chiede a ogni lettera.
#[tauri::command]
pub async fn ricerca_raggruppata(
    app: tauri::AppHandle,
    query: String,
    origine: Option<Origine>,
) -> Esito<RicercaRaggruppata> {
    let origine = origine.unwrap_or_default();
    leggi_a_parte(app, "ricerca a gruppi", move |c| {
        library::ricerca_raggruppata(c, &origine, &query)
    })
    .await
    .map_err(errore)
}

/// I generi della libreria, dal più presente: i riquadri della scheda Cerca.
#[tauri::command]
pub async fn generi_della_libreria(
    app: tauri::AppHandle,
    origine: Option<Origine>,
) -> Esito<Vec<Genere>> {
    let origine = origine.unwrap_or_default();
    leggi_a_parte(app, "generi", move |c| library::generi(c, &origine))
        .await
        .map_err(errore)
}

/// Una pagina dei brani di un genere.
#[tauri::command]
pub async fn brani_del_genere(
    app: tauri::AppHandle,
    nome: String,
    offset: i64,
    limite: i64,
    origine: Option<Origine>,
) -> Esito<Vec<TrackSummary>> {
    let (offset, limite) = pagina(offset, limite);
    let origine = origine.unwrap_or_default();
    leggi_a_parte(app, "brani di un genere", move |c| {
        library::brani_del_genere(c, &origine, &nome, offset, limite)
    })
    .await
    .map_err(errore)
}
