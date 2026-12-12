/**
 * Ordinare e filtrare i brani di una playlist o di un album, sul telefono.
 *
 * «Ordina» cambia solo come la pagina li mostra — come su Spotify: l'ordine
 * della playlist resta quello che le si è dato, e «Personalizzato» lo ritrova.
 * «Aggiunti di recente» mette prima i brani entrati da poco nella libreria:
 * una riga di playlist non sa quando è entrata nella playlist, e l'identificativo
 * di un brano cresce con l'ordine in cui la libreria lo ha conosciuto.
 *
 * «Cerca nella playlist» (anche negli album) tiene le righe il cui titolo,
 * artista o album contiene la frase, senza badare a maiuscole e accenti.
 */
import type { Brano } from "./ipc";
import { piega } from "./raccolta";

export type OrdinePagina = "personalizzato" | "titolo" | "artista" | "album" | "aggiunti";

export const ORDINI_PAGINA: readonly OrdinePagina[] = [
  "personalizzato",
  "titolo",
  "artista",
  "album",
  "aggiunti",
];

const collatore = new Intl.Collator(undefined, { sensitivity: "base", numeric: true });

/**
 * I brani nell'ordine scelto. Con «Personalizzato» torna lo stesso elenco —
 * lo stesso oggetto: chi lo riceve sa che gli indici sono quelli veri.
 */
export function ordinaBrani(brani: Brano[], ordine: OrdinePagina): Brano[] {
  if (ordine === "personalizzato") return brani;
  const copia = [...brani];
  switch (ordine) {
    case "titolo":
      return copia.sort((a, b) => collatore.compare(a.title, b.title));
    case "artista":
      return copia.sort(
        (a, b) =>
          collatore.compare(a.artist, b.artist) ||
          collatore.compare(a.album, b.album) ||
          (a.trackNumber ?? 0) - (b.trackNumber ?? 0),
      );
    case "album":
      return copia.sort(
        (a, b) =>
          collatore.compare(a.album, b.album) ||
          (a.discNumber ?? 0) - (b.discNumber ?? 0) ||
          (a.trackNumber ?? 0) - (b.trackNumber ?? 0),
      );
    case "aggiunti":
      return copia.sort((a, b) => b.id - a.id);
  }
}

/**
 * Le righe che contengono la frase. Con la frase vuota torna lo stesso
 * elenco, come `ordinaBrani`.
 */
export function filtraBrani(brani: Brano[], frase: string): Brano[] {
  const cercata = piega(frase.trim());
  if (cercata === "") return brani;
  return brani.filter((b) => piega(`${b.title} ${b.artist} ${b.album}`).includes(cercata));
}
