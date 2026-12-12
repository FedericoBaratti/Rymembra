/**
 * «Leggo la libreria di <PC>… 12.000/50.000»: il primo collegamento, in
 * Attività coi lavori lunghi; nella riga in basso solo quel che va detto — una
 * lettura interrotta, una lettura lunga finita.
 *
 * Quando un dispositivo si collega, il suo catalogo entra in questa libreria
 * un secchio alla volta (`lontano/specchio.rs`): per cinquantamila brani sono
 * qualche minuto. Nel frattempo la libreria si usa — i brani arrivano negli
 * elenchi man mano — e questo dice che c'è ancora da aspettare. Sparisce da sé a
 * giro finito.
 *
 * # A chi ascolta lo schermo
 *
 * La striscia **non** è una regione viva: ha un contatore dentro, che cambia a
 * ogni passo del catalogo (e quella dello scarico a ogni 2 MiB), e un lettore di
 * schermo rileggeva il testo intero a ogni cambio, per i minuti della prima
 * lettura. Come la scansione (`AnnuncioScansione.tsx`) si dice il passaggio e
 * non lo stato: una regione montata sempre e vuota (`AnnuncioSpecchio`) dice
 * quando una lettura comincia e quando finisce, e chi vuole il punto guarda la
 * striscia (S9-11).
 */
import { useEffect, useRef, useState } from "react";

import { useArchivio } from "../archivio";
import { numero } from "../formato";
import { t } from "../lingue";
import { ipc } from "../ipc";
import {
  annunciDelloSpecchio,
  archivioLontano,
  archivioScarico,
  archivioSpecchio,
  inErrore,
  inLettura,
  percentualeScarico,
  type AvanzamentiSpecchio,
} from "../lontano";
import { dispositiviDiLibreria } from "../origine";
import { durataDi } from "../avvisi";
import { Icona } from "./Icone";
import { RigaAvviso } from "./RigaAvviso";

/**
 * L'inizio e la fine di una lettura, detti a chi ascolta lo schermo.
 *
 * Una regione sempre montata e vuota, col testo che le cambia sotto: una che
 * nasce già piena spesso non viene annunciata (vedi `Annuncio.tsx`).
 */
function AnnuncioSpecchio({
  avanzamenti,
  nomi,
  inLinea,
}: {
  avanzamenti: AvanzamentiSpecchio;
  nomi: ReadonlyMap<string, string>;
  /** I dispositivi che rispondono: di uno spento non si dice che la lettura si è interrotta. */
  inLinea: ReadonlySet<string>;
}) {
  const [detto, setDetto] = useState("");
  /** Com'era al disegno prima: si annuncia il passaggio, non lo stato. */
  const prima = useRef(avanzamenti);
  const nomiDiAdesso = useRef(nomi);
  nomiDiAdesso.current = nomi;
  const inLineaAdesso = useRef(inLinea);
  inLineaAdesso.current = inLinea;
  /**
   * Chi ha già detto che la lettura si è interrotta: il nucleo riprova ogni
   * cinque minuti, e un dispositivo che non risponde la interromperebbe ogni
   * volta. Si dice una volta, finché non finisce bene.
   */
  const dettiInErrore = useRef(new Set<string>());
  useEffect(() => {
    const eventi = annunciDelloSpecchio(prima.current, avanzamenti);
    prima.current = avanzamenti;
    const frasi = eventi.flatMap((e) => {
      const nome = nomiDiAdesso.current.get(e.dispositivo);
      if (e.tipo === "fine") dettiInErrore.current.delete(e.dispositivo);
      if (nome === undefined) return [];
      if (e.tipo === "errore") {
        if (!inLineaAdesso.current.has(e.dispositivo)) return [];
        if (dettiInErrore.current.has(e.dispositivo)) return [];
        dettiInErrore.current.add(e.dispositivo);
        return [t("devices.mirror.failed", { nome })];
      }
      return [
        t(e.tipo === "inizio" ? "devices.mirror.announce.start" : "devices.mirror.announce.end", { nome }),
      ];
    });
    if (frasi.length > 0) setDetto(frasi.join(" "));
  }, [avanzamenti]);
  return (
    <div className="solo-lettori" role="status" data-annuncio="">
      {detto}
    </div>
  );
}

/** I dispositivi della libreria per chiave: il nome, e chi risponde. */
function useDispositiviDelloSpecchio() {
  const stato = useArchivio(archivioLontano);
  const dispositivi = dispositiviDiLibreria(stato);
  return {
    nomi: new Map(dispositivi.map((d) => [d.chiave, d.nome])),
    inLinea: new Set(dispositivi.filter((d) => d.online).map((d) => d.chiave)),
  };
}

/**
 * Le letture in corso, «Leggo la libreria di <PC>… 12.000/50.000»: un lavoro
 * lungo, e i lavori lunghi stanno in Attività (`Attivita.tsx`), non nella riga
 * in basso. Nel frattempo la libreria si usa.
 */
export function LettureSpecchio() {
  const avanzamenti = useArchivio(archivioSpecchio);
  const { nomi } = useDispositiviDelloSpecchio();
  return (
    <>
      {inLettura(avanzamenti)
        .filter((a) => nomi.has(a.dispositivo))
        .map((a) => (
          <div key={a.dispositivo} className="notizia toast-card">
            <Icona nome="i-scan" dim={16} />
            <span>
              {t("devices.mirror.reading", {
                nome: nomi.get(a.dispositivo) ?? "",
                fatti: numero(a.fatti),
                totali: numero(a.totali),
              })}
            </span>
          </div>
        ))}
    </>
  );
}

