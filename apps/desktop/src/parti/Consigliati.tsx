/**
 * I brani da aggiungere a una playlist fatta a mano: i consigliati in fondo
 * alla pagina, e il foglio «Aggiungi».
 *
 * **I consigliati** stanno sotto i brani della playlist, come su Spotify: dieci
 * brani della libreria che le somigliano e che lei non ha, scelti dal nucleo
 * (`autoplay::consigliati`, senza rete: la radio di Rymembra a partire da
 * qualche brano della playlist). Il «+» ne aggiunge uno con un tocco;
 * «Aggiorna» ne chiede altri dieci.
 *
 * **Il foglio «Aggiungi»** è lo stesso elenco con un campo sopra: vuoto mostra
 * i consigliati, scrivendo cerca nella libreria.
 *
 * Un brano aggiunto resta nell'elenco col segno di spunta: sparire sotto il
 * dito farebbe toccare il «+» di quello dopo. E il «+» conta una volta sola
 * (`useAggiunti`).
 */
import { useEffect, useRef, useState } from "react";

import { Copertina } from "../Copertina";
import { nomeArtista } from "../formato";
import { ipc, type Brano, type OrigineLibreria } from "../ipc";
import { t } from "../lingue";
import { Foglio } from "./Foglio";
import { Icona } from "./Icone";

/** Quanti risultati mostra la ricerca del foglio. */
const RISULTATI = 30;

/**
 * I brani aggiunti da qui in questa visita — il segno di spunta — e il «+» che
 * li aggiunge.
 *
 * Un brano conta dal tocco, non dalla risposta: prima il segno arrivava con la
 * risposta del nucleo, e un doppio tocco, o un secondo tocco mentre la
 * playlist si scriveva, lo aggiungeva due volte. Un brano che non entra torna
 * libero, e il prossimo tocco riprova.
 */
function useAggiunti(
  onAggiungi: (brano: Brano) => Promise<void>,
  onErrore: (e: unknown) => void,
): [ReadonlySet<number>, (brano: Brano) => void] {
  const [aggiunti, setAggiunti] = useState<ReadonlySet<number>>(new Set());
  const presi = useRef(new Set<number>());
  const aggiungi = (brano: Brano) => {
    if (presi.current.has(brano.id)) return;
    presi.current.add(brano.id);
    onAggiungi(brano)
      .then(() => setAggiunti((prima) => new Set(prima).add(brano.id)))
      .catch((e: unknown) => {
        presi.current.delete(brano.id);
        onErrore(e);
      });
  };
  return [aggiunti, aggiungi];
}

function RigaDaAggiungere({
  brano,
  aggiunto,
  onAggiungi,
}: {
  brano: Brano;
  aggiunto: boolean;
  onAggiungi: (brano: Brano) => void;
}) {
  return (
    <li className="voce-raccolta riga-da-aggiungere">
      <span className="apri-voce-raccolta">
        <span className="copertina-raccolta" aria-hidden="true">
          {brano.coverArtHash !== null ? (
            <Copertina hash={brano.coverArtHash} titolo={brano.album} />
          ) : (
            <Icona nome="i-track" dim={22} />
          )}
        </span>
        <span className="testi-raccolta">
          <span className="nome-raccolta" dir="auto">
            {brano.title}
          </span>
          <span className="sotto-raccolta" dir="auto">
            {nomeArtista(brano.artist)}
          </span>
        </span>
      </span>
      <button
        type="button"
        className="tasto-altro"
        aria-label={
          aggiunto
            ? t("playlist.addedTrack", { titolo: brano.title })
            : t("playlist.addTrack", { titolo: brano.title })
        }
        aria-pressed={aggiunto}
        disabled={aggiunto}
        onClick={() => onAggiungi(brano)}
      >
        <Icona nome={aggiunto ? "i-check" : "i-plus"} dim={22} />
      </button>
    </li>
  );
}

