/**
 * La Libreria a lista unica: quali voci, in che ordine, e le fissate in cima.
 */
import { test } from "node:test";
import assert from "node:assert/strict";

import type { Album, Artista, Playlist, RaccoltaLibreria } from "../src/ipc";
import {
  SCELTA_DI_SERIE,
  leggiScelta,
  righeDellaBarra,
  vociDellaRaccolta,
  type Ingredienti,
  type SceltaRaccolta,
} from "../src/raccolta";

const playlist = (id: number, nome: string, extra: Partial<Playlist> = {}): Playlist => ({
  id,
  key: nome.toLowerCase(),
  name: nome,
  description: null,
  isSmart: false,
  tracks: 3,
  durationMs: 0,
  updatedAt: 0,
  createdAt: id,
  coverArtHash: null,
  cartella: null,
  ...extra,
});
const album = (chiave: string, titolo: string, artista: string): Album =>
  ({ albumKey: chiave, title: titolo, artist: artista }) as Album;
const artista = (nome: string): Artista => ({ name: nome }) as Artista;

const raccolta = (extra: Partial<RaccoltaLibreria> = {}): RaccoltaLibreria => ({
  playlist: [playlist(1, "Sera"), playlist(2, "Mattina", { cartella: "k1" })],
  cartelle: [{ chiave: "k1", nome: "Giorni", playlist: 1, atMs: 5 }],
  fissati: [{ tipo: "preferiti", chiave: "", atMs: 0 }],
  contesti: [],
  albumAggiunti: { "a|b": 50 },
  artistiAggiunti: {},
  ...extra,
});

const ingredienti = (extra: Partial<Ingredienti> = {}, scelta: Partial<SceltaRaccolta> = {}): Ingredienti => ({
  raccolta: raccolta(),
  album: [album("a|b", "Blue", "Joni Mitchell")],
  artisti: [artista("Björk")],
  preferiti: 10,
  scelta: { ...SCELTA_DI_SERIE, ...scelta },
  cartellaAperta: null,
  cerca: "",
  nomePreferiti: "Brani preferiti",
  ...extra,
});

const chiavi = (ing: Ingredienti) => vociDellaRaccolta(ing).map((v) => v.chiave);

test("le fissate stanno in cima, e la playlist in una cartella sta nella cartella", () => {
  const voci = vociDellaRaccolta(ingredienti({}, { ordine: "alfabetico" }));
  assert.equal(voci[0]?.chiave, "preferiti:");
  assert.ok(voci[0]?.fissata);
  assert.deepEqual(voci.slice(1).map((v) => v.chiave), [
    "artista:Björk",
    "album:a|b",
    "cartella_playlist:k1",
    "playlist:sera",
  ]);
});

test("dentro una cartella ci sono solo le sue playlist, e una fissata porta il segno", () => {
  assert.deepEqual(chiavi(ingredienti({ cartellaAperta: "k1" })), ["playlist:mattina"]);
  // Fissata alla radice e poi spostata qui: senza il segno il menu offriva solo
  // «Fissa», e non la si toglieva più.
  const fissati = [{ tipo: "playlist" as const, chiave: "mattina", atMs: 9 }];
  const voci = vociDellaRaccolta(
    ingredienti({ cartellaAperta: "k1", raccolta: raccolta({ fissati }) }),
  );
  assert.deepEqual(
    voci.map((v) => [v.chiave, v.fissata]),
    [["playlist:mattina", true]],
  );
});

test("una playlist in una cartella che non c'è più sta alla radice", () => {
  const ing = ingredienti({ raccolta: raccolta({ cartelle: [] }) }, { ordine: "alfabetico" });
  assert.ok(chiavi(ing).includes("playlist:mattina"));
});

test("i chip filtrano la lista, e una fissata fuori dal filtro non sale", () => {
  const fissati = [
    { tipo: "album" as const, chiave: "a|b", atMs: 9 },
    { tipo: "preferiti" as const, chiave: "", atMs: 0 },
  ];
  const ing = ingredienti({ raccolta: raccolta({ fissati }) }, { filtro: "playlist" });
  const voci = vociDellaRaccolta(ing);
  assert.equal(voci[0]?.chiave, "preferiti:");
  assert.ok(!voci.some((v) => v.voce.tipo === "album"));
  assert.deepEqual(chiavi(ingredienti({}, { filtro: "artisti" })), ["artista:Björk"]);
});

