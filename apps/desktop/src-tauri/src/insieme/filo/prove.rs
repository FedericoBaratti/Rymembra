//! Le prove del filo della sessione. Alcune leggono il sorgente (`corpo_di`):
//! per loro il testo è quello del padre e dei suoi sottomoduli.

use super::membro::{pezzi_dell_aggiunta, voce_di_chi_ospita};
use super::ospita::{
    DaAccodare, Lavoro, ancora_concesso, codice_sul_filo, con_le_maniglie, esito_dell_aggiunta,
    prossima_da_preparare, risolvi,
};
use super::*;
use rymembra_insieme::messaggi::{Persona, SorgenteSulFilo};
use rymembra_insieme::{CampioneOrologio, Impronta};
use std::collections::VecDeque;

fn fidati() -> Fidati {
    Fidati::da(vec![rymembra_app::insieme::Pari {
        id: 4,
        chiave: ChiavePubblica([4; 32]).in_testo(),
        nome: "PC di Marco".to_owned(),
        bloccato: false,
        associato_ms: 1,
        visto_ms: None,
    }])
}

#[test]
fn la_voce_che_suona_passa_davanti_e_le_sessioni_vecchie_si_buttano() {
    let mut in_fila: VecDeque<DaPreparare> = VecDeque::from([
        DaPreparare::Blocco {
            sessione: 1,
            uids: vec![1, 2],
        },
        DaPreparare::Blocco {
            sessione: 2,
            uids: vec![10, 11],
        },
        DaPreparare::Blocco {
            sessione: 2,
            uids: vec![12, 13],
        },
        DaPreparare::Subito {
            sessione: 2,
            uid: 40,
        },
    ]);
    assert_eq!(prossima_da_preparare(&mut in_fila), Some((2, vec![40])));
    assert_eq!(prossima_da_preparare(&mut in_fila), Some((2, vec![10, 11])));
    assert_eq!(prossima_da_preparare(&mut in_fila), Some((2, vec![12, 13])));
    assert_eq!(prossima_da_preparare(&mut in_fila), None);
}

#[test]
fn alla_finestra_vanno_solo_chiavi_della_sessione() {
    let della_sessione = AppError::new(ErrorCode::InsiemeIdentitaPersa);
    let del_database = AppError::new(ErrorCode::DbLocked);
    assert_eq!(
        chiave_per_la_finestra(&della_sessione, None),
        Some("errors.insieme.identitaPersa")
    );
    assert_eq!(chiave_per_la_finestra(&del_database, None), None);
    assert_eq!(
        chiave_per_la_finestra(&del_database, Some(ErrorCodeKind::InsiemeRifiutato)),
        Some("errors.insieme.rifiutato")
    );
}

#[test]
fn il_diario_della_rete_non_ha_indirizzi_ne_nomi_ne_codici() {
    let indirizzo: SocketAddr = "192.168.1.57:47811".parse().unwrap();
    let eventi = [
        rymembra_insieme::Evento::Aperta {
            id: IdConnessione(3),
            pari: ChiavePubblica([4; 32]),
            nome: "PC di Marco".to_owned(),
            ospita: true,
            in_entrata: false,
            dove: rymembra_insieme::Dove::Lan(indirizzo),
        },
        rymembra_insieme::Evento::Aperta {
            id: IdConnessione(5),
            pari: ChiavePubblica([9; 32]),
            nome: "Portatile di Luca".to_owned(),
            ospita: false,
            in_entrata: true,
            dove: rymembra_insieme::Dove::Lan(indirizzo),
        },
        rymembra_insieme::Evento::Codice {
            id: IdConnessione(5),
            codice: "4821".to_owned(),
        },
        rymembra_insieme::Evento::Chiusa {
            id: IdConnessione(3),
            codice: Some(ErrorCodeKind::InsiemeConnessioneCaduta),
        },
        rymembra_insieme::Evento::Associato {
            id: IdConnessione(5),
            pari: ChiavePubblica([9; 32]),
        },
        rymembra_insieme::Evento::Trovato {
            indirizzo,
            impronta: Impronta([1; 8]),
        },
        rymembra_insieme::Evento::Orologio {
            id: IdConnessione(3),
            campione: CampioneOrologio {
                t1: 1,
                t2: 2,
                t3: 3,
                t4: 4,
            },
        },
    ];
    let chiave_hex = ChiavePubblica([9; 32]).in_testo();
    let impronta = ChiavePubblica([9; 32]).impronta().to_string();
    let mut righe = Vec::new();
    for evento in &eventi {
        if let Some(riga) = riga_della_rete(evento, &fidati()) {
            for vietato in [
                "192.168",
                "47811",
                "Marco",
                "Luca",
                "4821",
                chiave_hex.as_str(),
                &chiave_hex[..16],
                impronta.as_str(),
            ] {
                assert!(!riga.contains(vietato), "«{vietato}» in «{riga}»");
            }
            righe.push(riga);
        }
    }
    assert_eq!(righe.len(), 5, "{righe:#?}");
    assert!(
        righe[0].contains("pari #4"),
        "il fidato per numero: {}",
        righe[0]
    );
    assert!(righe[1].contains("estraneo"));
    assert!(righe[3].contains("insieme.connessioneCaduta"));
}

