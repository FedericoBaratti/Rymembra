/**
 * Le scorciatoie dell'icona del telefono (l'icona di Rymembra tenuta premuta):
 * «Cerca», più l'ultima playlist e l'ultimo artista ascoltati.
 *
 * Kotlin manda la voce a Rust, Rust la tiene finché la finestra la prende
 * (`telefono:apri`, poi `telefono_scorciatoia_in_attesa`), e qui la voce
 * diventa dove andare. Le scorciatoie le scrive Rust (`per_le_scorciatoie`),
 * ma una fissata sulla schermata può sopravvivere alla sua playlist: chi apre
 * deve saper finire da un'altra parte.
 */
import type { Contesto } from "./ipc";

/** Dove porta una scorciatoia. */
export type DoveApre = { tipo: "cerca" } | { tipo: "contesto"; contesto: Contesto };

/**
 * La voce di una scorciatoia: `cerca`, o `playlist:<id>` o `artista:<nome>`.
 * `null` per tutto il resto: l'attività è esportata, e un'altra app può
 * mandarle quel che vuole.
 */
export function doveApre(voce: string): DoveApre | null {
  if (voce === "cerca") return { tipo: "cerca" };
  const due = voce.indexOf(":");
  if (due <= 0) return null;
  const tipo = voce.slice(0, due);
  const chiave = voce.slice(due + 1);
  if (chiave === "") return null;
  if (tipo === "playlist" && !/^[1-9]\d{0,15}$/.test(chiave)) return null;
  if (tipo !== "playlist" && tipo !== "artista") return null;
  return {
    tipo: "contesto",
    contesto: { tipo, chiave, ultimoMs: 0, titolo: null, sottotitolo: null, copertina: null },
  };
}
