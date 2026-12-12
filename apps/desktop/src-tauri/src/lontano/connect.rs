//! Connect: vedere cosa suona su un altro dispositivo, comandarne il lettore,
//! spostargli la musica e riprenderla qui. Fra i dispositivi associati di una
//! persona, dietro la capacità `connect` (`CAPACITA_CONNECT`).
//!
//! # Chi risponde
//!
//! [`stato`], [`comando`] e [`sposta`] rispondono alle domande di Connect, da
//! `servizio::rispondi`. Mentre si ascolta insieme — da chi ospita o da chi
//! segue — rispondono `lontano.inSessione`: la sessione ha le sue regole su
//! chi comanda, e Connect le scavalcherebbe. Un codice di questo dominio,
//! perché fra due dispositivi viaggiano solo quelli (`nodo::scrivi_risposta`).
//! Chi chiede, se è lui in sessione, si sente dire
//! `insieme.gestoNonDisponibile`, come ogni gesto che la sessione non vuole.
//!
//! # Chi chiede
//!
//! I comandi della finestra: [`connect_stato`], [`connect_comando`],
//! [`connect_sposta`] («Sposta lì») e [`connect_ascolta_qui`]. Il telecomando
//! aperto chiede lo stato ogni pochi secondi: chi suona non lo spinge, e non
//! c'è un'iscrizione. Costa una domanda piccola ogni tanto, solo a pannello
//! aperto.
//!
//! # I brani
//!
//! Viaggiano per nome, non per id: la chiave di chi ha il file e l'id nella
//! sua libreria (`rymembra_app::playback::brano_per_connect`, letto all'altro
//! capo con `riga_da_connect`). Un brano che l'altro non ha si lascia: Connect
//! porta quel che c'è. Se manca proprio quello che suonava, si parte dal
//! successivo, da capo.
//!
//! # Il diario
//!
//! Solo numeri: quanti brani, quanti tenuti. Mai titoli né chiavi.

use serde::{Deserialize, Serialize};
use std::time::Duration;

use crate::errore::{ErroreIpc, Esito, errore};
use crate::insieme::Ruolo;
use crate::media::Gesto;
use crate::nota;
use crate::nucleo::Nucleo;
use crate::riproduzione::StatoLettore;
use rymembra_app::playback::{brano_per_connect, riga_da_connect};
use rymembra_domain::errors::{AppError, ErrorCode};
use rymembra_lontano::protocollo::{BranoConnect, ComandoConnect, MASSIMA_FINESTRA_CONNECT};
use rymembra_lontano::{Domanda, Risposta};

use super::filo::leggi_a_parte;

/// Quanto si aspetta la risposta dell'altro dispositivo: un tasto premuto
/// deve dire presto se non è arrivato.
const ATTESA: Duration = Duration::from_secs(8);

/// Lo stato di Connect, come lo dà chi suona ([`Domanda::ConnectStato`]).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct StatoConnect {
    /// Il brano corrente, se ce n'è uno.
    pub brano: Option<SchedaConnect>,
    /// Suona adesso.
    pub suona: bool,
    /// A che punto del brano.
    pub posizione_ms: u64,
    /// La coda da lì in avanti, nell'ordine in cui suona, con il corrente per
    /// primo: quel che «Ascolta qui» porta sull'altro. Solo i brani che si
    /// possono nominare, al più `MASSIMA_FINESTRA_CONNECT`.
    pub coda: Vec<BranoConnect>,
}

/// Il brano corrente, per il telecomando.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SchedaConnect {
    /// Il titolo.
    pub titolo: String,
    /// L'artista.
    pub artista: String,
    /// L'album.
    pub album: String,
    /// Quanto dura.
    pub durata_ms: u64,
    /// Il suo nome per Connect; `None` per un brano che l'altro non saprebbe
    /// suonare (del cloud, fuori dalle cartelle condivise).
    pub nome: Option<BranoConnect>,
}

// ── le parti pure ───────────────────────────────────────────────────────────

/// La coda da `posizione` in avanti, al più [`MASSIMA_FINESTRA_CONNECT`] brani.
/// Senza posizione, da capo.
fn finestra(coda: &[i64], posizione: Option<usize>) -> &[i64] {
    let da = posizione.unwrap_or(0).min(coda.len());
    let fine = da.saturating_add(MASSIMA_FINESTRA_CONNECT).min(coda.len());
    coda.get(da..fine).unwrap_or_default()
}

