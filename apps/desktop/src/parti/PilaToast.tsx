/**
 * La riga degli avvisi in basso, e la scheda della scansione.
 *
 * Era una pila: ogni avviso in piedi accanto agli altri, la scansione, i
 * download, l'aggiornamento, gli errori. Sul telefono copriva mezzo elenco.
 * Adesso dentro ci sono solo righe degli avvisi (`RigaAvviso`), e se ne vede
 * una alla volta (`avvisi.ts`); i lavori lunghi — la scansione per prima —
 * stanno in Attività (`Attivita.tsx`), con un anellino che dice che girano.
 *
 * Il contenitore resta `pila-toast toast-stack`: è la parte che le skin
 * spostano e vestono, e lo Studio la disegna con una scheda della scansione
 * finta dentro.
 */
import type { ReactNode } from "react";

import { contiDellaCamminata, momentoDi } from "../fasiScansione";
import { numero } from "../formato";
import type { Avanzamento } from "../ipc";
import { t } from "../lingue";
import { Presenza } from "../presenza";
import { Icona } from "./Icone";

/**
 * La riga del toast: a che punto è la scansione.
 *
 * Durante la camminata le cartelle e i file trovati — sul NAS sono una decina
 * di secondi, e prima la barra restava ferma su «confronto col disco…» come se
 * non stesse succedendo niente. Durante l'attesa, che si sta aspettando la fine
 * di una scansione partita da sola: «occupato» non si dice più.
 */
function cosaDice(scansione: Avanzamento): string {
  switch (momentoDi(scansione)) {
    case "attende":
      return t("toast.scan.waiting");
    case "cerca":
      return t("toast.scan.searching", contiDellaCamminata(scansione, t));
    case "confronta":
      return t("toast.scan.comparing");
    case "legge":
      return t("toast.scan", {
        fatti: numero(scansione.fatti),
        totale: numero(scansione.totale),
      });
  }
}

export function PilaToast({ children }: { children?: ReactNode }) {
  return <div className="pila-toast toast-stack">{children}</div>;
}

/**
 * La scansione in corso: in Attività, e nella pila finta dello Studio.
 *
 * Senza `role="status"`: il conteggio qui dentro cambia quattro volte al
 * secondo, e una regione viva lo rileggeva tutto a chi ascolta lo schermo.
 * L'inizio e la fine li dice `AnnuncioScansione`; il punto a cui si è arrivati
 * lo dice la barra, a chi la interroga.
 */
export function SchedaScansione({
  scansione,
  onApriScansione,
  onAnnullaScansione,
}: {
  scansione: Avanzamento | null;
  onApriScansione: () => void;
  /**
   * Ferma la scansione. Prima c'era solo «Apri»: per fermarla bisognava andare
   * in Impostazioni › Cartelle e scansione, l'unico posto col suo «Annulla».
   */
  onAnnullaScansione: () => void;
}) {
  return (
    <>
      {scansione !== null && (
        <Presenza parte="toast-card">
          <div className="toast toast-card">
            <Icona nome="i-scan" dim={16} />
            <div className="dentro">
              <div className="cosa">{cosaDice(scansione)}</div>
              {/* L'avanzamento esisteva **solo a schermo**: una barra senza
                  ruolo è un rettangolo che si allunga, e a chi ascolta lo
                  schermo non diceva niente — né che c'è una scansione, né a che
                  punto è. `aria-valuenow` manca finché il totale non si sa
                  («confronto col disco…»), ed è il modo in cui si dichiara un
                  avanzamento indeterminato: un `0` lì vorrebbe dire «non è
                  ancora cominciato», che è un'altra cosa. Al suo posto, a chi
                  interroga la barra, la frase della riga sopra: «cerco i file,
                  tante cartelle» dice più di un avanzamento senza numero. */}
              <div
                className="toast-progress"
                role="progressbar"
                aria-label={t("toast.progress")}
                aria-valuemin={0}
                aria-valuemax={scansione.totale > 0 ? scansione.totale : undefined}
                aria-valuenow={scansione.totale > 0 ? scansione.fatti : undefined}
                aria-valuetext={
                  momentoDi(scansione) === "legge" ? undefined : cosaDice(scansione)
                }
              >
                <span
                  style={{
                    width:
                      scansione.totale > 0
                        ? `${Math.round((scansione.fatti / scansione.totale) * 100)}%`
                        : "0%",
                  }}
                />
              </div>
            </div>
            <button
              type="button"
              className="bottone minuto btn-ghost"
              onClick={onApriScansione}
            >
              {t("toast.open")}
            </button>
            <button
              type="button"
              className="bottone minuto btn-ghost"
              onClick={onAnnullaScansione}
            >
              {t("common.cancel")}
            </button>
          </div>
        </Presenza>
      )}
    </>
  );
}
