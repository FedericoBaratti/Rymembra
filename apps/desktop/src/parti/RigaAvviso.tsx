/**
 * La forma di ogni avviso: una riga, in basso, una alla volta.
 *
 * Chi avvisa dice cosa (il testo, l'icona, i suoi tasti) e quanto
 * (`durataDi` in `avvisi.ts`); qui c'è tutto il resto, uguale per tutti:
 *
 * - **il turno**: si iscrive alla riga (`avvisi.ts`) e si disegna solo quando
 *   è il più nuovo. Superato da uno più nuovo, se è di passaggio se ne va;
 *   se è uno stato aspetta e torna;
 * - **il conto**: parte quando l'avviso si vede, e si ferma col puntatore o
 *   il fuoco sopra — chi sta leggendo o sta per premere «Annulla» non deve
 *   vederselo sparire sotto il dito. Lasciato, riparte da capo;
 * - **via col dito** sul telefono, di lato, come una notifica di Android;
 *   la × sul computer, dove il dito non c'è.
 *
 * Uno stato mandato via non sparisce: si **silenzia**, e resta in Attività
 * finché la cosa dura.
 *
 * Le radici restano `.notizia` / `.errore` con `toast-card`: le skin vestono
 * quelle (la parte `toast-card` e la sua `Presenza`), e una classe nuova al
 * posto loro lascerebbe gli avvisi nudi in ogni skin fatta finora.
 *
 * # Fermi
 *
 * In Attività e nello Studio un avviso è una scheda e basta: niente turno,
 * niente conto, niente gesti (`AvvisiFermi`). Lo stesso componente disegna lo
 * stesso avviso nei due posti, e la riga e il pannello non possono dire due
 * cose diverse.
 *
 * # A chi ascolta lo schermo
 *
 * La riga non parla: le regioni vive stanno in `App` (`Annuncio`), sempre
 * montate, e dicono anche gli avvisi che un più nuovo ha superato prima che si
 * vedessero. L'errore resta `alert` sul suo riquadro, come prima.
 */
import {
  createContext,
  useContext,
  useEffect,
  useLayoutEffect,
  useMemo,
  useRef,
  type ReactNode,
} from "react";

import { contoAnnulla, gestoriDi, type GestoriPresa } from "../annullaATempo";
import { RIGA, conIscritto, iscrivi, silenzia, turnoDi, type Tono } from "../avvisi";
import { useDito } from "../dito";
import { esitoStrisciata } from "../gesti";
import { t } from "../lingue";
import { MOBILE } from "../piattaforma";
import { Presenza, useSpecchioPresente } from "../presenza";
import { vibra } from "../vibra";
import { Icona, type NomeIcona } from "./Icone";

/** Dentro Attività e nello Studio: schede ferme, fuori dalla riga. */
export const AvvisiFermi = createContext(false);