/// Da dove parte il primo brano spostato: dal punto in cui era, se è proprio
/// quello che suonava; da capo, se quello non si è potuto portare e si parte
/// dal successivo.
fn da_dove(corrente: Option<&BranoConnect>, primo: Option<&BranoConnect>, ms: u64) -> u64 {
    match (corrente, primo) {
        (Some(corrente), Some(primo)) if corrente == primo => ms,
        _ => 0,
    }
}

/// «Avanti» e «Indietro» valgono se suona ancora il brano che chi preme
/// vedeva. Senza un brano visto — chi preme non lo sapeva nominare — valgono
/// sempre: è come un tasto della cuffia.
fn suona_ancora(visto: Option<&BranoConnect>, adesso: Option<&BranoConnect>) -> bool {
    visto.is_none_or(|visto| adesso == Some(visto))
}

// ── chi risponde ────────────────────────────────────────────────────────────

/// La chiave di questo dispositivo: quella con cui gli altri nominano i suoi
/// brani.
fn mia_chiave(app: &Nucleo) -> Result<String, AppError> {
    super::comune(app)?
        .nodo()
        .map(|nodo| nodo.chiave())
        .ok_or_else(|| AppError::new(ErrorCode::LontanoSpento))
}

/// Chi risponde a Connect non risponde mentre ascolta insieme: vedi il `//!`.
fn libero_per_connect(app: &Nucleo) -> Result<(), AppError> {
    if matches!(crate::insieme::ruolo(app), Ruolo::Fuori) {
        Ok(())
    } else {
        Err(AppError::new(ErrorCode::LontanoInSessione))
    }
}

/// Connect non si usa mentre si ascolta insieme: vedi il `//!`.
fn fuori_dalla_sessione(app: &Nucleo) -> Result<(), AppError> {
    if matches!(crate::insieme::ruolo(app), Ruolo::Fuori) {
        Ok(())
    } else {
        Err(AppError::new(ErrorCode::InsiemeGestoNonDisponibile {
            gesto: "connect".to_owned(),
        }))
    }
}

/// Il nome per Connect di una riga di qui, `None` se non ne ha uno.
fn nomina(
    connection: &rusqlite::Connection,
    mia: &str,
    id: i64,
) -> Result<Option<BranoConnect>, AppError> {
    Ok(brano_per_connect(connection, mia, id)?
        .map(|(dispositivo, id)| BranoConnect { dispositivo, id }))
}

/// Lo stato del lettore di qui, nominato per Connect.
fn stato_di_qui(app: &Nucleo, mia: &str) -> Result<StatoConnect, AppError> {
    let Some(stato) = crate::riproduzione::stato_per_fuori(app) else {
        return Ok(StatoConnect::default());
    };
    let Some(brano) = stato.brano else {
        return Ok(StatoConnect::default());
    };
    let ids = finestra(&stato.coda, stato.posizione_coda).to_vec();
    let (nome, coda) = leggi_a_parte(app, |c| {
        let nome = nomina(c, mia, brano.id)?;
        let mut coda = Vec::with_capacity(ids.len());
        for id in ids {
            if let Some(nominato) = nomina(c, mia, id)? {
                coda.push(nominato);
            }
        }
        Ok((nome, coda))
    })?;
    Ok(StatoConnect {
        brano: Some(SchedaConnect {
            titolo: brano.title,
            artista: brano.artist,
            album: brano.album,
            durata_ms: stato.durata_ms,
            nome,
        }),
        suona: !stato.in_pausa,
        posizione_ms: stato.posizione_ms,
        coda,
    })
}

/// [`Domanda::ConnectStato`]: cosa suona qui.
///
/// # Errori
///
/// `lontano.inSessione` mentre si ascolta insieme; `db.queryFailed` se la
/// libreria non risponde.
pub(super) fn stato(app: &Nucleo) -> Result<Risposta, AppError> {
    libero_per_connect(app)?;
    let stato = stato_di_qui(app, &mia_chiave(app)?)?;
    super::servizio::dati(&stato)
}

