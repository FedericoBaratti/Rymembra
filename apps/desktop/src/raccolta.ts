/**
 * La Libreria a lista unica del telefono: quali voci, in che ordine.
 *
 * Come quella di Spotify, la Libreria è **una lista sola**: playlist, cartelle
 * di playlist, album, artisti e «Brani preferiti» insieme, con in cima le voci
 * fissate. Sopra la lista, i chip la filtrano (Playlist, Artisti, Album) e un
 * tasto la ordina: Recenti, Aggiunti di recente, Alfabetico, Autore.
 *
 * Qui c'è solo la decisione, in funzioni pure: lo schermo (`schermate/
 * Raccolta.tsx`) la disegna, e le prove la guardano senza React.
 *
 * # Le voci fissate
 *
 * Stanno in cima nell'ordine in cui le dà il nucleo — la più recente sopra —
 * e solo se la voce c'è nella lista di adesso: un album fissato non compare
 * sotto il chip Playlist, e una playlist fissata che non è ancora arrivata da un
 * altro dispositivo non lascia un buco. Salgono solo alla radice e col campo di
 * ricerca vuoto; dentro una cartella e cercando restano al loro posto, ma il
 * segno lo portano sempre, e con lui il menu e la strisciata che le tolgono.
 * Prima lì sembravano non fissate: una playlist fissata e poi spostata in una
 * cartella non si poteva più togliere, e contava per il tetto di 20.
 *
 * # Le scelte che si ricordano
 *
 * Filtro, ordine e vista si salvano in `ui.raccolta` come JSON (vedi
 * `preferenze.rs`): il nucleo non li capisce, e la lettura qui è indulgente —
 * un valore che non si riconosce vale quello di serie.
 */
import type {
  Album,
  Artista,
  CartellaDiPlaylist,
  Fissato,
  Playlist,
  RaccoltaLibreria,
  TipoFissato,
} from "./ipc";
import { eScaricata } from "./scaricati";

/** I chip che filtrano la lista; «tutto» è nessun chip acceso. */
export type FiltroRaccolta = "tutto" | "playlist" | "artisti" | "album";

/** Gli ordini della lista. */
export type OrdineRaccolta = "recenti" | "aggiunti" | "alfabetico" | "autore";

/** Lista o griglia. */
export type FormaRaccolta = "lista" | "griglia";

/** Quel che si ricorda di come si guarda la Libreria. */
export interface SceltaRaccolta {
  filtro: FiltroRaccolta;
  ordine: OrdineRaccolta;
  forma: FormaRaccolta;
}

export const SCELTA_DI_SERIE: SceltaRaccolta = {
  filtro: "tutto",
  ordine: "recenti",
  forma: "lista",
};

export const ORDINI_RACCOLTA: readonly OrdineRaccolta[] = [
  "recenti",
  "aggiunti",
  "alfabetico",
  "autore",
];

const FILTRI: readonly FiltroRaccolta[] = ["tutto", "playlist", "artisti", "album"];
const FORME: readonly FormaRaccolta[] = ["lista", "griglia"];

function una<T extends string>(valore: unknown, ammessi: readonly T[], serie: T): T {
  return typeof valore === "string" && (ammessi as readonly string[]).includes(valore)
    ? (valore as T)
    : serie;
}

/** Le scelte salvate, campo per campo: quel che non si riconosce vale quello di serie. */
export function leggiScelta(json: string | null): SceltaRaccolta {
  let dentro: Record<string, unknown> = {};
  try {
    const letto: unknown = json === null ? null : JSON.parse(json);
    if (typeof letto === "object" && letto !== null && !Array.isArray(letto)) {
      dentro = letto as Record<string, unknown>;
    }
  } catch {
    // Illeggibile: tutto di serie.
  }
  return {
    filtro: una(dentro.filtro, FILTRI, SCELTA_DI_SERIE.filtro),
    ordine: una(dentro.ordine, ORDINI_RACCOLTA, SCELTA_DI_SERIE.ordine),
    forma: una(dentro.forma, FORME, SCELTA_DI_SERIE.forma),
  };
}

/** Una voce della lista. */
export type VoceRaccolta =
  | { tipo: "preferiti"; brani: number }
  | { tipo: "playlist"; playlist: Playlist }
  | { tipo: "cartella"; cartella: CartellaDiPlaylist }
  | { tipo: "album"; album: Album }
  | { tipo: "artista"; artista: Artista };

/** Il tipo e la chiave con cui una voce si fissa (`raccolta_fissati`). */
export function fissatoDi(voce: VoceRaccolta): { tipo: TipoFissato; chiave: string } {
  switch (voce.tipo) {
    case "preferiti":
      return { tipo: "preferiti", chiave: "" };
    case "playlist":
      return { tipo: "playlist", chiave: voce.playlist.key };
    case "cartella":
      return { tipo: "cartella_playlist", chiave: voce.cartella.chiave };
    case "album":
      return { tipo: "album", chiave: voce.album.albumKey };
    case "artista":
      return { tipo: "artista", chiave: voce.artista.name };
  }
}

