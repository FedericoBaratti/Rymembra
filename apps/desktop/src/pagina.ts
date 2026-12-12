/**
 * Quale pagina si sta guardando.
 *
 * Non è uno stato solo: è la precedenza fra `vista`, la ricerca, la playlist
 * aperta, l'album aperto e l'artista aperto. Per anni quella precedenza è
 * stata scritta due volte in `App.tsx`, una per l'intestazione e una per il
 * corpo, e le due potevano divergere — e divergevano: aprire un album dalla
 * pagina di un artista dava le tracce dell'album sotto il titolo
 * dell'artista, senza copertina, senza «Riproduci», e con un tasto
 * «‹ Artisti» che portava **avanti** nella pagina dell'album.
 *
 * Adesso la scrive questa funzione, una volta, e l'intestazione e il corpo
 * guardano lo stesso risultato. Lo guarda anche lo Studio, che sceglie la
 * pagina da mettere sulla tela con le stesse parole.
 *
 * # Perché la Home sta in fondo e non in cima
 *
 * Sopra la ricerca voleva dire che dalla schermata su cui l'applicazione apre
 * la ricerca non funzionava: quel che si sta cercando è ciò che si vuole
 * vedere. Sopra l'album voleva dire che un disco aperto da un ripiano della
 * Home avrebbe rimesso la Home: `apriAlbum` scrive l'album e lascia `vista`
 * dov'è. Le pagine di servizio — Esplora, importazioni, impostazioni — restano
 * in cima perché là non c'è niente da cercare in libreria e niente da aprire.
 */
import type { Album, Artista, Genere, Playlist } from "./ipc";
import type { Vista } from "./parti/Navigazione";

/**
 * Le pagine di servizio: non cercano in libreria e non aprono niente.
 *
 * `cronologia` è del telefono: si apre dal pannello laterale come le
 * Impostazioni, ed è di servizio come loro — un elenco di ascolti, non un posto
 * in cui si cerca.
 */
export type PaginaDiServizio =
  | "esplora"
  | "importazioni"
  | "impostazioni"
  | "cronologia";

/** Le viste della libreria, quando niente è aperto sopra di loro. */
export type VistaLibreria = Exclude<Vista, PaginaDiServizio | "home" | "cerca">;

// Le di servizio una per una e non `{ tipo: PaginaDiServizio }`: così
// ogni confronto su `tipo` ne toglie una, e dopo le tre resta la libreria.
export type Pagina =
  | { tipo: "esplora" }
  | { tipo: "importazioni" }
  | { tipo: "impostazioni" }
  | { tipo: "cronologia" }
  | { tipo: "ricerca" }
  | { tipo: "playlist"; playlist: Playlist }
  | { tipo: "album"; album: Album }
  | { tipo: "artista"; artista: Artista }
  // La pagina di un genere, che si apre dai riquadri di Cerca e dalla griglia
  // dei recenti del telefono. Sotto l'album e l'artista: «Vai all'album» da una
  // sua riga apre il disco sopra di lei, e chiudendolo ci si ritorna.
  | { tipo: "genere"; genere: Genere }
  | { tipo: "home" }
  // La scheda Cerca del telefono col campo vuoto. Sotto la ricerca, perché
  // appena si scrive la pagina è quella dei risultati; e sotto l'album e
  // l'artista, perché un disco aperto da un risultato sta sopra la scheda da cui
  // lo si è aperto, e chiudendolo si torna lì.
  | { tipo: "cerca" }
  | { tipo: "libreria"; vista: VistaLibreria };

/** Quel che decide la pagina. */
export interface StatoPagina {
  vista: Vista;
  /** C'è qualcosa nella casella di ricerca. */
  cercando: boolean;
  playlist: Playlist | null;
  album: Album | null;
  artista: Artista | null;
  /** Il genere aperto: solo il telefono ne apre. */
  genere?: Genere | null | undefined;
}

export function diServizio(vista: Vista): vista is PaginaDiServizio {
  return (
    vista === "esplora" ||
    vista === "importazioni" ||
    vista === "impostazioni" ||
    vista === "cronologia"
  );
}

/** La pagina che si sta guardando. Aggiungendo un caso, va aggiunto qui. */
export function paginaCorrente(stato: StatoPagina): Pagina {
  if (diServizio(stato.vista)) return { tipo: stato.vista };
  if (stato.cercando) return { tipo: "ricerca" };
  if (stato.playlist !== null) return { tipo: "playlist", playlist: stato.playlist };
  if (stato.album !== null) return { tipo: "album", album: stato.album };
  if (stato.artista !== null) return { tipo: "artista", artista: stato.artista };
  if (stato.genere != null) return { tipo: "genere", genere: stato.genere };
  if (stato.vista === "home") return { tipo: "home" };
  if (stato.vista === "cerca") return { tipo: "cerca" };
  return { tipo: "libreria", vista: stato.vista };
}

/**
 * La pagina in una stringa: due pagine diverse, due stringhe diverse.
 *
 * La legge il recinto del corpo (`RecintoErrori` in `Recinto.tsx`) per
 * rialzarsi da solo: una pagina caduta non deve restare caduta quando se ne
 * apre un'altra, e «un'altra» vuol dire anche un altro album, un'altra
 * playlist, un altro artista — non solo un altro tipo di pagina.
 */
export function chiaveDiPagina(pagina: Pagina): string {
  switch (pagina.tipo) {
    case "playlist":
      return `playlist:${pagina.playlist.id}`;
    case "album":
      return `album:${pagina.album.albumKey}`;
    case "artista":
      return `artista:${pagina.artista.name}`;
    case "genere":
      return `genere:${pagina.genere.nome}`;
    case "libreria":
      return `libreria:${pagina.vista}`;
    default:
      return pagina.tipo;
  }
}
