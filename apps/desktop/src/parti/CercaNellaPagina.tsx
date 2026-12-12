/**
 * «Cerca nella playlist» e «Cerca nell'album», sul telefono.
 *
 * Come su Spotify il campo sta sopra la testata, e la pagina si apre già
 * scorsa di quanto è alto: non si vede finché non si tira giù. Lo scorrimento
 * si fa una volta, quando il campo arriva, e solo se la pagina è in cima — una
 * pagina che torna col suo scorrimento (Indietro) resta dov'era.
 *
 * Filtra l'elenco che si vede (`ordinePagina.ts`, `filtraBrani`); il tocco su
 * una riga trovata suona tutto il contesto da quella riga (`suonaQui`).
 */
import { useLayoutEffect, useRef, type RefObject } from "react";

import { t } from "../lingue";
import { Icona } from "./Icone";

export function CercaNellaPagina({
  frase,
  onFrase,
  segnaposto,
  scorrevole,
}: {
  frase: string;
  onFrase: (frase: string) => void;
  segnaposto: string;
  scorrevole: RefObject<HTMLElement | null>;
}) {
  const campo = useRef<HTMLDivElement>(null);
  useLayoutEffect(() => {
    const pagina = scorrevole.current;
    const io = campo.current;
    if (pagina === null || io === null || pagina.scrollTop !== 0) return;
    pagina.scrollTop = io.offsetHeight;
    // Solo all'arrivo: dopo, lo scorrimento è di chi tocca.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, []);
  return (
    <div ref={campo} className="cerca-nella-pagina">
      <div className="campo-cerca campo-raccolta">
        <Icona nome="i-search" dim={18} />
        <input
          className="campo-barra"
          type="search"
          enterKeyHint="search"
          aria-label={segnaposto}
          placeholder={segnaposto}
          value={frase}
          onChange={(e) => onFrase(e.target.value)}
          spellCheck={false}
          autoCapitalize="none"
          autoCorrect="off"
        />
        {frase !== "" && (
          <button
            type="button"
            className="tasto-barra"
            aria-label={t("search.clear")}
            onClick={() => onFrase("")}
          >
            <Icona nome="i-x" dim={16} />
          </button>
        )}
      </div>
    </div>
  );
}
