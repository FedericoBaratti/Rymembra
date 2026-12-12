/**
 * Il «+» del telefono, al posto del cuore: come su Spotify.
 *
 * Vuoto, un tocco salva il brano in «Brani preferiti» (e `App` lo dice, con
 * «Cambia» per scegliere altro). Pieno, la spunta: il tocco apre «Salvato in»
 * (`SalvatoIn.tsx`), dove si toglie dai preferiti o si mette nelle playlist.
 * Non è un interruttore, e per questo non ha `aria-pressed`: il nome dice il
 * gesto, che cambia con lo stato.
 */
import { t } from "../lingue";
import { Icona } from "./Icone";

export function Salva({
  salvato,
  titolo,
  dim,
  classe,
  tabIndex,
  onSalva,
}: {
  salvato: boolean;
  /** Il titolo del brano, per il nome del tasto. */
  titolo: string;
  dim: number;
  classe: string;
  /** `-1` dentro una riga, dove le frecce portano il fuoco: vedi `Elenco.tsx`. */
  tabIndex?: number | undefined;
  onSalva: () => void;
}) {
  return (
    <button
      type="button"
      className={`${classe} tasto-salva`}
      tabIndex={tabIndex}
      data-salvato={salvato || undefined}
      aria-haspopup={salvato ? "dialog" : undefined}
      aria-label={salvato ? t("savedIn.open", { titolo }) : t("savedIn.add", { titolo })}
      onClick={onSalva}
    >
      <Icona nome={salvato ? "i-check" : "i-plus"} dim={dim} />
    </button>
  );
}
