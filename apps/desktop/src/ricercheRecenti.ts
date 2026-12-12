/**
 * Le ricerche recenti della scheda Cerca del telefono.
 *
 * Come su Spotify: una ricerca si ricorda quando la si usa — un risultato
 * toccato, o l'Invio — e non a ogni lettera; la più recente sta in cima, una
 * frase già ricordata sale in cima invece di comparire due volte, e se ne
 * tengono venti. Ognuna si dimentica con la sua «×», o tutte con «Cancella
 * tutto».
 *
 * L'elenco lo tiene il nucleo (`ui.ricerche.recenti`, solo su questa macchina,
 * fuori dal profilo), che lo ripulisce di nuovo a ogni scrittura: qui c'è la
 * stessa regola, perché la pagina si aggiorni senza aspettare la risposta.
 */

/** Quante ricerche si ricordano: `RICERCHE_RECENTI_MASSIME` nel nucleo. */
export const RICERCHE_MASSIME = 20;

/** Le due frasi sono la stessa ricerca, a meno delle maiuscole. */
function stessa(a: string, b: string): boolean {
  return a.toLocaleLowerCase() === b.toLocaleLowerCase();
}

/** L'elenco con `frase` in cima. Una frase vuota non si ricorda. */
export function ricorda(elenco: readonly string[], frase: string): string[] {
  const pulita = frase.trim();
  if (pulita === "") return [...elenco];
  return [pulita, ...elenco.filter((voce) => !stessa(voce, pulita))].slice(0, RICERCHE_MASSIME);
}

/** L'elenco senza `frase`. */
export function dimentica(elenco: readonly string[], frase: string): string[] {
  return elenco.filter((voce) => !stessa(voce, frase));
}
