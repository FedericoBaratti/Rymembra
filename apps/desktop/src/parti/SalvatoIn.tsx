/**
 * «Salvato in»: dove sta un brano, e dove lo si vuole.
 *
 * Come il foglio di Spotify: «Brani preferiti» e le playlist fatte a mano, ognuna
 * con la sua spunta, più «Nuova playlist». Le spunte si cambiano liberamente, e
 * «Fatto» applica **solo le differenze**: una playlist che aveva il brano e lo
 * tiene non si tocca, una che lo perde lo perde ovunque ci stesse
 * (`playlistTogliIlBrano`) — si toglie una spunta, non una riga.
 *
 * Le playlist intelligenti non ci sono: l'appartenenza la decidono le regole.
 *
 * Sul telefono è un foglio, sul computer una finestrella: ci si arriva dal «+»
 * pieno (`Salva.tsx`), dall'avviso «Cambia», e sul computer dal cuore pieno.
 */
import { useEffect, useState, type ReactNode } from "react";

import { Copertina } from "../Copertina";
import { Dialogo } from "../Dialogo";
import { brani_, nomeArtista } from "../formato";
import { ipc, type Brano, type Playlist } from "../ipc";
import { t } from "../lingue";
import { MOBILE } from "../piattaforma";
import { Foglio, useChiudiFoglio } from "./Foglio";
import { Icona } from "./Icone";

/** Quel che «Fatto» ha cambiato, perché `App` aggiorni elenchi e pagine. */
export interface EsitoSalvatoIn {
  /** Il nuovo valore del cuore, se è cambiato. */
  preferito: boolean | null;
  /** Le playlist toccate, com'erano dopo. */
  playlist: Playlist[];
}

function Spunta({
  nome,
  sotto,
  copertina,
  scelta,
  onScelta,
}: {
  nome: string;
  sotto: string;
  copertina: ReactNode;
  scelta: boolean;
  onScelta: (scelta: boolean) => void;
}) {
  return (
    <li>
      <label className="scelta-salvato">
        <span className="copertina-salvato" aria-hidden="true">
          {copertina}
        </span>
        <span className="testi-salvato">
          <span className="nome-salvato" dir="auto">
            {nome}
          </span>
          <span className="sotto-salvato">{sotto}</span>
        </span>
        <input
          type="checkbox"
          className="spunta-salvato"
          checked={scelta}
          onChange={(e) => onScelta(e.target.checked)}
        />
      </label>
    </li>
  );
}

