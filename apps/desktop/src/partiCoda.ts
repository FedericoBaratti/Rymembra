/**
 * Le parti della coda, come Spotify: il brano «In riproduzione», poi
 * «Prossimi in coda» — quel che hai messo tu —, poi «Prossimi da» il disco o
 * la playlist da cui è partita la musica, e in fondo le scelte dell'autoplay.
 *
 * Il nucleo non manda un'origine per brano (vedi `PartiDellaCoda` in
 * `riproduzione/mod.rs`): manda quanti brani sono «In coda» — stanno sempre
 * in fila subito dopo il corrente — e le posizioni dei pochi che non sono del
 * contesto. Da qui la riga sa in che parte sta, e se è la prima della sua
 * parte porta l'intestazione: le intestazioni stanno **dentro** le righe e non
 * fra una riga e l'altra, perché la coda è una lista virtuale che conta le
 * sue righe una per brano (`virtuale.ts`).
 *
 * Funzioni pure, provate in `test/partiCoda.test.ts`.
 */
import type { PartiDellaCoda } from "./ipc";

/** In che parte della coda sta una riga. */
export type Parte = "ascoltato" | "corrente" | "inCoda" | "prossimo";

/** L'intestazione che una riga porta, se è la prima della sua parte. */
export type Sezione = "corrente" | "inCoda" | "prossimi" | "autoplay";

/** Le parti di una coda senza niente di speciale: tutto contesto. */
export const NESSUNA_PARTE: PartiDellaCoda = {
  inCoda: 0,
  consigliati: [],
  autoplay: [],
  contesto: null,
};

/** La parte della riga `indice`, con il corrente a `posizione`. */
export function parteDellaRiga(
  indice: number,
  posizione: number | null,
  parti: PartiDellaCoda,
): Parte {
  if (posizione === null) return "prossimo";
  if (indice < posizione) return "ascoltato";
  if (indice === posizione) return "corrente";
  return indice <= posizione + parti.inCoda ? "inCoda" : "prossimo";
}

/**
 * L'intestazione della riga `indice`, se ne ha una: il corrente, il primo
 * brano in coda, il primo del contesto dopo la fila, il primo di una serie
 * scelta dall'autoplay. Le righe già ascoltate non ne hanno: sono la coda
 * com'era, e Spotify non le mostra nemmeno.
 */
export function sezioneDellaRiga(
  indice: number,
  posizione: number | null,
  parti: PartiDellaCoda,
): Sezione | null {
  if (posizione === null || indice < posizione) return null;
  if (indice === posizione) return "corrente";
  const primoDelContesto = posizione + parti.inCoda + 1;
  if (indice < primoDelContesto) return indice === posizione + 1 ? "inCoda" : null;
  if (parti.autoplay.includes(indice)) {
    const primaDellAutoplay = indice === primoDelContesto || !parti.autoplay.includes(indice - 1);
    return primaDellAutoplay ? "autoplay" : null;
  }
  return indice === primoDelContesto ? "prossimi" : null;
}

/** La riga è un brano proposto da Smart Shuffle. */
export function eUnConsigliato(indice: number, parti: PartiDellaCoda): boolean {
  return parti.consigliati.includes(indice);
}
