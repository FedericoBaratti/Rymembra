//! La raccolta come viaggia: le cartelle di playlist, le voci fissate in cima
//! alla libreria, e le copertine proprie delle playlist.
//!
//! # Campi in più, e nessuna versione nuova
//!
//! Arrivano con la 3.3.1. Un documento della 3.3.0 non li ha e si legge come
//! sempre: le mappe restano vuote. Una 3.3.0 che legge un documento nuovo li
//! salta, perché [`crate::documento::interpreta`] legge campo per campo. Il
//! segno [`CAPACITA_RACCOLTA`] dice agli altri che questo dispositivo li
//! capisce.
//!
//! La cartella e la copertina di **una** playlist stanno invece nella playlist
//! ([`crate::documento::PlaylistSincronizzata`]): fanno parte della sua
//! testata, e vince chi l'ha toccata per ultimo, come per il nome.
//!
//! # Le copertine dentro il documento
//!
//! I byte viaggiano nel documento e non in un file a parte, come invece i
//! pacchetti delle skin. Una skin pesa fino a venti megabyte; una copertina di
//! playlist viaggia ridotta — la «media» delle copertine, 320 pixel — e pesa
//! qualche decina di chilobyte. Così arriva **insieme** alla playlist che la
//! usa, nella stessa passata, senza un secondo giro di file da elencare,
//! scaricare e ripulire. Il prezzo è che il documento le riporta a ogni
//! scrittura: lo tengono basso [`COPERTINA_MASSIMA`] e [`MASSIMO_COPERTINE`].
//!
//! In esadecimale e non in base64: il documento viaggia compresso, e dopo gzip
//! le due scritture pesano quasi uguali, perché tutte e due si riducono ai bit
//! che portano davvero. L'esadecimale non chiede una dipendenza, e si decodifica
//! in tre righe che non hanno casi strani.
//!
//! # Fidarsi poco
//!
//! I documenti degli altri non sono fidati, e queste mappe si tengono in
//! memoria per ogni pari: ognuna ha un tetto di voci e di lunghezza. Una voce
//! oltre il tetto si scarta da sola, come ogni record illeggibile.

use std::collections::BTreeMap;

use crate::registro::{Interruttore, Registro};

/// Il segno di chi sa portare cartelle di playlist, voci fissate e copertine.
pub const CAPACITA_RACCOLTA: &str = "raccolta-1";

/// Quante cartelle di playlist si leggono da un documento: mille.
pub const MASSIMO_CARTELLE: usize = 1_000;

/// Quante voci fissate si leggono da un documento: mille, lapidi comprese.
///
/// Se ne mostrano al più venti, ma uno «sfissa» resta come lapide finché la
/// sincronia non l'ha portato dappertutto, e le lapidi si accumulano.
pub const MASSIMO_FISSATI: usize = 1_000;

/// Quanto può essere lunga la chiave di una voce fissata, in byte.
///
/// Il tipo, i due punti e la chiave della cosa fissata: il nome di un artista o
/// la chiave di un album stanno larghi in mille byte.
pub const CHIAVE_FISSATO_MASSIMA: usize = 1_024;

/// Quanto può pesare una copertina che viaggia, in byte del JPEG.
///
/// Novantasei chilobyte: la «media» di 320 pixel ne pesa di solito fra venti e
/// cinquanta. Una copertina più grande non viaggia, e la playlist arriva senza.
pub const COPERTINA_MASSIMA: usize = 96 * 1024;

/// Quante copertine si leggono da un documento: trecento.
pub const MASSIMO_COPERTINE: usize = 300;

/// Quanto possono pesare in tutto le copertine che un dispositivo mette nel
/// suo documento, in byte di JPEG: otto mebibyte, sedici una volta scritti in
/// esadecimale.
///
/// Il tetto vero è quello del documento aperto (64 MiB): oltre, chi lo legge lo
/// rifiuta intero e la sincronia si ferma per tutti. Trecento copertine al
/// massimo del loro peso ci arriverebbero vicine prima ancora di contare
/// ascolti e playlist; con questo margine non succede. Le copertine oltre il
/// tetto non viaggiano, e la playlist arriva col mosaico.
pub const COPERTINE_IN_TUTTO: usize = 8 * 1024 * 1024;

/// Una cartella di playlist.
///
/// Piatta: una cartella contiene playlist, non altre cartelle. Tolta, resta
/// come lapide (`tolta`), perché una cartella cancellata su un dispositivo non
/// torni da quelli che ancora la hanno.
#[derive(Debug, Clone, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct CartellaDiPlaylist {
    /// Il nome come si scrive.
    pub nome: String,
    /// Quando è stata creata, rinominata o tolta, in millisecondi.
    #[serde(default)]
    pub at: i64,
    /// È stata tolta.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub tolta: bool,
}

