/**
 * Quel che si dice dell'uscita audio quando c'è qualcosa da dire.
 *
 * # Perché un componente e non due blocchi uguali
 *
 * Perché erano già due: la fascia flottante in `App` e quella in cima alla
 * terza colonna disegnavano lo stesso identico ripiego — `tSe` sul codice della
 * causa, la frase italiana del nucleo se la chiave non c'è, il tasto legato a
 * `riapribile` — in due copie che si sono scritte a mesi di distanza. Servirne
 * una terza per il messaggio del dispositivo cambiato voleva dire tre posti in
 * cui aggiornare la stessa frase, cioè due posti in cui dimenticarsene.
 *
 * # I due avvisi, e perché non sono lo stesso
 *
 * - **Non c'è audio** (un allarme): non si sente niente e non si sentirà
 *   finché qualcosa non cambia. È rosso, resta, e ha un tasto.
 * - **Il suono si è spostato** (una notizia): si sente, ma da un'altra
 *   parte. Non è un guasto — è la riapertura automatica che ha funzionato — e
 *   dirlo con la stessa fascia rossa insegnerebbe a ignorarla.
 *
 * Il secondo esiste perché la riapertura è automatica. Prima il gesto di
 * premere «Riapri» diceva da sé che qualcosa era cambiato; adesso il suono si
 * sposta da solo, e senza una riga che lo dica chi ha staccato le cuffie sente
 * la musica uscire dagli altoparlanti senza capire perché. È la stessa
 * informazione di prima, data invece che chiesta.
 */
import { useContext, useEffect, useRef, useState } from "react";

import { ipc, type StatoRiproduzione } from "../ipc";
import { durataDi } from "../avvisi";
import { Annuncio } from "./Annuncio";
import { Icona } from "./Icone";
import { AvvisiFermi, RigaAvviso } from "./RigaAvviso";
import { t, tSe } from "../lingue";

/**
 * Quanto resta a schermo l'avviso del dispositivo cambiato, in millisecondi.
 *
 * Sei secondi: abbastanza per leggerlo mentre si guarda altrove — chi ha appena
 * staccato le cuffie sta guardando il cavo, non lo schermo — e poco abbastanza
 * da non restare lì a fare da sfondo. Non è un guasto: non deve chiedere di
 * essere chiuso.
 */
const DURATA_SPOSTATO = 6_000;

/**
 * Il nome dell'uscita su cui il suono si è appena spostato, finché va detto.
 *
 * `null` quasi sempre. Diventa un nome solo sul **passaggio** fra due uscite
 * diverse, e torna `null` da sé dopo [`DURATA_SPOSTATO`].
 *
 * # Perché si ricava qui e non arriva dal nucleo
 *
 * Perché il nucleo dice già dove sta suonando, a ogni stato: «è cambiato» è la
 * differenza fra due di quei valori, e calcolarla qui costa un `useRef` mentre
 * mandarla di là costerebbe un evento in più che dice quel che lo stato dice
 * già — cioè due sorgenti per lo stesso fatto, che è il difetto che questo
 * modulo evita ovunque.
 *
 * Il primo valore non è un passaggio: all'avvio si passa da «non lo so» a
 * «Altoparlanti», e annunciarlo vorrebbe dire un avviso a ogni apertura della
 * finestra.
 */
function useSpostato(uscita: string | null): { nome: string; volta: number } | null {
  const precedente = useRef<string | null>(null);
  const [spostato, setSpostato] = useState<{ nome: string; volta: number } | null>(null);
  // Cresce sempre: chi ha chiuso la volta 1 non deve vedersi nascondere la
  // prossima perché anche lei, ripartendo da capo, si chiamerebbe 1.
  const volte = useRef(0);

  useEffect(() => {
    const prima = precedente.current;
    precedente.current = uscita;
    // Il primo valore, o il ritorno a «nessuna uscita»: né l'uno né l'altro
    // sono uno spostamento da raccontare.
    if (uscita === null || prima === null || prima === uscita) return;
    volte.current += 1;
    setSpostato({ nome: uscita, volta: volte.current });
    const conto = window.setTimeout(() => setSpostato(null), DURATA_SPOSTATO);
    return () => window.clearTimeout(conto);
  }, [uscita]);

  return spostato;
}

/** Dove sta la fascia, che qui vuol dire soltanto con che vestito. */
export type Dove = "fascia" | "colonna";

