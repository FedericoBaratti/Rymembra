import { test } from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";

/*
 * R18-17: le fasce di notizia e d'errore entravano nel flusso della pagina e
 * la spingevano giù — 77 px di titolo, indice e schede dopo «Scansiona», il
 * filtro e l'albero delle Cartelle sotto la fascia rossa, i tasti del primo
 * avvio spostati di 60 px mentre si stava per premere «Ascolta». Adesso stanno
 * nella pila dei toast, che galleggia sopra il lettore — in basso a destra sul
 * computer, a tutta larghezza sul telefono —; nel primo avvio galleggiano sopra
 * la scheda.
 *
 * Sul telefono la fascia in cima alla pagina era la forma di sempre, e nel
 * collaudo del 18/11 (D7) copriva la barra di stato nelle pagine d'album — la
 * tinta sale fin sotto di lei e il contenuto parte dal bordo dello schermo — e
 * nelle liste spingeva giù il contenuto. Non c'è più: una pila sola, che
 * rispetta il riquadro di sotto come le altre notifiche.
 */
const sorgente = (file: string) => readFileSync(new URL(`../src/${file}`, import.meta.url), "utf8");

test("le fasce stanno nella riga degli avvisi, sul computer e sul telefono, non nel flusso della pagina", () => {
  const app = sorgente("App.tsx");
  // Nella pagina mai, nemmeno sul telefono (D7).
  assert.doesNotMatch(app, /\{!primoVisibile && MOBILE && notizieDiFascia\}/);
  assert.doesNotMatch(app, /\{!primoVisibile && notizieDiFascia\}/);
  // Una riga sola, montata una volta, fuori da quel che lo schermo intero
  // rende `inert`: niente più copie per lo schermo intero (`avvisiGrande`) né
  // il contenitore aderente in cima alla pagina.
  assert.equal((app.match(/<PilaToast>/g) ?? []).length, 1);
  assert.doesNotMatch(app, /avvisiGrande|aderenti-pagina/);
  assert.equal((app.match(/avvisi=\{null\}/g) ?? []).length, 2, "«In riproduzione» non ha più la sua copia");
  // Dentro, una copia viva sola per chiave: non col primo avvio, che le
  // mostra da sé, né sotto lo Studio, che le mostra sopra di sé.
  const pila = app.slice(app.indexOf("<PilaToast>"), app.indexOf("</PilaToast>"));
  assert.match(pila, /\{!primoVisibile && !studioVisibile && notizieDiFascia\}/);
  assert.doesNotMatch(pila, /\{!MOBILE && !primoVisibile/);
  // E tutti quelli che avvisano, nella stessa riga.
  for (const chi of [
    "<AvvisoCoda ",
    "{avvisoCancellata}",
    "{avvisoSostituita}",
    "<AvvisiInsieme ",
    "{avvisiDiStato(() => undefined)}",
    "<StrisciaSpecchio ",
    "<ToastImportazioni",
    "<AvvisoAggiornamentoBreve ",
  ]) {
    assert.ok(pila.includes(chi), `manca ${chi} nella riga degli avvisi`);
  }
  // Gli stessi stati in Attività, fermi: chi ne ha scorso via uno lo ritrova.
  const attivita = app.slice(app.indexOf("const contenutoAttivita = "));
  assert.match(attivita.slice(0, attivita.indexOf("\n  );\n")), /\{avvisiDiStato\(chiudi\)\}/);
  assert.match(sorgente("parti/Attivita.tsx"), /<AvvisiFermi value=\{true\}>\{stati\}<\/AvvisiFermi>/);
});

test("sul telefono la riga si scorre via col dito, e a schermo intero sale sopra la copertina", () => {
  const foglio = sorgente("stile/telefono.css");
  const riga = foglio.slice(foglio.indexOf(':root[data-forma="telefono"] .pila-toast > .riga-avviso {'));
  const corpo = riga.slice(0, riga.indexOf("}"));
  assert.match(corpo, /touch-action: pan-y;/);
  assert.match(corpo, /transform: translateX\(var\(--via-x, 0px\)\);/);
  // In basso, a schermo intero, ci sono i comandi: la riga non ci sta sopra.
  const grande = foglio.slice(foglio.indexOf(':root[data-forma="telefono"]:has(.foglio-np) .pila-toast {'));
  const corpoGrande = grande.slice(0, grande.indexOf("}"));
  assert.match(corpoGrande, /bottom: auto;/);
  assert.match(corpoGrande, /top: calc\(/);
  // Dopo le altre posizioni della riga, che hanno lo stesso peso.
  assert.ok(
    foglio.indexOf(':root[data-forma="telefono"]:has(.foglio-np) .pila-toast {') >
      foglio.indexOf(':root[data-forma="telefono"][data-tastiera] .pila-toast {'),
  );
  // Sotto il velo di una finestrella o di un foglio, che rendono inerte il
  // resto: sopra si vedeva senza rispondere, e copriva le righe del foglio.
  const base = sorgente("stile/artisti-cartelle.css");
  const sotto = base.slice(base.indexOf(":root:has(.velo.scuro, .foglio-velo) .pila-toast {"));
  assert.match(sotto.slice(0, sotto.indexOf("}")), /z-index: calc\(var\(--strato-velo\) - 1\);/);
  // Niente × sul telefono: si manda via col dito.
  const componente = sorgente("parti/RigaAvviso.tsx");
  assert.match(componente, /\{!fermo && !MOBILE && \(/);
  assert.match(componente, /spento: fermo \|\| !MOBILE,/);
});

test("sul telefono la fascia nella pila riempie la pila invece di restare larga 360 px", () => {
  const foglio = sorgente("stile/telefono.css");
  const regola = foglio.slice(foglio.indexOf(':root[data-forma="telefono"] .pila-toast > .notizia,'));
  const corpo = regola.slice(0, regola.indexOf("}"));
  assert.match(corpo, /:root\[data-forma="telefono"\] \.pila-toast > \.errore \{/);
  assert.match(corpo, /width: auto;/);
  assert.match(corpo, /max-width: none;/);
});

test("nella pila le fasce sono toast: piene, ombreggiate e cliccabili", () => {
  const foglio = sorgente("stile/artisti-cartelle.css");
  const regola = foglio.slice(foglio.indexOf(".pila-toast > .notizia,"));
  const corpo = regola.slice(0, regola.indexOf("}"));
  assert.match(corpo, /\.pila-toast > \.errore \{/);
  assert.match(corpo, /pointer-events: auto;/);
  assert.match(corpo, /margin-bottom: 0;/);
  assert.match(foglio, /\.pila-toast > \.errore \{[^}]*background: linear-gradient\(var\(--danger-soft\), var\(--danger-soft\)\) var\(--color-surface-1\);/);
});

test("nel primo avvio le fasce galleggiano sopra la scheda e non spostano i tasti", () => {
  const foglio = sorgente("stile/libreria.css");
  const regola = foglio.slice(foglio.indexOf(':root[data-forma="computer"] .primo-avvisi {'));
  const corpo = regola.slice(0, regola.indexOf("}"));
  assert.match(corpo, /position: absolute;/);
  // Sotto la fascia del titolo, da cui si trascina la finestra.
  assert.match(corpo, /top: calc\(var\(--barra-titolo-h\) \+ var\(--spazio-2\)\);/);
  // Il contenitore è `.primo` (fisso), e la scheda in mezzo non deve esserlo.
  const scheda = foglio.slice(foglio.indexOf(".primo-scheda {"));
  assert.doesNotMatch(scheda.slice(0, scheda.indexOf("}")), /position:/);
  assert.match(sorgente("Primo.tsx"), /<div className="primo-avvisi">\{avvisi\}<\/div>/);
});

test("sul telefono il segno della sessione ha la sua colonna nel mini lettore", () => {
  // Quattro figli in tre colonne: «Avanti» scendeva in una seconda riga, che
  // l'altezza fissa della scheda tagliava, e la riga degli avvisi ci finiva sopra.
  const foglio = sorgente("stile/telefono-lettore.css");
  const regola = foglio.slice(foglio.indexOf(':root[data-forma="telefono"] .mini-lettore:has(> .tasto-insieme-mini) {'));
  assert.ok(regola.length > 0);
  assert.match(regola.slice(0, regola.indexOf("}")), /grid-template-columns: minmax\(0, 1fr\) 36px var\(--dito\) var\(--dito\);/);
  assert.match(sorgente("parti/MiniLettore.tsx"), /className="tasto-mini tasto-insieme-mini"/);
});

test("sul telefono la riga della sessione mostra anche la seconda frase", () => {
  const foglio = sorgente("stile/telefono.css");
  const prima = foglio.slice(foglio.indexOf(".fascia-insieme > .testo-avviso:has(> .sotto-insieme) > strong {"));
  assert.match(prima.slice(0, prima.indexOf("}")), /white-space: nowrap;/);
  const seconda = foglio.slice(foglio.indexOf(':root[data-forma="telefono"] .pila-toast .fascia-insieme .sotto-insieme {'));
  assert.match(seconda.slice(0, seconda.indexOf("}")), /-webkit-line-clamp: 2;/);
});
