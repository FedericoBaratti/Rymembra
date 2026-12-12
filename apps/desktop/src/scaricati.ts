/**
 * I download come Spotify, dal lato della finestra: quali raccolte hanno
 * «Scarica» acceso. Le regole — quel che scende, quel che se ne va — stanno nel
 * nucleo (`rymembra_app::scaricati`); qui c'è solo l'insieme da cui i tasti
 * sanno se sono accesi.
 */
import type { RaccoltaScaricata, TipoScaricabile } from "./ipc/lontano";

/** La chiave di una raccolta nell'insieme: tipo e chiave. */
export function chiaveScaricata(tipo: TipoScaricabile, chiave: string): string {
  return `${tipo}:${chiave}`;
}

/** L'insieme delle raccolte accese, da quel che il nucleo risponde. */
export function insiemeDelle(raccolte: readonly RaccoltaScaricata[]): ReadonlySet<string> {
  return new Set(raccolte.map((r) => chiaveScaricata(r.tipo, r.chiave)));
}

/** Se `tipo`/`chiave` ha «Scarica» acceso. */
export function eScaricata(
  insieme: ReadonlySet<string>,
  tipo: TipoScaricabile,
  chiave: string,
): boolean {
  return insieme.has(chiaveScaricata(tipo, chiave));
}

/** Nessuna raccolta: prima della prima lettura, e sul PC. */
export const NESSUNA: ReadonlySet<string> = new Set();
