/**
 * «Sei sui dati mobili e non si può» segue l'impostazione «Dati mobili» di
 * **adesso**, non quella di quando è nato: la fascia d'errore (AVD-2) e il motivo
 * di un brano saltato (D-5 della sua ripresa). Con «Download con rete mobile»
 * acceso dalle Impostazioni la frase non dice più il vero, e se ne va.
 *
 * Senza un DOM: si prova il cablaggio sul sorgente, e le regole pure di
 * `lontano.ts`.
 */
import { test } from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";

const sorgenti = new URL("../src/", import.meta.url);
const leggi = (percorso: string) =>
  readFileSync(new URL(percorso, sorgenti), "utf8").replace(/\r\n/g, "\n");

/**
 * D-5 della ripresa di AVD-2: l'avviso «saltato» resta qualche secondo, e la sua
 * frase si componeva una volta sola, alla nascita: la correzione di `guastoAdesso`
 * valeva per la fascia d'errore, non per questa.
 */
test("D-5: il motivo del salto si sceglie sull'impostazione di adesso, e con «Sì» non c'è", async () => {
  const { chiaveDelMotivoDelSalto } = await import("../src/lontano");
  assert.equal(typeof chiaveDelMotivoDelSalto, "function", "manca chiaveDelMotivoDelSalto");
  const codice = "lontano.reteAConsumo";
  assert.equal(chiaveDelMotivoDelSalto(codice, "no"), "errors.lontano.reteAConsumo");
  // Con «Sì» i dati mobili non sono più un motivo: resta il solo brano.
  assert.equal(chiaveDelMotivoDelSalto(codice, "si"), null);
  assert.equal(chiaveDelMotivoDelSalto(codice, null), "errors.lontano.reteAConsumo");
  // Gli altri motivi non dipendono dall'impostazione.
  assert.equal(chiaveDelMotivoDelSalto("fs.notFound", "si"), "errors.fs.notFound");
  assert.equal(chiaveDelMotivoDelSalto("fs.notFound", "no"), "errors.fs.notFound");
});

test("D-5: l'avviso «saltato» ancora in vista rilegge il motivo quando cambia l'impostazione", () => {
  const errori = leggi("ipc/errori.ts");
  assert.match(errori, /export function fraseDelSalto\(/);
  const corpo = errori.slice(errori.indexOf("export function fraseDelSalto("));
  assert.match(corpo.slice(0, corpo.indexOf("\n}\n")), /chiaveDelMotivoDelSalto\(codice, datiMobili\)/);
  const app = leggi("App.tsx");
  // La frase nasce con l'impostazione di quel momento…
  assert.match(
    app,
    /const testo = fraseDelSalto\(titolo, codice, archivioLontano\.leggi\(\)\?\.datiMobili\);/,
  );
  // …e il salto si ricorda con quel che serve a ricomporla.
  assert.match(app, /ultimoSalto\.current = \{ titolo, codice, testo \};/);
  // E un effetto su `datiMobili` la ricompone, solo se l'avviso in vista è ancora quello.
  const effetto = app.slice(app.indexOf("const salto = ultimoSalto.current;"));
  assert.ok(effetto.length < app.length, "manca l'effetto che rilegge l'avviso");
  const corpoEffetto = effetto.slice(0, effetto.indexOf("}, [datiMobili]);"));
  assert.ok(corpoEffetto.length < effetto.length, "l'effetto dipende da `datiMobili`");
  assert.match(corpoEffetto, /notizia\?\.testo !== salto\.testo\) return;/);
  assert.match(corpoEffetto, /fraseDelSalto\(salto\.titolo, salto\.codice, datiMobili\)/);
});

/**
 * AVD-2: la frase della fascia si sceglieva una volta, alla nascita del guasto
 * (`guastoDa` ne teneva il testo), e `App` non si ridisegnava quando cambiava
 * l'impostazione: la sua iscrizione a `archivioLontano` guarda solo le chiavi della
 * libreria.
 */
test("AVD-2: la fascia si ricompone quando cambia l'impostazione, in tutti i posti che la mostrano", () => {
  const errori = leggi("ipc/errori.ts");
  // Il guasto si porta dietro la chiave e i dati, non solo il testo già composto.
  assert.match(errori, /chiave: eErroreIpc\(value\) \? value\.i18nKey : null/);
  assert.match(errori, /export function guastoAdesso\(/);
  const corpo = errori.slice(errori.indexOf("export function guastoAdesso("));
  assert.match(corpo.slice(0, corpo.indexOf("\n}\n")), /tSe\(guasto\.chiave, guasto\.testo, guasto\.valori\)/);
  // `App` si ridisegna quando cambia `datiMobili` e il guasto — quello della fascia
  // e quello del pannello di «Ascolta insieme», che è lo stesso — passa da lì.
  const app = leggi("App.tsx");
  assert.match(app, /useArchivio\(archivioLontano, \(stato\) => stato\?\.datiMobili \?\? null\)/);
  assert.match(app, /const guastoDelLettore = guastoDa\(riproduzione\.errore\);/);
  assert.match(app, /const guasto = guastoAdesso\(errore \?\? guastoDelLettore, datiMobili\);/);
});

/**
 * Con «Sì» la frase del catalogo non dice il vero: `errors.lontano.reteAConsumo`
 * dice che «Download con rete mobile» è spento. Una fascia nata con «No», a cui chi
 * legge risponde accendendo l'interruttore, non descrive più niente: si ritira.
 */
test("AVD-2: con «Sì» la fascia dei dati mobili non descrive più niente e si ritira", async () => {
  const { fasciaDaRitirarePerDatiMobili } = await import("../src/lontano");
  assert.equal(fasciaDaRitirarePerDatiMobili("lontano.reteAConsumo", "si"), true);
  // Con «No» la fascia dice ancora il vero.
  assert.equal(fasciaDaRitirarePerDatiMobili("lontano.reteAConsumo", "no"), false);
  assert.equal(fasciaDaRitirarePerDatiMobili("lontano.reteAConsumo", null), false);
  // Gli altri guasti non dipendono dall'impostazione.
  assert.equal(fasciaDaRitirarePerDatiMobili("lontano.spento", "si"), false);
  assert.equal(fasciaDaRitirarePerDatiMobili(null, "si"), false);
  assert.equal(fasciaDaRitirarePerDatiMobili(undefined, "si"), false);
});

test("AVD-2: con «Sì» `guastoAdesso` lascia il guasto com'era e `App` lo ritira", () => {
  const errori = leggi("ipc/errori.ts");
  const corpo = errori.slice(errori.indexOf("export function guastoAdesso("));
  const ricompone = corpo.slice(0, corpo.indexOf("\n}\n"));
  // Prima il ritiro, poi la frase: con «Sì» il guasto non si ricompone.
  assert.ok(
    ricompone.indexOf("fasciaDaRitirarePerDatiMobili(") >= 0 &&
      ricompone.indexOf("fasciaDaRitirarePerDatiMobili(") < ricompone.indexOf("tSe("),
    "guastoAdesso ricompone la frase anche con «Sì»",
  );
  assert.match(
    leggi("App.tsx"),
    /if \(fasciaDaRitirarePerDatiMobili\(guasto\?\.codice, datiMobili\)\) chiudiErrore\(\);/,
  );
});
