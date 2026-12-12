/**
 * La scheda Cerca del telefono: la pagina d'arrivo e i risultati a gruppi.
 *
 * Col campo vuoto (`ArrivoCerca`): le **ricerche recenti**, ognuna con la sua
 * «×» e «Cancella tutto» in testa, e sotto i **riquadri dei generi** della
 * libreria; il tocco su un genere apre la sua pagina. Come la pagina d'arrivo
 * di Cerca di Spotify, con i generi della musica che si ha invece delle
 * categorie di un catalogo.
 *
 * Scrivendo (`RisultatiTelefono`): i chip — Brani, Artisti, Album, Playlist —
 * e, senza chip, il **risultato principale** in grande e sotto i gruppi, i
 * primi di ciascuno. Il chip Brani è l'elenco di sempre, con la selezione e
 * tutto il resto; gli altri sono i gruppi interi. Esplora, i cataloghi fuori
 * dalla libreria, resta il secondo segmento della testata.
 *
 * Quali sono i gruppi e quale il risultato principale lo decide il nucleo
 * (`ricerca_raggruppata`); quando una ricerca si ricorda lo decide `App`, che
 * sa quando un risultato è stato toccato.
 */
import { useEffect, useState, type ReactNode } from "react";

import { Copertina } from "../Copertina";
import { brani_, nomeArtista, titoloAlbum } from "../formato";
import {
  ipc,
  type Album,
  type ArtistaTrovato,
  type Brano,
  type Genere,
  type OrigineLibreria,
  type Playlist,
  type RicercaRaggruppata,
} from "../ipc";
import { t } from "../lingue";
import { Icona, type NomeIcona } from "../parti/Icone";
import { StatoVuoto } from "./Libreria";

/** Il chip acceso dei risultati: «tutto» è nessun chip. */
export type SchedaRisultati = "tutto" | "brani" | "artisti" | "album" | "playlist";

/** Quanti per gruppo quando non c'è un chip: il resto è dietro il chip. */
const PRIMI_DEL_GRUPPO = 4;

/** Una tinta per genere, sempre la stessa per lo stesso nome. */
function tintaDi(nome: string): number {
  let somma = 0;
  for (const carattere of nome) somma = (somma * 31 + (carattere.codePointAt(0) ?? 0)) % 997;
  return somma % 6;
}

export function ArrivoCerca({
  recenti,
  onCerca,
  onDimentica,
  onSvuota,
  origine,
  onGenere,
  onErrore,
}: {
  recenti: readonly string[];
  /** Il tocco su una ricerca recente: torna nel campo. */
  onCerca: (frase: string) => void;
  onDimentica: (frase: string) => void;
  onSvuota: () => void;
  origine: OrigineLibreria | undefined;
  onGenere: (genere: Genere) => void;
  onErrore: (e: unknown) => void;
}) {
  const [generi, setGeneri] = useState<readonly Genere[] | null>(null);
  const chiaveOrigine = JSON.stringify(origine ?? null);
  useEffect(() => {
    let annullato = false;
    ipc
      .generiDellaLibreria(origine)
      .then((letti) => {
        if (!annullato) setGeneri(letti);
      })
      .catch(onErrore);
    return () => {
      annullato = true;
    };
    // La chiave e non l'oggetto: un'origine uguale ricreata non rilegge niente.
  }, [chiaveOrigine, onErrore]);

  return (
    <div className="arrivo-cerca">
      {recenti.length > 0 && (
        <section className="sezione-cerca">
          <div className="testa-sezione-cerca">
            <h2>{t("search.recent.title")}</h2>
            <button type="button" className="svuota-recenti" onClick={onSvuota}>
              {t("search.recent.clear")}
            </button>
          </div>
          <ul className="ricerche-recenti">
            {recenti.map((frase) => (
              <li key={frase} className="ricerca-recente">
                <button type="button" className="apri-ricerca-recente" onClick={() => onCerca(frase)}>
                  <Icona nome="i-search" dim={18} />
                  <span dir="auto">{frase}</span>
                </button>
                <button
                  type="button"
                  className="tasto-altro"
                  aria-label={t("search.recent.forget", { frase })}
                  onClick={() => onDimentica(frase)}
                >
                  <Icona nome="i-x" dim={18} />
                </button>
              </li>
            ))}
          </ul>
        </section>
      )}
      <section className="sezione-cerca">
        <div className="testa-sezione-cerca">
          <h2>{t("search.genres.title")}</h2>
        </div>
        {generi !== null && generi.length === 0 && (
          <p className="vuoto-raccolta">{t("search.genres.none")}</p>
        )}
        {generi !== null && generi.length > 0 && (
          <div className="riquadri-generi">
            {generi.map((genere) => (
              <button
                key={genere.nome}
                type="button"
                className="riquadro-genere"
                data-tinta={tintaDi(genere.nome)}
                onClick={() => onGenere(genere)}
              >
                <span className="nome-genere" dir="auto">
                  {genere.nome}
                </span>
                {genere.copertina !== null && (
                  <span className="copertina-genere" aria-hidden="true">
                    <Copertina hash={genere.copertina} titolo={genere.nome} />
                  </span>
                )}
              </button>
            ))}
          </div>
        )}
      </section>
    </div>
  );
}

