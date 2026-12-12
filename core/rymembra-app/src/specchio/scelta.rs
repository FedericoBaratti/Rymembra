//! Quale copia di un brano si suona, e come si apre una riga specchio.
//!
//! # La copia
//!
//! Un brano che c'è più volte è **una voce sola** (`copia_di`), e si suona la
//! copia migliore — locale o in rete — **sempre**: il gruppo di una riga è il
//! suo rappresentante e le righe che gli stanno dietro. Fra quelle che si
//! possono suonare adesso vince la migliore ([`Qualita`]), a parità la locale.
//! Una copia in rete si può suonare se il dispositivo risponde, su ogni rete:
//! dalla 3.3.1 i dati mobili non la fermano più, come su Spotify (vedi
//! `dispositivi::DatiMobili`). Il ripiego sulla copia locale vale quando la
//! copia migliore è di un dispositivo che non risponde, e quando la linea verso
//! di lui è lenta — una rete a consumo, o il relay —: vedi
//! [`scegli_con_la_rete_pigra`].
//!
//! Se non c'è niente da suonare, il messaggio è «<PC> non raggiungibile»:
//! [`Scelta::NonRaggiungibile`] dice di quale dispositivo.

use std::collections::HashSet;

use rusqlite::{Connection, OptionalExtension as _};
use rymembra_domain::errors::{AppError, ErrorCode};

use super::doppioni::Qualita;
use super::parti;
use crate::dispositivi::{Livello, Qualita as QualitaInStreaming};
use crate::library::db_error;

/// Quel che serve ad aprire una riga specchio dalla rete.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RigaRemota {
    /// Il dispositivo a cui chiedere i byte.
    pub dispositivo: String,
    /// L'id nella sua libreria.
    pub id_remoto: i64,
    /// L'estensione, per il decodificatore.
    pub estensione: String,
    /// La versione del file, com'era all'ultimo catalogo.
    pub versione: String,
    /// L'impronta d'album del proprietario: due pezzi dello stesso disco
    /// d'immagine la portano uguale.
    pub album_impronta: Option<String>,
    /// Per un brano d'immagine CD, dove comincia (fotogrammi da 1/75 s).
    pub inizio_cd: Option<i64>,
    /// E dove finisce.
    pub fine_cd: Option<i64>,
    /// Il bitrate del file in kbit/s, se il catalogo lo dice: per decidere se
    /// su una linea lenta chiedere la versione leggera.
    pub kbps: Option<i64>,
}

/// La riga remota di una riga di `tracks`, se lo è.
///
/// # Errori
///
/// Quelli del database.
pub fn riga_remota(connection: &Connection, track_id: i64) -> Result<Option<RigaRemota>, AppError> {
    connection
        .query_row(
            "SELECT l.dispositivo, l.id_remoto, l.estensione, l.versione, l.album_impronta,
                    l.inizio_cd, l.fine_cd, t.bitrate
               FROM lontano_brani l LEFT JOIN tracks t ON t.id = l.track_id
              WHERE l.track_id = ?1",
            [track_id],
            |r| {
                Ok(RigaRemota {
                    dispositivo: r.get(0)?,
                    id_remoto: r.get(1)?,
                    estensione: r.get(2)?,
                    versione: r.get(3)?,
                    album_impronta: r.get(4)?,
                    inizio_cd: r.get(5)?,
                    fine_cd: r.get(6)?,
                    kbps: r.get::<_, Option<i64>>(7)?.filter(|kbps| *kbps > 0),
                })
            },
        )
        .optional()
        .map_err(|err| db_error("riga remota", &err))
}

/// Il dispositivo e l'id remoto di una riga, dal suo percorso, se è una riga
/// specchio: per l'ascolto che va al proprietario.
///
/// # Errori
///
/// Quelli del database.
pub fn proprietario_di(
    connection: &Connection,
    track_id: i64,
) -> Result<Option<(String, i64)>, AppError> {
    let path: Option<Option<String>> = connection
        .query_row("SELECT path FROM tracks WHERE id = ?1", [track_id], |r| {
            r.get(0)
        })
        .optional()
        .map_err(|err| db_error("percorso di una riga", &err))?;
    Ok(path
        .flatten()
        .as_deref()
        .and_then(parti)
        .map(|(dispositivo, id)| (dispositivo.to_owned(), id)))
}

