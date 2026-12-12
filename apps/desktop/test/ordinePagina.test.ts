/**
 * Ordinare e filtrare i brani di una pagina: l'ordine della playlist non cambia.
 */
import { test } from "node:test";
import assert from "node:assert/strict";

import type { Brano } from "../src/ipc";
import { filtraBrani, ordinaBrani } from "../src/ordinePagina";

const brano = (id: number, title: string, artist: string, album: string, trackNumber = 1) =>
  ({ id, title, artist, album, trackNumber, discNumber: 1 }) as Brano;
const brani = [
  brano(3, "Zebra", "Beach House", "Teen Dream", 2),
  brano(1, "àlba", "Björk", "Post"),
  brano(2, "Myth", "Beach House", "Teen Dream", 1),
];

test("«Personalizzato» e la frase vuota lasciano l'elenco com'è, lo stesso oggetto", () => {
  assert.equal(ordinaBrani(brani, "personalizzato"), brani);
  assert.equal(filtraBrani(brani, "  "), brani);
});

test("gli ordini della pagina", () => {
  const id = (elenco: readonly Brano[]) => elenco.map((b) => b.id);
  assert.deepEqual(id(ordinaBrani(brani, "titolo")), [1, 2, 3]);
  assert.deepEqual(id(ordinaBrani(brani, "artista")), [2, 3, 1]);
  assert.deepEqual(id(ordinaBrani(brani, "album")), [1, 2, 3]);
  assert.deepEqual(id(ordinaBrani(brani, "aggiunti")), [3, 2, 1]);
  assert.deepEqual(id(brani), [3, 1, 2], "l'elenco della playlist non si tocca");
});

test("il filtro guarda titolo, artista e album, senza accenti né maiuscole", () => {
  assert.deepEqual(filtraBrani(brani, "ALBA").map((b) => b.id), [1]);
  assert.deepEqual(filtraBrani(brani, "bjork").map((b) => b.id), [1]);
  assert.deepEqual(filtraBrani(brani, "teen").map((b) => b.id), [3, 2]);
});