fn voce(uid: u64, di: u32) -> VoceSulFilo {
    VoceSulFilo {
        uid,
        di,
        titolo: "t".to_owned(),
        artista: "a".to_owned(),
        album: "b".to_owned(),
        durata_ms: 1,
        numero: None,
        anno: None,
        copertina: None,
        sorgente: SorgenteSulFilo::Catalogo {
            riferimento: "x".to_owned(),
        },
        replaygain_db: None,
        picco: None,
        copia: None,
    }
}

#[test]
fn nel_lettore_chi_segue_vede_di_chi_e_la_voce_e_i_suoi_diritti() {
    let persone = vec![
        Persona {
            membro: 0,
            nome: "Sala".to_owned(),

            diritti: Diritti::Tutto,
        },
        Persona {
            membro: 2,
            nome: "Io".to_owned(),

            diritti: Diritti::Tutto,
        },
        Persona {
            membro: 3,
            nome: "Marco".to_owned(),

            diritti: Diritti::Tutto,
        },
    ];
    let dettagli = |agganciato, locale, calibrazione| Dettagli {
        agganciato,
        locale,
        calibrazione,
        revisione: 0,
    };
    let n = nel_lettore_di_chi_segue(
        "Sala (qui)",
        &persone,
        2,
        Diritti::Comanda,
        Some(&voce(1, 0)),
        dettagli(false, false, false),
    );
    assert!(!n.ospita);
    assert_eq!(n.host, "Sala (qui)");
    assert_eq!(n.persone, 3);
    assert_eq!(n.proprietario.as_deref(), Some("Sala"));
    assert!(!n.locale && !n.agganciato && !n.calibrazione);
    assert_eq!(
        n.diritti,
        Diritti::Comanda,
        "quel che chi ospita ha concesso"
    );
    let mia = nel_lettore_di_chi_segue(
        "Sala",
        &persone,
        2,
        Diritti::Tutto,
        Some(&voce(1, 2)),
        dettagli(true, true, true),
    );
    assert_eq!(mia.proprietario, None, "una voce mia non ha proprietario");
    assert!(mia.agganciato && mia.locale && mia.calibrazione);
    let niente = nel_lettore_di_chi_segue(
        "Sala",
        &persone,
        2,
        Diritti::Ascolta,
        None,
        dettagli(true, false, false),
    );
    assert_eq!(niente.proprietario, None);
}

#[test]
fn il_ruolo_va_e_torna_dall_atomico_coi_diritti() {
    for ruolo in [
        Ruolo::Fuori,
        Ruolo::Host,
        Ruolo::Membro(Diritti::Ascolta),
        Ruolo::Membro(Diritti::Comanda),
        Ruolo::Membro(Diritti::Tutto),
    ] {
        assert_eq!(ruolo_dal_byte(ruolo_in_byte(ruolo)), ruolo);
    }
    assert_eq!(ruolo_dal_byte(200), Ruolo::Fuori);
}

#[test]
fn nel_lettore_chi_ospita_e_sempre_agganciato_e_ha_i_gesti() {
    let dettagli = Dettagli {
        agganciato: false,
        locale: true,
        calibrazione: true,
        revisione: 0,
    };
    let n = nel_lettore_di_chi_ospita("Sala", 3, None, dettagli);
    assert!(n.ospita && n.agganciato && n.locale && n.calibrazione);
    assert_eq!(n.diritti, Diritti::Tutto);
    assert_eq!(n.proprietario, None);
    assert_eq!(n.persone, 3);
    let n = nel_lettore_di_chi_ospita("Sala", 3, Some("Marco".to_owned()), dettagli);
    assert_eq!(n.proprietario.as_deref(), Some("Marco"));
}

