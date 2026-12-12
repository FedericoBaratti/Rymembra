/**
 * La Libreria del telefono: la lista unica.
 *
 * Playlist, cartelle di playlist, album, artisti e «Brani preferiti» in una
 * lista sola, con in cima le voci fissate — la Libreria di Spotify, nell'aspetto
 * di Rymembra. Quali voci e in che ordine lo decide `raccolta.ts`; qui c'è il
 * disegno e i gesti:
 *
 * - **i chip**: Playlist, Artisti, Album filtrano la lista; Brani e Cartelle
 *   aprono le viste di sempre; Scaricati mostra le raccolte con «Scarica»
 *   acceso — playlist, album, Brani preferiti —, come il chip di Spotify (prima
 *   passava all'origine «Questo dispositivo», cioè a tutta la musica del
 *   telefono);
 * - **l'ordine** e **lista o griglia**, che si ricordano (`ui.raccolta`);
 * - **cerca nella Libreria**, un campo che si apre dalla lente e che Indietro
 *   chiude;
 * - **il tocco** apre la voce; **la pressione lunga** (o ⋮) apre il suo menu,
 *   con Fissa e Sposta nella cartella; **la strisciata a destra** la fissa o la
 *   sfissa;
 * - **una cartella** si apre qui dentro, e Indietro ne esce.
 *
 * Le voci possono essere migliaia: con «Tutti» gli album e gli artisti di ogni
 * dispositivo, 3569 in una libreria vera. Disegnate tutte, erano quasi
 * trentasettemila nodi, e ogni tocco che ridisegnava la lista — un filtro,
 * un'origine, un fissato — teneva fermo il telefono per mezzo secondo. Si
 * disegnano solo quelle in vista, con la finestra di `virtuale.ts` come negli
 * altri elenchi lunghi: le righe sono alte uguale (il nome sta su una riga), e
 * la griglia ha tre colonne fisse.
 */
import { memo, useEffect, useMemo, useRef, useState, type RefObject } from "react";

import { Copertina } from "../Copertina";
import { brani_, nomeArtista, titoloAlbum } from "../formato";
import {
  ipc,
  type Album,
  type Artista,
  type CartellaDiPlaylist,
  type OrigineLibreria,
  type Playlist,
  type RaccoltaLibreria,
} from "../ipc";
import { t } from "../lingue";
import type { Apertura } from "../Menu";
import { suIndietro } from "../indietro";
import { Icona, type NomeIcona } from "../parti/Icone";
import {
  ORDINI_RACCOLTA,
  leggiScelta,
  nomeDi,
  vociDellaRaccolta,
  type FiltroRaccolta,
  type OrdineRaccolta,
  type SceltaRaccolta,
  type VoceInLista,
  type VoceRaccolta,
} from "../raccolta";
import { useStrisciaADestra } from "../striscia";
import { useVirtuale } from "../virtuale";

/** Quel che la Libreria sa fare con una voce: lo fa `App`. */
export interface ManiDellaRaccolta {
  onApri: (voce: VoceRaccolta) => void;
  /** Il menu di una voce; le cartelle servono a «Sposta nella cartella». */
  onMenu: (
    e: React.MouseEvent,
    voce: VoceRaccolta,
    fissata: boolean,
    cartelle: readonly CartellaDiPlaylist[],
  ) => void;
  onFissa: (voce: VoceRaccolta, fissare: boolean) => void;
}

/** Le mani di una riga: il menu sa già le cartelle. */
type ManiDellaVoce = Omit<ManiDellaRaccolta, "onMenu"> & {
  onMenu: (e: React.MouseEvent, voce: VoceRaccolta, fissata: boolean) => void;
};

function etichettaOrdine(ordine: OrdineRaccolta): string {
  switch (ordine) {
    case "recenti":
      return t("library.sort.recents");
    case "aggiunti":
      return t("library.sort.added");
    case "alfabetico":
      return t("library.sort.alpha");
    case "autore":
      return t("library.sort.creator");
  }
}

/** La riga sotto il nome: che cosa è, e di chi. */
function sottotitoloDi(voce: VoceRaccolta): string {
  switch (voce.tipo) {
    case "preferiti":
      return `${t("library.kind.playlist")} · ${brani_(voce.brani)}`;
    case "playlist":
      return `${voce.playlist.isSmart ? t("page.playlist.smart") : t("library.kind.playlist")} · ${brani_(voce.playlist.tracks)}`;
    case "cartella":
      return `${t("library.kind.folder")} · ${t("library.folder.count", { n: voce.cartella.playlist })}`;
    case "album":
      return `${t("library.kind.album")} · ${nomeArtista(voce.album.artist)}`;
    case "artista":
      return t("library.kind.artist");
  }
}

