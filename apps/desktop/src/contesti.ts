/**
 * Da quale contesto parte la musica.
 *
 * «Recenti» — l'ordine di serie della Libreria del telefono — e la griglia in
 * cima alla Home mettono prima quel che si è ascoltato da poco: un album, una
 * playlist, un artista, i Brani preferiti, un genere. Il nucleo ne tiene gli
 * ultimi duecento (`contesti_ascoltati`, solo su questa macchina); qui si
 * decide quale contesto ha la pagina da cui si è premuto «Riproduci».
 *
 * Una pagina che non è un contesto — tutti i Brani, la ricerca, la Home — non
 * ne ha: suonare da lì non cambia i recenti, come su Spotify.
 */
import type { TipoContesto } from "./ipc";
import type { Pagina } from "./pagina";

export interface ContestoAscoltato {
  tipo: TipoContesto;
  /** Vedi `Contesto.chiave` in `ipc/libreria.ts`. */
  chiave: string;
}

/** Il contesto della pagina che si guarda, o `null` se non è un contesto. */
export function contestoDellaPagina(pagina: Pagina): ContestoAscoltato | null {
  switch (pagina.tipo) {
    case "album":
      return { tipo: "album", chiave: pagina.album.albumKey };
    case "playlist":
      return { tipo: "playlist", chiave: String(pagina.playlist.id) };
    case "artista":
      return { tipo: "artista", chiave: pagina.artista.name };
    case "genere":
      return { tipo: "genere", chiave: pagina.genere.nome };
    case "libreria":
      return pagina.vista === "preferiti" ? { tipo: "preferiti", chiave: "" } : null;
    default:
      return null;
  }
}