/** Le righe dei consigliati, e «Aggiorna». */
function ElencoConsigliati({
  playlist,
  aggiunti,
  onAggiungi,
  onErrore,
}: {
  playlist: number;
  aggiunti: ReadonlySet<number>;
  onAggiungi: (brano: Brano) => void;
  onErrore: (e: unknown) => void;
}) {
  const [giro, setGiro] = useState(0);
  const [brani, setBrani] = useState<readonly Brano[] | null>(null);
  useEffect(() => {
    let annullato = false;
    ipc
      .playlistConsigliati(playlist, giro)
      .then((letti) => {
        if (!annullato) setBrani(letti);
      })
      .catch(onErrore);
    return () => {
      annullato = true;
    };
  }, [playlist, giro, onErrore]);

  if (brani === null) return null;
  return (
    <section className="consigliati">
      <div className="testa-sezione-cerca">
        <h2>{t("playlist.suggested.title")}</h2>
        <button type="button" className="svuota-recenti" onClick={() => setGiro((n) => n + 1)}>
          {t("playlist.suggested.refresh")}
        </button>
      </div>
      {brani.length === 0 ? (
        <p className="vuoto-raccolta">{t("playlist.suggested.none")}</p>
      ) : (
        <ul className="voci-raccolta">
          {brani.map((brano) => (
            <RigaDaAggiungere
              key={brano.id}
              brano={brano}
              aggiunto={aggiunti.has(brano.id)}
              onAggiungi={onAggiungi}
            />
          ))}
        </ul>
      )}
    </section>
  );
}

/**
 * I consigliati sotto i brani di una playlist fatta a mano. `aggiunti` sono i
 * brani aggiunti da qui in questa visita: il segno di spunta.
 */
export function Consigliati({
  playlist,
  onAggiungi,
  onErrore,
}: {
  playlist: number;
  onAggiungi: (brano: Brano) => Promise<void>;
  onErrore: (e: unknown) => void;
}) {
  const [aggiunti, aggiungi] = useAggiunti(onAggiungi, onErrore);
  return (
    <ElencoConsigliati
      playlist={playlist}
      aggiunti={aggiunti}
      onAggiungi={aggiungi}
      onErrore={onErrore}
    />
  );
}

/** Il foglio «Aggiungi a questa playlist»: un campo, i consigliati o i trovati. */
export function AggiungiBrani({
  playlist,
  nome,
  origine,
  onAggiungi,
  onErrore,
  onChiudi,
}: {
  playlist: number;
  nome: string;
  origine: OrigineLibreria | undefined;
  onAggiungi: (brano: Brano) => Promise<void>;
  onErrore: (e: unknown) => void;
  onChiudi: () => void;
}) {
  const [frase, setFrase] = useState("");
  const [trovati, setTrovati] = useState<readonly Brano[]>([]);
  // La frase a cui `trovati` risponde: «nessun brano» si dice solo quando la
  // risposta a quel che c'è scritto è arrivata, non mentre la si aspetta.
  const [cercata, setCercata] = useState<string | null>(null);
  const [aggiunti, aggiungi] = useAggiunti(onAggiungi, onErrore);
  const cercando = frase.trim() !== "";
  useEffect(() => {
    if (!cercando) return;
    let annullato = false;
    // Un attimo di pazienza fra le lettere: una domanda per parola, non per tasto.
    const attesa = window.setTimeout(() => {
      ipc
        .cerca(frase, 0, RISULTATI, origine)
        .then((letti) => {
          if (annullato) return;
          setTrovati(letti);
          setCercata(frase);
        })
        .catch(onErrore);
    }, 140);
    return () => {
      annullato = true;
      window.clearTimeout(attesa);
    };
  }, [frase, cercando, origine, onErrore]);

  return (
    <Foglio
      etichetta={t("playlist.add.title", { nome })}
      classe="foglio-alto"
      onChiudi={onChiudi}
      testata={
        <div className="testata-foglio">
          <div className="titoli-foglio">
            <span className="titolo-foglio" dir="auto">
              {t("playlist.add.title", { nome })}
            </span>
          </div>
        </div>
      }
    >
      {/* Nel corpo e non nella testata: la testata è la presa da cui il foglio
          si trascina giù, e il dito lì è del gesto. */}
      <div className="campo-cerca campo-raccolta">
        <Icona nome="i-search" dim={18} />
        <input
          className="campo-barra"
          type="search"
          enterKeyHint="search"
          aria-label={t("search.placeholder")}
          placeholder={t("search.placeholder")}
          value={frase}
          onChange={(e) => setFrase(e.target.value)}
          spellCheck={false}
          autoCapitalize="none"
          autoCorrect="off"
        />
      </div>
      {cercando && cercata === frase && trovati.length === 0 ? (
        <p className="vuoto-raccolta">{t("page.find.none")}</p>
      ) : cercando ? (
        <ul className="voci-raccolta">
          {trovati.map((brano) => (
            <RigaDaAggiungere
              key={brano.id}
              brano={brano}
              aggiunto={aggiunti.has(brano.id)}
              onAggiungi={aggiungi}
            />
          ))}
        </ul>
      ) : (
        <ElencoConsigliati
          playlist={playlist}
          aggiunti={aggiunti}
          onAggiungi={aggiungi}
          onErrore={onErrore}
        />
      )}
    </Foglio>
  );
}
