/**
 * «Condividi»: la riga di testo, e quali file si possono mandare.
 */
import { test } from "node:test";
import assert from "node:assert/strict";

import { fileCondivisibile, rigaDiAlbum, rigaDiBrano } from "../src/condividi";

test("la riga di un brano e di un disco, senza trattini per i campi vuoti", () => {
  assert.equal(rigaDiBrano({ title: "Myth", artist: "Beach House", album: "Bloom" }), "Myth – Beach House · Bloom");
  assert.equal(rigaDiBrano({ title: "Myth", artist: "", album: "Bloom" }), "Myth – Bloom");
  assert.equal(rigaDiBrano({ title: "Myth", artist: " ", album: "" }), "Myth");
  assert.equal(rigaDiAlbum({ title: "Bloom", artist: "Beach House" }), "Bloom – Beach House");
  assert.equal(rigaDiAlbum({ title: "Bloom", artist: "" }), "Bloom");
});

test("il file si manda solo se è di qui e tutto suo", () => {
  assert.ok(fileCondivisibile("/storage/emulated/0/Music/a.flac"));
  assert.ok(!fileCondivisibile(null), "catalogo");
  assert.ok(!fileCondivisibile("nuvola://onedrive-k3x7q2ab/Musica/a.flac"), "cloud");
  assert.ok(!fileCondivisibile(`lontano://${"a".repeat(64)}/7`), "un altro dispositivo");
  assert.ok(!fileCondivisibile("/storage/Music/Album.cue|03"), "il pezzo di un'immagine CD");
});