/** Una riga di un gruppo: un artista, un album, una playlist. */
function Riga({
  tipo,
  nome,
  sotto,
  copertina,
  icona,
  onApri,
}: {
  tipo: "artista" | "album" | "playlist";
  nome: string;
  sotto: string;
  copertina: string | null;
  icona: NomeIcona;
  onApri: () => void;
}) {
  return (
    <li className="voce-raccolta" data-tipo={tipo}>
      <button type="button" className="apri-voce-raccolta" onClick={onApri}>
        <span className="copertina-raccolta" aria-hidden="true">
          {copertina !== null ? <Copertina hash={copertina} titolo={nome} /> : <Icona nome={icona} dim={24} />}
        </span>
        <span className="testi-raccolta">
          <span className="nome-raccolta" dir="auto">
            {nome}
          </span>
          <span className="sotto-raccolta">{sotto}</span>
        </span>
      </button>
    </li>
  );
}

/** Quel che i risultati sanno fare: lo fa `App`, che ricorda la ricerca. */
export interface ManiDeiRisultati {
  onArtista: (artista: ArtistaTrovato) => void;
  onAlbum: (album: Album) => void;
  onPlaylist: (playlist: Playlist) => void;
  /** Suona i brani in cima dei risultati, da quello toccato. */
  onBrano: (brani: readonly Brano[], indice: number) => void;
}

function RigaArtista({ artista, mani }: { artista: ArtistaTrovato; mani: ManiDeiRisultati }) {
  return (
    <Riga
      tipo="artista"
      nome={nomeArtista(artista.nome)}
      sotto={`${t("library.kind.artist")} · ${brani_(artista.brani)}`}
      copertina={artista.copertina}
      icona="i-artist"
      onApri={() => mani.onArtista(artista)}
    />
  );
}

function RigaAlbum({ album, mani }: { album: Album; mani: ManiDeiRisultati }) {
  return (
    <Riga
      tipo="album"
      nome={titoloAlbum(album.title)}
      sotto={`${t("library.kind.album")} · ${nomeArtista(album.artist)}`}
      copertina={album.coverArtHash}
      icona="i-album"
      onApri={() => mani.onAlbum(album)}
    />
  );
}

function RigaPlaylist({ playlist, mani }: { playlist: Playlist; mani: ManiDeiRisultati }) {
  return (
    <Riga
      tipo="playlist"
      nome={playlist.name}
      sotto={`${t("library.kind.playlist")} · ${brani_(playlist.tracks)}`}
      copertina={playlist.coverArtHash}
      icona={playlist.isSmart ? "i-wand" : "i-list"}
      onApri={() => mani.onPlaylist(playlist)}
    />
  );
}

