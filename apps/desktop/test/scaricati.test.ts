/**
 * I download come Spotify, dal lato della finestra (`src/scaricati.ts`,
 * `src/parti/TastoScarica.tsx`): l'insieme delle raccolte accese, i comandi che
 * esistono da tutte e due le parti, e le regole del tasto che si leggono nel
 * sorgente — niente tasto sulle playlist intelligenti, una conferma prima di
 * spegnere.
 */
import { test } from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";

import { chiaveScaricata, eScaricata, insiemeDelle, NESSUNA } from "../src/scaricati";

const leggi = (percorso: string) => readFileSync(new URL(percorso, import.meta.url), "utf8");

test("l'insieme dice quali raccolte sono scaricate, e i tipi non si confondono", () => {
  const insieme = insiemeDelle([
    { tipo: "playlist", chiave: "viaggi" },
    { tipo: "preferiti", chiave: "" },
  ]);
  assert.equal(eScaricata(insieme, "playlist", "viaggi"), true);
  assert.equal(eScaricata(insieme, "preferiti", ""), true);
  // Un album con la stessa chiave di una playlist è un'altra raccolta.
  assert.equal(eScaricata(insieme, "album", "viaggi"), false);
  assert.equal(eScaricata(NESSUNA, "playlist", "viaggi"), false);
  assert.equal(chiaveScaricata("album", "a:b"), "album:a:b");
});

test("i comandi dei download esistono da tutte e due le parti", () => {
  const ipc = leggi("../src/ipc.ts");
  const lib = leggi("../src-tauri/src/lib.rs");
  const guscio = leggi("../src-tauri/src/lontano/scaricati.rs");
  for (const comando of ["raccolte_scaricate", "raccolta_scarica"]) {
    assert.ok(ipc.includes(`("${comando}"`), `ipc.ts non chiama ${comando}`);
    assert.ok(lib.includes(`lontano::scaricati::${comando},`), `lib.rs non registra ${comando}`);
    assert.ok(
      guscio.includes(`#[tauri::command]\npub async fn ${comando}(`),
      `il guscio non definisce ${comando}`,
    );
  }
});

test("il tasto non sta sulle playlist intelligenti, e spegnerlo chiede prima", () => {
  const app = leggi("../src/App.tsx");
  assert.match(app, /!pagina\.playlist\.isSmart &&\s*\(eScaricata\(scaricate, "playlist"/);
  // Accendere è subito; spegnere passa dalla conferma di «Scarica qui».
  const cambia = app.slice(app.indexOf("const cambiaScarica"), app.indexOf("const cambiaScarica") + 1200);
  assert.match(cambia, /if \(!eScaricata\(scaricate, tipo, chiave\)\) \{\s*void scrivi\(true\);\s*return;/);
  assert.match(cambia, /setConfermaScarico\(\{/);
  assert.match(cambia, /fai: \(\) => void scrivi\(false\)/);
  const tasto = leggi("../src/parti/TastoScarica.tsx");
  assert.match(tasto, /aria-pressed=\{acceso\}/);
});