/** L'icona di chi non ha una copertina. */
function iconaDi(voce: VoceRaccolta): NomeIcona {
  switch (voce.tipo) {
    case "preferiti":
      return "i-heart-f";
    case "cartella":
      return "i-folder";
    case "playlist":
      return voce.playlist.isSmart ? "i-wand" : "i-list";
    case "album":
      return "i-album";
    case "artista":
      return "i-artist";
  }
}

function copertinaDi(voce: VoceRaccolta): string | null {
  switch (voce.tipo) {
    case "playlist":
      return voce.playlist.coverArtHash;
    case "album":
      return voce.album.coverArtHash;
    case "artista":
      return voce.artista.covers[0] ?? null;
    default:
      return null;
  }
}

function nomeVisto(voce: VoceRaccolta): string {
  if (voce.tipo === "album") return titoloAlbum(voce.album.title);
  if (voce.tipo === "artista") return nomeArtista(voce.artista.name);
  return nomeDi(voce, t("nav.favorites"));
}

const Voce = memo(function Voce({
  voce,
  fissata,
  griglia,
  mani,
}: {
  voce: VoceRaccolta;
  fissata: boolean;
  griglia: boolean;
  mani: ManiDellaVoce;
}) {
  // Anche nella griglia, col ⋮ qui sotto: prima la tessera aveva solo la
  // pressione lunga, che non si vede e che non tutti sanno fare.
  const striscia = useStrisciaADestra<HTMLLIElement>(() => mani.onFissa(voce, !fissata));
  const nome = nomeVisto(voce);
  const hash = copertinaDi(voce);
  return (
    <li
      ref={striscia.ref}
      className="voce-raccolta"
      data-tipo={voce.tipo}
      onPointerDown={striscia.onPointerDown}
    >
      <button
        type="button"
        className="apri-voce-raccolta"
        onClick={() => mani.onApri(voce)}
        onContextMenu={(e) => mani.onMenu(e, voce, fissata)}
      >
        <span className="copertina-raccolta" aria-hidden="true">
          {hash !== null ? (
            <Copertina hash={hash} titolo={nome} />
          ) : (
            <Icona nome={iconaDi(voce)} dim={griglia ? 40 : 24} />
          )}
        </span>
        <span className="testi-raccolta">
          <span className="nome-raccolta" dir="auto">
            {nome}
          </span>
          <span className="sotto-raccolta">
            {fissata && (
              <span className="segno-fissata" role="img" aria-label={t("library.pinned")}>
                <Icona nome="i-mark" dim={12} />
              </span>
            )}
            {sottotitoloDi(voce)}
          </span>
        </span>
      </button>
      <button
        type="button"
        className="tasto-altro"
        aria-label={t("row.more", { titolo: nome })}
        onClick={(e) => mani.onMenu(e, voce, fissata)}
      >
        <Icona nome="i-dots-v" dim={20} />
      </button>
    </li>
  );
});

/** I chip in cima: tre filtri, due porte, e Scaricati. */
function Chip({
  scelta,
  onFiltro,
  onBrani,
  onCartelle,
  scaricati,
  onScaricati,
}: {
  scelta: SceltaRaccolta;
  onFiltro: (filtro: FiltroRaccolta) => void;
  onBrani: () => void;
  onCartelle: () => void;
  scaricati: boolean;
  onScaricati: () => void;
}) {
  const filtro = (chiave: Exclude<FiltroRaccolta, "tutto">, etichetta: string) => (
    <button
      type="button"
      className="pillola-libreria"
      aria-pressed={scelta.filtro === chiave}
      onClick={() => onFiltro(scelta.filtro === chiave ? "tutto" : chiave)}
    >
      {etichetta}
    </button>
  );
  return (
    <div className="pillole-libreria chip-raccolta" role="group" aria-label={t("library.chips.aria")}>
      {filtro("playlist", t("library.kind.playlists"))}
      {filtro("artisti", t("nav.artists"))}
      {filtro("album", t("nav.albums"))}
      <button type="button" className="pillola-libreria" aria-pressed={scaricati} onClick={onScaricati}>
        {t("library.downloaded")}
      </button>
      <button type="button" className="pillola-libreria" onClick={onBrani}>
        {t("nav.tracks")}
      </button>
      <button type="button" className="pillola-libreria" onClick={onCartelle}>
        {t("nav.folders")}
      </button>
    </div>
  );
}

