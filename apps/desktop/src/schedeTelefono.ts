/**
 * Le tre schede del telefono, «Crea», e dove porta Indietro.
 *
 * Sul telefono la navigazione è una barra in basso con tre schede — Home, Cerca,
 * Libreria — e un quarto tasto, «Crea», che non è una scheda: apre un foglio
 * (nuova playlist, playlist intelligente, cartella di playlist, Ascolta
 * insieme). È la barra di Spotify, nell'aspetto di Rymembra.
 *
 * Quel che stava nella quarta scheda, «Altro» — le Impostazioni, le
 * importazioni, Ascolta insieme, i dispositivi, le donazioni — sta adesso nel
 * **pannello laterale** (`parti/PannelloLaterale.tsx`), che si apre dal segno di
 * Rymembra in alto a sinistra delle tre pagine di partenza, insieme a «Recenti»
 * (la cronologia). Le pagine che si aprono da lì non sono di nessuna scheda: la
 * barra in basso resta accesa sulla scheda da cui si è aperto il pannello
 * (`rientro`), e Indietro ci torna.
 *
 * # Una scheda non è uno stato
 *
 * La scheda accesa si **ricava** da quel che si guarda — la `Pagina` e la
 * `vista` sotto di lei — e non si tiene a parte. Una seconda fonte per la stessa
 * domanda sarebbe di nuovo il difetto che `pagina.ts` racconta: due risposte che
 * divergono, e una barra che dice Libreria sopra la pagina della Home. Così un
 * album aperto da un ripiano della Home lascia accesa la Home, perché `vista`
 * resta `"home"` sotto di lui; e lo stesso disco aperto dalla Libreria accende
 * la Libreria.
 *
 * «Brani preferiti» e le cartelle, invece, sono viste della Libreria e non
 * pagine sopra una vista: aperti da un riquadro dei recenti della Home
 * (`daCasa`) lasciano accesa la Home, e Indietro ci torna, come per Spotify.
 * Prima saltavano alla scheda Libreria, e Indietro portava alla sua lista.
 *
 * # Indietro
 *
 * Android ha una regola che ogni app rispetta e che la mano conosce: Indietro
 * risale **dentro** la scheda fino alla sua prima pagina, poi torna alla Home, e
 * dalla Home esce. La scala delle chiusure di `App.tsx` copre già il dentro —
 * lo schermo intero, il menu, il pannello, la selezione, la ricerca, l'album,
 * l'artista — e `passoIndietroTelefono` aggiunge quel che sul computer non
 * serve: la playlist aperta, la sezione delle Impostazioni, le pagine del
 * pannello, le viste dentro la Libreria e il ritorno fra le schede.
 */
import type { Pagina, VistaLibreria } from "./pagina";
import type { NomeIcona } from "./parti/Icone";
import type { Vista } from "./parti/Navigazione";

export type SchedaTelefono = "home" | "cerca" | "libreria";

/**
 * Le viste che stanno dentro la scheda Libreria.
 *
 * La prima è la sua radice, la lista unica (`raccolta`). Le altre ci si aprono
 * sopra: i brani e le cartelle dai chip della lista, i preferiti dalla voce
 * fissata «Brani preferiti»; album e artisti sono le viste del computer, che
 * sul telefono la lista unica filtra da sé, e ci si arriva scegliendo un
 * dispositivo dal pannello (`vistaPerIlFiltro`).
 */
export const VISTE_LIBRERIA: readonly VistaLibreria[] = [
  "raccolta",
  "album",
  "artisti",
  "brani",
  "cartelle",
  "preferiti",
];

/** Una vista che sta dentro la scheda Libreria. */
export function eDellaLibreria(vista: Vista): vista is VistaLibreria {
  return (VISTE_LIBRERIA as readonly Vista[]).includes(vista);
}

/** I due segmenti della scheda Cerca: in libreria, o fuori (Esplora). */
export type SegmentoCerca = "cerca" | "esplora";

/** Le pagine che si aprono dal pannello laterale: non sono di nessuna scheda. */
export function eDelPannello(vista: Vista): boolean {
  return vista === "impostazioni" || vista === "importazioni" || vista === "cronologia";
}

/**
 * A quale scheda appartiene una vista, senza niente aperto sopra. `daCasa`: la
 * vista della Libreria è stata aperta da un riquadro della Home.
 */
function schedaDellaVista(vista: Vista, daCasa = false): SchedaTelefono {
  if (vista === "home") return "home";
  if (vista === "cerca" || vista === "esplora") return "cerca";
  if (eDelPannello(vista)) return "home";
  return daCasa ? "home" : "libreria";
}

