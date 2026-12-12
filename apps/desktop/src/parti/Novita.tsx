/**
 * La finestra delle Novità: due, tre, quattro schermate illustrate, una volta
 * sola dopo un aggiornamento.
 *
 * # Cosa c'è qui e cosa no
 *
 * I passi e i testi sono scritti a mano in `novita.ts` e nei file di lingua. Qui
 * c'è **quando** si apre (`NovitaAllAvvio`), **com'è fatta** (`Novita`) e le
 * scene (`Scena`: poche forme SVG, niente immagini da caricare, tutto in
 * `currentColor` e nei token della skin). Se la versione non ha novità, o le ha
 * già viste, o è un'installazione nuova, non si vede niente: la decisione è del
 * nucleo (`novita_da_mostrare`, la tabella di §11.3.2).
 *
 * # Un Dialogo modale
 *
 * Il fuoco resta dentro, Esc chiude, e il resto della finestra è `inert`
 * (`Dialogo`). `aria-modal` fa il resto: il giro guidato non parte mentre c'è
 * (`unModaleAperto`), e viceversa le Novità non si aprono sopra il giro, il primo
 * avvio o lo Studio. Chiudere in qualunque modo — l'ultimo passo, «Chiudi», Esc —
 * vuol dire «le ho viste»: distinguerli vorrebbe dire riproporle a chi le ha
 * già chiuse una volta.
 *
 * # Come si sfoglia
 *
 * Con i puntini, con Avanti e Indietro, con le frecce della tastiera. Sul
 * telefono anche col dito (`dito.ts`), a schermo intero: a sinistra si va
 * avanti, come si sfogliano le pagine.
 *
 * # Dopo di lei
 *
 * La proposta di partire con Windows (`PropostaSottofondo`) e il giro
 * guidato aspettano che le Novità si siano chiuse: `onInAttesa` dice a `App`
 * quando.
 */
import { useEffect, useRef, useState } from "react";

import { Dialogo } from "../Dialogo";
import { useDito } from "../dito";
import { unModaleAperto } from "../Giro";
import { ipc, type NovitaDaMostrare } from "../ipc";
import { t } from "../lingue";
import {
  VERSIONI_CON_NOVITA,
  comeSiApreNovita,
  mossaDaTasto,
  mossaDelDito,
  novitaDi,
  passoDopo,
  type Illustrazione,
  type Mossa,
  type PassoNovita,
} from "../novita";

/**
 * Le scene: una per tema, nello stesso riquadro di 240×140.
 *
 * Poche forme, tratto a due colori — `currentColor` e l'accento della skin — e
 * niente movimento: una finestra che si legge una volta non ha bisogno di
 * muoversi, e così non c'è niente da spegnere con «Riduci tutto».
 */
