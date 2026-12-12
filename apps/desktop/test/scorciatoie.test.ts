import { test } from "node:test";
import assert from "node:assert/strict";

import { doveApre } from "../src/scorciatoie.ts";

test("«Cerca», una playlist e un artista: le voci che scrive Rymembra", () => {
  assert.deepEqual(doveApre("cerca"), { tipo: "cerca" });
  assert.deepEqual(doveApre("playlist:12"), {
    tipo: "contesto",
    contesto: { tipo: "playlist", chiave: "12", ultimoMs: 0, titolo: null, sottotitolo: null, copertina: null },
  });
  // Il nome di un artista può contenere i due punti: conta solo il primo.
  const artista = doveApre("artista:AC:DC");
  assert.equal(artista?.tipo, "contesto");
  assert.equal(artista?.tipo === "contesto" ? artista.contesto.chiave : "", "AC:DC");
});

test("tutto il resto non porta da nessuna parte", () => {
  for (const voce of ["", "cerca:x", ":12", "playlist:", "playlist:abc", "playlist:-3", "playlist:0", "album:k|a", "preferiti:", "artista:"]) {
    assert.equal(doveApre(voce), null, voce);
  }
});