/** Il risultato principale: la cosa cercata, in grande. */
function Principale({ gruppi, mani }: { gruppi: RicercaRaggruppata; mani: ManiDeiRisultati }) {
  const p = gruppi.principale;
  if (p === null) return null;
  let nome = "";
  let sotto = "";
  let copertina: string | null = null;
  let icona: NomeIcona = "i-track";
  let apri: (() => void) | null = null;
  let tipo: string = p.tipo;
  switch (p.tipo) {
    case "artista": {
      const artista = gruppi.artisti.find((a) => a.nome === p.nome);
      if (artista === undefined) return null;
      nome = nomeArtista(artista.nome);
      sotto = t("library.kind.artist");
      copertina = artista.copertina;
      icona = "i-artist";
      apri = () => mani.onArtista(artista);
      break;
    }
    case "album": {
      const album = gruppi.album.find((a) => a.albumKey === p.chiave);
      if (album === undefined) return null;
      nome = titoloAlbum(album.title);
      sotto = `${t("library.kind.album")} · ${nomeArtista(album.artist)}`;
      copertina = album.coverArtHash;
      icona = "i-album";
      apri = () => mani.onAlbum(album);
      break;
    }
    case "playlist": {
      const playlist = gruppi.playlist.find((una) => una.id === p.id);
      if (playlist === undefined) return null;
      nome = playlist.name;
      sotto = t("library.kind.playlist");
      copertina = playlist.coverArtHash;
      icona = "i-list";
      apri = () => mani.onPlaylist(playlist);
      break;
    }
    case "brano": {
      const indice = gruppi.brani.findIndex((b) => b.id === p.id);
      const brano = gruppi.brani[indice];
      if (brano === undefined) return null;
      nome = brano.title;
      sotto = `${t("search.kind.track")} · ${nomeArtista(brano.artist)}`;
      copertina = brano.coverArtHash;
      tipo = "brano";
      apri = () => mani.onBrano(gruppi.brani, indice);
      break;
    }
  }
  return (
    <section className="sezione-cerca">
      <div className="testa-sezione-cerca">
        <h2>{t("search.top")}</h2>
      </div>
      <button type="button" className="risultato-principale" data-tipo={tipo} onClick={apri}>
        <span className="copertina-principale" aria-hidden="true">
          {copertina !== null ? <Copertina hash={copertina} titolo={nome} /> : <Icona nome={icona} dim={40} />}
        </span>
        <span className="nome-principale" dir="auto">
          {nome}
        </span>
        <span className="sotto-principale">{sotto}</span>
      </button>
    </section>
  );
}

function Gruppo({
  titolo,
  onTutti,
  children,
}: {
  titolo: string;
  /** «Mostra tutti»: accende il chip del gruppo. Senza, il gruppo è tutto qui. */
  onTutti?: (() => void) | undefined;
  children: ReactNode;
}) {
  return (
    <section className="sezione-cerca">
      <div className="testa-sezione-cerca">
        <h2>{titolo}</h2>
        {onTutti !== undefined && (
          <button type="button" className="svuota-recenti" onClick={onTutti}>
            {t("search.showAll")}
          </button>
        )}
      </div>
      {children}
    </section>
  );
}