/**
 * La scheda accesa per la pagina che si guarda.
 *
 * La ricerca è sempre di Cerca, qualunque sia la vista sotto: sul telefono il
 * campo sta solo lì, e una ricerca rimasta da una sessione di prima si
 * ritrova dove la si può svuotare. Album, artista e playlist stanno nella
 * scheda da cui li si è aperti; le pagine del pannello in quella da cui si è
 * aperto il pannello (`rientro`). Una vista della Libreria aperta dalla Home
 * (`daCasa`) sta nella Home.
 */
export function schedaDi(
  pagina: Pagina,
  vista: Vista,
  rientro: Vista = "home",
  daCasa = false,
): SchedaTelefono {
  switch (pagina.tipo) {
    case "ricerca":
    case "cerca":
    case "esplora":
      return "cerca";
    case "impostazioni":
    case "importazioni":
    case "cronologia":
      return schedaDellaVista(rientro, daCasa);
    case "home":
      return "home";
    case "libreria":
      return daCasa ? "home" : "libreria";
    case "playlist":
    case "album":
    case "artista":
    case "genere":
      return schedaDellaVista(vista, daCasa);
  }
}

/**
 * La vista da cui comincia una scheda.
 *
 * La Libreria riparte sempre dalla lista unica, come Spotify: i filtri e
 * l'ordine se li ricorda lei (`ui.raccolta`). Cerca riparte dall'ultimo
 * segmento: tornare a una scheda vuol dire ritrovarla com'era.
 */
export function radiceDellaScheda(scheda: SchedaTelefono, segmento: SegmentoCerca): Vista {
  switch (scheda) {
    case "home":
      return "home";
    case "libreria":
      return "raccolta";
    case "cerca":
      return segmento;
  }
}

/** Quel che Indietro fa sul telefono, dopo la scala comune di `App.tsx`. */
export type PassoIndietro =
  /** Chiude la playlist aperta. */
  | "playlist"
  /** Esce dalla cartella di playlist aperta nella Libreria. */
  | "cartella"
  /** Dalla sezione delle Impostazioni all'elenco delle sezioni. */
  | "sezioni"
  /** Va a un'altra vista. */
  | { vai: Vista }
  /** Niente da chiudere: l'app va in secondo piano. */
  | null;

/**
 * Il passo di Indietro quando la scala comune non ha chiuso niente.
 *
 * Nell'ordine: la playlist aperta, la cartella di playlist aperta nella
 * Libreria, la sezione delle Impostazioni, le pagine
 * aperte dal pannello — che tornano dove si era aperto il pannello
 * (`rientro`) —, le viste dentro la Libreria, che tornano alla lista unica (o
 * alla Home, se da lì le si è aperte: `daCasa`), e infine la radice di
 * qualunque scheda, che torna alla Home. Dalla Home non c'è
 * un passo: `null`, e `MainActivity` manda l'app dietro senza chiuderla.
 *
 * Una sezione aperta **da fuori** (`sezioneDaFuori`: «Collega un
 * dispositivo» o «Cartelle della musica» nel pannello, un avviso) non passa
 * dall'elenco delle sezioni: chi ci è entrato da lì non l'ha mai visto.
 */
export function passoIndietroTelefono({
  vista,
  playlistAperta,
  cartellaAperta = false,
  dentroLaSezione,
  sezioneDaFuori = false,
  rientro = "home",
  daCasa = false,
}: {
  vista: Vista;
  playlistAperta: boolean;
  /** C'è una cartella di playlist aperta nella lista unica. */
  cartellaAperta?: boolean;
  dentroLaSezione: boolean;
  sezioneDaFuori?: boolean;
  /** Dove si era quando si è aperto il pannello laterale. */
  rientro?: Vista;
  /** La vista della Libreria è stata aperta da un riquadro della Home. */
  daCasa?: boolean;
}): PassoIndietro {
  if (playlistAperta) return "playlist";
  if (vista === "raccolta" && cartellaAperta) return "cartella";
  if (vista === "impostazioni" && dentroLaSezione && !sezioneDaFuori) return "sezioni";
  if (eDelPannello(vista)) {
    return { vai: eDelPannello(rientro) ? "home" : rientro };
  }
  if (eDellaLibreria(vista) && vista !== "raccolta") {
    return { vai: daCasa ? "home" : "raccolta" };
  }
  if (vista !== "home") return { vai: "home" };
  return null;
}

/** Le schede in fila, con la loro icona. Il testo lo mette chi le disegna. */
export const SCHEDE: readonly (readonly [SchedaTelefono, NomeIcona])[] = [
  ["home", "i-home"],
  ["cerca", "i-search"],
  ["libreria", "i-libreria"],
];
