/**
 * Le schede del telefono: quale si accende per una pagina, da dove riparte, e
 * dove porta Indietro quando la scala comune non ha più niente da chiudere.
 */
import { test } from "node:test";
import assert from "node:assert/strict";

import type { Album, Artista, Playlist } from "../src/ipc";
import { paginaCorrente } from "../src/pagina";
import {
  VISTE_LIBRERIA,
  eDellaLibreria,
  passoIndietroTelefono,
  radiceDellaScheda,
  schedaDi,
} from "../src/schedeTelefono";

const album = { albumKey: "a" } as Album;
const artista = { name: "x" } as Artista;
const playlist = { id: 1 } as Playlist;

test("un album resta nella scheda da cui lo si è aperto", () => {
  assert.equal(schedaDi({ tipo: "album", album }, "home"), "home");
  assert.equal(schedaDi({ tipo: "album", album }, "album"), "libreria");
  assert.equal(schedaDi({ tipo: "album", album }, "cerca"), "cerca");
  assert.equal(schedaDi({ tipo: "artista", artista }, "artisti"), "libreria");
  assert.equal(schedaDi({ tipo: "playlist", playlist }, "playlist"), "libreria");
  assert.equal(schedaDi({ tipo: "playlist", playlist }, "raccolta"), "libreria");
});

test("ricerca, Esplora e il campo vuoto sono tutti di Cerca", () => {
  assert.equal(schedaDi({ tipo: "ricerca" }, "home"), "cerca");
  assert.equal(schedaDi({ tipo: "cerca" }, "cerca"), "cerca");
  assert.equal(schedaDi({ tipo: "esplora" }, "esplora"), "cerca");
});

test("le pagine del pannello lasciano accesa la scheda da cui lo si è aperto", () => {
  assert.equal(schedaDi({ tipo: "impostazioni" }, "impostazioni"), "home");
  assert.equal(schedaDi({ tipo: "impostazioni" }, "impostazioni", "raccolta"), "libreria");
  assert.equal(schedaDi({ tipo: "importazioni" }, "importazioni", "esplora"), "cerca");
  assert.equal(schedaDi({ tipo: "cronologia" }, "cronologia", "home"), "home");
});

test("la pagina di una vista del telefono", () => {
  const base = { cercando: false, playlist: null, album: null, artista: null };
  assert.deepEqual(paginaCorrente({ ...base, vista: "cronologia" }), { tipo: "cronologia" });
  assert.deepEqual(paginaCorrente({ ...base, vista: "raccolta" }), {
    tipo: "libreria",
    vista: "raccolta",
  });
  // Di servizio: la casella della libreria non la copre, e un album aperto
  // prima resta sotto.
  assert.deepEqual(paginaCorrente({ ...base, vista: "impostazioni", cercando: true }), {
    tipo: "impostazioni",
  });
  assert.deepEqual(paginaCorrente({ ...base, vista: "cerca" }), { tipo: "cerca" });
  assert.deepEqual(paginaCorrente({ ...base, vista: "playlist" }), {
    tipo: "libreria",
    vista: "playlist",
  });
  // Scrivere nel campo di Cerca dà i risultati; un album aperto da lì gli sta sopra.
  assert.deepEqual(paginaCorrente({ ...base, vista: "cerca", cercando: true }), {
    tipo: "ricerca",
  });
  assert.equal(paginaCorrente({ ...base, vista: "cerca", album }).tipo, "album");
});

test("la Libreria riparte dalla lista unica, Cerca dall'ultimo segmento", () => {
  assert.equal(radiceDellaScheda("libreria", "cerca"), "raccolta");
  assert.equal(radiceDellaScheda("cerca", "esplora"), "esplora");
  assert.equal(radiceDellaScheda("home", "cerca"), "home");
});

test("le viste della Libreria sono sue, e solo loro", () => {
  assert.equal(VISTE_LIBRERIA[0], "raccolta");
  for (const v of VISTE_LIBRERIA) assert.ok(eDellaLibreria(v));
  assert.ok(!eDellaLibreria("home"));
  assert.ok(!eDellaLibreria("cerca"));
  assert.ok(!eDellaLibreria("impostazioni"));
  assert.ok(!eDellaLibreria("cronologia"));
});

test("Indietro risale nella scheda, poi alla Home, poi esce", () => {
  const passo = (vista: Parameters<typeof passoIndietroTelefono>[0]["vista"], extra = {}) =>
    passoIndietroTelefono({ vista, playlistAperta: false, dentroLaSezione: false, ...extra });
  assert.equal(passo("brani", { playlistAperta: true }), "playlist");
  assert.equal(passo("raccolta", { cartellaAperta: true }), "cartella");
  assert.equal(passo("impostazioni", { dentroLaSezione: true }), "sezioni");
  // Aperta dal pannello, la sezione torna dove si era aperto il pannello, non
  // all'elenco delle sezioni.
  assert.deepEqual(
    passo("impostazioni", { dentroLaSezione: true, sezioneDaFuori: true, rientro: "raccolta" }),
    { vai: "raccolta" },
  );
  assert.deepEqual(passo("impostazioni"), { vai: "home" });
  assert.deepEqual(passo("importazioni", { rientro: "esplora" }), { vai: "esplora" });
  assert.deepEqual(passo("cronologia", { rientro: "cronologia" }), { vai: "home" });
  // Dentro la Libreria si torna alla lista unica, poi alla Home.
  assert.deepEqual(passo("artisti"), { vai: "raccolta" });
  assert.deepEqual(passo("cartelle"), { vai: "raccolta" });
  assert.deepEqual(passo("raccolta"), { vai: "home" });
  assert.deepEqual(passo("esplora"), { vai: "home" });
  assert.equal(passo("home"), null);
});

test("«Brani preferiti» e le cartelle aperti dalla Home restano nella Home", () => {
  const preferiti = { tipo: "libreria", vista: "preferiti" } as const;
  assert.equal(schedaDi(preferiti, "preferiti"), "libreria");
  assert.equal(schedaDi(preferiti, "preferiti", "home", true), "home");
  // Una playlist o il pannello aperti sopra lasciano accesa la Home.
  assert.equal(schedaDi({ tipo: "playlist", playlist }, "preferiti", "home", true), "home");
  assert.equal(schedaDi({ tipo: "impostazioni" }, "impostazioni", "cartelle", true), "home");
  const passo = (daCasa: boolean) =>
    passoIndietroTelefono({
      vista: "cartelle",
      playlistAperta: false,
      dentroLaSezione: false,
      daCasa,
    });
  assert.deepEqual(passo(true), { vai: "home" });
  assert.deepEqual(passo(false), { vai: "raccolta" });
});