function Scelte({
  brano,
  playlist,
  onFatto,
  onCreata,
  onErrore,
  onAnnulla,
}: {
  brano: Brano;
  playlist: readonly Playlist[];
  onFatto: (esito: EsitoSalvatoIn) => void;
  /**
   * Una playlist è nata da qui: esiste già, col brano dentro, anche se poi si
   * annulla. `App` rilegge l'elenco: senza, la playlist nuova mancava dalla
   * barra, da «Aggiungi a playlist» e dal «Salvato in» dopo, fino al riavvio.
   */
  onCreata: () => void;
  onErrore: (e: unknown) => void;
  /**
   * Sul computer, la finestrella: «Annulla» e la chiusura dopo «Fatto». Sul
   * telefono non c'è, e si chiude il foglio, scivolando.
   */
  onAnnulla: (() => void) | undefined;
}) {
  const chiudiFoglio = useChiudiFoglio();
  const chiudi = onAnnulla ?? chiudiFoglio;
  const [preferito, setPreferito] = useState(brano.liked);
  /** Le playlist che il brano ha adesso: `null` finché il nucleo non risponde. */
  const [dentro, setDentro] = useState<ReadonlySet<number> | null>(null);
  const [scelte, setScelte] = useState<ReadonlySet<number>>(new Set());
  /** Le playlist create da qui: hanno già il brano. */
  const [nuove, setNuove] = useState<readonly Playlist[]>([]);
  const [nome, setNome] = useState<string | null>(null);
  const [occupato, setOccupato] = useState(false);

  useEffect(() => {
    let annullato = false;
    ipc
      .playlistConIlBrano(brano.id)
      .then((ids) => {
        if (annullato) return;
        setDentro(new Set(ids));
        setScelte(new Set(ids));
      })
      .catch(onErrore);
    return () => {
      annullato = true;
    };
  }, [brano.id, onErrore]);

  const aMano = [...nuove, ...playlist.filter((p) => !p.isSmart && !nuove.some((n) => n.id === p.id))];
  const alterna = (id: number, scelta: boolean) =>
    setScelte((prima) => {
      const dopo = new Set(prima);
      if (scelta) dopo.add(id);
      else dopo.delete(id);
      return dopo;
    });

  const crea = async () => {
    const pulito = (nome ?? "").trim();
    if (pulito === "") return;
    setOccupato(true);
    try {
      const { playlist: creata } = await ipc.playlistCreaEAggiungi(pulito, [brano.id]);
      onCreata();
      setNuove((prima) => [creata, ...prima]);
      setDentro((prima) => new Set(prima ?? []).add(creata.id));
      alterna(creata.id, true);
      setNome(null);
    } catch (e) {
      onErrore(e);
    } finally {
      setOccupato(false);
    }
  };

  const fatto = async () => {
    if (dentro === null) return;
    setOccupato(true);
    const toccate: Playlist[] = [...nuove];
    // Quel che il brano ha adesso, passo per passo: se un passo cade, un
    // secondo «Fatto» rifà solo quel che manca. Prima rifaceva anche le
    // aggiunte già riuscite, e il brano entrava due volte.
    const ora = new Set(dentro);
    try {
      for (const p of aMano) {
        const prima = ora.has(p.id);
        const dopo = scelte.has(p.id);
        if (prima === dopo) continue;
        const cambiata = dopo
          ? (await ipc.playlistAggiungi(p.id, [brano.id])).playlist
          : await ipc.playlistTogliIlBrano(p.id, brano.id);
        if (dopo) ora.add(p.id);
        else ora.delete(p.id);
        toccate.push(cambiata);
      }
      onFatto({ preferito: preferito === brano.liked ? null : preferito, playlist: toccate });
      chiudi();
    } catch (e) {
      // Quel che è già passato resta: lo si dice ad `App`, che rilegge.
      setDentro(ora);
      onFatto({ preferito: null, playlist: toccate });
      onErrore(e);
      setOccupato(false);
    }
  };

  return (
    <div className="salvato-in" aria-busy={dentro === null || occupato}>
      <ul className="scelte-salvato">
        <Spunta
          nome={t("nav.favorites")}
          sotto={t("savedIn.favorites.sub")}
          copertina={<Icona nome="i-heart-f" dim={20} />}
          scelta={preferito}
          onScelta={setPreferito}
        />
        {dentro !== null &&
          aMano.map((p) => (
            <Spunta
              key={p.id}
              nome={p.name}
              sotto={brani_(p.tracks)}
              copertina={
                p.coverArtHash !== null ? (
                  <Copertina hash={p.coverArtHash} titolo={p.name} />
                ) : (
                  <Icona nome="i-list" dim={20} />
                )
              }
              scelta={scelte.has(p.id)}
              onScelta={(scelta) => alterna(p.id, scelta)}
            />
          ))}
      </ul>
      {nome === null ? (
        <button
          type="button"
          className="bottone minuto btn-ghost nuova-salvato"
          disabled={occupato}
          onClick={() => setNome("")}
        >
          <Icona nome="i-plus" dim={14} />
          {t("playlist.new")}
        </button>
      ) : (
        <form
          className="crea-playlist"
          onSubmit={(e) => {
            e.preventDefault();
            void crea();
          }}
        >
          <input
            className="campo field-input"
            placeholder={t("addTo.newName")}
            aria-label={t("addTo.newName")}
            value={nome}
            maxLength={200}
            spellCheck={false}
            autoFocus
            onChange={(e) => setNome(e.target.value)}
          />
          <button
            type="submit"
            className="bottone primario"
            disabled={occupato || nome.trim() === ""}
          >
            {t("addTo.create")}
          </button>
        </form>
      )}
      <div className="tasti-finestrella">
        {onAnnulla !== undefined && (
          <button type="button" className="bottone" onClick={onAnnulla}>
            {t("common.cancel")}
          </button>
        )}
        <button
          type="button"
          className="bottone btn-accent"
          disabled={dentro === null || occupato}
          onClick={() => void fatto()}
        >
          {t("savedIn.done")}
        </button>
      </div>
    </div>
  );
}

export function SalvatoIn({
  brano,
  playlist,
  onFatto,
  onCreata,
  onErrore,
  onChiudi,
}: {
  brano: Brano;
  playlist: readonly Playlist[];
  onFatto: (esito: EsitoSalvatoIn) => void;
  /** Vedi la stessa voce di `Scelte`. */
  onCreata: () => void;
  onErrore: (e: unknown) => void;
  onChiudi: () => void;
}) {
  const scelte = (annulla: (() => void) | undefined) => (
    <Scelte
      brano={brano}
      playlist={playlist}
      onFatto={onFatto}
      onCreata={onCreata}
      onErrore={onErrore}
      onAnnulla={annulla}
    />
  );
  if (!MOBILE) {
    return (
      <Dialogo
        titolo={t("savedIn.title")}
        classe="finestrella stretta glass-modal"
        onChiudi={onChiudi}
      >
        {scelte(onChiudi)}
      </Dialogo>
    );
  }
  return (
    <Foglio
      etichetta={t("savedIn.title")}
      classe="foglio-alto"
      onChiudi={onChiudi}
      testata={
        <div className="testata-foglio">
          <span className="copertina-foglio" aria-hidden="true">
            <Copertina hash={brano.coverArtHash} titolo={brano.album} />
          </span>
          <div className="titoli-foglio">
            <span className="titolo-foglio">{t("savedIn.title")}</span>
            <span className="sotto-foglio" dir="auto">
              {brano.title} · {nomeArtista(brano.artist)}
            </span>
          </div>
        </div>
      }
    >
      {scelte(undefined)}
    </Foglio>
  );
}
