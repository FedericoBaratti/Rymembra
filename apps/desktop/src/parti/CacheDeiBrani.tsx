/**
 * La cache dei brani degli altri dispositivi, nella scheda «Dispositivi» del
 * telefono: quanto usa, e «Svuota».
 *
 * La cache sta nei dati dell'app (`lontano/cache.rs`), e da Android non la si
 * svuota senza cancellare anche la libreria: la riga è l'unico modo. Il nucleo
 * risponde `null` dove la cache non c'è — il PC —, e allora la riga non c'è.
 */
import { useEffect, useState } from "react";

import { ipc, type CacheDeiBrani as Stato } from "../ipc";
import { pesoDi } from "../formato";
import { t } from "../lingue";

export function CacheDeiBrani({ onErrore }: { onErrore: (err: unknown) => void }) {
  const [stato, setStato] = useState<Stato | null>(null);
  const [occupato, setOccupato] = useState(false);
  useEffect(() => {
    let vivo = true;
    ipc
      .lontanoCache()
      .then((letto) => {
        if (vivo) setStato(letto);
      })
      // Una cache che non risponde non è un guasto da mostrare: la riga resta via.
      .catch(() => {});
    return () => {
      vivo = false;
    };
  }, []);
  if (stato === null) return null;

  const svuota = () => {
    setOccupato(true);
    ipc
      .lontanoCacheSvuota()
      .then(setStato)
      .catch(onErrore)
      .finally(() => setOccupato(false));
  };

  return (
    <div className="riga-opzione">
      <div className="che-cosa">
        <div className="etichetta">{t("settings.devices.cache")}</div>
        <div className="spiegazione">
          {t("settings.devices.cache.sub", { usati: pesoDi(stato.usati), tetto: pesoDi(stato.tetto) })}
        </div>
      </div>
      <button
        type="button"
        className="bottone btn-ghost"
        disabled={occupato || stato.usati === 0}
        onClick={svuota}
      >
        {t("settings.devices.cache.clear")}
      </button>
    </div>
  );
}
