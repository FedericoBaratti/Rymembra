/**
 * «Qualità in streaming», nella scheda «Dispositivi»: a che qualità arrivano i
 * brani degli altri dispositivi. Come Spotify, sul telefono un livello per il
 * Wi-Fi e uno per i dati mobili; sul PC uno solo, che vale per tutte e due.
 *
 * I livelli sono quelli di `dispositivi::Livello`: «Automatica», di serie, fa
 * quel che faceva la 3.3.0 — il file in diretta, una copia a 160 kbit/s di un
 * file senza perdita attraverso il relay o sui dati mobili —; i quattro fissi
 * chiedono una copia Opus a quel bitrate quando il file pesa di più;
 * «Originale» chiede sempre il file. Prende il posto di «Qualità originale
 * anche sulle linee lente», che il nucleo converte leggendo.
 *
 * Un `<select>` e non delle linguette: sei livelli non stanno in fila sullo
 * schermo di un telefono.
 */
import { useId } from "react";

import {
  ipc,
  type InvitoLontano,
  type LivelloQualita,
  type QualitaInStreaming as Qualita,
  type StatoLontano,
} from "../ipc";
import { t } from "../lingue";

/** Il comando di `SchedaDispositivi` che risponde col pannello. */
type Fai = (comando: () => Promise<StatoLontano | InvitoLontano | void>) => void;

/** I livelli, nell'ordine in cui si leggono. */
export const LIVELLI: readonly LivelloQualita[] = [
  "automatica",
  "bassa",
  "normale",
  "alta",
  "altissima",
  "originale",
];

/** Una riga: l'etichetta, la spiegazione se c'è, e il livello. */
function RigaLivello({
  etichetta,
  spiegazione,
  livello,
  occupato,
  onScegli,
}: {
  etichetta: string;
  spiegazione?: string | undefined;
  livello: LivelloQualita;
  occupato: boolean;
  onScegli: (livello: LivelloQualita) => void;
}) {
  const idBase = useId();
  const idScelta = `${idBase}-scelta`;
  const idSpiegazione = `${idBase}-spiegazione`;
  return (
    <div className="riga-opzione">
      <div className="che-cosa">
        <label className="etichetta" htmlFor={idScelta}>
          {etichetta}
        </label>
        {spiegazione !== undefined && (
          <div className="spiegazione" id={idSpiegazione}>
            {spiegazione}
          </div>
        )}
      </div>
      <select
        id={idScelta}
        className="scegli-conto"
        value={livello}
        disabled={occupato}
        aria-describedby={spiegazione !== undefined ? idSpiegazione : undefined}
        onChange={(e) => onScegli(e.target.value as LivelloQualita)}
      >
        {LIVELLI.map((voce) => (
          <option key={voce} value={voce}>
            {t(`settings.devices.quality.level.${voce}`)}
          </option>
        ))}
      </select>
    </div>
  );
}

/**
 * Le righe della qualità. Sul PC la rete non è mai a consumo e vale il livello
 * del Wi-Fi: la scelta si scrive per tutte e due le reti, perché il nucleo
 * tenga una cosa sola.
 */
export function QualitaInStreaming({
  qualita,
  telefono,
  occupato,
  fai,
}: {
  qualita: Qualita;
  telefono: boolean;
  occupato: boolean;
  fai: Fai;
}) {
  const scegli = (nuova: Qualita) => fai(() => ipc.lontanoQualita(nuova));
  if (!telefono) {
    return (
      <RigaLivello
        etichetta={t("settings.devices.quality")}
        spiegazione={t("settings.devices.quality.sub")}
        livello={qualita.wifi}
        occupato={occupato}
        onScegli={(livello) => scegli({ wifi: livello, mobile: livello })}
      />
    );
  }
  return (
    <>
      <RigaLivello
        etichetta={t("settings.devices.quality.wifi")}
        spiegazione={t("settings.devices.quality.sub")}
        livello={qualita.wifi}
        occupato={occupato}
        onScegli={(livello) => scegli({ ...qualita, wifi: livello })}
      />
      <RigaLivello
        etichetta={t("settings.devices.quality.mobile")}
        livello={qualita.mobile}
        occupato={occupato}
        onScegli={(livello) => scegli({ ...qualita, mobile: livello })}
      />
    </>
  );
}