export function RisultatiTelefono({
  query,
  origine,
  scheda,
  onScheda,
  elencoBrani,
  braniInCima,
  mani,
  onErrore,
}: {
  /** La frase, già pigra: vedi `ricerca.ts`. */
  query: string;
  origine: OrigineLibreria | undefined;
  scheda: SchedaRisultati;
  onScheda: (scheda: SchedaRisultati) => void;
  /** L'elenco intero dei brani trovati: il chip Brani. */
  elencoBrani: ReactNode;
  /** I primi brani, disegnati come le righe di ogni elenco. */
  braniInCima: (brani: readonly Brano[]) => ReactNode;
  mani: ManiDeiRisultati;
  onErrore: (e: unknown) => void;
}) {
  const [gruppi, setGruppi] = useState<{ chiave: string; gruppi: RicercaRaggruppata } | null>(null);
  const chiave = `${query}\u0000${JSON.stringify(origine ?? null)}`;
  useEffect(() => {
    if (query.trim() === "") return;
    let annullato = false;
    ipc
      .ricercaRaggruppata(query, origine)
      .then((letti) => {
        if (!annullato) setGruppi({ chiave, gruppi: letti });
      })
      .catch(onErrore);
    return () => {
      annullato = true;
    };
    // La chiave porta la frase e l'origine.
  }, [chiave, onErrore]);

  const chip = (quale: Exclude<SchedaRisultati, "tutto">, etichetta: string) => (
    <button
      type="button"
      className="pillola-libreria"
      aria-pressed={scheda === quale}
      onClick={() => onScheda(scheda === quale ? "tutto" : quale)}
    >
      {etichetta}
    </button>
  );
  const chips = (
    <div className="pillole-libreria chip-raccolta" role="group" aria-label={t("search.chips.aria")}>
      {chip("brani", t("nav.tracks"))}
      {chip("artisti", t("nav.artists"))}
      {chip("album", t("nav.albums"))}
      {chip("playlist", t("library.kind.playlists"))}
    </div>
  );

  if (scheda === "brani") {
    return (
      <div className="risultati-cerca">
        {chips}
        {elencoBrani}
      </div>
    );
  }
  // Le righe di una ricerca di prima non si mostrano sotto la frase nuova.
  const letti = gruppi !== null && gruppi.chiave === chiave ? gruppi.gruppi : null;
  if (letti === null) {
    return (
      <div className="risultati-cerca" aria-busy="true">
        {chips}
      </div>
    );
  }
  const vuoti =
    letti.brani.length === 0 &&
    letti.artisti.length === 0 &&
    letti.album.length === 0 &&
    letti.playlist.length === 0;
  if (vuoti) {
    return (
      <div className="risultati-cerca">
        {chips}
        <StatoVuoto icona="i-search" titolo={t("empty.search.title")} testo={t("empty.search.body")} />
      </div>
    );
  }

  const tutti = scheda === "tutto";
  // Un chip senza niente: lo dice, invece di lasciare i chip sopra il vuoto.
  const delChip =
    scheda === "artisti" ? letti.artisti : scheda === "album" ? letti.album : letti.playlist;
  if (!tutti && delChip.length === 0) {
    return (
      <div className="risultati-cerca">
        {chips}
        <p className="vuoto-raccolta">{t("search.chip.none")}</p>
      </div>
    );
  }
  const quanti = <T,>(elenco: readonly T[]) => (tutti ? elenco.slice(0, PRIMI_DEL_GRUPPO) : elenco);
  const altri = (elenco: readonly unknown[], quale: SchedaRisultati) =>
    tutti && elenco.length > PRIMI_DEL_GRUPPO ? () => onScheda(quale) : undefined;
  return (
    <div className="risultati-cerca">
      {chips}
      {tutti && <Principale gruppi={letti} mani={mani} />}
      {tutti && letti.brani.length > 0 && (
        <Gruppo titolo={t("nav.tracks")} onTutti={altri(letti.brani, "brani")}>
          {braniInCima(letti.brani.slice(0, PRIMI_DEL_GRUPPO))}
        </Gruppo>
      )}
      {(tutti || scheda === "artisti") && letti.artisti.length > 0 && (
        <Gruppo titolo={t("nav.artists")} onTutti={altri(letti.artisti, "artisti")}>
          <ul className="voci-raccolta">
            {quanti(letti.artisti).map((artista) => (
              <RigaArtista key={artista.nome} artista={artista} mani={mani} />
            ))}
          </ul>
        </Gruppo>
      )}
      {(tutti || scheda === "album") && letti.album.length > 0 && (
        <Gruppo titolo={t("nav.albums")} onTutti={altri(letti.album, "album")}>
          <ul className="voci-raccolta">
            {quanti(letti.album).map((album) => (
              <RigaAlbum key={album.albumKey} album={album} mani={mani} />
            ))}
          </ul>
        </Gruppo>
      )}
      {(tutti || scheda === "playlist") && letti.playlist.length > 0 && (
        <Gruppo titolo={t("library.kind.playlists")} onTutti={altri(letti.playlist, "playlist")}>
          <ul className="voci-raccolta">
            {quanti(letti.playlist).map((playlist) => (
              <RigaPlaylist key={playlist.id} playlist={playlist} mani={mani} />
            ))}
          </ul>
        </Gruppo>
      )}
    </div>
  );
}
