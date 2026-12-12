//! Quanto un flusso chiede per volta, quante richieste tiene in volo, e quanti
//! byte si permette di avere in mano.
//!
//! # Perché non è uguale per tutti
//!
//! Perché non tutti i byte sono uguali davanti alla legge. Quelli di un
//! catalogo di solo ascolto non si possono tenere: i termini lo vietano, e il
//! tetto di due finestre è un patto, non una regolazione (vedi il `//!` di
//! [`super`]). Quelli di un file che sta su un altro dispositivo di chi
//! ascolta, o in una sua cartella cloud, sono suoi: tenerne in memoria un
//! minuto davanti al cursore è quel che fa sentire la musica senza buchi su
//! una linea che ogni tanto si ferma.
//!
//! E non tutte le sorgenti reggono lo stesso passo: a un archivio pubblico si
//! fa **una** richiesta per volta, perché tre insieme sono tre volte il carico
//! su chi ci ospita gratis; a un proprio dispositivo se ne fanno tre o
//! quattro, perché ogni richiesta paga un giro di andata e ritorno a tubo
//! vuoto e in fila la banda resterebbe per metà inutilizzata.
//!
//! Il lettore è uno solo ([`super::deposito`]); questa è la tabella che gli
//! dice come comportarsi.

use super::{FINESTRA, FINESTRA_MASSIMA};

/// Quanti secondi di musica si tengono davanti quando la rete non ha ancora
/// dato motivo di tenerne di più.
///
/// Dieci: tre volte l'anello del motore. Coprono un singhiozzo della linea e
/// il tempo di una richiesta lenta, senza scaricare mezzo brano a chi dopo
/// venti secondi passa al successivo.
const SECONDI_DI_BASE: u64 = 10;

/// Quante volte lo stallo più lungo visto si vuole avere davanti.
///
/// Tre: una linea che si è fermata quattro secondi si fermerà ancora, e
/// qualche volta di più. Con dodici secondi davanti lo stallo passa senza che
/// la musica se ne accorga, e ne resta per quello dopo.
const VOLTE_LO_STALLO: u64 = 3;

/// I byte al secondo che si suppongono quando della musica non si sa la
/// durata: quelli di un CD non compresso.
///
/// Per eccesso apposta: servono solo a tradurre dei secondi in byte, e con un
/// bitrate sopravvalutato si tiene davanti più musica di quella chiesta, mai
/// meno — sempre sotto il tetto di memoria, che non dipende da questo numero.
const BYTE_AL_SECONDO_SUPPOSTI: u64 = 176_400;

/// Come si decide quanto tenere davanti al cursore.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Davanti {
    /// Come i cataloghi: la finestra che si legge e, quando si sta leggendo di
    /// fila, quella dopo. Le finestre raddoppiano da [`FINESTRA`] a
    /// [`FINESTRA_MASSIMA`] e tornano piccole a ogni salto.
    Finestre,
    /// Tanti secondi di musica.
    Secondi {
        /// Si adatta alla rete, fino a `massimo_s`; altrimenti tiene sempre
        /// `massimo_s`.
        automatico: bool,
        /// Il massimo scelto da chi ascolta.
        massimo_s: u64,
        /// Quanto dura il brano, per sapere quanti byte fa un secondo. Zero
        /// se non si sa.
        durata_ms: u64,
        /// Quanto si chiede alla prima richiesta dopo l'apertura o dopo un
        /// salto: poco, perché il primo suono aspetta lei.
        primo: u64,
        /// Quanto si chiede alle altre.
        blocco: u64,
        /// Le richieste si stringono alla linea: vedi [`Ampiezza::alla_linea`].
        alla_linea: bool,
    },
}

/// Le regole di un flusso. Si costruisce con [`Politica::catalogo`] o con
/// [`Politica::ampia`]: i campi non si toccano da fuori, perché il tetto dei
/// cataloghi non deve potersi allentare per distrazione.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Politica {
    /// Quante richieste insieme, al più.
    pub(super) in_volo: usize,
    /// Quanti byte in mano, al più, contando anche quelli chiesti e non
    /// ancora arrivati.
    pub(super) bilancio: u64,
    /// Quanto tenere davanti.
    pub(super) davanti: Davanti,
    /// Quanti byte della testa del file non si buttano: il decodificatore ci
    /// torna, e richiederla ogni volta sarebbe un giro di rete per niente.
    /// Zero per i cataloghi: lì quel che è passato non si tiene, a nessuna
    /// dimensione.
    pub(super) testa: u64,
}