#[test]
fn il_campo_del_lettore_si_ridisegna_solo_quando_cambia() {
    let dettagli = Dettagli {
        agganciato: true,
        locale: false,
        calibrazione: false,
        revisione: 0,
    };
    let una = Some(nel_lettore_di_chi_ospita("Sala", 2, None, dettagli));
    assert!(
        !diversi(&una, &una.clone()),
        "uguale: niente da ridisegnare"
    );
    assert!(diversi(&una, &None), "all'uscita sì");
    assert!(diversi(&None, &una), "all'ingresso sì");
    let calibrando = Some(nel_lettore_di_chi_ospita(
        "Sala",
        2,
        None,
        Dettagli {
            calibrazione: true,
            revisione: 0,
            ..dettagli
        },
    ));
    assert!(diversi(&una, &calibrando));
}

#[test]
fn chi_ospita_dice_di_chi_e_la_voce_che_suona_solo_se_e_di_un_membro() {
    let persone = vec![
        Persona {
            membro: 0,
            nome: "Sala".to_owned(),

            diritti: Diritti::Tutto,
        },
        Persona {
            membro: 4,
            nome: "Marco".to_owned(),

            diritti: Diritti::Tutto,
        },
    ];
    let mut servite = Servite::default();
    let mut di_marco = voce(1_099_511_627_777, 4);
    di_marco.sorgente = SorgenteSulFilo::File {
        gettone: Gettone([7; 16]),
        estensione: None,
        dimensione: 1,
        segmento: None,
    };
    servite.ospita_voce(di_marco).unwrap();
    assert_eq!(
        proprietario_di_chi_ospita(Some(1_099_511_627_777), &servite, &persone).as_deref(),
        Some("Marco")
    );
    // Una voce di questo PC (che `Servite` descrive con `di: 0`), una che
    // non c'è, e nessuna corrente: nessun proprietario.
    assert_eq!(
        proprietario_di_chi_ospita(Some(3), &servite, &persone),
        None
    );
    assert_eq!(proprietario_di_chi_ospita(None, &servite, &persone), None);
    assert_eq!(
        proprietario_di_chi_ospita(Some(ponte::UID_CALIBRAZIONE), &servite, &persone),
        None
    );
}

#[test]
fn i_proprietari_sono_le_voci_altrui_in_coda_col_nome_del_loro_pc() {
    let persone = vec![
        Persona {
            membro: 0,
            nome: "Sala".to_owned(),

            diritti: Diritti::Tutto,
        },
        Persona {
            membro: 4,
            nome: "Marco".to_owned(),

            diritti: Diritti::Tutto,
        },
    ];
    // Le voci 1 e 3 sono di altri, la 2 di questo PC; la 9 di un membro
    // che non c'è più non si nomina.
    let di = |uid: u64| match uid {
        1 => Some((-11, 0)),
        3 => Some((-13, 4)),
        9 => Some((-19, 7)),
        _ => None,
    };
    let p = proprietari(&[1, 2, 3, 9], &persone, di);
    let coppie: Vec<(i64, &str)> = p.iter().map(|x| (x.id, x.nome.as_str())).collect();
    assert_eq!(coppie, vec![(-11, "Sala"), (-13, "Marco")]);
}

/// Il corpo di una funzione di `filo` o dei suoi sottomoduli, senza le prove.
fn corpo_di(firma: &str) -> &'static str {
    let filo = concat!(
        include_str!("rete.rs"),
        include_str!("ospita.rs"),
        include_str!("membro.rs"),
        include_str!("../filo.rs"),
    );
    let filo = filo.split("\n#[cfg(test)]").next().unwrap_or(filo);
    let da = filo.find(firma).expect(firma);
    let resto = &filo[da..];
    &resto[..resto.find("\n    }\n").unwrap_or(resto.len())]
}

