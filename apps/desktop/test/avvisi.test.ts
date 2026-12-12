/**
 * La riga degli avvisi: uno alla volta, il più nuovo, e per quanto
 * (`src/avvisi.ts`). Le regole sono funzioni pure su un archivio: qui si
 * provano senza disegnare niente.
 */
import { test } from "node:test";
import assert from "node:assert/strict";

import { creaArchivio } from "../src/archivio";
import {
  DURATA_BREVE,
  DURATA_CON_GESTO,
  DURATA_ERRORE,
  ERRORI_RICORDATI,
  NESSUN_AVVISO,
  NESSUN_RECENTE,
  conErrore,
  conSilenziVisti,
  durataDi,
  inCima,
  iscrivi,
  silenzia,
  silenziDaVedere,
  superate,
  turnoDi,
  type StatoAvvisi,
} from "../src/avvisi";

const riga = () => creaArchivio<StatoAvvisi>(NESSUN_AVVISO);

test("quanto resta: tre secondi, cinque con un tasto, sei un errore, finché dura uno stato", () => {
  assert.equal(DURATA_BREVE, 3_000);
  assert.equal(DURATA_CON_GESTO, 5_000);
  assert.equal(DURATA_ERRORE, 6_000);
  assert.equal(durataDi({ tono: "fatto" }), DURATA_BREVE);
  assert.equal(durataDi({ tono: "neutro" }), DURATA_BREVE);
  assert.equal(durataDi({ tono: "fatto", conGesto: true }), DURATA_CON_GESTO);
  assert.equal(durataDi({ tono: "errore" }), DURATA_ERRORE);
  // Un errore col suo rimedio resta: sparire prima del gesto nasconderebbe il rimedio.
  assert.equal(durataDi({ tono: "errore", conGesto: true }), null);
  assert.equal(durataDi({ tono: "fatto", resta: true }), null);
});

test("la conferma nuova prende il posto della vecchia", () => {
  const r = riga();
  iscrivi("notizia", 1, false, r);
  iscrivi("coda", 7, false, r);
  assert.equal(inCima(r.leggi()), "coda");
  assert.deepEqual(superate(r.leggi()), ["notizia"]);
  assert.equal(turnoDi(r.leggi(), "notizia"), "superato");
  // Lo stesso testo una seconda volta è un avviso nuovo: torna in cima.
  iscrivi("notizia", 2, false, r);
  assert.equal(inCima(r.leggi()), "notizia");
});

test("uno stato coperto da una conferma aspetta, e torna quando lei se ne va", () => {
  const r = riga();
  iscrivi("database", 0, true, r);
  const via = iscrivi("notizia", 1, false, r);
  assert.equal(inCima(r.leggi()), "notizia");
  assert.equal(turnoDi(r.leggi(), "database"), "attesa");
  assert.deepEqual(superate(r.leggi()), []);
  via();
  assert.equal(inCima(r.leggi()), "database");
});

test("uno stato scorso via esce dalla riga, resta da vedere in Attività, e poi non accende più il punto", () => {
  const r = riga();
  iscrivi("conto:a", 0, true, r);
  silenzia("conto:a", r);
  assert.equal(inCima(r.leggi()), null);
  assert.equal(silenziDaVedere(r.leggi()), true);
  r.scrivi(conSilenziVisti);
  assert.equal(silenziDaVedere(r.leggi()), false);
  // Uno scorso via dopo riaccende il punto.
  iscrivi("database", 0, true, r);
  silenzia("database", r);
  assert.equal(silenziDaVedere(r.leggi()), true);
});

test("uno stato scorso via che va e viene resta fuori, e non scavalca chi è arrivato intanto", () => {
  // La lettura interrotta di un dispositivo che esce dalla rete e ci rientra:
  // il componente si smonta e si rimonta con la stessa volta.
  const r = riga();
  const via = iscrivi("specchio:pc", 0, true, r);
  silenzia("specchio:pc", r);
  via();
  iscrivi("coda", 3, false, r);
  iscrivi("specchio:pc", 0, true, r);
  assert.equal(inCima(r.leggi()), "coda", "lo stato tornato non manda via «Annulla»");
  assert.deepEqual(superate(r.leggi()), []);
  assert.equal(turnoDi(r.leggi(), "specchio:pc"), "attesa");
  // Una volta nuova della stessa cosa invece si fa vedere.
  iscrivi("specchio:pc", 1, true, r);
  assert.equal(inCima(r.leggi()), "specchio:pc");
});

test("uno stato non scorso via che torna con la stessa volta riprende il suo posto", () => {
  const r = riga();
  const via = iscrivi("audio", "perso", true, r);
  iscrivi("notizia", 1, false, r);
  via();
  iscrivi("audio", "perso", true, r);
  assert.equal(inCima(r.leggi()), "notizia", "la conferma arrivata dopo resta in vista");
});

test("una conferma chiusa che torna con lo stesso numero è una conferma nuova", () => {
  // «Libreria letta», «Importazioni finite»: chi le manda ricomincia da uno
  // dopo averle chiuse, e la seconda non deve passare per la prima.
  const r = riga();
  const via = iscrivi("specchio-letta", 1, false, r);
  via();
  iscrivi("coda", 4, false, r);
  iscrivi("specchio-letta", 1, false, r);
  assert.equal(inCima(r.leggi()), "specchio-letta");
  assert.deepEqual(superate(r.leggi()), ["coda"]);
});

test("la pulizia di una volta vecchia non porta via la nuova", () => {
  const r = riga();
  const vecchia = iscrivi("notizia", 1, false, r);
  iscrivi("notizia", 2, false, r);
  vecchia();
  assert.equal(inCima(r.leggi()), "notizia");
});

test("gli errori di poco fa: in testa, senza copie dello stesso, gli ultimi dieci", () => {
  let recenti = NESSUN_RECENTE;
  recenti = conErrore(recenti, { id: 1, testo: "A", dettaglio: null, quando: 10 });
  recenti = conErrore(recenti, { id: 2, testo: "A", dettaglio: null, quando: 20 });
  assert.equal(recenti.errori.length, 1, "lo stesso guasto ridetto non si ripete");
  assert.equal(recenti.errori[0]?.quando, 20);
  assert.equal(recenti.nonVisti, 1);
  for (let i = 0; i < ERRORI_RICORDATI + 5; i += 1) {
    recenti = conErrore(recenti, { id: 10 + i, testo: `E${i}`, dettaglio: null, quando: 100 + i });
  }
  assert.equal(recenti.errori.length, ERRORI_RICORDATI);
  assert.equal(recenti.errori[0]?.testo, `E${ERRORI_RICORDATI + 4}`);
});