/// Quale riga si suona.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Scelta {
    /// Questa riga (può essere un'altra copia del brano).
    Suona(i64),
    /// Le copie del brano stanno tutte su dispositivi che adesso non si
    /// possono usare: il primo di loro, per dire «<PC> non raggiungibile».
    NonRaggiungibile(String),
}

/// Una riga del gruppo, per scegliere.
struct Candidata {
    id: i64,
    dispositivo: Option<String>,
    sparita: bool,
    qualita: Qualita,
}

/// La riga da suonare al posto di `id`: vedi il `//!`. `ammessa` dice se si
/// può usare un dispositivo, dalla sua chiave.
///
/// Chi non ha dispositivi collegati non paga niente: una `EXISTS` e basta.
///
/// # Errori
///
/// Quelli del database.
pub fn copia_da_suonare(
    connection: &Connection,
    id: i64,
    ammessa: &dyn Fn(&str) -> bool,
) -> Result<Scelta, AppError> {
    let cosa = "copia da suonare";
    let ci_sono_righe_remote: bool = connection
        .query_row("SELECT EXISTS (SELECT 1 FROM lontano_brani)", [], |r| {
            r.get(0)
        })
        .map_err(|err| db_error(cosa, &err))?;
    if !ci_sono_righe_remote {
        return Ok(Scelta::Suona(id));
    }
    let Some(copia_di) = connection
        .query_row("SELECT copia_di FROM tracks WHERE id = ?1", [id], |r| {
            r.get::<_, Option<i64>>(0)
        })
        .optional()
        .map_err(|err| db_error(cosa, &err))?
    else {
        // La riga non c'è: se ne accorge chi la apre, col suo errore.
        return Ok(Scelta::Suona(id));
    };
    let radice = copia_di.unwrap_or(id);
    let candidate: Vec<Candidata> = {
        let mut st = connection
            .prepare_cached(
                "SELECT t.id, l.dispositivo, l.sparito_ms IS NOT NULL,
                        t.codec, t.sample_rate, t.bitrate, t.file_size, t.duration_ms
                   FROM tracks t LEFT JOIN lontano_brani l ON l.track_id = t.id
                  WHERE (t.id = ?1 OR t.copia_di = ?1) AND t.path IS NOT NULL",
            )
            .map_err(|err| db_error(cosa, &err))?;
        let lette = st
            .query_map([radice], |r| {
                Ok(Candidata {
                    id: r.get(0)?,
                    dispositivo: r.get(1)?,
                    sparita: r.get::<_, Option<i64>>(2)?.unwrap_or(0) != 0,
                    qualita: Qualita::da_riga(
                        r.get::<_, Option<String>>(3)?.as_deref(),
                        r.get(4)?,
                        r.get(5)?,
                        r.get(6)?,
                        r.get(7)?,
                    ),
                })
            })
            .map_err(|err| db_error(cosa, &err))?;
        lette
            .collect::<Result<Vec<_>, _>>()
            .map_err(|err| db_error(cosa, &err))?
    };
    let usabili = candidate.iter().filter(|c| match &c.dispositivo {
        None => true,
        Some(dispositivo) => !c.sparita && ammessa(dispositivo),
    });
    // La migliore; a parità la locale, poi l'id più basso.
    let migliore =
        usabili.max_by_key(|c| (c.qualita, c.dispositivo.is_none(), std::cmp::Reverse(c.id)));
    if let Some(migliore) = migliore {
        return Ok(Scelta::Suona(migliore.id));
    }
    // Niente da suonare: tutte le copie sono di dispositivi che adesso non si
    // possono usare. Il primo di loro, per dire «<PC> non raggiungibile».
    Ok(match candidate.iter().find_map(|c| c.dispositivo.clone()) {
        Some(dispositivo) => Scelta::NonRaggiungibile(dispositivo),
        None => Scelta::Suona(id),
    })
}

/// La rete su cui si suona.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Rete {
    /// Wi-Fi, cavo: una copia in rete costa niente.
    Libera,
    /// Dati mobili, o una rete a consumo: si suona lo stesso, ma una copia di
    /// qui vince su una migliore in rete.
    AConsumo,
}

