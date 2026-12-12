/**
 * Lo scafale del telefono e la terza colonna sul tablet (tappa 6).
 *
 * Su un tablet di lato la pagina è larga più di 1100 pixel, e la terza colonna
 * risulta aperta (`terzaColonna.ts`): il mini lettore si fa da parte. Se lo
 * scafale non ha la colonna, il lettore sparisce. Qui si tiene fermo che la
 * colonna ci sia, e che sul telefono non la si possa chiudere a mano: il mini
 * lettore non avrebbe un tasto per riaprirla.
 */
import { test } from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";

import { SCAFALE_TELEFONO } from "../src/scafaleTelefono.ts";

test("lo scafale del telefono ha la terza colonna, e non la coda", () => {
  const nomi = SCAFALE_TELEFONO.children.map((figlio) => figlio.name);
  assert.ok(nomi.includes("column"), "senza colonna, su un tablet di lato il lettore sparisce");
  assert.ok(!nomi.includes("queue"), "la coda sta dentro «In riproduzione»");
  // Il mini lettore e la colonna nello stesso albero: chi si vede lo decidono i predicati.
  assert.ok(nomi.includes("player"));
  // Gli indirizzi sono del telefono: le misure di una skin non valgono qui.
  for (const figlio of SCAFALE_TELEFONO.children) assert.match(figlio.at, /^telefono-/);
});

test("sul telefono la colonna non ha la «×»: la decide la larghezza", () => {
  const colonna = readFileSync(new URL("../src/parti/Colonna.tsx", import.meta.url), "utf8");
  assert.match(colonna, /\{!MOBILE && \(\s*<button[\s\S]*?onClick=\{onChiudi\}/);
});
