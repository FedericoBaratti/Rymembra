/**
 * Il pannello laterale del telefono: quel che non sta nelle tre schede.
 *
 * Si apre dal segno di Rymembra in alto a sinistra delle tre pagine di
 * partenza — Home, Cerca, Libreria —, come il pannello del profilo di Spotify,
 * ed entra da sinistra. In cima c'è Attività (`Attivita.tsx`) quando ha
 * qualcosa da dire: i lavori lunghi, l'aggiornamento, gli avvisi scorsi via;
 * il segno che apre il pannello porta il suo anellino. Sotto, le righe di
 * `schermate/Altro.tsx`: Ascolta insieme, «Recenti», i dispositivi, le
 * importazioni, le cartelle, le Impostazioni, le donazioni.
 *
 * È un `Foglio` con un'altra forma (`.pannello-laterale` in
 * `telefono-fogli.css`) e senza il trascinamento in giù, e ne eredita il resto:
 * il velo, Indietro che lo chiude, il fuoco che entra e torna, la pagina sotto
 * inerte. Una riga toccata fa il suo
 * mestiere e il pannello scivola via: la pagina che si apre la si vede
 * arrivare, non comparire sotto un pannello ancora aperto.
 */
import type { ReactNode } from "react";

import { t } from "../lingue";
import { Altro, type AzioniAltro } from "../schermate/Altro";
import { Foglio, useChiudiFoglio } from "./Foglio";
import { Icona } from "./Icone";

function Righe(azioni: AzioniAltro) {
  const chiudi = useChiudiFoglio();
  const poi =
    <T extends unknown[]>(fai: (...argomenti: T) => void) =>
    (...argomenti: T) => {
      chiudi();
      fai(...argomenti);
    };
  return (
    <Altro
      onInsieme={poi(azioni.onInsieme)}
      onRecenti={poi(azioni.onRecenti)}
      onImportazioni={poi(azioni.onImportazioni)}
      onIncollaLink={poi(azioni.onIncollaLink)}
      onCartelle={poi(azioni.onCartelle)}
      onImpostazioni={poi(azioni.onImpostazioni)}
      onDona={poi(azioni.onDona)}
      onDispositivo={poi(azioni.onDispositivo)}
      onCollega={poi(azioni.onCollega)}
      onConnect={azioni.onConnect === undefined ? undefined : poi(azioni.onConnect)}
    />
  );
}

/** Attività, con il gesto che chiude il pannello per chi porta altrove. */
function Attivita({ contenuto }: { contenuto: (chiudi: () => void) => ReactNode }) {
  return <>{contenuto(useChiudiFoglio())}</>;
}

export function PannelloLaterale({
  onChiudi,
  attivita,
  ...azioni
}: AzioniAltro & {
  /** Il pannello è uscito: lo si smonta. */
  onChiudi: () => void;
  /** Il contenuto di Attività, che riceve come si chiude il pannello. */
  attivita: (chiudi: () => void) => ReactNode;
}) {
  return (
    <Foglio
      etichetta={t("panel.aria")}
      classe="pannello-laterale"
      trascinabile={false}
      onChiudi={onChiudi}
      testata={
        <div className="testata-pannello">
          <Icona nome="i-mark" dim={28} />
          <span>Rymembra</span>
        </div>
      }
    >
      <Attivita contenuto={attivita} />
      <Righe {...azioni} />
    </Foglio>
  );
}
