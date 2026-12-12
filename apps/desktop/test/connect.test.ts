import { test } from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";

import { comandabili, sceltoFra } from "../src/connect.ts";
import type { DispositivoLontano } from "../src/ipc.ts";

/*
 * Connect: il foglio «Dispositivi» mostra solo chi si può comandare, e i comandi
 * che chiama esistono da tutte e due le parti. Il resto — il protocollo, il tetto
 * dei tasti, i brani nominati per proprietario — lo provano `rymembra-lontano`,
 * `rymembra-app` e `lontano/connect.rs`.
 */

const leggi = (percorso: string) => readFileSync(new URL(percorso, import.meta.url), "utf8");

function dispositivo(chiave: string, fatto: Partial<DispositivoLontano> = {}): DispositivoLontano {
  return {
    chiave,
    nome: chiave,
    piattaforma: "android",
    dispositivo: chiave,
    online: true,
    vistoMs: null,
    associatoMs: 1,
    revocato: false,
    versione: "3.3.1",
    insiemeAcceso: false,
    insiemeOspita: false,
    connect: true,
    insieme: null,
    via: "diretto",
    ...fatto,
  };
}

test("si comanda solo chi risponde adesso, sa Connect e non ci ha dimenticati", () => {
  const elenco = [
    dispositivo("a"),
    dispositivo("spento", { online: false }),
    dispositivo("vecchio", { connect: false }),
    dispositivo("revocato", { revocato: true }),
    dispositivo("b"),
  ];
  assert.deepEqual(
    comandabili(elenco).map((d) => d.chiave),
    ["a", "b"],
  );
});

test("resta scelto quello scelto finché c'è; se sparisce, il primo", () => {
  const elenco = [dispositivo("a"), dispositivo("b")];
  assert.equal(sceltoFra(elenco, "b"), "b");
  assert.equal(sceltoFra(elenco, null), "a");
  assert.equal(sceltoFra(elenco, "sparito"), "a");
  assert.equal(sceltoFra([], "a"), null);
});

test("i comandi di Connect esistono da tutte e due le parti", () => {
  const ipc = leggi("../src/ipc.ts");
  const lib = leggi("../src-tauri/src/lib.rs");
  const connect = leggi("../src-tauri/src/lontano/connect.rs");
  for (const comando of ["connect_stato", "connect_comando", "connect_sposta", "connect_ascolta_qui"]) {
    assert.ok(ipc.includes(`("${comando}"`), `ipc.ts non chiama ${comando}`);
    assert.ok(lib.includes(`lontano::connect::${comando},`), `lib.rs non registra ${comando}`);
    assert.ok(
      connect.includes(`#[tauri::command]\npub async fn ${comando}(`),
      `il nucleo non definisce ${comando}`,
    );
  }
});

test("il tasto non c'è durante «Ascolta insieme», sul computer e sul telefono", () => {
  const pannello = leggi("../src/parti/Connect.tsx");
  assert.match(pannello, /if \(insieme\) return null;/);
  for (const dove of [
    "../src/Lettore.tsx",
    "../src/parti/Colonna.tsx",
    "../src/schermate/InRiproduzioneTelefono.tsx",
  ]) {
    assert.match(leggi(dove), /<BottoneConnect\s+insieme=\{stato\.insieme\}/, dove);
  }
});
