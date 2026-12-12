import { test } from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";

/*
 * I comandi della libreria a lista unica, della ricerca a gruppi e delle
 * playlist nuove: quel che `ipc.ts` chiama deve essere registrato in `lib.rs` e
 * definito nel nucleo, o il telefono riceverebbe «comando sconosciuto» al primo
 * tocco.
 */

const leggi = (percorso: string) => readFileSync(new URL(percorso, import.meta.url), "utf8");

test("i comandi della raccolta e delle playlist nuove esistono da tutte e due le parti", () => {
  const ipc = leggi("../src/ipc.ts");
  const lib = leggi("../src-tauri/src/lib.rs");
  const raccolta = leggi("../src-tauri/src/raccolta.rs");
  const playlist = leggi("../src-tauri/src/playlist.rs");
  const telefono = leggi("../src-tauri/src/telefono.rs");
  const comandi: [string, string, string][] = [
    ...[
      "raccolta_voci",
      "raccolta_fissati",
      "raccolta_fissa",
      "raccolta_sfissa",
      "contesto_ascoltato",
      "playlist_cartella_crea",
      "playlist_cartella_rinomina",
      "playlist_cartella_cancella",
      "playlist_in_cartella",
      "raccolta_ui",
      "raccolta_ui_scrivi",
      "ricerche_recenti",
      "ricerche_recenti_scrivi",
      "ricerca_raggruppata",
      "generi_della_libreria",
      "brani_del_genere",
    ].map((nome): [string, string, string] => [nome, "raccolta", raccolta]),
    ...[
      "playlist_togli_il_brano",
      "playlist_con_il_brano",
      "playlist_descrivi",
      "playlist_copertina",
      "playlist_consigliati",
    ].map((nome): [string, string, string] => [nome, "playlist", playlist]),
    ...["condividi_testo", "condividi_brano"].map(
      (nome): [string, string, string] => [nome, "telefono", telefono],
    ),
  ];
  for (const [comando, modulo, sorgente] of comandi) {
    assert.ok(ipc.includes(`("${comando}"`), `ipc.ts non chiama ${comando}`);
    assert.ok(lib.includes(`${modulo}::${comando},`), `lib.rs non registra ${comando}`);
    assert.ok(
      sorgente.includes(`#[tauri::command]\npub async fn ${comando}(`),
      `il nucleo non definisce ${comando}`,
    );
  }
});