/// La riga da suonare al posto di `id`, con la rete di adesso: vedi il `//!`.
///
/// - Una rete libera: la migliore.
/// - Su rete a consumo, se il gruppo ha una copia di qui: quella (vedi
///   [`scegli_con_la_rete_pigra`]).
/// - Su rete a consumo e senza copia di qui: la migliore, in rete. Se è pesante
///   arriva in versione leggera, ma questo lo decide chi apre.
///
/// `presenti` sono i dispositivi che rispondono adesso. Qui la strada verso un
/// dispositivo non si guarda: chi la sa usa [`scegli_con_la_rete_pigra`].
///
/// # Errori
///
/// `lontano.irraggiungibile` se tutte le copie sono di dispositivi che non
/// rispondono; quelli del database.
pub fn scegli_con_la_rete(
    connection: &Connection,
    id: i64,
    presenti: &HashSet<String>,
    rete: Rete,
) -> Result<i64, AppError> {
    scegli_con_la_rete_pigra(
        connection,
        id,
        presenti,
        || rete,
        |_| false,
        QualitaInStreaming::default(),
    )
    .map(|s| s.riga)
}

/// Perché, fra una copia di qui e una in rete migliore, si suona quella che si
/// suona: per il diario di chi sceglie.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FraDue {
    /// La linea verso il dispositivo è veloce: la migliore, in rete.
    InRete,
    /// Quella di qui: il dispositivo si raggiunge solo attraverso il relay.
    DiQuiPerIlRelay,
    /// Quella di qui: la rete è a consumo.
    DiQuiPerLaReteAConsumo,
    /// La migliore, in rete, su una linea lenta: la persona ha chiesto la
    /// qualità originale anche lì.
    InReteSempreOriginale,
}

/// La copia scelta da [`scegli_con_la_rete_pigra`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Scelto {
    /// La riga da suonare.
    pub riga: i64,
    /// Se il gruppo aveva una copia di qui **e** una in rete migliore, quale
    /// ha vinto e perché; `None` quando la scelta non dipendeva dalla linea.
    pub fra_due: Option<FraDue>,
}

impl Scelto {
    const fn sola(riga: i64) -> Self {
        Self {
            riga,
            fra_due: None,
        }
    }
}

