/**
 * L'avviso dei conti cloud da ricollegare, nella riga degli avvisi.
 *
 * # Perché
 *
 * Un accesso scaduto — l'app Google lasciata in «Testing» che dura sette
 * giorni, una password cambiata, un permesso revocato — si vedeva solo dentro
 * Impostazioni › Cartelle e scansione, nella scheda dei conti. Chi non ci
 * entrava scopriva il guasto quando un brano di quel conto non partiva, e anche
 * lì l'errore diceva «ricollega» senza dire dove. Qui lo stato dei conti arriva
 * da `FornitoreContiNuvola`, che lo ascolta per tutta la finestra, e il conto
 * da ricollegare si nomina: a differenza di un errore del nucleo, che non porta
 * parametri, qui si sa quale.
 *
 * # Uno stato per conto
 *
 * Ogni conto da ricollegare è uno stato della riga degli avvisi
 * (`RigaAvviso`), con «Ricollega…» che apre la stessa finestrella della scheda
 * (`RicollegaConto`). La riga ne mostra uno alla volta; scorso via, un conto
 * tace nella riga fino al prossimo avvio e resta in Attività — un conto che
 * non si vuole ricollegare adesso non deve restare rosso sopra ogni pagina, e
 * la scheda dei conti continua a dirlo.
 */
import { useState } from "react";

import { RicollegaConto } from "../AggiungiCartella";
import { NOMI_SERVIZI } from "../cartelleNuvola";
import { useContiNuvolaDellaFinestra } from "../contiNuvola";
import type { ContoNuvola } from "../ipc";
import { t } from "../lingue";
import { RigaAvviso } from "./RigaAvviso";

export function AvvisoConti({ onNotizia }: { onNotizia: (testo: string) => void }) {
  const { conti } = useContiNuvolaDellaFinestra();
  const [ricollega, setRicollega] = useState<ContoNuvola | null>(null);

  return (
    <>
      {(conti ?? [])
        .filter((conto) => conto.stato === "daRicollegare")
        .map((conto) => (
          <RigaAvviso
            key={conto.conto}
            chiave={`conto:${conto.conto}`}
            tono="errore"
            icona="i-nuvola"
            testo={t("cloudAccounts.banner", {
              conto: `${NOMI_SERVIZI[conto.servizio]} · ${conto.nome}`,
            })}
            durata={null}
            dati={{ "data-avviso": "conti" }}
            azioni={
              <button
                type="button"
                className="bottone minuto btn-ghost"
                onClick={() => setRicollega(conto)}
              >
                {t("settings.cloudAccounts.reconnect")}
              </button>
            }
          />
        ))}
      {ricollega !== null && (
        <RicollegaConto
          conto={ricollega}
          onChiudi={() => setRicollega(null)}
          onFatto={(tornato) =>
            onNotizia(
              t("folders.add.connected", {
                servizio: NOMI_SERVIZI[tornato.servizio],
                nome: tornato.nome,
              }),
            )
          }
        />
      )}
    </>
  );
}
