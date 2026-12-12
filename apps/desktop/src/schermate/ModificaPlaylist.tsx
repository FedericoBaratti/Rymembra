/**
 * «Modifica» di una playlist fatta a mano, sul telefono: la copertina, il nome
 * e la descrizione.
 *
 * Come la pagina «Modifica playlist» di Spotify, in un foglio. La copertina si
 * sceglie fra le immagini del telefono (al più 20 MB: la riduce il nucleo, e
 * viaggia con la sincronia delle playlist) o si toglie, e allora torna il
 * mosaico dei suoi brani. Nome e descrizione si scrivono con «Salva»; il
 * riordino e il «−» dei brani stanno nella pagina, con «Riordina».
 *
 * La copertina si applica subito, e non con «Salva»: sceglierla è già la
 * decisione, e il foglio mostra quella nuova.
 */
import { useState } from "react";

import { Copertina } from "../Copertina";
import { open } from "../dialoghi";
import { ipc, type Playlist } from "../ipc";
import { t } from "../lingue";
import { Foglio, useChiudiFoglio } from "../parti/Foglio";
import { Icona } from "../parti/Icone";

/** Le immagini che il nucleo sa ridurre a copertina: estensioni e tipi. */
const ESTENSIONI_IMMAGINE = ["jpg", "jpeg", "png", "webp", "gif", "bmp"];
const TIPI_IMMAGINE = ["image/jpeg", "image/png", "image/webp", "image/gif", "image/bmp"];

function Campi({
  playlist,
  copertine,
  onCambiata,
  onRiordina,
  onErrore,
}: {
  playlist: Playlist;
  /** Il mosaico dei suoi brani, quando una copertina sua non ce l'ha. */
  copertine: readonly (string | null)[];
  onCambiata: (playlist: Playlist) => void;
  onRiordina: (() => void) | undefined;
  onErrore: (e: unknown) => void;
}) {
  const chiudi = useChiudiFoglio();
  const [nome, setNome] = useState(playlist.name);
  const [descrizione, setDescrizione] = useState(playlist.description ?? "");
  const [occupato, setOccupato] = useState(false);
  const [adesso, setAdesso] = useState(playlist);

  const copertina = async (percorso: string | null) => {
    setOccupato(true);
    try {
      const cambiata = await ipc.playlistCopertina(playlist.id, percorso);
      setAdesso(cambiata);
      onCambiata(cambiata);
    } catch (e) {
      onErrore(e);
    } finally {
      setOccupato(false);
    }
  };
  const scegli = async () => {
    const percorso = await open({
      filters: [{ name: t("playlist.edit.image"), extensions: ESTENSIONI_IMMAGINE }],
      mime: TIPI_IMMAGINE,
    }).catch((e: unknown) => {
      onErrore(e);
      return null;
    });
    if (percorso !== null) await copertina(percorso);
  };
  const salva = async () => {
    setOccupato(true);
    try {
      let cambiata = adesso;
      const nuovoNome = nome.trim();
      if (nuovoNome !== "" && nuovoNome !== playlist.name) {
        cambiata = await ipc.playlistRinomina(playlist.id, nuovoNome);
      }
      const nuova = descrizione.trim() === "" ? null : descrizione.trim();
      if (nuova !== (playlist.description ?? null)) {
        cambiata = await ipc.playlistDescrivi(playlist.id, nuova);
      }
      onCambiata(cambiata);
      chiudi();
    } catch (e) {
      onErrore(e);
    } finally {
      setOccupato(false);
    }
  };

  const prima = copertine.find((h): h is string => h !== null) ?? null;
  return (
    <div className="modifica-playlist">
      <div className="copertina-modifica" aria-hidden="true">
        {adesso.coverArtHash !== null ? (
          <Copertina hash={adesso.coverArtHash} titolo={adesso.name} />
        ) : prima !== null ? (
          <Copertina hash={prima} titolo={adesso.name} />
        ) : (
          <Icona nome="i-list" dim={48} />
        )}
      </div>
      <div className="azioni-modifica">
        <button
          type="button"
          className="bottone minuto btn-ghost"
          disabled={occupato}
          onClick={() => void scegli()}
        >
          <Icona nome="i-import" dim={14} />
          {t("playlist.edit.chooseImage")}
        </button>
        {adesso.coverArtHash !== null && (
          <button
            type="button"
            className="bottone minuto btn-ghost"
            disabled={occupato}
            onClick={() => void copertina(null)}
          >
            <Icona nome="i-x" dim={14} />
            {t("playlist.edit.removeImage")}
          </button>
        )}
      </div>
      <label className="campo-modifica">
        <span>{t("rules.name")}</span>
        <input
          type="text"
          value={nome}
          maxLength={200}
          onChange={(e) => setNome(e.target.value)}
          dir="auto"
        />
      </label>
      <label className="campo-modifica">
        <span>{t("playlist.edit.description")}</span>
        <textarea
          value={descrizione}
          maxLength={1000}
          rows={3}
          onChange={(e) => setDescrizione(e.target.value)}
          dir="auto"
        />
      </label>
      {onRiordina !== undefined && (
        <button
          type="button"
          className="bottone btn-ghost"
          disabled={occupato}
          onClick={() => {
            chiudi();
            onRiordina();
          }}
        >
          <Icona nome="i-grip" dim={14} />
          {t("playlist.edit.reorder")}
        </button>
      )}
      <button
        type="button"
        className="bottone btn-accent salva-modifica"
        disabled={occupato || nome.trim() === ""}
        onClick={() => void salva()}
      >
        {t("common.save")}
      </button>
    </div>
  );
}

export function ModificaPlaylist({
  playlist,
  copertine,
  onCambiata,
  onRiordina,
  onErrore,
  onChiudi,
}: {
  playlist: Playlist;
  copertine: readonly (string | null)[];
  onCambiata: (playlist: Playlist) => void;
  /** «Riordina e togli brani»: il foglio si chiude e la pagina passa a Riordina. */
  onRiordina: (() => void) | undefined;
  onErrore: (e: unknown) => void;
  onChiudi: () => void;
}) {
  return (
    <Foglio
      etichetta={t("playlist.edit.title")}
      classe="foglio-alto"
      onChiudi={onChiudi}
      testata={
        <div className="testata-foglio">
          <div className="titoli-foglio">
            <span className="titolo-foglio">{t("playlist.edit.title")}</span>
          </div>
        </div>
      }
    >
      <Campi
        playlist={playlist}
        copertine={copertine}
        onCambiata={onCambiata}
        onRiordina={onRiordina}
        onErrore={onErrore}
      />
    </Foglio>
  );
}