/// Blocca e Dimentica con la libreria occupata: il cambio vale in memoria
/// e nel trasporto anche se la rilettura non riesce, nell'ordine che il
/// commento sopra i due rami vuole (Fidati, poi `PariTolto`, poi
/// `Rete::pari`); e una rilettura non riuscita si dice e si ritenta.
#[test]
fn bloccare_e_dimenticare_non_dipendono_dalla_rilettura() {
    let comando = corpo_di("fn comando(&mut self");
    let blocca = &comando[comando.find("Richiesta::Blocca").expect("Blocca")..];
    let in_memoria = blocca.find("self.fidati.segna_bloccato(id, bloccato)");
    let tolto = blocca.find("Evento::PariTolto");
    let rete = blocca.find("self.ricarica_fidati()");
    assert!(
        in_memoria.is_some() && in_memoria < tolto && tolto < rete,
        "Blocca: {in_memoria:?} {tolto:?} {rete:?}"
    );
    let dimentica = &comando[comando.find("Richiesta::Dimentica").expect("Dimentica")..];
    let in_memoria = dimentica.find("self.fidati.togli(id)");
    let tolto = dimentica.find("Evento::PariTolto");
    let rete = dimentica.find("self.ricarica_fidati()");
    assert!(
        in_memoria.is_some() && in_memoria < tolto && tolto < rete,
        "Dimentica: {in_memoria:?} {tolto:?} {rete:?}"
    );
    let ricarica = corpo_di("fn ricarica_fidati(");
    assert!(
        ricarica.contains("self.fidati_da_rileggere = Some("),
        "una rilettura non riuscita si ritenta"
    );
    assert!(ricarica.contains("nota!("), "e si scrive nel diario");
    assert!(corpo_di("fn scadenze(").contains("self.rileggi_se_tocca(adesso)"));
    assert!(corpo_di("fn rileggi_se_tocca(").contains(".fidati_da_rileggere"));
    assert!(corpo_di("fn attesa(").contains("self.fidati_da_rileggere"));
    // E la rete non parte con dei fidati mai letti.
    let accendi = corpo_di("fn accendi(");
    let guardia = accendi.find("if !self.fidati_letti").expect("la guardia");
    let avvia = accendi.find("Rete::avvia(").expect("l'avvio");
    assert!(guardia < avvia);
}

/// Chi ospita libera le copertine delle voci dei membri che escono dalla
/// coda (il campanello), di chi esce, e delle aggiunte rifiutate o rimaste
/// fuori; chi segue toglie dalle «chieste» i gettoni liberati, così una
/// voce che torna richiede la sua copertina.
#[test]
fn le_copertine_delle_voci_uscite_si_liberano_anche_da_chi_ospita() {
    for firma in [
        "fn campanello(",
        "fn membro_uscito(",
        "fn togli_l_aggiunta(",
    ] {
        assert!(
            corpo_di(firma).contains("self.dimentica_le_copertine("),
            "{firma}"
        );
    }
    assert!(corpo_di("fn specchia(").contains("dal.chieste.remove("));
}

/// L'uscita dal lettore finisce sempre con `Uscito`, anche se il lettore
/// cade in panico mentre rimette la coda di prima.
#[test]
fn l_uscita_dal_lettore_arriva_a_uscito_anche_dopo_un_panico() {
    let esci = corpo_di("fn esci_dal_lettore(");
    let sorvegliata = esci
        .find("crate::stato::sorvegliato(\"rymembra-insieme\", || ponte::esci(&self.app));")
        .expect("ponte::esci sorvegliata");
    let uscito = esci.find("self.nutri(Evento::Uscito)").expect("Uscito");
    assert!(sorvegliata < uscito);
}

/// Alla fine della sessione le copertine in memoria se ne vanno sotto il
/// lucchetto, e quelle su file (che le schede del sistema aprono: `su_file`)
/// subito dopo, **a lucchetto lasciato**: l'handler di `rymembra-cover` lo
/// prende sul filo della finestra, e un disco lento che toglie fino a 64 MiB
/// di file non deve tenerlo fermo (S12-4, la regola di `copertina_su_file`).
/// Chi ne sta scrivendo una proprio allora non trova più il suo gettone e la
/// toglie da sé; le copertine di una sessione nuova le mette in memoria questo
/// stesso filo, quindi non arrivano prima che i file vecchi siano tolti.
#[test]
fn l_uscita_dal_lettore_toglie_le_copertine_su_file_a_lucchetto_lasciato() {
    // Senza spazi: conta il codice, non come rustfmt lo va a capo.
    let esci: String = corpo_di("fn esci_dal_lettore(")
        .split_whitespace()
        .collect();
    // Il lucchetto si prende e si lascia nella stessa istruzione che svuota la
    // memoria: nessuna guardia con un nome che viva fino ai file.
    let memoria = esci
        .find("self.comune.copertine.lock().unwrap_or_else(PoisonError::into_inner).svuota();")
        .expect("la memoria si svuota in un'istruzione sola, che lascia subito il lucchetto");
    assert_eq!(
        esci.matches("copertine.lock()").count(),
        1,
        "il lucchetto delle copertine si prende una volta sola"
    );
    let su_file = esci
        .find("su_file::svuota(&cache);")
        .expect("la cartella riservata");
    assert!(memoria < su_file, "prima la memoria, poi i file");
    // E la cache è quella delle copertine lontane, non un'altra cartella.
    assert!(
        esci.contains("crate::lontano::sfoglia::cartella_copertine(&self.app)"),
        "la cartella è quella della cache delle copertine lontane"
    );
}