/** Quanti dispositivi si stanno leggendo: l'anellino di Attività. */
export function useLettureInCorso(): number {
  const avanzamenti = useArchivio(archivioSpecchio);
  const { nomi } = useDispositiviDelloSpecchio();
  return inLettura(avanzamenti).filter((a) => nomi.has(a.dispositivo)).length;
}

/**
 * Le letture interrotte: uno stato per dispositivo, nella riga in basso e in
 * Attività, col suo «Riprova adesso».
 *
 * Restano finché il nucleo non riprova da sé (ogni cinque minuti) o la persona
 * non preme «Riprova adesso» (S9-12). Solo per un dispositivo acceso: se si
 * spegne a metà lettura la sua ultima fase resta `errore` finché non torna, e
 * lo stato resterebbe per giorni — le sue righe grigie dicono già che non
 * risponde, come il vuoto del filtro.
 */
export function ErroriSpecchio({ onErrore }: { onErrore: (errore: unknown) => void }) {
  const avanzamenti = useArchivio(archivioSpecchio);
  const { nomi, inLinea } = useDispositiviDelloSpecchio();
  return (
    <>
      {inErrore(avanzamenti)
        .filter((a) => inLinea.has(a.dispositivo))
        .map((a) => (
          <RigaAvviso
            key={a.dispositivo}
            chiave={`specchio:${a.dispositivo}`}
            tono="errore"
            icona="i-alert"
            testo={t("devices.mirror.failed", { nome: nomi.get(a.dispositivo) ?? "" })}
            durata={null}
            azioni={
              <button
                type="button"
                className="bottone minuto btn-ghost"
                onClick={() => {
                  ipc.lontanoSpecchioOra(a.dispositivo).catch(onErrore);
                }}
              >
                {t("devices.mirror.retryNow")}
              </button>
            }
          />
        ))}
    </>
  );
}

/**
 * Quanto deve durare una lettura perché la sua fine meriti una riga: un
 * dispositivo che si ricollega rilegge in un attimo quel che è cambiato, e la
 * rete del telefono cambia più volte al giorno. Una riga ogni volta sarebbe
 * peggio della pila di prima; la prima lettura di una libreria vera, che dura
 * minuti, la merita.
 */
const LETTURA_LUNGA_MS = 10_000;

/**
 * Nella riga in basso: le letture interrotte, la fine di una lettura lunga
 * («Libreria di <PC> letta»), e quel che si dice a chi ascolta lo schermo.
 * Montata una volta, nella riga: le letture in corso le mostra Attività.
 */
export function StrisciaSpecchio({ onErrore }: { onErrore: (errore: unknown) => void }) {
  const avanzamenti = useArchivio(archivioSpecchio);
  const { nomi, inLinea } = useDispositiviDelloSpecchio();
  const prima = useRef(avanzamenti);
  const cominciate = useRef(new Map<string, number>());
  const nomiDiAdesso = useRef(nomi);
  nomiDiAdesso.current = nomi;
  const [letta, setLetta] = useState<{ nome: string; id: number } | null>(null);
  useEffect(() => {
    const adesso = Date.now();
    for (const e of annunciDelloSpecchio(prima.current, avanzamenti)) {
      if (e.tipo === "inizio") cominciate.current.set(e.dispositivo, adesso);
      if (e.tipo !== "fine") continue;
      const da = cominciate.current.get(e.dispositivo);
      cominciate.current.delete(e.dispositivo);
      const nome = nomiDiAdesso.current.get(e.dispositivo);
      if (da === undefined || nome === undefined || adesso - da < LETTURA_LUNGA_MS) continue;
      setLetta((p) => ({ nome, id: (p?.id ?? 0) + 1 }));
    }
    prima.current = avanzamenti;
  }, [avanzamenti]);
  return (
    <>
      <AnnuncioSpecchio avanzamenti={avanzamenti} nomi={nomi} inLinea={inLinea} />
      <ErroriSpecchio onErrore={onErrore} />
      {letta !== null && (
        <RigaAvviso
          chiave="specchio-letta"
          identita={letta.id}
          tono="fatto"
          icona="i-check"
          testo={t("devices.mirror.announce.end", { nome: letta.nome })}
          durata={durataDi({ tono: "fatto" })}
          onVia={() => setLetta(null)}
        />
      )}
    </>
  );
}

/**
 * La striscia di «Scarica qui», finché scende qualcosa: «Scarico <titolo> 45%
 * · 3 in coda», con «Annulla».
 *
 * Stava in cima alla pagina «Sfoglia». Con la libreria unica «Scarica qui» parte
 * dal menù di una riga o di un album, in qualunque vista, e l'avanzamento sta
 * dove sta quello della scansione: in Attività, coi lavori lunghi.
 *
 * Non è una regione viva: la percentuale cambia ogni 2 MiB, e un lettore di
 * schermo la rileggerebbe tutta. La fine dello scarico la dice già la notizia
 * di `Dispositivi.tsx` («Scaricati 12 brani»).
 */
export function StrisciaScarico({ onErrore }: { onErrore: (errore: unknown) => void }) {
  const stato = useArchivio(archivioScarico);
  if (stato === null || stato.titolo === null) return null;
  return (
    <div className="notizia toast-card">
      <Icona nome="i-import" dim={16} />
      <span>
        {t("devices.download.running", {
          titolo: stato.titolo,
          percento: percentualeScarico(stato),
        })}
        {stato.inCoda > 0 ? ` · ${t("devices.download.queued", { n: stato.inCoda })}` : ""}
      </span>
      <button
        type="button"
        className="bottone minuto btn-ghost"
        onClick={() => {
          ipc
            .lontanoScaricoAnnulla()
            .then((adesso) => archivioScarico.scrivi(adesso))
            .catch(onErrore);
        }}
      >
        {t("common.cancel")}
      </button>
    </div>
  );
}
