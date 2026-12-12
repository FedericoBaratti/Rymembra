/**
 * Le fasce degli avvisi: una notizia riuscita, un avviso, o un guasto.
 *
 * Tre canali e non uno: «5 brani scritti» in rosso, col triangolo d'avviso,
 * sembrava un'esportazione fallita. Il colore di una fascia è metà del suo
 * messaggio. L'avviso è il terzo: niente è andato storto e niente è riuscito —
 * «il PC non risponde» —, quindi non porta la spunta del successo né il rosso del
 * guasto; la sua icona la sceglie chi lo manda.
 *
 * Sta in un componente suo perché la mostrano la riga degli avvisi in basso,
 * il primo avvio, e lo Studio con una notizia finta, per chi ridipinge
 * `toast-card` (lì dentro `AvvisiFermi`).
 *
 * Ognuna è una riga degli avvisi (`parti/RigaAvviso.tsx`): una alla volta, la
 * più nuova in vista, per quanto dice `durataDi`. Ogni volta porta un numero
 * suo (`id`): due «In coda» di fila sono due avvisi, e il secondo fa ripartire
 * il conto.
 */
import { durataDi } from "../avvisi";
import { t } from "../lingue";
import type { NomeIcona } from "./Icone";
import { RigaAvviso } from "./RigaAvviso";

/** Un avviso neutro: il testo e l'icona con cui si dice. */
export interface AvvisoNeutro {
  testo: string;
  icona: NomeIcona;
  /**
   * Il gesto che segue, se c'è: «Cambia» dopo «Aggiunto a Brani preferiti»,
   * che apre «Salvato in» — come l'avviso di Spotify.
   */
  azione?: { etichetta: string; onClick: () => void } | undefined;
}

/** Una notizia, e quale volta. */
export interface Notizia {
  testo: string;
  id: number;
}

/** Un avviso neutro, e quale volta. */
export type AvvisoInVista = AvvisoNeutro & { id: number };

export function Fascia({
  notizia,
  onChiudiNotizia,
  avviso,
  onChiudiAvviso,
  messaggio,
  idErrore = 0,
  dettaglio,
  onRiprova,
  azione,
  onChiudiErrore,
}: {
  notizia: Notizia | null;
  onChiudiNotizia: () => void;
  /** Un avviso neutro: una cosa da sapere, che non è né un successo né un guasto. */
  avviso?: AvvisoInVista | null | undefined;
  onChiudiAvviso?: (() => void) | undefined;
  /** Il guasto, già in parole. */
  messaggio: string | null;
  /** Quale volta del guasto: un guasto nuovo, anche con le stesse parole, torna in cima. */
  idErrore?: number | undefined;
  /** Quel che il servizio ha scritto con parole sue, se l'ha scritto. */
  dettaglio?: string | null | undefined;
  /** Solo quando riprovare ha senso: senza, il tasto non c'è. */
  onRiprova?: (() => void) | undefined;
  /** Il gesto che porta alla soluzione: vedi `azioneDelGuasto` in `App.tsx`. */
  azione?: { etichetta: string; onClick: () => void } | undefined;
  onChiudiErrore: () => void;
}) {
  return (
    <>
      {/* Senza `role="status"`: la notizia la dice una regione sola, sempre
          montata, in `App` (vedi `Annuncio.tsx`), anche quando una più nuova
          la supera prima che si veda. L'errore resta `alert` sul suo riquadro. */}
      {notizia !== null && (
        <RigaAvviso
          chiave="notizia"
          identita={notizia.id}
          tono="fatto"
          icona="i-check"
          testo={notizia.testo}
          durata={durataDi({ tono: "fatto" })}
          onVia={onChiudiNotizia}
        />
      )}
      {avviso != null && (
        // La forma della notizia senza la spunta: `data-tono` ne spegne
        // l'accento verde, e l'icona la porta chi avvisa.
        <RigaAvviso
          chiave="avviso"
          identita={avviso.id}
          tono="neutro"
          icona={avviso.icona}
          testo={avviso.testo}
          durata={durataDi({ tono: "neutro", conGesto: avviso.azione !== undefined })}
          onVia={onChiudiAvviso}
          azioni={
            avviso.azione && (
              <button
                type="button"
                className="bottone minuto btn-ghost"
                onClick={avviso.azione.onClick}
              >
                {avviso.azione.etichetta}
              </button>
            )
          }
        />
      )}
      {messaggio && (
        // Un guasto senza rimedio si legge e se ne va (e resta in Attività);
        // uno col suo gesto resta finché non lo si fa o non lo si manda via.
        <RigaAvviso
          chiave="errore"
          identita={idErrore}
          tono="errore"
          icona="i-alert"
          testo={messaggio}
          dettaglio={dettaglio ?? null}
          durata={durataDi({
            tono: "errore",
            conGesto: onRiprova !== undefined || azione !== undefined,
          })}
          onVia={onChiudiErrore}
          azioni={
            <>
              {/* «Riprova» compare solo quando il catalogo dice che riprovare
                  ha senso: la cartella di rete che non risponde, dove il gesto
                  è «rimetti la puntina dov'era». */}
              {onRiprova && (
                <button type="button" className="bottone minuto btn-ghost" onClick={onRiprova}>
                  {t("common.retry")}
                </button>
              )}
              {/* Il posto dove si rimedia, quando la frase lo nomina:
                  «ricollega l'account», «fai una scansione». */}
              {azione && (
                <button
                  type="button"
                  className="bottone minuto btn-ghost"
                  onClick={azione.onClick}
                >
                  {azione.etichetta}
                </button>
              )}
            </>
          }
        />
      )}
    </>
  );
}