#[test]
fn un_aggiunta_del_membro_a_coda_piena_risponde_coda_piena() {
    let a = UID_DEI_MEMBRI + 1;
    let b = UID_DEI_MEMBRI + 2;
    let voci = [(a, -5), (b, -6)];
    let piena = Some("insieme.codaPiena".to_owned());
    // Coda piena: niente dentro, niente «vai» (direbbe «superato»), il
    // codice al membro e tutte e due da dimenticare.
    let mut vai = Vec::new();
    let esito = esito_dell_aggiunta(&voci, 0, Ok(()), Some(a), |uid| {
        vai.push(uid);
        None
    });
    assert_eq!(esito, (piena.clone(), vec![a, b]));
    assert!(vai.is_empty(), "nessun «vai» su una voce rimasta fuori");
    // Metà dentro: la prima suona, la seconda resta fuori, e il membro lo
    // sa lo stesso.
    let esito = esito_dell_aggiunta(&voci, 1, Ok(()), Some(a), |uid| {
        vai.push(uid);
        None
    });
    assert_eq!(esito, (piena, vec![b]));
    assert_eq!(vai, vec![a]);
    // Tutte dentro: l'esito è quello del «vai», o niente.
    let esito = esito_dell_aggiunta(&voci, 2, Ok(()), Some(a), |_| {
        Some("insieme.superato".to_owned())
    });
    assert_eq!(esito, (Some("insieme.superato".to_owned()), vec![]));
    assert_eq!(
        esito_dell_aggiunta(&voci, 2, Ok(()), None, |_| unreachable!()),
        (None, vec![])
    );
    // Un errore dopo l'accoda (l'apertura della prima, a coda vuota): le
    // voci entrate restano, si dimenticano solo le altre.
    let esito = esito_dell_aggiunta(
        &voci,
        1,
        Err("insieme.irraggiungibile".to_owned()),
        Some(a),
        |_| unreachable!(),
    );
    assert_eq!(esito, (Some("insieme.irraggiungibile".to_owned()), vec![b]));
}

#[test]
fn solo_i_codici_della_sessione_viaggiano_nell_esito() {
    assert_eq!(
        codice_sul_filo("insieme.gestoNonDisponibile"),
        "insieme.gestoNonDisponibile"
    );
    assert_eq!(codice_sul_filo("db.locked"), "insieme.rifiutato");
    assert_eq!(codice_sul_filo("internal.aborted"), "insieme.rifiutato");
}

#[test]
fn la_vetrina_mette_le_scadenze_sull_orologio_di_parete() {
    let mut s = Situazione::default();
    (s, _) = fasi::passo(s, Evento::Acceso, 0);
    (s, _) = fasi::passo(
        s,
        Evento::Aperta {
            id: IdConnessione(3),
            connessione: Connessione {
                chiave: ChiavePubblica([4; 32]),
                nome: "PC di Marco".to_owned(),
                dichiarato: "Marco".to_owned(),
                ospita: true,
                in_entrata: false,
                pari: Some(4),
            },
        },
        0,
    );
    (s, _) = fasi::passo(
        s,
        Evento::Ricevuto {
            id: IdConnessione(3),
            messaggio: Messaggio::Invito {
                invito: 1,
                scade_fra_ms: 60_000,
            },
        },
        1_000,
    );
    let impostazioni = rymembra_app::insieme::Impostazioni {
        attivo: true,
        ..Default::default()
    };
    let fidati = fidati();
    let vicinato = Vicinato::default();
    let v = vetrina(&Parti {
        s: &s,
        impostazioni: &impostazioni,
        nome: "Io",
        fidati: &fidati,
        vicinato: &vicinato,
        aggancio: None,
        calibrazione: false,
        proprietari: &[],
        indirizzi_di_qui: &[],
        adesso_ms: 1_700_000_000_000,
        ora: 11_000,
    });
    assert_eq!(v.fase, FaseIpc::Libera);
    assert_eq!(v.inviti.len(), 1);
    assert_eq!(v.inviti[0].scade_ms, 1_700_000_000_000 + 50_000);
    assert_eq!(v.inviti[0].da, "PC di Marco");
    assert_eq!(v.inviti[0].pari, 4);
    assert!(v.fidati[0].presente && v.fidati[0].ospita && !v.fidati[0].in_sessione);
    assert!(v.sincronia.is_none());
}