/// [`Domanda::ConnectComando`]: un tasto del lettore di qui, premuto da un
/// altro dispositivo. Passa per la stessa fila dei tasti della cuffia e della
/// notifica (`media::premi`), e non aspetta che il gesto finisca.
///
/// # Errori
///
/// `lontano.inSessione` mentre si ascolta insieme; `lontano.protocollo` per
/// un tasto di una versione più nuova.
pub(super) fn comando(
    app: &Nucleo,
    comando: ComandoConnect,
    visto: Option<BranoConnect>,
) -> Result<Risposta, AppError> {
    libero_per_connect(app)?;
    let gesto = match comando {
        ComandoConnect::Riprendi => Gesto::Riprendi,
        ComandoConnect::Pausa => Gesto::Pausa,
        ComandoConnect::Prossimo => Gesto::Prossimo,
        ComandoConnect::Precedente => Gesto::Precedente,
        ComandoConnect::VaiA { ms } => Gesto::VaiA(ms),
        ComandoConnect::Sconosciuto => {
            return Err(AppError::new(ErrorCode::LontanoProtocollo)
                .with_cause("un tasto di Connect di una versione più nuova"));
        }
    };
    if matches!(gesto, Gesto::Prossimo | Gesto::Precedente) && visto.is_some() {
        let mia = mia_chiave(app)?;
        let adesso = match crate::riproduzione::stato_per_fuori(app).and_then(|s| s.brano) {
            Some(brano) => leggi_a_parte(app, |c| nomina(c, &mia, brano.id))?,
            None => None,
        };
        // Il brano è già cambiato: il tasto è arrivato due volte, o qualcuno
        // l'ha cambiato intanto. Non si salta un brano in più.
        if !suona_ancora(visto.as_ref(), adesso.as_ref()) {
            return Ok(Risposta::Fatto);
        }
    }
    crate::media::premi(app, gesto);
    Ok(Risposta::Fatto)
}

/// Quel che risponde [`sposta`]: quanti brani sono rimasti.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Spostata {
    /// I brani che questo dispositivo ha trovato, e suona.
    pub tenuti: u32,
}

/// [`Domanda::ConnectSposta`]: la musica di un altro dispositivo, qui. I brani
/// si cercano subito, e si risponde con quanti se ne sono tenuti; la partenza
/// — che può aprire un file dalla rete — va su un filo suo, e chi ha chiesto
/// non la aspetta.
///
/// # Errori
///
/// `lontano.inSessione` mentre si ascolta insieme; `db.queryFailed` se la
/// libreria non risponde.
pub(super) fn sposta(
    app: &Nucleo,
    brani: &[BranoConnect],
    ms: u64,
    suona: bool,
) -> Result<Risposta, AppError> {
    libero_per_connect(app)?;
    let mia = mia_chiave(app)?;
    let righe = leggi_a_parte(app, |c| {
        brani
            .iter()
            .map(|b| riga_da_connect(c, &mia, &b.dispositivo, b.id))
            .collect::<Result<Vec<_>, _>>()
    })?;
    let primo_tenuto = righe.first().copied().flatten().is_some();
    let tenuti: Vec<i64> = righe.into_iter().flatten().collect();
    nota!(
        "[connect] una coda arriva da un altro dispositivo brani={} tenuti={}",
        brani.len(),
        tenuti.len()
    );
    let risposta = Spostata {
        tenuti: u32::try_from(tenuti.len()).unwrap_or(u32::MAX),
    };
    if !tenuti.is_empty() {
        let da_ms = if primo_tenuto { ms } else { 0 };
        parti(app, tenuti, !suona, da_ms);
    }
    super::servizio::dati(&risposta)
}

/// Fa partire qui la coda spostata, su un filo suo.
fn parti(app: &Nucleo, brani: Vec<i64>, in_pausa: bool, da_ms: u64) {
    let app = app.clone();
    let filo = std::thread::Builder::new()
        .name("rymembra-connect".to_owned())
        .spawn(move || {
            crate::stato::sorvegliato("rymembra-connect", || {
                let Some(lettore) = app.try_state::<StatoLettore>() else {
                    return;
                };
                if let Err(err) = crate::riproduzione::suona_ora_da(
                    app.clone(),
                    lettore,
                    brani,
                    0,
                    in_pausa,
                    da_ms,
                ) {
                    nota!("[connect] la coda arrivata non parte codice={}", err.code);
                }
            });
        });
    if filo.is_err() {
        nota!("[connect] il filo della coda arrivata non parte");
    }
}

// ── chi chiede ──────────────────────────────────────────────────────────────

/// Un errore per la finestra, senza la causa di rete: può contenere un
/// indirizzo. Vedi `senza_causa_di_rete`.
fn per_la_finestra(err: AppError) -> Box<ErroreIpc> {
    errore(super::senza_causa_di_rete(err))
}

/// Una domanda di Connect al dispositivo `chiave`. Il nodo la rifiuta da sé a
/// chi non dichiara `connect`.
fn chiedi(app: &Nucleo, chiave: &str, domanda: Domanda) -> Result<Risposta, AppError> {
    super::comune(app)?
        .nodo()
        .ok_or_else(|| AppError::new(ErrorCode::LontanoSpento))?
        .chiedi(chiave, domanda, ATTESA)
}