impl Registro for CartellaDiPlaylist {
    fn fondi(&self, altro: &Self) -> Self {
        match self.at.cmp(&altro.at) {
            std::cmp::Ordering::Greater => self.clone(),
            std::cmp::Ordering::Less => altro.clone(),
            // A parità esatta vince chi non distrugge, come per i preferiti; e
            // fra due vive il nome più grande, che non dipende da chi guarda.
            std::cmp::Ordering::Equal => {
                if (!self.tolta, &self.nome) >= (!altro.tolta, &altro.nome) {
                    self.clone()
                } else {
                    altro.clone()
                }
            }
        }
    }
}

/// La chiave di una voce fissata nel documento: `tipo:chiave`.
///
/// Il tipo non contiene mai i due punti (`playlist`, `cartella`, `album`,
/// `artista`, `preferiti`); la chiave sì, e per questo si divide al primo.
#[must_use]
pub fn chiave_fissato(tipo: &str, chiave: &str) -> String {
    format!("{tipo}:{chiave}")
}

/// Il tipo e la chiave di una voce fissata, dalla sua chiave nel documento.
#[must_use]
pub fn tipo_e_chiave(voce: &str) -> Option<(&str, &str)> {
    voce.split_once(':').filter(|(tipo, _)| !tipo.is_empty())
}

/// I byte di una copertina, per il documento.
#[must_use]
pub fn in_esadecimale(byte: &[u8]) -> String {
    use std::fmt::Write as _;
    let mut testo = String::with_capacity(byte.len().saturating_mul(2));
    for b in byte {
        // Scrivere in una `String` non fallisce.
        let _ = write!(testo, "{b:02x}");
    }
    testo
}

/// I byte di una copertina, dal documento. `None` se il testo non è
/// esadecimale, o se supera [`COPERTINA_MASSIMA`].
#[must_use]
pub fn da_esadecimale(testo: &str) -> Option<Vec<u8>> {
    if !testo.len().is_multiple_of(2) || testo.len() > COPERTINA_MASSIMA.saturating_mul(2) {
        return None;
    }
    let (coppie, _) = testo.as_bytes().as_chunks::<2>();
    coppie
        .iter()
        .map(|&[alta, bassa]| {
            let cifra = |c: u8| char::from(c).to_digit(16);
            u8::try_from(cifra(alta)? * 16 + cifra(bassa)?).ok()
        })
        .collect()
}