#[test]
fn la_vetrina_arrotonda_l_errore_al_decimo_di_millisecondo() {
    let s = Situazione::default();
    let impostazioni = rymembra_app::insieme::Impostazioni::default();
    let fidati = Fidati::default();
    let vicinato = Vicinato::default();
    let v = vetrina(&Parti {
        s: &s,
        impostazioni: &impostazioni,
        nome: "Io",
        fidati: &fidati,
        vicinato: &vicinato,
        calibrazione: false,
        proprietari: &[],
        indirizzi_di_qui: &[],
        aggancio: Some(Aggancio {
            agganciato: true,
            errore_ns: Some(1_234_567),
            incertezza_ns: Some(260_000),
            rete_lenta: false,
        }),
        adesso_ms: 0,
        ora: 0,
    });
    let sincronia = v.sincronia.unwrap();
    assert_eq!(sincronia.errore_ms, Some(1.2));
    assert_eq!(sincronia.incertezza_ms, Some(0.3));
}

#[test]
fn i_gesti_in_fila_di_un_membro_abbassato_o_allontanato_si_buttano() {
    let esecutore = corpo_di("fn avvia_l_esecutore(");
    let controllo = esecutore.find("ancora_concesso(");
    let esegue = esecutore.find("esegui(&app, incarico.lavoro)");
    assert!(
        controllo.is_some() && controllo < esegue,
        "l'esecutore non rilegge i diritti: {controllo:?} {esegue:?}"
    );
}

#[test]
fn associare_non_dipende_dalla_rilettura() {
    // Reperto R26-5, sul modello di `bloccare_e_dimenticare_…`: il PC nuovo
    // va fra i fidati in memoria prima della rilettura, e una scrittura non
    // riuscita si ritenta, con la chiave che resta fidata per la rete.
    let salvata = corpo_di("fn salvata(");
    let in_memoria = salvata.find("self.fidati.aggiungi(");
    let rilettura = salvata.find("self.ricarica_fidati()");
    assert!(
        in_memoria.is_some() && in_memoria < rilettura,
        "{in_memoria:?} {rilettura:?}"
    );
    assert!(corpo_di("fn associato(").contains("self.da_salvare.push("));
    assert!(corpo_di("fn rileggi_se_tocca(").contains("self.salva_le_associazioni()"));
    assert!(corpo_di("fn ricarica_fidati(").contains("self.da_salvare.iter()"));
}

#[test]
fn il_nome_dichiarato_passa_dalla_stessa_ripulitura_della_libreria() {
    assert!(corpo_di("pub(super) fn dalla_rete(").contains("ripulisci_nome(&nome)"));
}