/// Le scelte di una politica ampia: vedi [`Politica::ampia`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Ampiezza {
    /// Quante richieste insieme.
    pub in_volo: usize,
    /// Il buffer si adatta alla rete.
    pub automatico: bool,
    /// Quanti secondi di musica tenere davanti, al più.
    pub massimo_s: u32,
    /// Il tetto di memoria, in byte: vince su tutto il resto.
    pub tetto_byte: u64,
    /// Quanto dura il brano, in millisecondi; zero se non si sa.
    pub durata_ms: u64,
    /// La prima richiesta dopo l'apertura o un salto.
    pub primo_blocco: u64,
    /// Le richieste dopo.
    pub blocco: u64,
    /// Su una linea lenta le richieste si stringono: nessuna chiede più di
    /// un secondo di quel che la linea sta dando, e mai meno di 64 KiB.
    ///
    /// Serve dove la connessione è una sola e porta anche altro: un altro
    /// dispositivo, magari attraverso un relay che rallenta chi manda. Lì i
    /// byte chiesti e non ancora arrivati fanno la coda, e chiunque chieda
    /// qualcosa di nuovo sulla stessa connessione aspetta dietro di loro: il
    /// brano dopo che si apre, un salto, il catalogo. Il 1° dicembre, con due
    /// richieste da un mebibyte su un relay a mezzo megabit, la coda era di
    /// mezzo minuto, e il tempo di andata e ritorno di tre-dieci secondi.
    ///
    /// La linea si misura intera — i byte di tutte le richieste, sul tempo in
    /// cui li stava portando —, non richiesta per richiesta e non sulle pause
    /// fra un riempimento e l'altro. Da quando un secondo di linea supera il
    /// blocco non cambia niente: per un blocco da un mebibyte, da circa
    /// 8 Mbit/s in su.
    pub alla_linea: bool,
}

impl Politica {
    /// La politica dei cataloghi di solo ascolto, e di chiunque non ne chieda
    /// un'altra: una richiesta per volta, e in mano mai più di due finestre —
    /// quella che si legge e quella che arriva.
    ///
    /// È il tetto di sempre, quello che `TERMS.md` § 2 rende necessario: una
    /// prova in `flusso` fallisce se lo si supera.
    #[must_use]
    pub const fn catalogo() -> Self {
        Self {
            in_volo: 1,
            bilancio: 2 * FINESTRA_MASSIMA,
            davanti: Davanti::Finestre,
            testa: 0,
        }
    }

    /// La politica dei byte che sono di chi ascolta — i suoi dispositivi, le
    /// sue cartelle cloud: più richieste insieme, e davanti al cursore dei
    /// secondi di musica invece di una finestra.
    ///
    /// I numeri si stringono dentro limiti che nessuna impostazione sposta: da
    /// una a otto richieste insieme, blocchi fra 16 KiB e
    /// [`FINESTRA_MASSIMA`], e un tetto di memoria che non scende sotto quel
    /// che serve a tenere la testa e due blocchi.
    #[must_use]
    pub fn ampia(ampiezza: Ampiezza) -> Self {
        let blocco = ampiezza.blocco.clamp(16 * 1024, FINESTRA_MASSIMA);
        let primo = ampiezza.primo_blocco.clamp(16 * 1024, blocco);
        let testa = FINESTRA;
        Self {
            in_volo: ampiezza.in_volo.clamp(1, 8),
            bilancio: ampiezza
                .tetto_byte
                .max(testa.saturating_add(blocco.saturating_mul(2))),
            davanti: Davanti::Secondi {
                automatico: ampiezza.automatico,
                massimo_s: u64::from(ampiezza.massimo_s).max(1),
                durata_ms: ampiezza.durata_ms,
                primo,
                blocco,
                alla_linea: ampiezza.alla_linea,
            },
            testa,
        }
    }

    /// È la politica stretta dei cataloghi.
    pub(super) const fn a_finestre(&self) -> bool {
        matches!(self.davanti, Davanti::Finestre)
    }

    /// Quanti byte fa un secondo di questo brano, sapendo quanto è lungo il
    /// file.
    pub(super) fn byte_al_secondo(&self, totale: Option<u64>) -> u64 {
        let Davanti::Secondi { durata_ms, .. } = self.davanti else {
            return BYTE_AL_SECONDO_SUPPOSTI;
        };
        totale
            .filter(|_| durata_ms > 0)
            .and_then(|totale| totale.saturating_mul(1000).checked_div(durata_ms))
            .filter(|al_secondo| *al_secondo > 0)
            .unwrap_or(BYTE_AL_SECONDO_SUPPOSTI)
    }