/** Una chiave sola per voce: per React, e per riconoscere le fissate. */
export function chiaveDi(voce: VoceRaccolta): string {
  const { tipo, chiave } = fissatoDi(voce);
  return `${tipo}:${chiave}`;
}

/** Il nome con cui una voce si legge e si ordina. */
export function nomeDi(voce: VoceRaccolta, preferiti: string): string {
  switch (voce.tipo) {
    case "preferiti":
      return preferiti;
    case "playlist":
      return voce.playlist.name;
    case "cartella":
      return voce.cartella.nome;
    case "album":
      return voce.album.title;
    case "artista":
      return voce.artista.name;
  }
}

/** Chi firma la voce, per l'ordine «Autore»: l'artista di un album, il nome per il resto. */
function autoreDi(voce: VoceRaccolta, preferiti: string): string {
  return voce.tipo === "album" ? voce.album.artist : nomeDi(voce, preferiti);
}

/** Minuscole e senza accenti: «Björk» si trova scrivendo «bjork». */
export function piega(testo: string): string {
  return testo.normalize("NFD").replace(/\p{M}/gu, "").toLocaleLowerCase();
}

/** La chiave di un contesto ascoltato che corrisponde alla voce, se ce n'è una. */
function contestoDi(voce: VoceRaccolta): string | null {
  switch (voce.tipo) {
    case "preferiti":
      return "preferiti:";
    case "playlist":
      return `playlist:${voce.playlist.id}`;
    case "album":
      return `album:${voce.album.albumKey}`;
    case "artista":
      return `artista:${voce.artista.name}`;
    case "cartella":
      return null;
  }
}

/** Quel che serve per mettere insieme la lista. */
export interface Ingredienti {
  raccolta: RaccoltaLibreria;
  album: readonly Album[];
  artisti: readonly Artista[];
  /** Quanti brani preferiti ci sono. */
  preferiti: number;
  scelta: SceltaRaccolta;
  /** La cartella di playlist aperta, o `null` alla radice. */
  cartellaAperta: string | null;
  /** Il campo di ricerca della Libreria. */
  cerca: string;
  /** Il nome di «Brani preferiti» nella lingua di chi legge. */
  nomePreferiti: string;
  /**
   * Il chip «Scaricati»: le raccolte con «Scarica» acceso (`scaricati.ts`), e
   * solo quelle — le playlist anche se stanno in una cartella, gli album, i
   * Brani preferiti —, come il chip di Spotify. `null` col chip spento.
   */
  scaricate?: ReadonlySet<string> | null;
}

/** Una voce della lista, con il segno se è fissata. */
export interface VoceInLista {
  voce: VoceRaccolta;
  chiave: string;
  fissata: boolean;
}

/** Le cartelle vive, per chiave. */
function cartelleVive(raccolta: RaccoltaLibreria): Map<string, CartellaDiPlaylist> {
  return new Map(raccolta.cartelle.map((cartella) => [cartella.chiave, cartella]));
}

/** Le voci della lista, prima di ordinarle: quelle che il filtro e la cartella lasciano. */
function vociAmmesse({
  raccolta,
  album,
  artisti,
  preferiti,
  scelta,
  cartellaAperta,
  scaricate = null,
}: Ingredienti): VoceRaccolta[] {
  if (scaricate !== null && cartellaAperta === null) {
    return vociScaricate(raccolta, album, preferiti, scaricate, scelta.filtro);
  }
  const vive = cartelleVive(raccolta);
  if (cartellaAperta !== null) {
    return raccolta.playlist
      .filter((playlist) => playlist.cartella === cartellaAperta)
      .map((playlist) => ({ tipo: "playlist", playlist }));
  }
  const voci: VoceRaccolta[] = [];
  const { filtro } = scelta;
  if (filtro === "tutto" || filtro === "playlist") {
    voci.push({ tipo: "preferiti", brani: preferiti });
    for (const cartella of raccolta.cartelle) voci.push({ tipo: "cartella", cartella });
    for (const playlist of raccolta.playlist) {
      // Una playlist in una cartella viva sta dentro la cartella; una chiave che
      // non porta a una cartella viva vale la radice.
      if (playlist.cartella !== null && vive.has(playlist.cartella)) continue;
      voci.push({ tipo: "playlist", playlist });
    }
  }
  if (filtro === "tutto" || filtro === "album") {
    for (const uno of album) voci.push({ tipo: "album", album: uno });
  }
  if (filtro === "tutto" || filtro === "artisti") {
    for (const artista of artisti) voci.push({ tipo: "artista", artista });
  }
  return voci;
}

