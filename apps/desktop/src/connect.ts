/**
 * Connect, le parti pure del foglio «Dispositivi» (`parti/Connect.tsx`): chi si
 * può comandare, e quale dispositivo si mostra.
 */
import type { DispositivoLontano } from "./ipc";

/** Ogni quanto il foglio aperto chiede lo stato del dispositivo scelto. */
export const OGNI_QUANTO_MS = 3000;

/** I dispositivi che si possono comandare: collegati, raggiungibili adesso, e con Connect. */
export function comandabili(dispositivi: readonly DispositivoLontano[]): DispositivoLontano[] {
  return dispositivi.filter((d) => d.online && d.connect && !d.revocato);
}

/** Il dispositivo da mostrare: quello scelto se c'è ancora, se no il primo. */
export function sceltoFra(
  dispositivi: readonly DispositivoLontano[],
  scelto: string | null,
): string | null {
  if (scelto !== null && dispositivi.some((d) => d.chiave === scelto)) return scelto;
  return dispositivi[0]?.chiave ?? null;
}
