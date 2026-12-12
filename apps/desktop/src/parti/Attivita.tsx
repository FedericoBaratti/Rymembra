/**
 * Attività: i lavori lunghi, l'aggiornamento, gli avvisi scorsi via e gli
 * errori di poco fa.
 *
 * # Perché un posto a parte
 *
 * La riga degli avvisi in basso dice una cosa alla volta, per pochi secondi
 * (`avvisi.ts`). Quel che dura minuti — la scansione, la prima lettura di un
 * dispositivo, un download, la coda delle importazioni, l'aggiornamento — lì
 * sarebbe una riga ferma sopra l'elenco per tutto quel tempo, che è il difetto
 * della pila di prima. Quei lavori stanno qui; fuori se ne vede solo il segno
 * (`SegnoAttivita`): un anellino che gira finché c'è un lavoro, un punto rosso
 * se c'è un avviso che non si è visto, uno dell'accento se c'è un
 * aggiornamento.
 *
 * Anche gli **stati** — il database danneggiato, l'audio perso, un conto da
 * ricollegare, una lettura interrotta, un invito — stanno qui, fermi
 * (`AvvisiFermi`): sono gli stessi componenti della riga, quindi chi ne ha
 * scorso via uno lo ritrova col suo tasto. E gli ultimi errori, con l'ora:
 * un errore senza rimedio resta nella riga sei secondi, e chi non era lì a
 * guardare deve poterlo leggere dopo.
 *
 * # Dove
 *
 * Sul telefono nel pannello laterale, sopra le sue righe; il segno sta sul
 * segno di Rymembra che lo apre. Sul computer è una voce in fondo alla barra
 * laterale, sopra «Dona», che apre una finestrella. Il contenuto è uno solo
 * (`ContenutoAttivita`); chi lo monta gli passa come si chiude, perché un
 * tasto che porta altrove — «Apri» della scansione — deve anche chiuderlo.
 *
 * Una sezione senza schede non si vede, e lo dice il foglio di stile
 * (`:has(.toast-card)`): ogni scheda decide da sé se disegnarsi, e chiedere
 * prima a ognuna se lo farà vorrebbe dire due copie della stessa regola.
 */
import { useEffect, useId, type ReactNode } from "react";

import { useArchivio } from "../archivio";
import { Dialogo } from "../Dialogo";
import { RECENTI, RIGA, dimenticaErrori, segnaVisti, silenziDaVedere } from "../avvisi";
import { dataOraBreve } from "../formato";
import { archivioScarico } from "../lontano";
import { t } from "../lingue";
import { useLibreria } from "../libreria";
import { AvvisoAggiornamento, useAggiornamentoDaVedere } from "./Aggiornamenti";
import { Icona } from "./Icone";
import { useImportazioniDellaFinestra } from "./Importazioni";
import { AvvisiFermi } from "./RigaAvviso";
import { LettureSpecchio, StrisciaScarico, useLettureInCorso } from "./StrisciaSpecchio";

/** Quel che il segno di Attività deve dire. */
export interface StatoAttivita {
  /** Un lavoro lungo in corso: l'anellino gira. */
  lavori: boolean;
  /** Un errore o uno stato scorso via che Attività non ha ancora mostrato: il punto rosso. */
  avvisi: boolean;
  /** Un aggiornamento da guardare: il punto dell'accento. */
  aggiornamento: boolean;
}

export function useAttivita(onErrore: (e: unknown) => void): StatoAttivita {
  const scansione = useArchivio(useLibreria().scansione, (s) => s !== null);
  const letture = useLettureInCorso();
  const scarico = useArchivio(archivioScarico, (s) => s !== null && s.titolo !== null);
  const { stato: coda } = useImportazioniDellaFinestra();
  const importa = (coda?.conteggi.attesa ?? 0) > 0 && coda?.attiva === true;
  const aggiornamento = useAggiornamentoDaVedere(onErrore);
  const nonVisti = useArchivio(RECENTI, (r) => r.nonVisti);
  const silenziati = useArchivio(RIGA, silenziDaVedere);
  return {
    lavori: scansione || letture > 0 || scarico || importa || aggiornamento?.inCorso === true,
    avvisi: nonVisti > 0 || silenziati,
    aggiornamento: aggiornamento !== null,
  };
}

/** Il segno, a parole: per chi non lo vede. */
export function descriviAttivita(base: string, stato: StatoAttivita): string {
  return [
    base,
    stato.lavori ? t("activity.aria.jobs") : null,
    stato.avvisi ? t("activity.aria.notices") : null,
    stato.aggiornamento ? t("activity.aria.update") : null,
  ]
    .filter((p) => p !== null)
    .join(", ");
}