/**
 * Le voci del chip «Scaricati»: vedi `Ingredienti.scaricate`. Gli altri chip
 * valgono insieme a lui, come su Spotify: «Album» e «Scaricati» sono gli album
 * scaricati, e con «Artisti» non resta niente, perché un artista non si scarica.
 */
function vociScaricate(
  raccolta: RaccoltaLibreria,
  album: readonly Album[],
  preferiti: number,
  scaricate: ReadonlySet<string>,
  filtro: FiltroRaccolta,
): VoceRaccolta[] {
  const voci: VoceRaccolta[] = [];
  if (filtro === "tutto" || filtro === "playlist") {
    if (eScaricata(scaricate, "preferiti", "")) voci.push({ tipo: "preferiti", brani: preferiti });
    for (const playlist of raccolta.playlist) {
      if (eScaricata(scaricate, "playlist", playlist.key)) voci.push({ tipo: "playlist", playlist });
    }
  }
  if (filtro === "tutto" || filtro === "album") {
    for (const uno of album) {
      if (eScaricata(scaricate, "album", uno.albumKey)) voci.push({ tipo: "album", album: uno });
    }
  }
  return voci;
}

const COLLATORE = new Intl.Collator(undefined, { numeric: true, sensitivity: "base" });

/** Il momento con cui una voce si ordina in «Recenti» e in «Aggiunti». */
function momenti(ingredienti: Ingredienti): {
  recente: (voce: VoceRaccolta) => number;
  aggiunta: (voce: VoceRaccolta) => number;
} {
  const { raccolta } = ingredienti;
  const ascoltati = new Map<string, number>();
  for (const contesto of raccolta.contesti) {
    ascoltati.set(`${contesto.tipo}:${contesto.chiave}`, contesto.ultimoMs);
  }
  const aggiunta = (voce: VoceRaccolta): number => {
    switch (voce.tipo) {
      case "preferiti":
        return 0;
      case "playlist":
        return voce.playlist.createdAt;
      case "cartella":
        return voce.cartella.atMs;
      case "album":
        return raccolta.albumAggiunti[voce.album.albumKey] ?? 0;
      case "artista":
        return raccolta.artistiAggiunti[voce.artista.name] ?? 0;
    }
  };
  const recente = (voce: VoceRaccolta): number => {
    if (voce.tipo === "cartella") {
      // Una cartella è recente quanto la più recente delle sue playlist.
      let piu = voce.cartella.atMs;
      for (const playlist of raccolta.playlist) {
        if (playlist.cartella !== voce.cartella.chiave) continue;
        piu = Math.max(piu, ascoltati.get(`playlist:${playlist.id}`) ?? 0, playlist.createdAt);
      }
      return piu;
    }
    const chiave = contestoDi(voce);
    // Come Spotify: «Recenti» mette insieme quel che si è ascoltato e quel che
    // si è appena aggiunto, il più recente dei due.
    return Math.max(chiave === null ? 0 : (ascoltati.get(chiave) ?? 0), aggiunta(voce));
  };
  return { recente, aggiunta };
}

/** Le voci ordinate, senza le fissate in cima. */
function ordina(voci: VoceRaccolta[], ingredienti: Ingredienti): VoceRaccolta[] {
  const { ordine } = ingredienti.scelta;
  const nome = (voce: VoceRaccolta) => nomeDi(voce, ingredienti.nomePreferiti);
  const alfabetico = (a: VoceRaccolta, b: VoceRaccolta) =>
    COLLATORE.compare(nome(a), nome(b)) || chiaveDi(a).localeCompare(chiaveDi(b));
  const { recente, aggiunta } = momenti(ingredienti);
  const perMomento = (quando: (voce: VoceRaccolta) => number) => (a: VoceRaccolta, b: VoceRaccolta) =>
    quando(b) - quando(a) || alfabetico(a, b);
  const confronto =
    ordine === "recenti"
      ? perMomento(recente)
      : ordine === "aggiunti"
        ? perMomento(aggiunta)
        : ordine === "autore"
          ? (a: VoceRaccolta, b: VoceRaccolta) =>
              COLLATORE.compare(
                autoreDi(a, ingredienti.nomePreferiti),
                autoreDi(b, ingredienti.nomePreferiti),
              ) || alfabetico(a, b)
          : alfabetico;
  return [...voci].sort(confronto);
}

/** Se la voce risponde al campo di ricerca della Libreria. */
function risponde(voce: VoceRaccolta, cerca: string, nomePreferiti: string): boolean {
  const parole = piega(cerca).split(/\s+/).filter((parola) => parola !== "");
  if (parole.length === 0) return true;
  const testo = piega(
    voce.tipo === "album"
      ? `${voce.album.title} ${voce.album.artist}`
      : nomeDi(voce, nomePreferiti),
  );
  return parole.every((parola) => testo.includes(parola));
}