#[test]
fn chi_ospita_vede_il_nome_scelto_da_lui() {
    use crate::insieme::fasi::{MembroDiQui, Ospitata};
    let mut s = Situazione::default();
    (s, _) = fasi::passo(s, Evento::Acceso, 0);
    (s, _) = fasi::passo(
        s,
        Evento::Aperta {
            id: IdConnessione(5),
            connessione: Connessione {
                chiave: ChiavePubblica([5; 32]),
                nome: "Portatile di Anna".to_owned(),
                dichiarato: "Fisso di Marco".to_owned(),
                ospita: false,
                in_entrata: true,
                pari: Some(5),
            },
        },
        0,
    );
    s.fase = Fase::Ospita(Ospitata {
        porta: 47_811,
        membri: vec![MembroDiQui {
            membro: 1,
            conn: IdConnessione(5),
            secchiello: crate::insieme::gesti::Secchiello::default(),
            diritti: rymembra_insieme::messaggi::Diritti::Tutto,
        }],
        prossimo: 2,
        inviti: Vec::new(),
        richieste: Vec::new(),
    });
    let impostazioni = rymembra_app::insieme::Impostazioni::default();
    let fidati = fidati();
    let vicinato = Vicinato::default();
    let v = vetrina(&Parti {
        s: &s,
        impostazioni: &impostazioni,
        nome: "Io",
        fidati: &fidati,
        vicinato: &vicinato,
        aggancio: None,
        calibrazione: false,
        proprietari: &[],
        indirizzi_di_qui: &[],
        adesso_ms: 0,
        ora: 0,
    });
    let persone = v.sessione.expect("la sessione").persone;
    assert_eq!(persone[1].nome, "Portatile di Anna");
    assert_eq!(persone[1].dichiarato.as_deref(), Some("Fisso di Marco"));
    assert_eq!(persone[0].dichiarato, None, "chi ospita è questo PC");
}

#[test]
fn un_gesto_in_fila_si_rilegge_coi_diritti_di_adesso() {
    use rymembra_insieme::messaggi::{Azione, Diritti};
    // Reperto R26-4, decisione D-108: un `Pausa` del membro 2 rimasto in fila
    // mentre chi ospita lo porta ad «Ascolta», e uno del membro 3 intanto
    // allontanato.
    let vivi: HashMap<u32, Diritti> = HashMap::from([(2, Diritti::Ascolta), (4, Diritti::Comanda)]);
    let pausa = Lavoro::Azione(Azione::Pausa);
    assert_eq!(
        ancora_concesso(2, &pausa, &vivi).as_deref(),
        Some("insieme.nonConcesso")
    );
    assert_eq!(
        ancora_concesso(3, &pausa, &vivi).as_deref(),
        Some("insieme.rifiutato")
    );
    assert_eq!(
        ancora_concesso(4, &pausa, &vivi),
        None,
        "«Comanda» la pausa la fa"
    );
    let accoda = Lavoro::Accoda {
        voci: vec![DaAccodare::DelMembro(1, -1)],
        dopo: false,
        suona: false,
        chiave: ChiavePubblica([7; 32]),
    };
    assert_eq!(
        ancora_concesso(4, &accoda, &vivi).as_deref(),
        Some("insieme.nonConcesso"),
        "ma non la coda"
    );
    // Le voci di chi esce le toglie chi ospita: sempre.
    assert_eq!(ancora_concesso(3, &Lavoro::Togli(vec![1]), &vivi), None);
}

fn scheda_di_prova(titolo: &str) -> ponte::SchedaVoce {
    ponte::SchedaVoce {
        titolo: titolo.to_owned(),
        artista: "Interprete".to_owned(),
        album: "Album".to_owned(),
        durata_ms: 200_000,
        numero: Some(1),
        anno: None,
        copertina: None,
        replaygain_db: None,
        picco: None,
    }
}

/// Il telefono che segue sceglie una cartella del PC che ospita: un'aggiunta
/// fatta solo di brani di chi ospita parte lo stesso, nell'ordine, anche
/// mescolata ai brani suoi; quelli riconosciuti per un altro host no.
#[test]
fn un_aggiunta_coi_brani_di_chi_ospita_parte_anche_senza_voci_proprie() {
    let di_chi_ospita = |riga| ponte::DaAggiungere::DiChiOspita {
        riga,
        scheda: scheda_di_prova("di chi ospita"),
    };
    let mio = ponte::DaAggiungere::Mio(ponte::BranoDiQuesto {
        track_id: 5,
        scheda: scheda_di_prova("mio"),
        file: None,
        riferimento: Some("catalogo:1".to_owned()),
        copertina: None,
    });
    let riga_di = |pezzo: &Pezzo| match pezzo {
        Pezzo::DiChiOspita(voce) => match voce.sorgente {
            SorgenteSulFilo::DiChiOspita { riga } => Some(riga),
            _ => None,
        },
        Pezzo::Propria(_) => None,
    };
    let mut uid = 0;
    let (pezzi, fuori) = pezzi_dell_aggiunta(
        vec![di_chi_ospita(77), di_chi_ospita(80)],
        true,
        &mut uid,
        |_, _| unreachable!("nessun brano proprio da servire"),
    );
    assert_eq!(fuori, 0);
    assert_eq!(
        pezzi.iter().map(riga_di).collect::<Vec<_>>(),
        vec![Some(77), Some(80)]
    );
    let (pezzi, fuori) = pezzi_dell_aggiunta(
        vec![di_chi_ospita(77), mio.clone(), di_chi_ospita(80)],
        true,
        &mut uid,
        |_, _| true,
    );
    assert_eq!(fuori, 0);
    assert!(
        matches!(pezzi.get(1), Some(Pezzo::Propria(4))),
        "il proprio al suo posto"
    );
    assert_eq!(
        pezzi.iter().map(riga_di).collect::<Vec<_>>(),
        vec![Some(77), None, Some(80)]
    );
    // Riconosciuti per un host che non è più quello: i loro id sono dell'altro.
    let (pezzi, fuori) = pezzi_dell_aggiunta(
        vec![di_chi_ospita(77), mio, di_chi_ospita(80)],
        false,
        &mut uid,
        |_, _| true,
    );
    assert_eq!(fuori, 2);
    assert!(matches!(pezzi.as_slice(), [Pezzo::Propria(_)]));
}

