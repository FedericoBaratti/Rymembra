/**
 * Le parti della coda (`src/partiCoda.ts`): in che parte sta una riga, e quale
 * riga porta il titolo della sua parte.
 */
import { test } from "node:test";
import assert from "node:assert/strict";

import { NESSUNA_PARTE, eUnConsigliato, parteDellaRiga, sezioneDellaRiga } from "../src/partiCoda";
import type { PartiDellaCoda } from "../src/ipc";

const parti = (p: Partial<PartiDellaCoda>): PartiDellaCoda => ({ ...NESSUNA_PARTE, ...p });

test("le righe dopo il corrente: prima la fila dell'utente, poi il contesto", () => {
  const p = parti({ inCoda: 2 });
  // [0 ascoltato] [1 corrente] [2 3 in coda] [4 5 prossimi]
  assert.deepEqual(
    [0, 1, 2, 3, 4, 5].map((i) => parteDellaRiga(i, 1, p)),
    ["ascoltato", "corrente", "inCoda", "inCoda", "prossimo", "prossimo"],
  );
  assert.deepEqual(
    [0, 1, 2, 3, 4, 5].map((i) => sezioneDellaRiga(i, 1, p)),
    [null, "corrente", "inCoda", null, "prossimi", null],
  );
});

test("senza niente in coda il contesto comincia subito dopo il corrente", () => {
  assert.deepEqual(
    [0, 1, 2].map((i) => sezioneDellaRiga(i, 0, NESSUNA_PARTE)),
    ["corrente", "prossimi", null],
  );
});

test("le scelte dell'autoplay hanno il loro titolo, anche subito dopo la fila", () => {
  // [0 corrente] [1 in coda] [2 contesto] [3 4 autoplay]
  const p = parti({ inCoda: 1, autoplay: [3, 4] });
  assert.deepEqual(
    [0, 1, 2, 3, 4].map((i) => sezioneDellaRiga(i, 0, p)),
    ["corrente", "inCoda", "prossimi", "autoplay", null],
  );
  // Finito il contesto, l'autoplay prende il posto di «Prossimi da».
  const finito = parti({ autoplay: [1] });
  assert.equal(sezioneDellaRiga(1, 0, finito), "autoplay");
});

test("senza un corrente non ci sono parti", () => {
  assert.equal(sezioneDellaRiga(0, null, parti({ inCoda: 3 })), null);
  assert.equal(parteDellaRiga(0, null, parti({ inCoda: 3 })), "prossimo");
});

test("i proposti di Smart Shuffle si riconoscono dalla posizione", () => {
  const p = parti({ consigliati: [4, 8] });
  assert.equal(eUnConsigliato(4, p), true);
  assert.equal(eUnConsigliato(5, p), false);
});