/**
 * La lista della Libreria: le fissate in cima, nell'ordine del nucleo, poi il
 * resto nell'ordine scelto.
 *
 * Col campo di ricerca pieno le fissate non salgono: si cerca una cosa, e la
 * cima la deciderebbe un gesto fatto per un altro motivo. Dentro una cartella
 * nemmeno. Il segno invece c'è sempre (vedi «Le voci fissate»).
 */
export function vociDellaRaccolta(ingredienti: Ingredienti): VoceInLista[] {
  const cercando = ingredienti.cerca.trim() !== "";
  const voci = vociAmmesse(ingredienti).filter((voce) =>
    risponde(voce, ingredienti.cerca, ingredienti.nomePreferiti),
  );
  const ordinate = ordina(voci, ingredienti);
  const fissate = new Map<string, number>();
  ingredienti.raccolta.fissati.forEach((fissato: Fissato, posto) => {
    fissate.set(`${fissato.tipo}:${fissato.chiave}`, posto);
  });
  const salgono = ingredienti.cartellaAperta === null && !cercando;
  const sopra: VoceInLista[] = [];
  const sotto: VoceInLista[] = [];
  for (const voce of ordinate) {
    const chiave = chiaveDi(voce);
    const fissata = fissate.has(chiave);
    (salgono && fissata ? sopra : sotto).push({ voce, chiave, fissata });
  }
  sopra.sort((a, b) => (fissate.get(a.chiave) ?? 0) - (fissate.get(b.chiave) ?? 0));
  return [...sopra, ...sotto];
}

/** Se la voce è fissata adesso. */
export function eFissata(fissati: readonly Fissato[], voce: VoceRaccolta): boolean {
  const { tipo, chiave } = fissatoDi(voce);
  return fissati.some((fissato) => fissato.tipo === tipo && fissato.chiave === chiave);
}


/** Una riga dell'elenco delle playlist nella barra laterale del computer. */
export type RigaDellaBarra =
  | { tipo: "playlist"; playlist: Playlist; fissata: boolean }
  | {
      tipo: "cartella";
      cartella: CartellaDiPlaylist;
      fissata: boolean;
      /** Le sue playlist, nell'ordine dell'elenco. */
      playlist: Playlist[];
      /**
       * Le chiavi delle sue playlist fissate (fissate alla radice e poi
       * spostate qui, o da un altro dispositivo): non salgono, ma portano il
       * segno, come il menu che dice «Togli».
       */
      fissate: ReadonlySet<string>;
    };

/**
 * L'elenco delle playlist della barra laterale del computer, nel suo stile: le
 * voci fissate in cima nell'ordine del nucleo, poi le cartelle, poi le
 * playlist della radice nell'ordine in cui arrivano.
 *
 * Le regole sono quelle della Libreria del telefono: una playlist sta dentro
 * la sua cartella se la cartella è viva, altrimenti alla radice; dentro una
 * cartella una playlist fissata non sale, ma il segno lo porta (prima no, e il
 * menu diceva «Togli» a una riga senza segno). Album, artisti e «Brani
 * preferiti» la barra li ha già fra le destinazioni, e qui non entrano.
 */
export function righeDellaBarra(
  playlist: readonly Playlist[],
  cartelle: readonly CartellaDiPlaylist[],
  fissati: readonly Fissato[],
): RigaDellaBarra[] {
  const vive = new Set(cartelle.map((cartella) => cartella.chiave));
  const posto = new Map<string, number>();
  fissati.forEach((fissato, i) => posto.set(`${fissato.tipo}:${fissato.chiave}`, i));
  const righe: RigaDellaBarra[] = [
    ...cartelle.map((cartella) => {
      const dentro = playlist.filter((p) => p.cartella === cartella.chiave);
      return {
        tipo: "cartella" as const,
        cartella,
        fissata: posto.has(`cartella_playlist:${cartella.chiave}`),
        playlist: dentro,
        fissate: new Set(
          dentro.filter((p) => posto.has(`playlist:${p.key}`)).map((p) => p.key),
        ),
      };
    }),
    ...playlist
      .filter((p) => p.cartella === null || !vive.has(p.cartella))
      .map((p) => ({
        tipo: "playlist" as const,
        playlist: p,
        fissata: posto.has(`playlist:${p.key}`),
      })),
  ];
  const chiave = (riga: RigaDellaBarra) =>
    riga.tipo === "cartella"
      ? `cartella_playlist:${riga.cartella.chiave}`
      : `playlist:${riga.playlist.key}`;
  const sopra = righe
    .filter((riga) => riga.fissata)
    .sort((a, b) => (posto.get(chiave(a)) ?? 0) - (posto.get(chiave(b)) ?? 0));
  return [...sopra, ...righe.filter((riga) => !riga.fissata)];
}