/// L'impronta di una copertina: sessantaquattro cifre esadecimali minuscole,
/// come le chiama lo store.
#[must_use]
pub fn e_un_impronta(testo: &str) -> bool {
    testo.len() == 64
        && testo
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

/// Le cartelle di playlist di un documento, entro i tetti.
pub(crate) fn cartelle(valore: Option<&serde_json::Value>) -> BTreeMap<String, CartellaDiPlaylist> {
    voci(valore, MASSIMO_CARTELLE, |chiave, voce| {
        let cartella: CartellaDiPlaylist = serde_json::from_value(voce.clone()).ok()?;
        let nome_valido = cartella.nome.chars().count() <= rymembra_domain::omonime::NOME_MASSIMO;
        (!chiave.is_empty() && chiave.len() <= 64 && nome_valido).then_some(cartella)
    })
}

/// Le voci fissate di un documento, entro i tetti.
pub(crate) fn fissati(valore: Option<&serde_json::Value>) -> BTreeMap<String, Interruttore> {
    voci(valore, MASSIMO_FISSATI, |chiave, voce| {
        if chiave.len() > CHIAVE_FISSATO_MASSIMA || tipo_e_chiave(chiave).is_none() {
            return None;
        }
        serde_json::from_value(voce.clone()).ok()
    })
}

/// Le copertine di un documento, entro i tetti: solo impronte vere, e testi
/// esadecimali che stanno in [`COPERTINA_MASSIMA`].
///
/// Il testo non si decodifica qui: lo si fa solo per le copertine che servono
/// davvero, quando si applica.
pub(crate) fn copertine(valore: Option<&serde_json::Value>) -> BTreeMap<String, String> {
    voci(valore, MASSIMO_COPERTINE, |chiave, voce| {
        let testo = voce.as_str()?;
        let forma = testo.len().is_multiple_of(2)
            && testo.len() <= COPERTINA_MASSIMA.saturating_mul(2)
            && testo.bytes().all(|b| b.is_ascii_hexdigit());
        (e_un_impronta(chiave) && forma).then(|| testo.to_owned())
    })
}

/// Le voci di una mappa del documento che `leggi` accetta, al più `quante`.
///
/// Il tetto si applica dopo aver scartato quelle illeggibili, in ordine di
/// chiave: lo stesso documento dà le stesse voci su ogni dispositivo.
fn voci<V>(
    valore: Option<&serde_json::Value>,
    quante: usize,
    leggi: impl Fn(&str, &serde_json::Value) -> Option<V>,
) -> BTreeMap<String, V> {
    let Some(oggetto) = valore.and_then(serde_json::Value::as_object) else {
        return BTreeMap::new();
    };
    let mut chiavi: Vec<&String> = oggetto.keys().collect();
    chiavi.sort();
    chiavi
        .into_iter()
        .filter_map(|chiave| {
            let voce = oggetto.get(chiave)?;
            leggi(chiave, voce).map(|letta| (chiave.clone(), letta))
        })
        .take(quante)
        .collect()
}

#[cfg(test)]
mod prove {
    use super::*;

    #[test]
    fn la_cartella_piu_recente_vince_e_a_parita_resta_viva() {
        let viva = CartellaDiPlaylist {
            nome: "Estate".to_owned(),
            at: 10,
            tolta: false,
        };
        let tolta = CartellaDiPlaylist {
            nome: "Estate".to_owned(),
            at: 10,
            tolta: true,
        };
        assert_eq!(viva.fondi(&tolta), viva);
        assert_eq!(tolta.fondi(&viva), viva);
        let piu_tardi = CartellaDiPlaylist { at: 11, ..tolta };
        assert_eq!(viva.fondi(&piu_tardi), piu_tardi);
        assert_eq!(piu_tardi.fondi(&viva), piu_tardi);
        assert_eq!(viva.fondi(&viva), viva);
    }

    #[test]
    fn l_esadecimale_fa_il_giro() {
        let byte: Vec<u8> = (0..=255).collect();
        let testo = in_esadecimale(&byte);
        assert_eq!(testo.len(), 512);
        assert_eq!(da_esadecimale(&testo), Some(byte));
        assert_eq!(da_esadecimale("0"), None);
        assert_eq!(da_esadecimale("zz"), None);
        assert_eq!(da_esadecimale("AB"), Some(vec![0xab]));
    }

    #[test]
    fn una_copertina_oltre_il_tetto_non_viaggia() {
        let impronta = "a".repeat(64);
        let giusta = "00".repeat(COPERTINA_MASSIMA);
        let troppa = "00".repeat(COPERTINA_MASSIMA + 1);
        let valore = serde_json::json!({
            impronta.clone(): giusta,
            "b".repeat(64): troppa,
            "non-un-impronta": "00",
        });
        let lette = copertine(Some(&valore));
        assert_eq!(lette.keys().collect::<Vec<_>>(), vec![&impronta]);
        assert_eq!(da_esadecimale(&"00".repeat(COPERTINA_MASSIMA + 1)), None);
    }

    #[test]
    fn le_voci_fissate_si_leggono_entro_i_tetti() {
        let lunga = format!("artista:{}", "x".repeat(CHIAVE_FISSATO_MASSIMA));
        let valore = serde_json::json!({
            "preferiti:": { "on": true, "at": 0 },
            "playlist:estate": { "on": false, "at": 5 },
            "senza-tipo": { "on": true, "at": 1 },
            ":vuoto": { "on": true, "at": 1 },
            lunga: { "on": true, "at": 1 },
            "album:x": "illeggibile",
        });
        let lette = fissati(Some(&valore));
        assert_eq!(
            lette.keys().map(String::as_str).collect::<Vec<_>>(),
            vec!["playlist:estate", "preferiti:"]
        );
        assert_eq!(tipo_e_chiave("artista:AC:DC"), Some(("artista", "AC:DC")));
    }

    #[test]
    fn il_tetto_delle_cartelle_vale_e_non_dipende_dall_ordine_del_testo() {
        let mut oggetto = serde_json::Map::new();
        for indice in (0..MASSIMO_CARTELLE + 5).rev() {
            oggetto.insert(
                format!("c{indice:05}"),
                serde_json::json!({ "nome": "x", "at": 1 }),
            );
        }
        let lette = cartelle(Some(&serde_json::Value::Object(oggetto)));
        assert_eq!(lette.len(), MASSIMO_CARTELLE);
        assert!(lette.contains_key("c00000"));
        assert!(!lette.contains_key(&format!("c{:05}", MASSIMO_CARTELLE)));
    }
}