export function AvvisoAudio({
  stato,
  dove,
  onErrore,
}: {
  stato: StatoRiproduzione;
  dove: Dove;
  /** Un «Riapri» che fallisce va detto: è l'ultimo tasto rimasto. */
  onErrore: (e: unknown) => void;
}) {
  const fermo = useContext(AvvisiFermi);
  const mosso = useSpostato(stato.uscita);
  // Nella riga lo spostamento è una conferma, e la riga decide quanto resta
  // (`durataDi`): chiusa lì, non torna finché non c'è uno spostamento nuovo.
  // In Attività no: è una conferma, non uno stato.
  const [chiusaLaVolta, setChiusaLaVolta] = useState(0);
  const spostato =
    mosso === null || fermo || (dove === "fascia" && mosso.volta === chiusaLaVolta)
      ? null
      : mosso.nome;
  /*
   * Chi lo dice a chi ascolta lo schermo, e una copia sola.
   *
   * Il riquadro dello spostamento nasce insieme alla sua frase, e una
   * regione di stato che nasce piena spesso non parla (vedi `Annuncio.tsx`):
   * staccate le cuffie, chi ascolta lo schermo non sentiva niente. La frase
   * la dice un `Annuncio` sempre montato. E una copia sola, quella della
   * fascia: la terza colonna mostra lo stesso avviso nello stesso momento, e
   * due regioni lo avrebbero fatto sentire due volte. Per la stessa ragione
   * l'allarme «non c'è audio» è un `alert` solo nella fascia.
   */
  const daDire =
    stato.audio === null && spostato !== null
      ? `${t("audio.moved.what")} ${t("audio.moved.where", { nome: spostato })}`
      : null;
  const annuncio = dove === "fascia" && !fermo && <Annuncio testo={daDire} />;

  if (stato.audio !== null) {
    const guasto = stato.audio;
    /* La causa tradotta dal codice, con la frase del nucleo come ripiego.
       `tSe` perché il codice non lo può verificare TypeScript: arriva da
       `rymembra-play`, che di lingue non ne conosce. Prima si stampava la frase
       e basta, ed era italiana accanto a un'etichetta inglese. */
    /* L'uscita fissata che se n'è andata non è un guasto da riparare ma
       un'attesa: il nucleo riprende da sé quando torna. Dirlo così — «In
       attesa di …» al posto di «Non c'è audio» — toglie l'allarme a chi ha
       soltanto spento le cuffie. */
    const cosa =
      guasto.attesa !== null
        ? t("audio.waiting.what", { nome: guasto.attesa })
        : t("audio.lost.what");
    /* Senza il codice della causa il motore non si è mai aperto, e la causa è
       un errore del nucleo: la frase la dice il suo codice (`errors.…`, con la
       variante `.telefono` che `tSe` sceglie da sé), cioè che cosa controllare.
       La causa del motore — «l'apertura del dispositivo non è finita entro 20
       secondi», in italiano anche con l'interfaccia in inglese — resta il
       ripiego, ed è nel diario. La frase del catalogo finisce già col punto, e
       qui sotto se ne aggiunge uno. */
    const perche =
      guasto.attesa !== null
        ? t("audio.waiting.how")
        : guasto.causaCodice === null
          ? tSe(`errors.${guasto.codice}`, guasto.causa).replace(/\.+$/, "")
          : tSe(`audio.lost.cause.${guasto.causaCodice}`, guasto.causa);
    const tasto = guasto.riapribile && (
      <button
        type="button"
        className="bottone minuto btn-ghost"
        /* Il brano si ritrova dov'era e riparte se stava andando: il tasto non
           è più l'unica strada — il nucleo riapre da sé quando l'elenco delle
           uscite cambia — ma resta per i guasti che dall'elenco non si vedono.
           Mentre si aspetta l'uscita fissata è la scorciatoia per sentire
           subito da un'altra parte, e il titolo lo dice. */
        title={
          guasto.attesa !== null
            ? t("audio.lost.reopen.elsewhere")
            : t("audio.lost.reopen.title")
        }
        onClick={() => {
          ipc.riapriAudio().catch(onErrore);
        }}
      >
        {dove === "colonna" && <Icona nome="i-repeat" dim={14} />}
        {t("audio.lost.reopen")}
      </button>
    );

    if (dove === "colonna") {
      return (
        <>
          {annuncio}
          <div className="audio-perso">
            <div className="cosa">
              <strong>{cosa}</strong> {perche}.
            </div>
            {tasto}
          </div>
        </>
      );
    }
    // Uno stato: resta finché l'audio non torna; scorso via, resta in Attività.
    return (
      <>
        {annuncio}
        <RigaAvviso
          chiave="audio"
          identita={`${guasto.codice}|${guasto.attesa ?? ""}`}
          tono="errore"
          icona="i-alert"
          classe="audio-perso"
          testo={
            <>
              <strong>{cosa}</strong> {perche}.
            </>
          }
          durata={null}
          azioni={tasto || undefined}
        />
      </>
    );
  }

  if (spostato === null) return <>{annuncio}</>;

  // Lo spostamento. Nella colonna riusa il vestito della fascia — stessa
  // larghezza, stessi margini — con la tinta dell'accento al posto di quella
  // dell'allarme: dice che è successo qualcosa, non che c'è qualcosa che non va.
  const testo = (
    <>
      <strong>{t("audio.moved.what")}</strong>{" "}
      {t("audio.moved.where", { nome: spostato })}
    </>
  );
  if (dove === "colonna") {
    return (
      <>
        {annuncio}
        <div className="audio-perso audio-spostato">
          <div className="cosa">{testo}</div>
        </div>
      </>
    );
  }
  return (
    <>
      {annuncio}
      <RigaAvviso
        chiave="audio-spostato"
        identita={mosso?.volta ?? 0}
        tono="fatto"
        icona="i-check"
        classe="audio-spostato"
        testo={testo}
        durata={durataDi({ tono: "fatto" })}
        onVia={() => setChiusaLaVolta(mosso?.volta ?? 0)}
      />
    </>
  );
}