    /// Quanti byte tenere davanti al cursore, per una politica a secondi.
    ///
    /// `velocita` sono i byte al secondo che la rete sta dando (zero se non si
    /// sa ancora), `stallo_ms` il silenzio più lungo visto fra due arrivi
    /// mentre una richiesta era in volo.
    ///
    /// # La regola
    ///
    /// Senza l'automatico, sempre il massimo. Con l'automatico si parte da
    /// [`SECONDI_DI_BASE`] e si sale per due ragioni, tutte e due misurate:
    ///
    /// - la linea si è **fermata**: si vogliono davanti [`VOLTE_LO_STALLO`]
    ///   volte lo stallo più lungo;
    /// - la linea è **lenta rispetto alla musica**: sotto il doppio del
    ///   bitrate il margine per recuperare è poco, e si tiene il massimo
    ///   finché c'è.
    ///
    /// # Il pavimento
    ///
    /// Mai meno di una finestra intera ([`FINESTRA_MASSIMA`]), finché il
    /// massimo di chi ascolta lo permette: è quel che il lettore di prima
    /// teneva davanti di fatto, leggendo di fila, e scendere sotto vorrebbe
    /// dire che un salto in avanti di mezzo minuto — che prima cadeva in
    /// memoria — adesso aspetterebbe la rete. Per un MP3 sono quasi un minuto
    /// di musica; per un FLAC da CD, un quarto.
    ///
    /// Mai oltre il massimo di chi ascolta, e mai oltre metà del bilancio di
    /// memoria: l'altra metà è per la testa, per quel che sta dietro al
    /// cursore, e per le richieste in volo.
    pub(super) fn byte_davanti(&self, totale: Option<u64>, velocita: u64, stallo_ms: u64) -> u64 {
        let Davanti::Secondi {
            automatico,
            massimo_s,
            ..
        } = self.davanti
        else {
            return 0;
        };
        let al_secondo = self.byte_al_secondo(totale);
        let secondi = if automatico {
            let per_lo_stallo = stallo_ms
                .saturating_mul(VOLTE_LO_STALLO)
                .checked_div(1000)
                .unwrap_or(0);
            let lenta = velocita > 0 && velocita < al_secondo.saturating_mul(2);
            if lenta {
                massimo_s
            } else {
                SECONDI_DI_BASE.max(per_lo_stallo).min(massimo_s)
            }
        } else {
            massimo_s
        };
        let al_massimo = massimo_s.saturating_mul(al_secondo);
        secondi
            .saturating_mul(al_secondo)
            .max(FINESTRA_MASSIMA.min(al_massimo))
            .min(self.bilancio.checked_div(2).unwrap_or(0))
    }
}

impl Default for Politica {
    /// Quella stretta: chi non sceglie non tiene niente.
    fn default() -> Self {
        Self::catalogo()
    }
}

#[cfg(test)]
mod prove {
    use super::*;

    fn ampia(automatico: bool, massimo_s: u32, durata_ms: u64) -> Politica {
        Politica::ampia(Ampiezza {
            in_volo: 3,
            automatico,
            massimo_s,
            // Largo abbastanza da non entrare nei conti di queste prove: il
            // tetto ha la sua.
            tetto_byte: 512 * 1024 * 1024,
            durata_ms,
            primo_blocco: 64 * 1024,
            blocco: 256 * 1024,
            alla_linea: false,
        })
    }

    #[test]
    fn i_cataloghi_restano_a_due_finestre_e_una_richiesta() {
        let stretta = Politica::catalogo();
        assert_eq!(stretta.in_volo, 1);
        assert_eq!(stretta.bilancio, 2 * FINESTRA_MASSIMA);
        assert_eq!(stretta.testa, 0);
        assert_eq!(stretta.byte_davanti(Some(10_000_000), 1_000_000, 0), 0);
        assert_eq!(Politica::default(), stretta, "chi non sceglie è stretto");
    }