/// I dati di una risposta, nella forma attesa.
fn dai_dati<T: serde::de::DeserializeOwned>(risposta: Risposta) -> Result<T, AppError> {
    match risposta {
        Risposta::Dati(valore) => serde_json::from_value(valore)
            .map_err(|err| AppError::new(ErrorCode::LontanoProtocollo).with_cause(err.to_string())),
        _ => Err(AppError::new(ErrorCode::LontanoProtocollo)
            .with_cause("a una domanda di Connect si risponde con dei dati")),
    }
}

/// Cosa suona sul dispositivo `chiave`.
///
/// La coda si taglia a [`MASSIMA_FINESTRA_CONNECT`]: chi risponde ne manda al
/// più tanti, ma la risposta viene dalla rete, e una più lunga — un altro
/// dispositivo guasto, o non più nostro — costerebbe una lettura del database
/// per brano in «Ascolta qui», e tutta la lista alla finestra.
fn stato_dell_altro(app: &Nucleo, chiave: &str) -> Result<StatoConnect, AppError> {
    let mut stato: StatoConnect = dai_dati(chiedi(app, chiave, Domanda::ConnectStato)?)?;
    stato.coda.truncate(MASSIMA_FINESTRA_CONNECT);
    Ok(stato)
}

/// Cosa suona su un altro dispositivo: per il telecomando.
#[tauri::command]
pub async fn connect_stato(app: Nucleo, chiave: String) -> Esito<StatoConnect> {
    crate::disparte::comanda("connect", move || {
        stato_dell_altro(&app, &chiave).map_err(per_la_finestra)
    })
    .await
}

/// Un tasto del lettore di un altro dispositivo. `visto` è il brano che il
/// telecomando mostrava: vedi [`Domanda::ConnectComando`].
#[tauri::command]
pub async fn connect_comando(
    app: Nucleo,
    chiave: String,
    comando: ComandoConnect,
    visto: Option<BranoConnect>,
) -> Esito<()> {
    crate::disparte::comanda("connect", move || {
        match chiedi(&app, &chiave, Domanda::ConnectComando { comando, visto }) {
            Ok(Risposta::Fatto) => Ok(()),
            Ok(_) => Err(per_la_finestra(
                AppError::new(ErrorCode::LontanoProtocollo)
                    .with_cause("a un tasto di Connect si risponde «fatto»"),
            )),
            Err(err) => Err(per_la_finestra(err)),
        }
    })
    .await
}

/// «Sposta lì»: la coda di qui, da dove si è, passa al dispositivo `chiave`,
/// e qui la musica si ferma. Torna quanti brani l'altro ha tenuto; con zero,
/// qui non si ferma niente.
#[tauri::command]
pub async fn connect_sposta(app: Nucleo, chiave: String) -> Esito<u32> {
    crate::disparte::comanda("connect", move || {
        sposta_li(&app, &chiave).map_err(per_la_finestra)
    })
    .await
}

fn sposta_li(app: &Nucleo, chiave: &str) -> Result<u32, AppError> {
    fuori_dalla_sessione(app)?;
    let stato = stato_di_qui(app, &mia_chiave(app)?)?;
    let corrente = stato.brano.as_ref().and_then(|b| b.nome.as_ref());
    let ms = da_dove(corrente, stato.coda.first(), stato.posizione_ms);
    let quanti = stato.coda.len();
    if quanti == 0 {
        return Ok(0);
    }
    let domanda = Domanda::ConnectSposta {
        brani: stato.coda,
        ms,
        suona: stato.suona,
    };
    let Spostata { tenuti } = dai_dati(chiedi(app, chiave, domanda)?)?;
    nota!("[connect] la coda va su un altro dispositivo brani={quanti} tenuti={tenuti}");
    if tenuti > 0 && stato.suona {
        crate::media::premi(app, Gesto::Pausa);
    }
    Ok(tenuti)
}

/// «Ascolta qui»: la coda del dispositivo `chiave` passa qui, dal punto in cui
/// era, e là la musica si ferma — prima, così non suona in due posti. Torna
/// quanti brani si sono tenuti; con zero, non si tocca niente.
#[tauri::command]
pub async fn connect_ascolta_qui(app: Nucleo, chiave: String) -> Esito<u32> {
    crate::disparte::comanda("connect", move || ascolta_qui(&app, &chiave)).await
}