export function RigaAvviso({
  chiave,
  identita = 0,
  tono,
  icona,
  testo,
  dettaglio = null,
  azioni,
  durata,
  resta,
  onVia,
  presa,
  classe,
  ruolo,
  etichetta,
  dati,
  children,
}: {
  /** Chi avvisa: una chiave per riga (`"notizia"`, `"coda"`, `"database"`). */
  chiave: string;
  /** Quale volta: cambiandola l'avviso torna in cima, e il conto riparte. */
  identita?: string | number;
  tono: Tono;
  icona: NomeIcona;
  /** La frase. Senza, la riga è di chi la riempie (`children`). */
  testo?: ReactNode;
  /** Quel che il servizio ha scritto con parole sue, sotto la frase. */
  dettaglio?: string | null;
  /** I tasti di chi avvisa (Annulla, Riprova, Ricollega…). */
  azioni?: ReactNode;
  /** Da `durataDi`; `null` è «finché dura», o il conto è di chi avvisa (`presa`). */
  durata: number | null;
  /**
   * Uno stato: superato non se ne va, aspetta. Di serie lo è chi non ha un
   * conto, né suo né di chi avvisa.
   */
  resta?: boolean;
  /**
   * Quando se ne va: il conto è finito, l'hanno mandato via, uno più nuovo
   * l'ha superato. Senza, mandarlo via lo silenzia (`silenzia`).
   */
  onVia?: (() => void) | undefined;
  /** Il conto di chi ne ha uno suo: `annullaATempo`, con `Ctrl+Z`. */
  presa?: GestoriPresa | undefined;
  classe?: string | undefined;
  ruolo?: "group" | undefined;
  etichetta?: string | undefined;
  dati?: Record<`data-${string}`, string | undefined>;
  /**
   * Il contenuto, per chi ha una forma sua — un invito di «Ascolta insieme»,
   * col nome, il conto alla rovescia e i suoi tasti — che il CSS veste per
   * figli diretti della riga.
   */
  children?: ReactNode;
}) {
  const fermo = useContext(AvvisiFermi);
  const stato = resta ?? (durata === null && presa === undefined);
  const ultimoVia = useRef(onVia);
  ultimoVia.current = onVia;
  const statoOra = useRef(stato);
  statoOra.current = stato;
  const scheda = useRef<HTMLDivElement>(null);

  const via = useMemo(
    () => () => {
      const fai = ultimoVia.current;
      if (fai !== undefined) fai();
      else silenzia(chiave);
    },
    [chiave],
  );

  // Iscritto prima che il browser disegni: un avviso nuovo non deve
  // comparire per un fotogramma accanto a quello che sta per superare.
  useLayoutEffect(() => {
    if (fermo) return;
    return iscrivi(chiave, identita, statoOra.current);
  }, [fermo, chiave, identita]);
  // Un errore che guadagna o perde il suo «Riprova» cambia natura, non volta.
  useLayoutEffect(() => {
    if (fermo) return;
    RIGA.scrivi((s) => conIscritto(s, chiave, identita, stato));
  }, [fermo, chiave, identita, stato]);

  const turno = useSpecchioPresente(
    RIGA,
    (s) => (fermo ? "cima" : turnoDi(s, chiave)),
    (t) => t === "cima",
  );
  const inVista = fermo || turno === "cima";

  useEffect(() => {
    if (!fermo && turno === "superato") via();
  }, [fermo, turno, via]);

  // Il conto, solo mentre si vede: un avviso coperto da uno più nuovo non
  // deve consumare il suo tempo dietro.
  const conto = useMemo(
    () => (durata === null ? null : contoAnnulla(via, durata)),
    [durata, via],
  );
  useEffect(() => {
    if (fermo || conto === null || !inVista) return;
    conto.parti();
    return () => conto.ferma();
  }, [fermo, conto, inVista, identita]);

  const rimetti = () => {
    const nodo = scheda.current;
    if (nodo === null) return;
    nodo.removeAttribute("data-strisciando");
    nodo.style.removeProperty("--via-x");
    nodo.style.removeProperty("opacity");
  };
  const dito = useDito({
    assi: "x",
    spento: fermo || !MOBILE,
    // I tasti dentro la riga restano tasti.
    ignora: "button, a, select, input",
    onParte: () => scheda.current?.setAttribute("data-strisciando", ""),
    onMuovi: (dx) => {
      const nodo = scheda.current;
      if (nodo === null) return;
      nodo.style.setProperty("--via-x", `${dx}px`);
      nodo.style.opacity = String(Math.max(0.2, 1 - Math.abs(dx) / (nodo.offsetWidth || 1)));
    },
    onFine: ({ dx, vx }) => {
      const nodo = scheda.current;
      const esito = esitoStrisciata({ dx, vx, larghezza: nodo?.offsetWidth ?? 1 });
      rimetti();
      if (esito === null) return;
      vibra("scatto");
      via();
    },
    onAnnulla: rimetti,
  });

  if (!inVista) return null;

  const prese = presa ?? (conto === null ? undefined : gestoriDi(conto));

  return (
    <Presenza parte="toast-card">
      <div
        ref={scheda}
        className={[tono === "errore" ? "errore" : "notizia", "toast-card riga-avviso", classe]
          .filter(Boolean)
          .join(" ")}
        data-tono={tono === "neutro" ? "neutro" : undefined}
        data-fermo={fermo || undefined}
        // Fermo non grida: aprire Attività con tre stati rossi non deve
        // leggerli tutti e tre d'un fiato.
        role={ruolo ?? (tono === "errore" && !fermo ? "alert" : undefined)}
        aria-label={etichetta}
        {...dati}
        {...prese}
        onPointerDown={fermo ? undefined : dito.onPointerDown}
      >
        <Icona nome={icona} dim={16} />
        {testo !== undefined && (
          <span className="testo-avviso">
            {testo}
            {dettaglio !== null && <span className="dettaglio-errore">{dettaglio}</span>}
          </span>
        )}
        {children}
        {azioni}
        {!fermo && !MOBILE && (
          <button
            type="button"
            className="tasto icon-btn"
            aria-label={tono === "errore" ? t("toast.dismiss") : t("common.close")}
            onClick={via}
          >
            <Icona nome="i-x" dim={14} />
          </button>
        )}
      </div>
    </Presenza>
  );
}