/// La voce che il membro manda per un brano di chi ospita sta nei tetti del
/// filo anche con un titolo lunghissimo, e chi ospita la capisce.
#[test]
fn la_voce_di_un_brano_di_chi_ospita_sta_nei_tetti_del_filo() {
    let voce = voce_di_chi_ospita(1, 77, &scheda_di_prova(&"x".repeat(5_000)));
    assert_eq!(voce.copertina, None);
    assert_eq!(voce.copia, None);
    let comando = Messaggio::Comando {
        id: 1,
        azione: Azione::Aggiungi {
            voci: vec![voce],
            dove: Dove::Dopo,
            suona: true,
        },
    };
    assert_eq!(comando.valida(), Ok(()));
    let Messaggio::Comando { azione, .. } = comando else {
        unreachable!();
    };
    assert!(azione.conosciuta());
}

/// Chi ospita: le voci del membro prendono la maniglia, quelle che il
/// registro non ha preso si saltano, i brani di qui restano al loro posto. Un
/// `Aggiungi` fatto solo di brani di qui non è vuoto.
#[test]
fn i_brani_di_qui_di_un_membro_restano_al_loro_posto() {
    let voci = con_le_maniglie(
        vec![
            DaAccodare::DiQui(5),
            DaAccodare::DelMembro(101, 0),
            DaAccodare::DelMembro(102, 0),
            DaAccodare::DiQui(6),
        ],
        |uid| (uid == 101).then_some(-1),
    );
    assert_eq!(
        voci,
        vec![
            DaAccodare::DiQui(5),
            DaAccodare::DelMembro(101, -1),
            DaAccodare::DiQui(6),
        ]
    );
    assert_eq!(
        con_le_maniglie(vec![DaAccodare::DiQui(5)], |_| None),
        vec![DaAccodare::DiQui(5)]
    );
}

/// L'esecutore: i brani di qui diventano voci tutti in una volta e tornano al
/// loro posto, quelli che non entrano si saltano; senza brani di qui il
/// database non si tocca; il «no» per un membro che non può passa così com'è.
#[test]
fn l_esecutore_apre_i_brani_di_qui_e_li_rimette_in_fila() {
    let voci = [
        DaAccodare::DiQui(5),
        DaAccodare::DelMembro(101, -1),
        DaAccodare::DiQui(6),
        DaAccodare::DiQui(7),
    ];
    let risolte = risolvi(&voci, |righe| {
        assert_eq!(righe, [5, 6, 7]);
        Ok(vec![Some((1, -10)), None, Some((2, -11))])
    })
    .expect("aperte");
    assert_eq!(
        risolte,
        vec![(1, -10, false), (101, -1, true), (2, -11, false)]
    );
    assert_eq!(
        risolvi(&[DaAccodare::DelMembro(101, -1)], |_| unreachable!()).expect("del membro"),
        vec![(101, -1, true)]
    );
    let errore = risolvi(&voci, |_| Err(AppError::new(ErrorCode::InsiemeBraniAltrui)))
        .expect_err("un membro che non può");
    assert_eq!(errore.code().kind(), ErrorCodeKind::InsiemeBraniAltrui);
    // E il codice arriva al membro: è della sessione.
    assert_eq!(
        codice_sul_filo("insieme.braniAltrui"),
        "insieme.braniAltrui"
    );
}
