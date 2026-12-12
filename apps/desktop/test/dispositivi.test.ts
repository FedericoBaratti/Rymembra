/**
 * La pagina «Dispositivi» (`src/parti/Dispositivi.tsx`): quel che il nucleo non
 * vede e la finestra deve fare da sé. «Smetti di aspettare» mentre il
 * collegamento si sta accendendo (reperto R13-2, decisione D-26), e la conferma
 * prima di «Dimentica» per tutti e tre i tipi di dispositivo (D-28).
 *
 * Senza un DOM nelle prove: la sequenza «accendi poi collega» è una funzione
 * pura di `lontano.ts`, e il resto si guarda nel sorgente del componente.
 */
import { test } from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";

import type { StatoLontano } from "../src/ipc";
import { accendiPoiCollega, archivioLontano, tentativiDiCollegamento } from "../src/lontano";

const DISPOSITIVI = readFileSync(
  new URL("../src/parti/Dispositivi.tsx", import.meta.url),
  "utf8",
).replace(/\r\n/g, "\n");

/**
 * Il testo da `apertura` alla chiusura che lo segue: `}` a capo per una
 * funzione, `  };` per una costante dentro un componente.
 */
function funzione(sorgente: string, apertura: string, chiusura = "\n}\n"): string {
  const inizio = sorgente.indexOf(apertura);
  assert.ok(inizio >= 0, `non trovo «${apertura}»`);
  const fine = sorgente.indexOf(chiusura, inizio);
  assert.ok(fine > inizio, `non trovo la fine di «${apertura}»`);
  return sorgente.slice(inizio, fine);
}

function stato(): StatoLontano {
  return {
    attivo: true,
    acceso: true,
    chiave: null,
    impronta: null,
    relay: null,
    datiMobili: "no",
    errore: null,
    dispositivi: [],
    invito: null,
    richieste: [],
  };
}

test("«Smetti di aspettare» mentre il collegamento si accende: non ci si collega", async () => {
  // Reperto R13-2: la finestrella diceva già «Aspetto la conferma…», chi la
  // lasciava annullava un collegamento che non c'era ancora, e appena
  // `lontanoAttiva` rispondeva il collegamento partiva lo stesso — senza più
  // niente da premere per fermarlo.
  const tentativi = tentativiDiCollegamento();
  const annullato = tentativi.nuovo();
  let arriva: (pannello: StatoLontano) => void = () => undefined;
  let collegati = 0;
  const esito = accendiPoiCollega({
    attiva: () => new Promise<StatoLontano>((fatto) => (arriva = fatto)),
    collega: () => collegati++,
    annullato,
  });
  tentativi.lascia();
  arriva(stato());
  assert.equal(await esito, false);
  assert.equal(collegati, 0, "lasciato mentre si accendeva: nessun collegamento");
  assert.equal(archivioLontano.leggi()?.attivo, true, "il pannello acceso arriva comunque");

  // Senza lasciare, ci si collega.
  const altro = tentativi.nuovo();
  assert.equal(
    await accendiPoiCollega({ attiva: async () => stato(), collega: () => collegati++, annullato: altro }),
    true,
  );
  assert.equal(collegati, 1);
  // Un tentativo vecchio resta annullato anche dopo che ne comincia uno nuovo.
  assert.equal(annullato(), true);
  assert.equal(altro(), false);
  archivioLontano.scrivi(null);
});