/** L'anellino e il punto, sopra un'icona. Muto: le parole le dice il tasto. */
export function SegnoAttivita({ stato }: { stato: StatoAttivita }) {
  return (
    <>
      {stato.lavori && <span className="anello-attivita" aria-hidden="true" />}
      {(stato.avvisi || stato.aggiornamento) && (
        <span
          className="punto-attivita"
          data-rosso={stato.avvisi || undefined}
          aria-hidden="true"
        />
      )}
    </>
  );
}

/** La voce in fondo alla barra laterale del computer, sopra «Dona». */
export function VoceAttivita({
  stretta,
  onApri,
  onErrore,
}: {
  stretta: boolean;
  onApri: () => void;
  onErrore: (e: unknown) => void;
}) {
  const stato = useAttivita(onErrore);
  return (
    <button
      type="button"
      className="voce nav-pill"
      aria-haspopup="dialog"
      aria-label={descriviAttivita(t("activity.title"), stato)}
      title={stretta ? t("activity.title") : undefined}
      onClick={onApri}
    >
      <span className="icona-attivita">
        <Icona nome="i-timeline" dim={19} />
        <SegnoAttivita stato={stato} />
      </span>
      <span className="etichetta">{t("activity.title")}</span>
    </button>
  );
}

function Sezione({ titolo, children }: { titolo: string; children: ReactNode }) {
  const id = useId();
  return (
    <section className="gruppo-attivita" aria-labelledby={id}>
      <h3 id={id}>{titolo}</h3>
      <div className="schede-attivita">{children}</div>
    </section>
  );
}

export function ContenutoAttivita({
  lavori,
  stati,
  conVuoto,
  onErrore,
}: {
  /** La scansione e le importazioni: le loro schede vogliono i gesti di `App`. */
  lavori: ReactNode;
  /** Gli stati della riga, gli stessi componenti: qui si disegnano fermi. */
  stati: ReactNode;
  /** «Niente in corso» quando non c'è niente: nella finestrella sì, nel pannello no. */
  conVuoto: boolean;
  onErrore: (e: unknown) => void;
}) {
  const recenti = useArchivio(RECENTI);
  const silenzi = useArchivio(RIGA, silenziDaVedere);
  // Aperta, tutto quel che c'è è visto: anche quel che arriva adesso.
  useEffect(() => {
    if (recenti.nonVisti > 0 || silenzi) segnaVisti();
  }, [recenti.nonVisti, silenzi]);

  return (
    <div className="attivita" data-con-vuoto={conVuoto || undefined}>
      <Sezione titolo={t("activity.jobs")}>
        {lavori}
        <LettureSpecchio />
        <StrisciaScarico onErrore={onErrore} />
      </Sezione>
      <Sezione titolo={t("activity.update")}>
        <AvvisoAggiornamento onErrore={onErrore} />
      </Sezione>
      <Sezione titolo={t("activity.notices")}>
        <AvvisiFermi value={true}>{stati}</AvvisiFermi>
      </Sezione>
      {recenti.errori.length > 0 && (
        <section className="gruppo-attivita">
          <div className="testa-errori">
            <h3>{t("activity.errors")}</h3>
            <button type="button" className="bottone minuto btn-ghost" onClick={dimenticaErrori}>
              {t("activity.errors.clear")}
            </button>
          </div>
          <ul className="elenco-errori">
            {recenti.errori.map((e) => (
              <li key={e.id} className="errore-recente">
                <Icona nome="i-alert" dim={14} />
                <span className="testo-avviso">
                  {e.testo}
                  {e.dettaglio !== null && <span className="dettaglio-errore">{e.dettaglio}</span>}
                </span>
                <time dateTime={new Date(e.quando).toISOString()}>{dataOraBreve(e.quando)}</time>
              </li>
            ))}
          </ul>
        </section>
      )}
      {conVuoto && <p className="vuoto-attivita">{t("activity.empty")}</p>}
    </div>
  );
}

/** Sul computer: Attività in una finestrella, dalla voce della barra laterale. */
export function FinestraAttivita({
  onChiudi,
  children,
}: {
  onChiudi: () => void;
  children: ReactNode;
}) {
  return (
    <Dialogo
      titolo={t("activity.title")}
      classe="finestrella finestra-attivita glass-modal"
      onChiudi={onChiudi}
    >
      {children}
      <div className="tasti-finestrella">
        <button type="button" className="bottone primario" onClick={onChiudi} data-fuoco-iniziale>
          {t("common.close")}
        </button>
      </div>
    </Dialogo>
  );
}