fn ascolta_qui(app: &Nucleo, chiave: &str) -> Esito<u32> {
    fuori_dalla_sessione(app).map_err(per_la_finestra)?;
    let mia = mia_chiave(app).map_err(per_la_finestra)?;
    let stato = stato_dell_altro(app, chiave).map_err(per_la_finestra)?;
    let righe = leggi_a_parte(app, |c| {
        stato
            .coda
            .iter()
            .map(|b| riga_da_connect(c, &mia, &b.dispositivo, b.id))
            .collect::<Result<Vec<_>, _>>()
    })
    .map_err(per_la_finestra)?;
    let primo_tenuto = righe.first().copied().flatten().is_some();
    let corrente = stato.brano.as_ref().and_then(|b| b.nome.as_ref());
    let da_ms = if primo_tenuto {
        da_dove(corrente, stato.coda.first(), stato.posizione_ms)
    } else {
        0
    };
    let tenuti: Vec<i64> = righe.into_iter().flatten().collect();
    nota!(
        "[connect] una coda viene qui da un altro dispositivo brani={} tenuti={}",
        stato.coda.len(),
        tenuti.len()
    );
    if tenuti.is_empty() {
        return Ok(0);
    }
    if stato.suona {
        let pausa = Domanda::ConnectComando {
            comando: ComandoConnect::Pausa,
            visto: None,
        };
        chiedi(app, chiave, pausa).map_err(per_la_finestra)?;
    }
    let quanti = u32::try_from(tenuti.len()).unwrap_or(u32::MAX);
    let lettore = crate::disparte::stato_del_nucleo::<StatoLettore>(app)?;
    crate::riproduzione::suona_ora_da(app.clone(), lettore, tenuti, 0, !stato.suona, da_ms)?;
    Ok(quanti)
}

#[cfg(test)]
mod prove {
    use super::*;

    fn brano(dispositivo: &str, id: i64) -> BranoConnect {
        BranoConnect {
            dispositivo: dispositivo.to_owned(),
            id,
        }
    }

    #[test]
    fn la_finestra_parte_dal_brano_che_suona_e_ha_un_tetto() {
        let coda: Vec<i64> = (1..=500).collect();
        assert_eq!(finestra(&coda, Some(3))[0], 4);
        assert_eq!(finestra(&coda, Some(3)).len(), MASSIMA_FINESTRA_CONNECT);
        assert_eq!(finestra(&coda, None)[0], 1);
        assert_eq!(finestra(&coda, Some(498)), &[499, 500]);
        // Una posizione oltre la coda non è un panico.
        assert!(finestra(&coda, Some(9_999)).is_empty());
        assert!(finestra(&[], Some(0)).is_empty());
    }

    #[test]
    fn si_riparte_dal_punto_solo_se_il_primo_e_il_brano_che_suonava() {
        let (a, b) = (brano("pc", 1), brano("pc", 2));
        assert_eq!(da_dove(Some(&a), Some(&a), 61_000), 61_000);
        // Il corrente non si è potuto portare: il primo è il successivo, da capo.
        assert_eq!(da_dove(Some(&a), Some(&b), 61_000), 0);
        assert_eq!(da_dove(None, Some(&b), 61_000), 0);
        assert_eq!(da_dove(Some(&a), None, 61_000), 0);
    }

    #[test]
    fn avanti_ripetuto_dopo_il_cambio_di_brano_non_salta_un_brano_in_piu() {
        let (a, b) = (brano("pc", 1), brano("pc", 2));
        assert!(suona_ancora(Some(&a), Some(&a)));
        assert!(!suona_ancora(Some(&a), Some(&b)), "è già cambiato");
        assert!(!suona_ancora(Some(&a), None), "non suona più niente");
        // Chi non sapeva nominare il brano preme come una cuffia.
        assert!(suona_ancora(None, Some(&b)));
        assert!(suona_ancora(None, None));
    }

    #[test]
    fn lo_stato_viaggia_con_i_nomi_dei_campi_della_finestra() {
        let stato = StatoConnect {
            brano: Some(SchedaConnect {
                titolo: "T".to_owned(),
                artista: "A".to_owned(),
                album: "Al".to_owned(),
                durata_ms: 200_000,
                nome: Some(brano("pc", 1)),
            }),
            suona: true,
            posizione_ms: 5,
            coda: vec![brano("pc", 1)],
        };
        let json = serde_json::to_value(&stato).unwrap();
        assert_eq!(json["posizioneMs"], 5);
        assert_eq!(json["brano"]["durataMs"], 200_000);
        assert_eq!(json["coda"][0]["dispositivo"], "pc");
        assert_eq!(serde_json::from_value::<StatoConnect>(json).unwrap(), stato);
    }
}