function Scena({ nome }: { nome: Illustrazione }) {
  return (
    <svg
      className="novita-scena"
      viewBox="0 0 240 140"
      aria-hidden="true"
      focusable="false"
      fill="none"
      stroke="currentColor"
      strokeWidth="2"
      strokeLinecap="round"
      strokeLinejoin="round"
    >
      {nome === "telefono" && (
        <>
          {/* Il telefono con le righe della libreria, una spinta verso destra
              (in coda), e in basso le tre schede e «Crea». */}
          <rect x="84" y="10" width="72" height="122" rx="12" />
          <path d="M98 32h44M98 48h44M98 64h30" />
          <path className="accento" d="M98 84h30m-6-6l6 6-6 6" />
          <path d="M84 104h72" opacity="0.5" />
          <circle cx="100" cy="118" r="3" fill="currentColor" />
          <circle cx="116" cy="118" r="3" />
          <circle cx="132" cy="118" r="3" />
          <path className="accento" d="M146 113v10m-5-5h10" />
        </>
      )}
      {nome === "connect" && (
        <>
          {/* Il computer e il telefono: la musica passa dall'uno all'altro, e
              torna indietro. */}
          <rect x="16" y="34" width="80" height="54" rx="6" />
          <path d="M40 104h32M56 88v16" />
          <path d="M48 50v22l18-11z" opacity="0.5" />
          <rect x="172" y="28" width="48" height="84" rx="9" />
          <path className="accento" d="M188 56v24l18-12z" />
          <path className="accento" d="M104 50c20-20 44-20 62 0m-9-7l9 7-10 3" />
          <path d="M166 92c-20 20-44 20-62 0" strokeDasharray="3 6" />
        </>
      )}
      {nome === "scarico" && (
        <>
          {/* Il telefono in cui scende un brano, e accanto i livelli della
              qualità, uno acceso. */}
          <rect x="40" y="14" width="64" height="114" rx="10" />
          <path className="accento" d="M72 30v40m-14-14l14 14 14-14" />
          <path d="M56 90h32M56 104h22" />
          <rect x="140" y="98" width="14" height="22" rx="3" />
          <rect x="162" y="80" width="14" height="40" rx="3" />
          <rect className="accento" x="184" y="60" width="14" height="60" rx="3" fill="currentColor" />
          <rect x="206" y="40" width="14" height="80" rx="3" strokeDasharray="3 4" opacity="0.4" />
        </>
      )}
      {nome === "widget" && (
        <>
          {/* La schermata del telefono col widget del lettore e le icone, e un
              tablet di lato con «In riproduzione» aperta a destra. */}
          <rect x="16" y="16" width="64" height="112" rx="10" />
          <rect className="accento" x="24" y="32" width="48" height="20" rx="5" />
          <path className="accento" d="M58 37v10l8-5z" />
          <rect x="26" y="66" width="10" height="10" rx="3" />
          <rect x="43" y="66" width="10" height="10" rx="3" />
          <rect x="60" y="66" width="10" height="10" rx="3" />
          <rect x="104" y="30" width="120" height="80" rx="10" />
          <path d="M182 30v80" opacity="0.5" />
          <path d="M116 50h54M116 64h54M116 78h40" />
          <rect className="accento" x="191" y="42" width="24" height="24" rx="4" />
          <path d="M192 82h22M192 92h16" />
        </>
      )}
    </svg>
  );
}

/** La finestra, con i passi di una versione. */
function Novita({
  versione,
  passi,
  onChiudi,
}: {
  versione: string;
  passi: readonly PassoNovita[];
  onChiudi: () => void;
}) {
  const [n, setN] = useState(0);
  const passo = passi[n];
  const ultimo = n === passi.length - 1;
  const vai = (mossa: Mossa) => setN((prima) => passoDopo(prima, passi.length, mossa));

  const corpo = useRef<HTMLDivElement>(null);
  // Col dito, sul telefono: a sinistra avanti, a destra indietro. I tasti e i
  // puntini hanno già il loro mestiere, e non iniziano un gesto.
  const dito = useDito({
    assi: "x",
    ignora: "button",
    onFine: ({ dx, vx }) => {
      const mossa = mossaDelDito({
        dx,
        vx,
        larghezza: corpo.current?.offsetWidth ?? 0,
      });
      if (mossa !== null) vai(mossa);
    },
  });

  if (passo === undefined) return null;
  return (
    <Dialogo
      titolo={t("whatsNew.title", { v: versione })}
      classe="finestrella novita glass-modal"
      onChiudi={onChiudi}
    >
      {/* Le frecce si ascoltano su tutto il contenuto e non solo sulla scena: il
          fuoco comincia sul tasto «Avanti», che sta in fondo. `display: contents`
          (`finestrelle.css`) perché il contenitore non sia una scatola in più. */}
      <div
        className="novita-tastiera"
        onKeyDown={(e) => {
          const mossa = mossaDaTasto(e.key);
          if (mossa === null) return;
          e.preventDefault();
          vai(mossa);
        }}
      >
        <div ref={corpo} className="novita-corpo" {...dito}>
          {/* Un passo nuovo è un elemento nuovo (`key`), che entra con una
              dissolvenza sua: vedi `novita-entra` in `finestrelle.css`. */}
          <div className="novita-passo" key={n}>
            <Scena nome={passo.illustrazione} />
            <h3>{t(passo.titoloKey)}</h3>
            <p>{t(passo.testoKey)}</p>
          </div>
        </div>
        <ol className="novita-puntini" aria-label={t("whatsNew.steps")}>
          {passi.map((_, i) => (
            <li key={i}>
              <button
                type="button"
                className="novita-puntino"
                data-stato={i === n ? "corrente" : i < n ? "fatto" : "dopo"}
                aria-label={t("whatsNew.step", { n: i + 1, tot: passi.length })}
                {...(i === n ? { "aria-current": "step" as const } : {})}
                onClick={() => setN(i)}
              />
            </li>
          ))}
        </ol>
        <div className="tasti-finestrella">
          {!ultimo && (
            <button type="button" className="bottone" onClick={onChiudi}>
              {t("whatsNew.close")}
            </button>
          )}
          {n > 0 && (
            <button type="button" className="bottone" onClick={() => vai("indietro")}>
              {t("whatsNew.back")}
            </button>
          )}
          <button
            type="button"
            className="bottone primario"
            data-fuoco-iniziale
            onClick={() => (ultimo ? onChiudi() : vai("avanti"))}
          >
            {ultimo ? t("whatsNew.close") : t("whatsNew.next")}
          </button>
        </div>
      </div>
    </Dialogo>
  );
}

