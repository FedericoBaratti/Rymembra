/**
 * Le ricerche recenti: in cima l'ultima, una volta sola, al più venti.
 */
import { test } from "node:test";
import assert from "node:assert/strict";

import { RICERCHE_MASSIME, dimentica, ricorda } from "../src/ricercheRecenti";

test("l'ultima ricerca sta in cima, e una già ricordata sale invece di raddoppiare", () => {
  assert.deepEqual(ricorda(["blue", "björk"], "  Joni "), ["Joni", "blue", "björk"]);
  assert.deepEqual(ricorda(["blue", "björk"], "BJÖRK"), ["BJÖRK", "blue"]);
  assert.deepEqual(ricorda(["blue"], "   "), ["blue"], "una frase vuota non si ricorda");
});

test("se ne tengono al più venti", () => {
  const tante = Array.from({ length: RICERCHE_MASSIME }, (_, i) => `r${i}`);
  const dopo = ricorda(tante, "nuova");
  assert.equal(dopo.length, RICERCHE_MASSIME);
  assert.equal(dopo[0], "nuova");
  assert.ok(!dopo.includes(`r${RICERCHE_MASSIME - 1}`));
});

test("una ricerca si dimentica a meno delle maiuscole", () => {
  assert.deepEqual(dimentica(["Blue", "joni"], "blue"), ["joni"]);
});
