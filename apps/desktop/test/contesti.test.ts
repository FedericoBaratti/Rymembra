/**
 * Da quale contesto parte la musica: le pagine che lo sono, e quelle che no.
 */
import { test } from "node:test";
import assert from "node:assert/strict";

import { contestoDellaPagina } from "../src/contesti";
import type { Album, Artista, Playlist } from "../src/ipc";

test("album, playlist, artista, genere e preferiti sono contesti", () => {
  const album = { albumKey: "joni|blue" } as Album;
  const playlist = { id: 7 } as Playlist;
  const artista = { name: "Björk" } as Artista;
  assert.deepEqual(contestoDellaPagina({ tipo: "album", album }), { tipo: "album", chiave: "joni|blue" });
  assert.deepEqual(contestoDellaPagina({ tipo: "playlist", playlist }), { tipo: "playlist", chiave: "7" });
  assert.deepEqual(contestoDellaPagina({ tipo: "artista", artista }), { tipo: "artista", chiave: "Björk" });
  assert.deepEqual(
    contestoDellaPagina({ tipo: "genere", genere: { nome: "Jazz", brani: 3, copertina: null } }),
    { tipo: "genere", chiave: "Jazz" },
  );
  assert.deepEqual(contestoDellaPagina({ tipo: "libreria", vista: "preferiti" }), {
    tipo: "preferiti",
    chiave: "",
  });
});

test("tutti i Brani, la ricerca e la Home non sono un contesto", () => {
  assert.equal(contestoDellaPagina({ tipo: "libreria", vista: "brani" }), null);
  assert.equal(contestoDellaPagina({ tipo: "ricerca" }), null);
  assert.equal(contestoDellaPagina({ tipo: "home" }), null);
});