    #[test]
    fn un_brano_leggero_tiene_davanti_almeno_una_finestra() {
        // Un MP3 da 9,6 MiB di quattro minuti: 40 kB al secondo. Dieci
        // secondi sarebbero quattrocento kilobyte: meno di quel che il lettore
        // di prima teneva davanti leggendo di fila.
        let politica = ampia(true, 60, 240_000);
        let totale = Some(9_600_000);
        let al_secondo = politica.byte_al_secondo(totale);
        assert_eq!(al_secondo, 40_000);
        assert_eq!(
            politica.byte_davanti(totale, al_secondo * 10, 0),
            FINESTRA_MASSIMA
        );
        // Ma mai oltre il massimo di chi ascolta: con dieci secondi, dieci.
        assert_eq!(
            ampia(true, 10, 240_000).byte_davanti(totale, al_secondo * 10, 0),
            10 * al_secondo
        );
    }

    #[test]
    fn su_una_rete_tranquilla_si_tengono_i_secondi_di_base() {
        // Un FLAC ad alta risoluzione da 120 MiB di quattro minuti: mezzo
        // megabyte al secondo, perché i secondi pesino più del pavimento.
        let politica = ampia(true, 60, 240_000);
        let totale = Some(120 * 1024 * 1024);
        let al_secondo = politica.byte_al_secondo(totale);
        assert_eq!(al_secondo, 524_288);
        // La rete dà dieci volte il bitrate e non si è mai fermata.
        assert_eq!(
            politica.byte_davanti(totale, al_secondo * 10, 0),
            SECONDI_DI_BASE * al_secondo
        );
    }

    #[test]
    fn dopo_uno_stallo_se_ne_vogliono_tre_davanti() {
        let politica = ampia(true, 60, 240_000);
        let totale = Some(120 * 1024 * 1024);
        let al_secondo = politica.byte_al_secondo(totale);
        // Quattro secondi di stallo: dodici davanti.
        assert_eq!(
            politica.byte_davanti(totale, al_secondo * 10, 4_000),
            12 * al_secondo
        );
        // Uno stallo enorme non supera il massimo di chi ascolta.
        assert_eq!(
            politica.byte_davanti(totale, al_secondo * 10, 600_000),
            60 * al_secondo
        );
    }

    #[test]
    fn su_una_rete_lenta_rispetto_alla_musica_si_tiene_il_massimo() {
        let politica = ampia(true, 60, 240_000);
        let totale = Some(120 * 1024 * 1024);
        let al_secondo = politica.byte_al_secondo(totale);
        // Una volta e mezza il bitrate: sotto il doppio.
        assert_eq!(politica.byte_davanti(totale, 786_432, 0), 60 * al_secondo);
    }

    #[test]
    fn senza_l_automatico_e_sempre_il_massimo() {
        let politica = ampia(false, 30, 240_000);
        let totale = Some(120 * 1024 * 1024);
        let al_secondo = politica.byte_al_secondo(totale);
        assert_eq!(
            politica.byte_davanti(totale, al_secondo * 100, 0),
            30 * al_secondo
        );
    }

    #[test]
    fn il_tetto_di_memoria_vince_sui_secondi() {
        // Un brano ad altissima risoluzione, un megabyte al secondo, con
        // sedici megabyte di tetto: sessanta secondi non ci stanno.
        let politica = Politica::ampia(Ampiezza {
            in_volo: 3,
            automatico: false,
            massimo_s: 60,
            tetto_byte: 16 * 1024 * 1024,
            durata_ms: 100_000,
            primo_blocco: 64 * 1024,
            blocco: 256 * 1024,
            alla_linea: false,
        });
        let davanti = politica.byte_davanti(Some(100 * 1024 * 1024), 0, 0);
        assert_eq!(davanti, 8 * 1024 * 1024, "metà del tetto, non di più");
    }

    #[test]
    fn senza_durata_si_suppone_un_cd_e_i_numeri_assurdi_si_stringono() {
        let politica = Politica::ampia(Ampiezza {
            in_volo: 100,
            automatico: true,
            massimo_s: 0,
            tetto_byte: 0,
            durata_ms: 0,
            primo_blocco: u64::MAX,
            blocco: u64::MAX,
            alla_linea: true,
        });
        assert_eq!(politica.in_volo, 8);
        assert_eq!(politica.byte_al_secondo(Some(1)), BYTE_AL_SECONDO_SUPPOSTI);
        assert!(politica.bilancio >= FINESTRA + 2 * FINESTRA_MASSIMA);
        let Davanti::Secondi {
            massimo_s,
            primo,
            blocco,
            ..
        } = politica.davanti
        else {
            unreachable!("è una politica a secondi");
        };
        assert_eq!(
            (massimo_s, primo, blocco),
            (1, FINESTRA_MASSIMA, FINESTRA_MASSIMA)
        );
    }
}
