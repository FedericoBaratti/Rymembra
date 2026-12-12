/**
 * Connect: il lettore degli altri dispositivi, da qui.
 *
 * Come il foglio «Dispositivi» di Spotify: i dispositivi collegati che
 * rispondono adesso e sanno Connect (`comandabili`), e per quello scelto cosa
 * suona, i tasti, «Ascolta qui» (la sua musica passa qui, dal punto in cui era)
 * e «Fai suonare lì» (quella di qui passa lì). Il nucleo fa il resto:
 * `lontano/connect.rs`.
 *
 * Lo stato dell'altro si chiede a foglio aperto, ogni `OGNI_QUANTO_MS`
 * (`connect.ts`), e
 * subito dopo ogni tasto: chi suona non lo spinge.
 *
 * Mentre si ascolta insieme il tasto non c'è: la sessione ha le sue regole su
 * chi comanda, e il nucleo rifiuterebbe comunque. Se è l'**altro** a ascoltare
 * insieme, risponde `lontano.inSessione`, e il foglio lo dice al posto di «Non
 * risponde».
 *
 * Una risposta arriva dopo un'altra domanda: se nel frattempo si è scelto un
 * altro dispositivo, quella del primo si butta (`chiesto`), altrimenti il suo
 * brano compariva sotto il nome del secondo e «Avanti» mandava il brano
 * sbagliato.
 *
 * Sul telefono è un foglio, sul computer una finestrella, come «Salvato in».
 */
import { useCallback, useEffect, useRef, useState } from "react";

import { Dialogo } from "../Dialogo";
import { OGNI_QUANTO_MS, comandabili, sceltoFra } from "../connect";
import { eErroreIpc, ipc, type ComandoConnect, type StatoConnect, type StatoLontano } from "../ipc";
import { t, useLingua } from "../lingue";
import { useAscolto } from "../pagine";
import { MOBILE } from "../piattaforma";
import { Foglio } from "./Foglio";
import { Icona } from "./Icone";

/** Il tasto della barra o di «In riproduzione». Non c'è mentre si ascolta insieme. */
export function BottoneConnect({
  insieme,
  suonaQui,
  classe,
  dim,
  onErrore,
}: {
  /** Si ascolta insieme: lo stato della sessione, se c'è. */
  insieme: unknown;
  /** Qui c'è un brano: senza, «Fai suonare lì» non ha niente da portare. */
  suonaQui: boolean;
  classe: string;
  dim: number;
  onErrore: (e: unknown) => void;
}) {
  useLingua();
  const [aperto, setAperto] = useState(false);
  if (insieme) return null;
  return (
    <>
      <button
        type="button"
        className={classe}
        aria-label={t("connect.open")}
        title={t("connect.title")}
        aria-haspopup="dialog"
        aria-expanded={aperto}
        onClick={() => setAperto(true)}
      >
        <Icona nome="i-dispositivi" dim={dim} />
      </button>
      {aperto && (
        <PannelloConnect suonaQui={suonaQui} onChiudi={() => setAperto(false)} onErrore={onErrore} />
      )}
    </>
  );
}

/**
 * Il foglio (o la finestrella) dei dispositivi. Lo apre [`BottoneConnect`], e
 * sul telefono anche la riga del pannello laterale: il tasto sta solo in «In
 * riproduzione», che senza un brano non si apre.
 */