test("la finestrella del link accende e collega con la sequenza che sa di essere stata lasciata", () => {
  const accendi = funzione(DISPOSITIVI, "const accendiECollega =", "\n  };\n");
  assert.match(accendi, /accendiPoiCollega\(/);
  assert.doesNotMatch(accendi, /\.then\(\(nuovo\) => \{[^}]*collega\(/, "niente collegamento in un `then` cieco");
  const lascia = funzione(DISPOSITIVI, "const lascia =", "\n  };\n");
  assert.match(lascia, /tentativi\.lascia\(\)/, "lasciare annulla anche il tentativo che si sta accendendo");
});

test("«Dimentica» chiede conferma per tutti e tre i tipi di dispositivo", () => {
  // Decisione D-28: chiedeva conferma solo per i collegati via internet; un
  // PC di «Ascolta insieme» o un dispositivo della sincronia si dimenticavano
  // al primo clic.
  for (const riga of ["function RigaFidato(", "function RigaSincronia(", "function RigaDispositivo("]) {
    const corpo = funzione(DISPOSITIVI, riga);
    const tasto = corpo.slice(corpo.lastIndexOf("<button"), corpo.indexOf('t("devices.forget")}'));
    assert.match(tasto, /onDomanda\(\{/, `${riga} chiede prima di dimenticare`);
    assert.match(tasto, /consenso: true/, `${riga}: è un consenso, che le skin non ridisegnano`);
  }
});

// ── «Qualità originale anche sulle linee lente» ─────────────────────────────

const sorgente = (percorso: string) =>
  readFileSync(new URL(percorso, import.meta.url), "utf8").replace(/\r\n/g, "\n");

test("dalla 3.3.1 i dati mobili sono «Download con rete mobile», un interruttore solo sul telefono", () => {
  // Come Spotify: ascoltare non chiede niente, e «Chiedi / Sì / Solo Wi-Fi» non c'è più.
  assert.doesNotMatch(DISPOSITIVI, /settings\.devices\.mobileData\.(ask|yes|no)/);
  const riga = DISPOSITIVI.slice(
    DISPOSITIVI.lastIndexOf("{MOBILE && (", DISPOSITIVI.indexOf('t("settings.devices.mobileData")')),
    DISPOSITIVI.indexOf('ipc.lontanoDatiMobili(acceso ? "si" : "no")'),
  );
  assert.match(riga, /^\{MOBILE && \(\s*<Interruttore\s+etichetta=\{t\("settings\.devices\.mobileData"\)\}/);
  assert.match(riga, /spiegazione=\{t\("settings\.devices\.mobileData\.sub"\)\}/);
  assert.match(riga, /acceso=\{stato\.datiMobili === "si"\}/);
});

test("«Qualità in streaming» sta su ogni piattaforma, dopo i dati mobili, e chiama il suo comando", () => {
  // Lo decide chi ascolta, e anche il PC ascolta attraverso un relay: la riga
  // non sta dentro il `MOBILE &&` dei dati mobili, che si chiude subito prima.
  const tra = DISPOSITIVI.slice(
    DISPOSITIVI.indexOf('ipc.lontanoDatiMobili(acceso ? "si" : "no")'),
    DISPOSITIVI.indexOf("<QualitaInStreaming "),
  );
  assert.match(tra, /\/>\s*\)\}\s*(\{\/\*[^]*?\*\/\}\s*)?$/);
  assert.match(
    DISPOSITIVI,
    /<QualitaInStreaming qualita=\{stato\.qualita\} telefono=\{MOBILE\} occupato=\{occupato\} fai=\{fai\} \/>/,
  );
  assert.ok(
    DISPOSITIVI.indexOf("<QualitaInStreaming ") < DISPOSITIVI.indexOf('t("settings.devices.link")'),
    "prima di «Collega un dispositivo»",
  );
  const QUALITA = sorgente("../src/parti/QualitaInStreaming.tsx");
  // Sul telefono due righe, una per rete, e ognuna cambia solo la sua.
  assert.match(QUALITA, /scegli\(\{ \.\.\.qualita, wifi: livello \}\)/);
  assert.match(QUALITA, /scegli\(\{ \.\.\.qualita, mobile: livello \}\)/);
  // Sul PC una sola, che vale per tutte e due.
  assert.match(QUALITA, /scegli\(\{ wifi: livello, mobile: livello \}\)/);
  assert.match(QUALITA, /ipc\.lontanoQualita\(nuova\)/);
});

test("«Qualità in streaming»: i livelli, il campo e il comando hanno gli stessi nomi dalle due parti", () => {
  const LONTANO_TS = sorgente("../src/ipc/lontano.ts");
  assert.match(LONTANO_TS, /qualita: QualitaInStreaming;/);
  assert.match(sorgente("../src-tauri/src/lontano/ipc.rs"), /pub qualita: rymembra_app::dispositivi::Qualita,/);
  assert.match(sorgente("../src/ipc.ts"), /lontanoQualita:[^]*?invoke<StatoLontano>\("lontano_qualita", \{ qualita \}\)/);
  assert.match(sorgente("../src-tauri/src/lib.rs"), /::lontano_qualita,/);
  // Gli stessi sei livelli del nucleo, in minuscolo come li scrive serde.
  const nucleo = sorgente("../../../core/rymembra-app/src/dispositivi.rs");
  const enumerato = nucleo.slice(
    nucleo.lastIndexOf("#[derive", nucleo.indexOf("pub enum Livello {")),
    nucleo.indexOf("impl Livello {"),
  );
  const delNucleo = [...enumerato.matchAll(/^ {4}([A-Z][a-z]+),$/gm)].map((m) => m[1]!.toLowerCase());
  const tipo = LONTANO_TS.slice(LONTANO_TS.indexOf("export type LivelloQualita ="), LONTANO_TS.indexOf("export interface QualitaInStreaming"));
  const dellaFinestra = [...tipo.matchAll(/"([a-z]+)"/g)].map((m) => m[1]);
  assert.deepEqual(dellaFinestra, delNucleo);
  assert.match(enumerato, /#\[serde\(rename_all = "lowercase"\)\]/);
});

test("«Qualità in streaming» ha le sue frasi, e ogni livello la sua, in italiano e in inglese", () => {
  for (const lingua of ["it", "en"]) {
    const frasi = JSON.parse(sorgente(`../src/lingue/${lingua}.json`)) as Record<string, string>;
    for (const chiave of ["", ".wifi", ".mobile", ".sub"]) {
      assert.ok(frasi[`settings.devices.quality${chiave}`], `${lingua}: manca settings.devices.quality${chiave}`);
    }
    for (const livello of ["automatica", "bassa", "normale", "alta", "altissima", "originale"]) {
      assert.ok(frasi[`settings.devices.quality.level.${livello}`], `${lingua}: manca il livello ${livello}`);
    }
    const spiegazione = frasi["settings.devices.quality.sub"] ?? "";
    assert.match(spiegazione, /Opus a 160 kbit\/s|160 kbit\/s Opus/, `${lingua}: non dice cosa fa «Automatica»`);
    assert.match(spiegazione, /relay/, `${lingua}: non dice quando`);
    assert.equal(frasi["settings.devices.originalQuality"], undefined, `${lingua}: la frase di prima è rimasta`);
  }
});

test("«Brani in cache» sta solo sul telefono, dice quanto usa e svuota col suo comando", () => {
  assert.match(DISPOSITIVI, /\{MOBILE && <CacheDeiBrani onErrore=\{onErrore\} \/>\}/);
  const CACHE = sorgente("../src/parti/CacheDeiBrani.tsx");
  assert.match(CACHE, /ipc\s*\.lontanoCache\(\)/);
  assert.match(CACHE, /ipc\s*\.lontanoCacheSvuota\(\)/);
  // Dove il nucleo risponde `null` (il PC) la riga non c'è.
  assert.match(CACHE, /if \(stato === null\) return null;/);
  assert.match(sorgente("../src/ipc.ts"), /invoke<CacheDeiBrani \| null>\("lontano_cache"\)/);
  assert.match(sorgente("../src/ipc.ts"), /invoke<CacheDeiBrani \| null>\("lontano_cache_svuota"\)/);
  const LIB = sorgente("../src-tauri/src/lib.rs");
  assert.match(LIB, /::lontano_cache,/);
  assert.match(LIB, /::lontano_cache_svuota,/);
  for (const lingua of ["it", "en"]) {
    const frasi = JSON.parse(sorgente(`../src/lingue/${lingua}.json`)) as Record<string, string>;
    assert.match(frasi["settings.devices.cache.sub"] ?? "", /\{usati\}[^]*\{tetto\}/, `${lingua}: usati e tetto`);
    assert.ok(frasi["settings.devices.cache.clear"], `${lingua}: manca «Svuota»`);
  }
});