export function Raccolta({
  playlist,
  preferiti,
  origine,
  cartellaAperta,
  giro,
  versioneLibreria,
  scaricate,
  onBrani,
  onCartelle,
  apriMenu,
  onErrore,
  mani,
  scorrevole,
}: {
  /** Le playlist di `App`: quando cambiano, la Libreria si rilegge. */
  playlist: readonly Playlist[];
  /** Quanti brani preferiti. */
  preferiti: number;
  origine: OrigineLibreria | undefined;
  cartellaAperta: string | null;
  /** Cresce quando fissate o cartelle sono cambiate: si rileggono. */
  giro: number;
  /**
   * Cambia quando la musica è cambiata (una scansione, un'importazione): gli
   * album e gli artisti si rileggono. Non con `giro`: fissare una voce non
   * cambia gli album, e rileggerli tutti a ogni tocco sarebbe peso per niente.
   */
  versioneLibreria: string;
  /** Le raccolte con «Scarica» acceso, per il chip «Scaricati». */
  scaricate: ReadonlySet<string>;
  onBrani: () => void;
  onCartelle: () => void;
  apriMenu: (apertura: Apertura) => void;
  onErrore: (e: unknown) => void;
  mani: ManiDellaRaccolta;
  /** Lo scorrevole della pagina (`overflow-y: auto`): la finestra lo segue. */
  scorrevole: RefObject<HTMLElement | null>;
}) {
  const [dati, setDati] = useState<RaccoltaLibreria | null>(null);
  const [album, setAlbum] = useState<readonly Album[]>([]);
  const [artisti, setArtisti] = useState<readonly Artista[]>([]);
  const [scelta, setScelta] = useState<SceltaRaccolta | null>(null);
  const [cerca, setCerca] = useState<string | null>(null);
  // Il chip «Scaricati»: non si ricorda, come la ricerca.
  const [soloScaricate, setSoloScaricate] = useState(false);

  // Indietro con la ricerca aperta la chiude, e si resta nella Libreria: prima
  // risaliva dritto alla Home. Nascosta sotto `<Activity>` (`VISTE_TENUTE` in
  // `App.tsx`) l'effetto non c'è, e con lui il gestore.
  const cercando = cerca !== null;
  useEffect(() => {
    if (!cercando) return;
    return suIndietro(() => {
      setCerca(null);
      return true;
    });
  }, [cercando]);

  useEffect(() => {
    let annullato = false;
    ipc
      .raccoltaUi()
      .then((json) => {
        if (!annullato) setScelta(leggiScelta(json));
      })
      .catch(() => {
        if (!annullato) setScelta(leggiScelta(null));
      });
    return () => {
      annullato = true;
    };
  }, []);

  useEffect(() => {
    let annullato = false;
    ipc
      .raccoltaVoci()
      .then((letta) => {
        if (!annullato) setDati(letta);
      })
      .catch(onErrore);
    return () => {
      annullato = true;
    };
  }, [playlist, giro, onErrore]);

  const chiaveOrigine = JSON.stringify(origine ?? null);
  useEffect(() => {
    let annullato = false;
    Promise.all([ipc.album(0, Number.MAX_SAFE_INTEGER, origine), ipc.artisti(origine)])
      .then(([tuttiGliAlbum, tuttiGliArtisti]) => {
        if (annullato) return;
        setAlbum(tuttiGliAlbum);
        setArtisti(tuttiGliArtisti);
      })
      .catch(onErrore);
    return () => {
      annullato = true;
    };
    // La chiave e non l'oggetto: un'origine uguale ricreata non rilegge niente.
  }, [chiaveOrigine, versioneLibreria, onErrore]);

  const cartelle = dati?.cartelle;
  const maniDellaVoce: ManiDellaVoce = useMemo(
    () => ({
      ...mani,
      onMenu: (e, voce, fissata) => mani.onMenu(e, voce, fissata, cartelle ?? []),
    }),
    [mani, cartelle],
  );

  const scegli = (nuova: SceltaRaccolta) => {
    setScelta(nuova);
    ipc.raccoltaUiScrivi(JSON.stringify(nuova)).catch(onErrore);
  };

  const voci: VoceInLista[] = useMemo(
    () =>
      dati === null || scelta === null
        ? []
        : vociDellaRaccolta({
            raccolta: dati,
            album,
            artisti,
            preferiti,
            scelta,
            cartellaAperta,
            cerca: cerca ?? "",
            nomePreferiti: t("nav.favorites"),
            scaricate: soloScaricate ? scaricate : null,
          }),
    [dati, album, artisti, preferiti, scelta, cartellaAperta, cerca, soloScaricate, scaricate],
  );

  const elenco = useRef<HTMLUListElement>(null);
  const griglia = scelta?.forma === "griglia";
  const finestra = useVirtuale({
    totale: voci.length,
    contenitore: scorrevole,
    ancora: elenco,
    selettoreRiga: ".voce-raccolta",
    griglia,
    // Sta sotto un `<Activity>`: tornando da una playlist lo scorrimento è
    // quello lasciato.
    memoria: true,
    // Un altro filtro, ordine, forma, origine, cartella o ricerca è un altro
    // elenco: si torna in cima. Un fissato no, e lo scorrimento resta.
    chiave: JSON.stringify([
      scelta?.filtro,
      scelta?.ordine,
      scelta?.forma,
      cartellaAperta,
      chiaveOrigine,
      cerca,
      soloScaricate,
    ]),
  });

  if (dati === null || scelta === null) {
    return <div className="raccolta" aria-busy="true" />;
  }

  /**
   * Il posto delle righe che non si disegnano. In griglia occupa una riga sua,
   * che si porta dietro lo spazio fra due righe: lo si toglie, come in
   * `pagliaDiGriglia`. Un `li` e non un `div`, perché sta in un `ul`.
   */
  const paglia = (chiave: string, righe: number) =>
    righe <= 0 ? null : (
      <li
        key={chiave}
        className="paglia"
        role="presentation"
        style={
          griglia
            ? {
                gridColumn: "1 / -1",
                height: Math.max(righe * finestra.altezza - finestra.scarto, 0),
              }
            : { height: righe * finestra.altezza }
        }
      />
    );
  return (
    <div className="raccolta">
      {cartellaAperta === null && (
        <Chip
          scelta={scelta}
          onFiltro={(filtro) => scegli({ ...scelta, filtro })}
          onBrani={onBrani}
          onCartelle={onCartelle}
          scaricati={soloScaricate}
          onScaricati={() => setSoloScaricate((prima) => !prima)}
        />
      )}
      <div className="comandi-raccolta">
        <button
          type="button"
          className="tasto-barra"
          aria-label={t("library.search")}
          aria-pressed={cerca !== null}
          onClick={() => setCerca(cerca === null ? "" : null)}
        >
          <Icona nome="i-search" dim={20} />
        </button>
        <button
          type="button"
          className="ordine-raccolta"
          onClick={(e) => {
            const riquadro = e.currentTarget.getBoundingClientRect();
            apriMenu({
              x: riquadro.left,
              y: riquadro.bottom + 4,
              testata: { titolo: t("sort.heading") },
              voci: ORDINI_RACCOLTA.map((ordine) => ({
                etichetta: etichettaOrdine(ordine),
                azione: () => scegli({ ...scelta, ordine }),
                scelta: ordine === scelta.ordine,
              })),
            });
          }}
        >
          <Icona nome="i-sort" dim={18} />
          {etichettaOrdine(scelta.ordine)}
        </button>
        <button
          type="button"
          className="tasto-barra"
          aria-label={griglia ? t("library.asList") : t("library.asGrid")}
          onClick={() => scegli({ ...scelta, forma: griglia ? "lista" : "griglia" })}
        >
          <Icona nome={griglia ? "i-list" : "i-layers"} dim={20} />
        </button>
      </div>
      {cerca !== null && (
        <div className="campo-cerca campo-raccolta">
          <Icona nome="i-search" dim={18} />
          <input
            className="campo-barra"
            type="search"
            enterKeyHint="search"
            placeholder={t("library.search.placeholder")}
            value={cerca}
            // Aperto per scriverci: il fuoco ci va subito.
            autoFocus
            onChange={(e) => setCerca(e.target.value)}
            spellCheck={false}
            autoCapitalize="none"
            autoCorrect="off"
          />
        </div>
      )}
      {voci.length === 0 ? (
        <p className="vuoto-raccolta">
          {cerca !== null && cerca.trim() !== ""
            ? t("library.search.none")
            : cartellaAperta !== null
              ? t("library.folder.empty")
              : soloScaricate
                ? t("library.downloaded.none")
                : t("library.empty")}
        </p>
      ) : (
        <ul
          ref={elenco}
          className="voci-raccolta"
          data-forma={scelta.forma}
          data-scorso={finestra.scorso || undefined}
        >
          {paglia("sopra", finestra.sopra)}
          {voci.slice(finestra.primo, finestra.ultimo).map(({ voce, chiave, fissata }) => (
            <Voce key={chiave} voce={voce} fissata={fissata} griglia={griglia} mani={maniDellaVoce} />
          ))}
          {paglia("sotto", finestra.sotto)}
        </ul>
      )}
    </div>
  );
}
