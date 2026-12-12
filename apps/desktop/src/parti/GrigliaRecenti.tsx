/**
 * La griglia dei recenti in cima alla Home del telefono.
 *
 * Otto tessere in due colonne — gli album, le playlist, gli artisti, i Brani
 * preferiti, i generi da cui si è ascoltato da poco, il più recente per primo —
 * come la griglia in cima alla Home di Spotify. Una tessera è bassa e larga: la
 * copertina a sinistra, il nome accanto. Il tocco apre il contesto; per
 * suonarlo c'è il suo «Riproduci», nella sua pagina.
 *
 * I contesti li sa il nucleo (`Casa.contesti`, al più otto, solo quelli che qui
 * portano ancora a qualcosa); da dove vengono lo dice `contesti.ts`.
 */
import { Copertina } from "../Copertina";
import { nomeArtista, titoloAlbum } from "../formato";
import type { Contesto } from "../ipc";
import { t } from "../lingue";
import { Icona, type NomeIcona } from "./Icone";

/** Il nome di un contesto, come lo dice la tessera. */
export function nomeDelContesto(contesto: Contesto): string {
  switch (contesto.tipo) {
    case "album":
      return titoloAlbum(contesto.titolo ?? "");
    case "playlist":
      return contesto.titolo ?? "";
    case "artista":
      return nomeArtista(contesto.chiave);
    case "preferiti":
      return t("nav.favorites");
    case "genere":
      return contesto.chiave;
    case "cartella":
      // Il percorso intero non sta in una tessera: l'ultima cartella.
      return contesto.chiave.split(/[\/]/).filter((pezzo) => pezzo !== "").pop() ?? contesto.chiave;
  }
}

function iconaDelContesto(contesto: Contesto): NomeIcona {
  switch (contesto.tipo) {
    case "album":
      return "i-album";
    case "playlist":
      return "i-list";
    case "artista":
      return "i-artist";
    case "preferiti":
      return "i-heart-f";
    case "genere":
      return "i-bussola";
    case "cartella":
      return "i-folder";
  }
}

export function GrigliaRecenti({
  contesti,
  onApri,
}: {
  contesti: readonly Contesto[];
  onApri: (contesto: Contesto) => void;
}) {
  if (contesti.length === 0) return null;
  return (
    <section className="griglia-recenti" aria-label={t("home.recents.aria")}>
      {contesti.slice(0, 8).map((contesto) => {
        const nome = nomeDelContesto(contesto);
        return (
          <button
            key={`${contesto.tipo}:${contesto.chiave}`}
            type="button"
            className="tessera-recente"
            data-tipo={contesto.tipo}
            onClick={() => onApri(contesto)}
          >
            <span className="copertina-recente" aria-hidden="true">
              {contesto.copertina !== null ? (
                <Copertina hash={contesto.copertina} titolo={nome} />
              ) : (
                <Icona nome={iconaDelContesto(contesto)} dim={22} />
              )}
            </span>
            <span className="nome-recente" dir="auto">
              {nome}
            </span>
          </button>
        );
      })}
    </section>
  );
}