/// [`scegli_con_la_rete`], con la rete **chiesta solo se serve**, e con la
/// strada verso ogni dispositivo.
///
/// Sapere su che rete si è può costare — su Android è una chiamata JNI — e per
/// quasi ogni brano non serve: senza righe di altri dispositivi, o con la copia
/// migliore di qui, la risposta non dipende dalla rete. `rete` si chiama dopo
/// la `EXISTS` che dice che di righe remote ce ne sono, e solo se la copia scelta
/// è in rete. `via_relay` dice se un dispositivo, dalla sua chiave, si raggiunge
/// solo attraverso il relay.
///
/// # Su una linea lenta, prima la copia di qui
///
/// Se la migliore è in rete ma il gruppo ha anche una copia di qui, e la linea
/// è lenta — la rete è a consumo, o quel dispositivo passa dal relay —, si
/// suona quella di qui. Il 2 dicembre, in
/// macchina, il telefono sceglieva il FLAC del PC a 1,8 Mbit/s attraverso un
/// relay da un megabit, con l'MP3 dello stesso brano già nella sua memoria:
/// una copia di qui non costa dati, non si ferma e non tiene accesa la radio,
/// e dal PC su quella linea sarebbe arrivata al più la versione leggera.
///
/// Non se su quella rete si è scelto il livello «Originale» (`qualita`, vedi
/// `dispositivi::Qualita`): chi l'ha scelto vuole il file migliore anche lì,
/// e una copia peggiore di qui non lo è. Fino alla 3.3.0 era «Qualità
/// originale anche sulle linee lente».
///
/// # Errori
///
/// Come [`scegli_con_la_rete`].
pub fn scegli_con_la_rete_pigra(
    connection: &Connection,
    id: i64,
    presenti: &HashSet<String>,
    rete: impl FnOnce() -> Rete,
    via_relay: impl Fn(&str) -> bool,
    qualita: QualitaInStreaming,
) -> Result<Scelto, AppError> {
    let ci_sono_righe_remote: bool = connection
        .query_row("SELECT EXISTS (SELECT 1 FROM lontano_brani)", [], |r| {
            r.get(0)
        })
        .map_err(|err| db_error("copia da suonare", &err))?;
    if !ci_sono_righe_remote {
        return Ok(Scelto::sola(id));
    }
    let migliore = match copia_da_suonare(connection, id, &|d| presenti.contains(d))? {
        Scelta::Suona(riga) => riga,
        Scelta::NonRaggiungibile(_) => {
            return Err(AppError::new(ErrorCode::LontanoIrraggiungibile)
                .with_cause("tutte le copie del brano stanno su dispositivi che non rispondono"));
        }
    };
    let Some(remota) = riga_remota(connection, migliore)? else {
        return Ok(Scelto::sola(migliore));
    };
    let rete = rete();
    let Some(di_qui) = copia_di_qui(connection, id)? else {
        // Nessuna copia di qui: la migliore, su ogni rete.
        return Ok(Scelto::sola(migliore));
    };
    let fra_due = |riga, perche| Scelto {
        riga,
        fra_due: Some(perche),
    };
    let sempre_originale = qualita.per(matches!(rete, Rete::AConsumo)) == Livello::Originale;
    let lenta = match rete {
        Rete::AConsumo => Some(FraDue::DiQuiPerLaReteAConsumo),
        Rete::Libera if via_relay(&remota.dispositivo) => Some(FraDue::DiQuiPerIlRelay),
        Rete::Libera => None,
    };
    Ok(match (lenta, sempre_originale) {
        (None, _) => fra_due(migliore, FraDue::InRete),
        (Some(perche), false) => fra_due(di_qui, perche),
        (Some(_), true) => fra_due(migliore, FraDue::InReteSempreOriginale),
    })
}

/// La copia **di qui** del gruppo di `id`, se c'è: il ripiego quando la copia
/// scelta — in rete — non si apre.
///
/// `scegli_con_la_rete` ha deciso con quel che sapeva: la presenza di un
/// dispositivo, che può essere vecchia (il PC si è spento da un momento e il
/// filo non se n'è ancora accorto). Se la copia in rete non si apre, il brano
/// non deve restare muto con una copia di qui nel gruppo. Non passa dalla
/// scelta: ripeterla sceglierebbe di nuovo la copia in rete.
///
/// Una riga di questa macchina, mai una riga specchio: `None` se il gruppo non
/// ne ha.
///
/// # Errori
///
/// Quelli del database.
pub fn copia_di_qui(connection: &Connection, id: i64) -> Result<Option<i64>, AppError> {
    match copia_da_suonare(connection, id, &|_| false)? {
        Scelta::Suona(riga) if riga_remota(connection, riga)?.is_none() => Ok(Some(riga)),
        Scelta::Suona(_) | Scelta::NonRaggiungibile(_) => Ok(None),
    }
}

#[cfg(test)]
mod prove {
    use super::*;
    use crate::specchio::comuni::{chiave, libreria};