export function PannelloConnect({
  suonaQui,
  onChiudi,
  onErrore,
}: {
  suonaQui: boolean;
  onChiudi: () => void;
  onErrore: (e: unknown) => void;
}) {
  const [pannello, setPannello] = useState<StatoLontano | null>(null);
  const [scelto, setScelto] = useState<string | null>(null);
  const [remoto, setRemoto] = useState<StatoConnect | null>(null);
  const [nonRisponde, setNonRisponde] = useState(false);
  const [inSessione, setInSessione] = useState(false);
  const [occupato, setOccupato] = useState(false);
  const [avviso, setAvviso] = useState<string | null>(null);

  useAscolto<StatoLontano>("lontano:stato", setPannello, true, () => {
    ipc
      .lontanoStato()
      .then(setPannello)
      .catch(() => undefined);
  });

  const elenco = comandabili(pannello?.dispositivi ?? []);
  const chiave = sceltoFra(elenco, scelto);
  /** Il dispositivo scelto adesso: la risposta per un altro non si scrive. */
  const chiesto = useRef(chiave);
  chiesto.current = chiave;

  const rileggi = useCallback(() => {
    if (chiave === null) return;
    ipc
      .connectStato(chiave)
      .then((stato) => {
        if (chiesto.current !== chiave) return;
        setRemoto(stato);
        setNonRisponde(false);
        setInSessione(false);
      })
      .catch((e: unknown) => {
        if (chiesto.current !== chiave) return;
        const sessione = eErroreIpc(e) && e.code === "lontano.inSessione";
        setInSessione(sessione);
        setNonRisponde(!sessione);
      });
  }, [chiave]);

  useEffect(() => {
    setRemoto(null);
    setNonRisponde(false);
    setInSessione(false);
    setAvviso(null);
    if (chiave === null) return;
    rileggi();
    const giro = window.setInterval(rileggi, OGNI_QUANTO_MS);
    return () => window.clearInterval(giro);
  }, [chiave, rileggi]);

  const premi = (comando: ComandoConnect) => {
    if (chiave === null) return;
    ipc
      .connectComando(chiave, comando, remoto?.brano?.nome ?? null)
      .then(rileggi)
      .catch(onErrore);
  };

  const sposta = (verso: "qui" | "li") => {
    if (chiave === null || occupato) return;
    setOccupato(true);
    setAvviso(null);
    const chiamata = verso === "qui" ? ipc.connectAscoltaQui(chiave) : ipc.connectSposta(chiave);
    chiamata
      .then((tenuti) => {
        if (tenuti === 0) {
          setAvviso(t(verso === "qui" ? "connect.nothingHere" : "connect.nothingThere"));
          return;
        }
        if (verso === "qui") onChiudi();
        else rileggi();
      })
      .catch(onErrore)
      .finally(() => setOccupato(false));
  };

  const brano = remoto?.brano ?? null;
  const contenuto = (
    <div className="connect">
      <p className="connect-qui">
        <Icona nome={MOBILE ? "i-telefono" : "i-computer"} dim={18} />
        <span>{t("connect.here")}</span>
      </p>
      {elenco.length === 0 ? (
        <p className="connect-nessuno">{t("connect.none")}</p>
      ) : (
        <ul className="connect-elenco" aria-label={t("connect.others")}>
          {elenco.map((d) => (
            <li key={d.chiave}>
              <button
                type="button"
                className="connect-voce"
                aria-pressed={d.chiave === chiave}
                onClick={() => setScelto(d.chiave)}
              >
                <Icona nome={d.piattaforma === "android" ? "i-telefono" : "i-computer"} dim={18} />
                <span className="connect-nome" dir="auto">
                  {d.nome}
                </span>
              </button>
            </li>
          ))}
        </ul>
      )}
      {chiave !== null && (
        <section className="connect-altro" aria-live="polite">
          {nonRisponde ? (
            <p className="connect-stato">{t("connect.unreachable")}</p>
          ) : inSessione ? (
            <p className="connect-stato">{t("connect.inSession")}</p>
          ) : brano === null ? (
            <p className="connect-stato">{remoto === null ? t("connect.asking") : t("connect.silent")}</p>
          ) : (
            <p className="connect-brano">
              <span className="connect-titolo" dir="auto">
                {brano.titolo}
              </span>
              <span className="connect-artista" dir="auto">
                {brano.artista}
              </span>
            </p>
          )}
          {brano !== null && !nonRisponde && !inSessione && (
            <div className="connect-tasti">
              <button
                type="button"
                className="tasto icon-btn"
                aria-label={t("player.previous")}
                onClick={() => premi({ tipo: "precedente" })}
              >
                <Icona nome="i-prev" dim={20} />
              </button>
              <button
                type="button"
                className="tasto icon-btn"
                aria-label={remoto?.suona ? t("player.pause") : t("player.resume")}
                onClick={() => premi({ tipo: remoto?.suona ? "pausa" : "riprendi" })}
              >
                <Icona nome={remoto?.suona ? "i-pause" : "i-play"} dim={22} />
              </button>
              <button
                type="button"
                className="tasto icon-btn"
                aria-label={t("player.next")}
                onClick={() => premi({ tipo: "prossimo" })}
              >
                <Icona nome="i-next" dim={20} />
              </button>
            </div>
          )}
          <div className="connect-sposta">
            <button
              type="button"
              className="bottone"
              disabled={occupato || nonRisponde || inSessione || brano === null}
              onClick={() => sposta("qui")}
            >
              {t("connect.listenHere")}
            </button>
            <button
              type="button"
              className="bottone"
              disabled={occupato || nonRisponde || inSessione || !suonaQui}
              onClick={() => sposta("li")}
            >
              {t("connect.playThere")}
            </button>
          </div>
          {avviso !== null && <p className="connect-avviso">{avviso}</p>}
        </section>
      )}
    </div>
  );

  if (!MOBILE) {
    return (
      <Dialogo titolo={t("connect.title")} classe="finestrella stretta glass-modal" onChiudi={onChiudi}>
        {contenuto}
        <div className="tasti-finestrella">
          <button type="button" className="bottone primario" onClick={onChiudi}>
            {t("common.close")}
          </button>
        </div>
      </Dialogo>
    );
  }
  return (
    <Foglio etichetta={t("connect.title")} onChiudi={onChiudi}>
      {contenuto}
    </Foglio>
  );
}