test("il chip Scaricati lascia le raccolte con «Scarica» acceso, anche dentro una cartella", () => {
  // M6: prima il chip passava all'origine «Questo dispositivo», cioè a tutta la
  // musica del telefono.
  const scaricate = new Set(["playlist:mattina", "album:a|b"]);
  assert.deepEqual(chiavi(ingredienti({ scaricate }, { ordine: "alfabetico" })), [
    "album:a|b",
    "playlist:mattina",
  ]);
  assert.deepEqual(chiavi(ingredienti({ scaricate }, { filtro: "album" })), ["album:a|b"]);
  assert.deepEqual(chiavi(ingredienti({ scaricate }, { filtro: "artisti" })), []);
  // Spento, la lista è quella di sempre.
  assert.ok(chiavi(ingredienti({ scaricate: null })).includes("artista:Björk"));
});

test("Recenti mette prima quel che si è ascoltato da poco", () => {
  const contesti = [
    { tipo: "artista" as const, chiave: "Björk", ultimoMs: 1000, titolo: null, sottotitolo: null, copertina: null },
  ];
  const ing = ingredienti({ raccolta: raccolta({ contesti, fissati: [] }) });
  assert.equal(chiavi(ing)[0], "artista:Björk");
});

test("il campo di ricerca piega gli accenti, e cercando le fissate non salgono", () => {
  assert.deepEqual(chiavi(ingredienti({ cerca: "bjork" })), ["artista:Björk"]);
  assert.deepEqual(chiavi(ingredienti({ cerca: "joni" })), ["album:a|b"]);
  // Cercando non salgono, ma il segno resta: il menu deve poterle togliere.
  const fissati = [{ tipo: "playlist" as const, chiave: "sera", atMs: 9 }];
  const voci = vociDellaRaccolta(
    ingredienti({ cerca: "r", raccolta: raccolta({ fissati }) }, { ordine: "alfabetico" }),
  );
  assert.deepEqual(
    voci.map((v) => [v.chiave, v.fissata]),
    [
      ["artista:Björk", false],
      ["preferiti:", false],
      ["cartella_playlist:k1", false],
      ["playlist:sera", true],
    ],
  );
});

test("le scelte salvate si leggono campo per campo", () => {
  assert.deepEqual(leggiScelta(null), SCELTA_DI_SERIE);
  assert.deepEqual(leggiScelta("non json"), SCELTA_DI_SERIE);
  assert.deepEqual(leggiScelta('{"filtro":"album","ordine":"boh","forma":"griglia"}'), {
    filtro: "album",
    ordine: "recenti",
    forma: "griglia",
  });
});

test("la barra del computer: fissate in cima, poi cartelle, poi la radice", () => {
  const elenco = [
    playlist(1, "Sera"),
    playlist(2, "Mattina", { cartella: "k1" }),
    playlist(3, "Notte"),
    playlist(4, "Persa", { cartella: "sparita" }),
  ];
  const cartelle = [{ chiave: "k1", nome: "Giorni", playlist: 1, atMs: 5 }];
  const nomi = (righe: ReturnType<typeof righeDellaBarra>) =>
    righe.map((r) => (r.tipo === "cartella" ? `[${r.cartella.nome}]` : r.playlist.name));
  assert.deepEqual(nomi(righeDellaBarra(elenco, cartelle, [])), ["[Giorni]", "Sera", "Notte", "Persa"]);
  const fissate = righeDellaBarra(elenco, cartelle, [
    { tipo: "playlist", chiave: "notte", atMs: 9 },
    { tipo: "preferiti", chiave: "", atMs: 0 },
    { tipo: "cartella_playlist", chiave: "k1", atMs: 3 },
    // Dentro una cartella non sale: la riga resta nella cartella, col segno.
    { tipo: "playlist", chiave: "mattina", atMs: 2 },
  ]);
  assert.deepEqual(nomi(fissate), ["Notte", "[Giorni]", "Sera", "Persa"]);
  assert.deepEqual(
    fissate.map((r) => r.fissata),
    [true, true, false, false],
  );
  const cartella = fissate[1];
  assert.ok(cartella?.tipo === "cartella");
  assert.deepEqual(
    cartella.playlist.map((p) => p.name),
    ["Mattina"],
  );
  assert.deepEqual([...cartella.fissate], ["mattina"]);
  const senza = righeDellaBarra(elenco, cartelle, []).find((r) => r.tipo === "cartella");
  assert.ok(senza?.tipo === "cartella");
  assert.equal(senza.fissate.size, 0);
});