    fn riga_locale(c: &Connection, id: i64, codec: &str, copia_di: Option<i64>) {
        c.execute(
            "INSERT INTO tracks (id, path, track_key, title, artist, album, file_size, date_added,
                                 date_modified, codec, bitrate, sample_rate, copia_di)
             VALUES (?1, ?2, 'k', 'T', 'A', 'B', 1, 1, 1, ?3, 320, 44100, ?4)",
            rusqlite::params![id, format!("C:/M/{id}"), codec, copia_di],
        )
        .unwrap();
    }

    fn riga_remota_di(
        c: &Connection,
        id: i64,
        dispositivo: &str,
        codec: &str,
        copia_di: Option<i64>,
        sparita: bool,
    ) {
        c.execute(
            "INSERT INTO tracks (id, path, track_key, title, artist, album, file_size, date_added,
                                 date_modified, source, codec, bitrate, sample_rate, copia_di)
             VALUES (?1, ?2, 'k', 'T', 'A', 'B', 1, 1, 1, 'lontano', ?3, 320, 44100, ?4)",
            rusqlite::params![
                id,
                crate::specchio::percorso(dispositivo, id + 1000),
                codec,
                copia_di
            ],
        )
        .unwrap();
        c.execute(
            "INSERT INTO lontano_brani (track_id, dispositivo, id_remoto, estensione, versione,
                                        album_impronta, inizio_cd, fine_cd, sparito_ms)
             VALUES (?1, ?2, ?3, 'flac', '9-9', 'ab', 750, 1500, ?4)",
            rusqlite::params![id, dispositivo, id + 1000, sparita.then_some(5)],
        )
        .unwrap();
    }

    #[test]
    fn senza_dispositivi_si_suona_la_riga_chiesta_e_basta() {
        let c = libreria();
        riga_locale(&c, 1, "Mpeg", None);
        assert_eq!(
            copia_da_suonare(&c, 1, &|_| true).unwrap(),
            Scelta::Suona(1)
        );
        // Una riga che non c'è: se ne accorge chi apre.
        assert_eq!(
            copia_da_suonare(&c, 99, &|_| true).unwrap(),
            Scelta::Suona(99)
        );
    }

    #[test]
    fn la_copia_migliore_in_rete_si_suona_sempre_quando_risponde() {
        // La locale (1) sta dietro la flac del PC (2).
        let c = libreria();
        let pc = chiave('a');
        riga_locale(&c, 1, "Mpeg", Some(2));
        riga_remota_di(&c, 2, &pc, "Flac", None, false);
        for chiesta in [1, 2] {
            assert_eq!(
                copia_da_suonare(&c, chiesta, &|_| true).unwrap(),
                Scelta::Suona(2),
                "chiesta la {chiesta}"
            );
        }
    }

    #[test]
    fn col_pc_spento_si_ripiega_sulla_copia_locale() {
        let c = libreria();
        let pc = chiave('a');
        riga_locale(&c, 1, "Mpeg", Some(2));
        riga_remota_di(&c, 2, &pc, "Flac", None, false);
        // La voce è la remota (id 2): il PC non risponde.
        assert_eq!(
            copia_da_suonare(&c, 2, &|_| false).unwrap(),
            Scelta::Suona(1)
        );
        assert_eq!(
            copia_da_suonare(&c, 1, &|_| false).unwrap(),
            Scelta::Suona(1)
        );
    }

    #[test]
    fn sui_dati_mobili_con_no_la_copia_remota_vale_come_irraggiungibile() {
        // Chi chiama dice «non ammessa» per quel dispositivo (rete a consumo,
        // impostazione «No»): si suona la locale, anche se è peggiore.
        let c = libreria();
        let pc = chiave('b');
        riga_locale(&c, 1, "Mpeg", Some(2));
        riga_remota_di(&c, 2, &pc, "Flac", None, false);
        let pc2 = pc.clone();
        assert_eq!(
            copia_da_suonare(&c, 2, &move |d| d != pc2).unwrap(),
            Scelta::Suona(1)
        );
    }

    #[test]
    fn senza_copia_locale_e_col_pc_spento_si_dice_quale_pc() {
        let c = libreria();
        let pc = chiave('c');
        riga_remota_di(&c, 2, &pc, "Flac", None, false);
        assert_eq!(
            copia_da_suonare(&c, 2, &|_| false).unwrap(),
            Scelta::NonRaggiungibile(pc)
        );
    }

    #[test]
    fn una_riga_in_attesa_di_sparire_non_si_suona() {
        let c = libreria();
        let pc = chiave('d');
        riga_locale(&c, 1, "Mpeg", Some(2));
        riga_remota_di(&c, 2, &pc, "Flac", None, true);
        assert_eq!(
            copia_da_suonare(&c, 2, &|_| true).unwrap(),
            Scelta::Suona(1)
        );
    }

    #[test]
    fn a_parita_si_suona_la_locale_e_con_la_locale_migliore_anche() {
        let c = libreria();
        let pc = chiave('e');
        riga_locale(&c, 1, "Flac", None);
        riga_remota_di(&c, 2, &pc, "Flac", Some(1), false);
        assert_eq!(
            copia_da_suonare(&c, 2, &|_| true).unwrap(),
            Scelta::Suona(1)
        );
        // Due locali dello stesso brano, non legate, sono due righe: ognuna
        // suona se stessa.
        riga_locale(&c, 3, "Mpeg", None);
        assert_eq!(
            copia_da_suonare(&c, 3, &|_| true).unwrap(),
            Scelta::Suona(3)
        );
    }

    #[test]
    fn la_riga_remota_dice_come_aprirsi_e_di_chi_e() {
        let c = libreria();
        let pc = chiave('f');
        riga_locale(&c, 1, "Mpeg", None);
        riga_remota_di(&c, 2, &pc, "Flac", None, false);
        assert_eq!(riga_remota(&c, 1).unwrap(), None);
        let r = riga_remota(&c, 2).unwrap().unwrap();
        assert_eq!((r.dispositivo.as_str(), r.id_remoto), (pc.as_str(), 1002));
        assert_eq!(
            (r.estensione.as_str(), r.inizio_cd, r.fine_cd),
            ("flac", Some(750), Some(1500))
        );
        assert_eq!(proprietario_di(&c, 2).unwrap(), Some((pc, 1002)));
        assert_eq!(proprietario_di(&c, 1).unwrap(), None);
        assert_eq!(proprietario_di(&c, 99).unwrap(), None);
    }

    fn presenti(c: char) -> HashSet<String> {
        HashSet::from([chiave(c)])
    }

    #[test]
    fn sulla_rete_libera_si_suona_la_migliore_e_sui_dati_anche_senza_copia_di_qui() {
        let pc = chiave('a');
        let c = libreria();
        riga_locale(&c, 1, "Mpeg", Some(2));
        riga_remota_di(&c, 2, &pc, "Flac", None, false);
        assert_eq!(
            scegli_con_la_rete(&c, 1, &presenti('a'), Rete::Libera).unwrap(),
            2
        );
        // Nessuna copia di qui: la migliore anche sui dati mobili, come su
        // Spotify. Dalla 3.3.1 non si chiede più niente.
        let d = libreria();
        riga_remota_di(&d, 2, &pc, "Flac", None, false);
        assert_eq!(
            scegli_con_la_rete(&d, 2, &presenti('a'), Rete::AConsumo).unwrap(),
            2
        );
    }

    #[test]
    fn sui_dati_mobili_con_una_copia_di_qui_si_suona_lei() {
        // Il giro in macchina del 2 dicembre: il FLAC del PC migliore dell'MP3
        // del telefono, sui dati mobili. Si suona l'MP3.
        let c = libreria();
        let pc = chiave('a');
        riga_locale(&c, 1, "Mpeg", Some(2));
        riga_remota_di(&c, 2, &pc, "Flac", None, false);
        let scelto = scegli_con_la_rete_pigra(
            &c,
            2,
            &presenti('a'),
            || Rete::AConsumo,
            |_| false,
            QualitaInStreaming::default(),
        )
        .unwrap();
        assert_eq!(
            scelto,
            Scelto {
                riga: 1,
                fra_due: Some(FraDue::DiQuiPerLaReteAConsumo)
            }
        );
        // Se la migliore è di qui, la rete non c'entra.
        let e = libreria();
        riga_locale(&e, 1, "Flac", None);
        riga_remota_di(&e, 2, &pc, "Mpeg", Some(1), false);
        assert_eq!(
            scegli_con_la_rete(&e, 2, &presenti('a'), Rete::AConsumo).unwrap(),
            1
        );
    }

    #[test]
    fn attraverso_il_relay_si_suona_la_copia_di_qui_e_in_diretta_la_migliore() {
        let pc = chiave('a');
        let c = libreria();
        riga_locale(&c, 1, "Mpeg", Some(2));
        riga_remota_di(&c, 2, &pc, "Flac", None, false);
        let col_relay = |dispositivo: &str| dispositivo == pc;
        assert_eq!(
            scegli_con_la_rete_pigra(
                &c,
                2,
                &presenti('a'),
                || Rete::Libera,
                col_relay,
                QualitaInStreaming::default()
            )
            .unwrap(),
            Scelto {
                riga: 1,
                fra_due: Some(FraDue::DiQuiPerIlRelay)
            }
        );
        // In diretta, sul Wi-Fi: il FLAC del PC.
        assert_eq!(
            scegli_con_la_rete_pigra(
                &c,
                2,
                &presenti('a'),
                || Rete::Libera,
                |_| false,
                QualitaInStreaming::default()
            )
            .unwrap(),
            Scelto {
                riga: 2,
                fra_due: Some(FraDue::InRete)
            }
        );
        // Il relay verso un altro dispositivo non conta.
        let altro = chiave('b');
        assert_eq!(
            scegli_con_la_rete_pigra(
                &c,
                2,
                &presenti('a'),
                || Rete::Libera,
                |d| d == altro,
                QualitaInStreaming::default()
            )
            .unwrap()
            .riga,
            2
        );
        // Senza copia di qui, attraverso il relay si suona la copia in rete: la
        // versione leggera è affare di chi apre.
        let d = libreria();
        riga_remota_di(&d, 2, &pc, "Flac", None, false);
        assert_eq!(
            scegli_con_la_rete_pigra(
                &d,
                2,
                &presenti('a'),
                || Rete::Libera,
                col_relay,
                QualitaInStreaming::default()
            )
            .unwrap(),
            Scelto {
                riga: 2,
                fra_due: None
            }
        );
    }

    #[test]
    fn con_il_pc_spento_si_ripiega_e_senza_copie_si_dice_irraggiungibile() {
        let c = libreria();
        let pc = chiave('a');
        riga_locale(&c, 1, "Mpeg", Some(2));
        riga_remota_di(&c, 2, &pc, "Flac", None, false);
        let nessuno = HashSet::new();
        assert_eq!(
            scegli_con_la_rete(&c, 2, &nessuno, Rete::Libera).unwrap(),
            1
        );
        let d = libreria();
        riga_remota_di(&d, 2, &pc, "Flac", None, false);
        let err = scegli_con_la_rete(&d, 2, &nessuno, Rete::Libera).unwrap_err();
        assert_eq!(
            err.code().kind(),
            rymembra_domain::errors::ErrorCodeKind::LontanoIrraggiungibile
        );
    }

    #[test]
    fn con_la_qualita_originale_anche_sulle_linee_lente_si_suona_la_migliore() {
        let pc = chiave('a');
        let c = libreria();
        riga_locale(&c, 1, "Mpeg", Some(2));
        riga_remota_di(&c, 2, &pc, "Flac", None, false);
        let sceglie = |rete: Rete, relay: bool| {
            scegli_con_la_rete_pigra(
                &c,
                2,
                &presenti('a'),
                || rete,
                |_| relay,
                QualitaInStreaming::SEMPRE_ORIGINALE,
            )
        };
        let in_rete = Scelto {
            riga: 2,
            fra_due: Some(FraDue::InReteSempreOriginale),
        };
        // Attraverso il relay, e sui dati mobili: il FLAC del PC.
        assert_eq!(sceglie(Rete::Libera, true).unwrap(), in_rete);
        assert_eq!(sceglie(Rete::AConsumo, false).unwrap(), in_rete);
        // L'originale solo sul Wi-Fi: sui dati mobili vince la copia di qui,
        // attraverso il relay sul Wi-Fi il FLAC del PC.
        let solo_wifi = QualitaInStreaming {
            wifi: Livello::Originale,
            mobile: Livello::Automatica,
        };
        assert_eq!(
            scegli_con_la_rete_pigra(
                &c,
                2,
                &presenti('a'),
                || Rete::AConsumo,
                |_| false,
                solo_wifi
            )
            .unwrap(),
            Scelto {
                riga: 1,
                fra_due: Some(FraDue::DiQuiPerLaReteAConsumo)
            }
        );
        assert_eq!(
            scegli_con_la_rete_pigra(&c, 2, &presenti('a'), || Rete::Libera, |_| true, solo_wifi)
                .unwrap(),
            in_rete
        );
        // In diretta, sul Wi-Fi, come sempre: la migliore.
        assert_eq!(
            sceglie(Rete::Libera, false).unwrap(),
            Scelto {
                riga: 2,
                fra_due: Some(FraDue::InRete)
            }
        );
    }

    #[test]
    fn la_rete_si_chiede_solo_se_la_copia_scelta_e_in_rete() {
        use std::cell::Cell;
        let pc = chiave('a');
        let chiamata = Cell::new(0);
        let rete = || {
            chiamata.set(chiamata.get() + 1);
            Rete::Libera
        };
        // Senza righe di altri dispositivi: nessuna domanda alla rete.
        let c = libreria();
        riga_locale(&c, 1, "Mpeg", None);
        assert_eq!(
            scegli_con_la_rete_pigra(
                &c,
                1,
                &HashSet::new(),
                rete,
                |_| false,
                QualitaInStreaming::default()
            )
            .unwrap()
            .riga,
            1
        );
        assert_eq!(chiamata.get(), 0, "su Android è una chiamata JNI");
        // Con righe remote, ma la copia migliore è di qui: nemmeno.
        let d = libreria();
        riga_locale(&d, 1, "Flac", None);
        riga_remota_di(&d, 2, &pc, "Mpeg", Some(1), false);
        assert_eq!(
            scegli_con_la_rete_pigra(
                &d,
                2,
                &presenti('a'),
                rete,
                |_| false,
                QualitaInStreaming::default()
            )
            .unwrap()
            .riga,
            1
        );
        assert_eq!(chiamata.get(), 0);
        // La copia migliore è in rete: si guarda su che rete si è.
        let e = libreria();
        riga_locale(&e, 1, "Mpeg", Some(2));
        riga_remota_di(&e, 2, &pc, "Flac", None, false);
        assert_eq!(
            scegli_con_la_rete_pigra(
                &e,
                1,
                &presenti('a'),
                rete,
                |_| false,
                QualitaInStreaming::default()
            )
            .unwrap()
            .riga,
            2
        );
        assert_eq!(chiamata.get(), 1);
    }

    #[test]
    fn il_ripiego_e_la_copia_di_qui_del_gruppo_e_non_passa_dalla_scelta() {
        // Il rappresentante è remoto e la presenza è vecchia: la scelta dice
        // «suona la riga del PC», e l'apertura, se fallisce, deve poter ripiegare
        // sulla copia di qui. Ripetere la scelta ridarebbe la copia in rete.
        let pc = chiave('a');
        let c = libreria();
        riga_locale(&c, 1, "Mpeg", Some(2));
        riga_remota_di(&c, 2, &pc, "Flac", None, false);
        assert_eq!(
            scegli_con_la_rete(&c, 1, &presenti('a'), Rete::Libera).unwrap(),
            2,
            "la scelta, con la presenza vecchia, è la copia in rete"
        );
        assert_eq!(copia_di_qui(&c, 2).unwrap(), Some(1), "dal rappresentante");
        assert_eq!(copia_di_qui(&c, 1).unwrap(), Some(1), "dalla copia di qui");
        // Un gruppo senza una copia di qui: niente ripiego.
        let d = libreria();
        riga_remota_di(&d, 2, &pc, "Flac", None, false);
        assert_eq!(copia_di_qui(&d, 2).unwrap(), None);
        // Un brano senza dispositivi di mezzo è la sua copia di qui.
        let e = libreria();
        riga_locale(&e, 1, "Mpeg", None);
        assert_eq!(copia_di_qui(&e, 1).unwrap(), Some(1));
    }

    #[test]
    fn una_riga_in_grazia_da_sola_non_si_suona() {
        // La voce di una playlist può stare su una riga che il proprietario non
        // manda più (in grazia, `copia_di` = id), senza un'altra copia del brano
        // (se c'è, la voce è già passata a lei: `archivio::nascondi_le_sparite`).
        // Da sola non si suona, e dice di quale dispositivo si tratta.
        let pc = chiave('a');
        let c = libreria();
        riga_locale(&c, 1, "Mpeg", None);
        riga_remota_di(&c, 2, &pc, "Flac", Some(2), true);
        assert_eq!(
            copia_da_suonare(&c, 2, &|_| true).unwrap(),
            Scelta::NonRaggiungibile(pc.clone()),
            "da sola, una riga in grazia non si suona"
        );
        assert_eq!(copia_di_qui(&c, 2).unwrap(), None);
    }
}