/**
 * Chiede al nucleo se mostrare le Novità, e le apre quando si può.
 *
 * Chiede **subito**, all'apertura dell'app, anche se poi dovrà aspettare: in
 * un'installazione nuova il nucleo registra la versione nella stessa risposta, e
 * se si aspettasse la fine del primo avvio la libreria sarebbe già piena — cioè
 * quel che distingue un aggiornamento da un'installazione nuova sarebbe
 * sparito. Un guasto nella domanda non si mostra: una finestra di novità che
 * non si riesce a decidere non si apre, e non tiene ferma né la proposta né il
 * giro.
 */
export function NovitaAllAvvio({
  avviato,
  primoVisibile,
  studioVisibile,
  giroAperto,
  onInAttesa,
}: {
  /** L'applicazione ha i suoi dati. */
  avviato: boolean;
  primoVisibile: boolean;
  studioVisibile: boolean;
  giroAperto: boolean;
  /**
   * Le Novità sono ancora da mostrare — non lo sa ancora, o è da aprire, o è
   * aperta — e la proposta del sottofondo e il giro aspettano.
   */
  onInAttesa: (inAttesa: boolean) => void;
}) {
  const [risposta, setRisposta] = useState<NovitaDaMostrare | null>(null);
  /** Le Novità sono state chiuse in questa sessione. */
  const [chiuse, setChiuse] = useState(false);
  const [aperta, setAperta] = useState(false);

  useEffect(() => {
    let vivo = true;
    ipc
      .novitaDaMostrare(VERSIONI_CON_NOVITA)
      .then((letta) => {
        if (!vivo) return;
        setRisposta(letta);
        if (!letta.mostra) onInAttesa(false);
      })
      .catch(() => {
        // Non si decide: non si apre, e niente aspetta.
        if (vivo) onInAttesa(false);
      });
    return () => {
      vivo = false;
    };
    // `onInAttesa` è un `useState` di `App`: stabile, e la domanda si fa una volta.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, []);

  const daMostrare = risposta?.mostra === true && !chiuse;
  useEffect(() => {
    const come = comeSiApreNovita({
      daMostrare,
      aperta,
      avviato,
      primoVisibile,
      studioVisibile,
      giroAperto,
      modaleAperto: unModaleAperto(),
    });
    if (come === "apri") {
      setAperta(true);
      return;
    }
    if (come !== "aspetta") return;
    // Un altro dialogo aspetta una risposta — la copia del Store che propone la
    // libreria di prima —: si guarda il documento finché non si chiude, come fa
    // il giro. Un modale non è uno stato di questo componente, e la sua
    // chiusura non rifa questo effetto.
    const osserva = new MutationObserver(() => {
      if (unModaleAperto()) return;
      osserva.disconnect();
      setAperta(true);
    });
    osserva.observe(document.body, {
      childList: true,
      subtree: true,
      attributes: true,
      attributeFilter: ["aria-modal", "role", "hidden"],
    });
    return () => osserva.disconnect();
  }, [daMostrare, aperta, avviato, primoVisibile, studioVisibile, giroAperto]);

  if (!aperta || risposta === null) return null;
  const passi = novitaDi(risposta.versione);
  if (passi === null) return null;

  const chiudi = () => {
    setAperta(false);
    setChiuse(true);
    onInAttesa(false);
    // Una scrittura che non va non si mostra: vuol dire soltanto che le Novità si
    // rivedono al prossimo avvio, come il giro (`giroFatto`).
    ipc.novitaViste(risposta.versione).catch(() => undefined);
  };
  return <Novita versione={risposta.versione} passi={passi} onChiudi={chiudi} />;
}
