/**
 * La barra delle schede del telefono: Home, Cerca, Libreria, e «Crea».
 *
 * Il perché delle tre schede sta in `schedeTelefono.ts`. Qui c'è la forma:
 *
 * - **la pillola dietro l'icona**, e non un colore sull'etichetta: si vede col
 *   pollice sopra, e dice «sei qui» anche a chi non legge le etichette;
 * - **l'etichetta sempre**, anche sulla scheda spenta: tre icone senza nome sono
 *   tre indovinelli la prima settimana;
 * - **il tocco sulla scheda accesa** risale alla sua prima pagina, o in cima se
 *   ci si è già — lo decide `App`, che sa cosa c'è aperto;
 * - **«Crea» non è una scheda**: non si accende mai, apre un foglio (nuova
 *   playlist, playlist intelligente, cartella di playlist, Ascolta insieme), e
 *   chiuso il foglio si è dov'eri. Come il «+» di Spotify.
 *
 * Il punto delle importazioni in corso, che stava sulla scheda Altro, sta adesso
 * sul segno di Rymembra in alto a sinistra, da cui si apre il pannello che le
 * mostra.
 *
 * Sotto `memo`, come gli altri widget (vedi «I widget sotto `memo`» in
 * `Impaginazione.tsx`): si ridisegna per la scheda e per la lingua, non per
 * ogni cambio di stato dell'app.
 */
import { memo } from "react";

import { t, useLingua } from "../lingue";
import { SCHEDE, type SchedaTelefono } from "../schedeTelefono";
import { Icona } from "./Icone";

function etichettaDi(scheda: SchedaTelefono): string {
  switch (scheda) {
    case "home":
      return t("nav.home");
    case "libreria":
      return t("nav.library");
    case "cerca":
      return t("nav.search");
  }
}

export const BarraSchede = memo(function BarraSchede({
  scheda,
  onScheda,
  onCrea,
}: {
  scheda: SchedaTelefono;
  onScheda: (scheda: SchedaTelefono) => void;
  /** Il tocco su «Crea»: apre il foglio delle cose da creare. */
  onCrea: () => void;
}) {
  useLingua();
  return (
    <nav className="barra-schede" aria-label={t("nav.aria")}>
      {SCHEDE.map(([chiave, icona]) => {
        const qui = chiave === scheda;
        return (
          <button
            key={chiave}
            type="button"
            className="scheda-telefono"
            aria-current={qui ? "page" : undefined}
            data-accesa={qui || undefined}
            onClick={() => onScheda(chiave)}
          >
            <span className="pillola-scheda">
              <Icona nome={icona} dim={22} />
            </span>
            <span className="etichetta-scheda">{etichettaDi(chiave)}</span>
          </button>
        );
      })}
      <button type="button" className="scheda-telefono" aria-haspopup="dialog" onClick={onCrea}>
        <span className="pillola-scheda">
          <Icona nome="i-plus" dim={22} />
        </span>
        <span className="etichetta-scheda">{t("nav.create")}</span>
      </button>
    </nav>
  );
});
