/**
 * Cuore, stelle e volume: cosa penso di quel che sto sentendo, e quanto forte.
 *
 * Le due copie da cui viene differivano per un numero solo — la misura del
 * cuore — il che è precisamente il motivo per cui erano due copie: nessuno
 * estrae trentacinque righe per un `16` che diventa `18`, e così le altre
 * trentaquattro si correggono in un posto e restano sbagliate nell'altro.
 *
 * # Perché i dati tecnici del file stanno qui dentro
 *
 * Perché questa fascia è l'unico pezzo che la colonna e lo schermo intero
 * condividono già, sotto i comandi di trasporto in tutte e due. Aggiungere la
 * riga qui vuol dire scriverla una volta e vederla nei due posti; aggiungerla
 * nelle due schermate vorrebbe dire due copie che divergono al primo ritocco —
 * cioè esattamente il difetto per cui questo componente è stato estratto.
 *
 * Il dato arriva da `stato.formato`, che è già qui: non serve una prop in più.
 * `Formato` non disegna niente quando il dato manca, quindi la fascia resta
 * quella di prima per chi ha spento l'interruttore o ha una libreria vecchia.
 */
import { memo, type CSSProperties } from "react";

import { Stelle } from "../Stelle";
import { useVolumeSottoIlDito } from "../volume";
import { idDiLibreria } from "../insieme";
import { ipc, type Brano, type StatoRiproduzione } from "../ipc";
import { numero } from "../formato";
import { Formato } from "./Formato";
import { Icona } from "./Icone";
import { t, useLingua } from "../lingue";

/** Dove sta il giudizio, e quindi quanto è grande il cuore. */
export type TagliaGiudizio = "colonna" | "grande";

const CUORE = { colonna: 16, grande: 18 } as const;

export const Giudizio = memo(function Giudizio({
  stato,
  brano,
  taglia,
  conStelle = true,
  conVolume = true,
  onPreferito,
  onVoto,
  onErrore,
}: {
  stato: StatoRiproduzione;
  brano: Brano;
  taglia: TagliaGiudizio;
  /** Le cinque stelle. */
  conStelle?: boolean;
  /** Il cursore del volume. */
  conVolume?: boolean;
  onPreferito: (brano: Brano) => void;
  onVoto: (brano: Brano, stelle: number) => void;
  onErrore: (e: unknown) => void;
}) {
  // Sotto `memo` (vedi «I widget sotto `memo`» in `Impaginazione.tsx`): si
  // ridisegna per le sue prop, e per la lingua, che non è una prop — senza
  // l'iscrizione i testi resterebbero quelli del primo disegno.
  useLingua();
  const comanda = (azione: Promise<void>) => {
    azione.catch(onErrore);
  };

  // Il cursore segue il dito, e il nucleo lo sente venti volte al secondo:
  // vedi `volume.ts`.
  const { volume, sposta: mandaVolume } = useVolumeSottoIlDito(
    stato.volume,
    onErrore,
  );

  // Cuore e stelle sono della libreria di questo PC: su una voce di «Ascolta
  // insieme» — un brano che sta in coda perché la sessione ce l'ha messo —
  // non c'è una riga su cui scriverli. Spariscono invece di spegnersi: il
  // volume e i dati del file accanto restano, e sono quel che qui serve.
  const diLibreria = idDiLibreria(brano.id);

  return (
    // L'ancora del giro guidato. Sta qui e non nelle due schermate che montano
    // questa fascia, per la stessa ragione per cui ci sta il formato del file:
    // scritta una volta, illuminata in tutti e due i posti.
    <div className="giudizio rating" data-giro="giudizio">
      {diLibreria && (
        <button
          type="button"
          className="cuore icon-btn heart"
          // Un nome fisso e lo stato in `aria-pressed`: col nome che cambiava
          // («Aggiungi ai preferiti» / «Togli dai preferiti») lo stato si
          // diceva due volte, e le due cose si contraddicevano — «Togli dai
          // preferiti, premuto». `aria-pressed` resta: lo guardano il foglio e
          // lo stato «checked» delle skin. Lo stesso per il muto qui sotto.
          aria-pressed={brano.liked}
          aria-label={t("track.favorite")}
          // Pieno apre «Salvato in» (`App`, `salvaBrano`).
          aria-haspopup={brano.liked ? "dialog" : undefined}
          onClick={() => onPreferito(brano)}
        >
          <Icona
            nome={brano.liked ? "i-heart-f" : "i-heart"}
            dim={CUORE[taglia]}
          />
        </button>
      )}
      {conStelle && diLibreria && (
        <Stelle
          valore={brano.rating}
          onVoto={(stelle) => onVoto(brano, stelle)}
        />
      )}
      <div className="volume" hidden={!conVolume}>
        <button
          type="button"
          className="tasto icon-btn"
          aria-pressed={stato.muto}
          aria-label={t("player.muted")}
          onClick={() => comanda(ipc.volume(stato.volume, !stato.muto))}
        >
          <Icona
            nome={stato.muto || stato.volume === 0 ? "i-vol-x" : "i-vol"}
            dim={16}
          />
        </button>
        <input
          type="range"
          className="scorrimento range-accent"
          min={0}
          max={1}
          step={0.01}
          value={volume}
          style={{ "--avanzamento": `${volume * 100}%` } as CSSProperties}
          aria-label={t("player.volume")}
          /* La percentuale, come il cursore gemello del lettore: senza, uno
             screen reader legge «0,72». Con la terza colonna aperta o a schermo
             intero la barra del lettore non c'è, e questo è l'unico cursore del
             volume. `test/cursoriVolume.test.ts` li controlla tutti e due. */
          aria-valuetext={t("player.volume.value", {
            percento: numero(Math.round(volume * 100)),
          })}
          /* Muovere il volume toglie il silenziamento: chi trascina la manopola
             sta chiedendo di sentire, e lasciarla muta gli farebbe credere che
             il comando sia rotto. */
          onChange={(e) => mandaVolume(Number(e.target.value))}
        />
      </div>
      {/* Ultimo figlio, e a capo da solo: nella colonna la fascia è larga
          348 px fissi, e una quinta cosa in fila spingerebbe fuori il cursore
          del volume. Il foglio la manda a capo dentro `.giudizio` e la tronca
          con i puntini, così nessun genitore deve cambiare misura. */}
      <Formato formato={stato.formato} classe="formato np-formato" />
    </div>
  );
});
