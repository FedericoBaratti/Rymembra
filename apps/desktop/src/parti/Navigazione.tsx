/**
 * La colonna di sinistra: dove vado.
 *
 * # La regola che l'ha svuotata
 *
 * Qui dentro c'erano cinque blocchi — playlist, cartelle, importazione,
 * aspetto, libreria — di cui uno solo era navigazione. Gli altri quattro erano
 * configurazione, e stavano nella barra laterale per il motivo per cui ci
 * finisce quasi tutto: era il posto dove c'era spazio.
 *
 * Il costo non era estetico. Una barra che contiene sia «dove sono» sia «cosa
 * sto per cambiare» non ha uno stato attivo che significhi qualcosa: il pulsante
 * «Scansiona» era sempre lì accanto ad Album, alla stessa distanza dal dito, e
 * chi scorreva l'elenco delle playlist si trovava sotto una barra di
 * avanzamento. Ora **a sinistra c'è solo navigazione**, e tutto il resto sta in
 * una pagina che si apre come le altre.
 *
 * In fondo, sotto una riga sottile, ne restano due che non sono destinazioni
 * della libreria: Impostazioni, perché quello *è* il posto dove tutti la cercano,
 * e sopra di lei le donazioni. Stanno separate dalle altre proprio per questo —
 * la riga sottile è il confine fra «dove sono» e le due cose che non sono
 * pagine — e le donazioni non hanno mai lo stato attivo perché non aprono
 * niente qui dentro: portano fuori, nel browser di sistema.
 *
 * Nella barra in fondo alla finestra il tasto non c'è. Non è una dimenticanza:
 * là le voci stanno in fila su una riga sola, e una in più toglierebbe spazio
 * alle sei che servono ad andare da qualche parte per chiedere una cosa che si
 * chiede una volta.
 *
 * # La richiusura è un bottone, **e** una soglia
 *
 * La barra si stringe a `--rail-w` e resta usabile: le icone bastano a
 * riconoscere sei destinazioni. Su un monitor grande è l'utente a decidere,
 * non la larghezza della finestra, perché c'è chi vuole comunque tutta la
 * larghezza per le colonne dell'elenco: il bottone possiede la scelta e questa
 * parte della frase resta vera.
 *
 * Quel che non era vero è «non la larghezza della finestra», detto senza
 * condizioni. Lo stato nasceva dal solo flag della skin e non guardava la
 * finestra mai: a `minWidth: 880` — il minimo vero, non un caso di scuola — la
 * barra aperta si teneva duecentoquaranta pixel e al lettore ne restavano 612,
 * sotto i 728 che la sua griglia chiede. Traboccava, e l'unico rimedio era un
 * bottone che chi non lo conosce non cerca. Sotto i mille pixel, quindi, si
 * stringe da sé.
 *
 * Si stringe e non si riallarga, come la terza colonna di `App.tsx`: riaprirla
 * tornando larghi annullerebbe una richiusura decisa a mano, e il verso che
 * conta è solo quello che evita il traboccamento.
 *
 * Si compone con il `@container` del lettore invece di combatterci: là sotto i
 * 760 pixel di **barra** si ritira il cursore del volume, qui sotto i 1000 di
 * **finestra** si stringe la navigazione. La seconda dà al lettore 172 pixel, e
 * quei 172 sono esattamente quel che lo porta di là dalla soglia del volume —
 * cioè stringere la barra laterale è la via per riavere il cursore, che è il
 * gesto che il commento del foglio descrive già.
 */
import { memo, useEffect, useMemo, useState, type ReactNode } from "react";

/**
 * Sotto questa larghezza di finestra la barra laterale si stringe da sé.
 *
 * Mille e non 880: a 880 il lettore trabocca già, e una soglia che coincide col
 * minimo della finestra arriverebbe sempre un pixel dopo il difetto. Cento pixel
 * di margine sopra il minimo sono il posto in cui la barra si ritira **prima**
 * che qualcosa si rompa, e restano ben sotto i 1100 a cui si chiude la terza
 * colonna: le due soglie non si accavallano, e fra l'una e l'altra c'è una
 * finestra in cui si vede l'effetto di ognuna.
 */
const LARGHEZZA_NAV_LARGA = 1000;

import { useArchivio } from "../archivio";
import { useDati } from "../dati";
import { numero } from "../formato";
import type { CartellaDiPlaylist, OrigineLibreria, Playlist, RaccoltaLibreria } from "../ipc";
import { TUTTI, dispositiviDiLibreria } from "../origine";
import { righeDellaBarra } from "../raccolta";
import { Icona, type NomeIcona } from "./Icone";
import { t, useLingua } from "../lingue";
import { archivioLontano } from "../lontano";

/** Dove si può andare. */
export type Vista =
  | "home"
  | "album"
  | "artisti"
  | "brani"
  // Dopo «Brani» e non altrove: le prime quattro sono i modi in cui la libreria
  // si guarda **da dentro** — per disco, per chi suona, per traccia — e questa
  // è il modo in cui si guarda da fuori, cioè come sta sul disco. È la stessa
  // posizione che ha in foobar2000, e la si trova lì per abitudine.
  | "cartelle"
  | "preferiti"
  // Ultima delle destinazioni con una voce, e dopo una riga che la separa dalle
  // altre: le sei di sopra guardano quel che si ha, questa guarda quel che c'è
  // fuori. Metterla in mezzo a loro direbbe che la libreria e i cataloghi sono
  // la stessa cosa, e la differenza fra le due è tutto il programma.
  | "esplora"
  | "impostazioni"
  // Una destinazione senza voce nella barra: per quasi tutto il tempo non c'è
  // niente da vedere, e una voce che non risponde è una voce che si impara a
  // saltare. Ci si arriva dal toast, dalle impostazioni e dalla tastiera.
  | "importazioni"
  // Tre destinazioni che ha soltanto il telefono, e che il computer non
  // mette mai: le schede in basso sono Home, Cerca e Libreria
  // (`schedeTelefono.ts`), e queste pagine sul computer non esistono. Sono viste
  // e non uno stato a parte perché la pagina la decide una funzione sola,
  // `paginaCorrente`, e due fonti per la stessa domanda sono quel che
  // `pagina.ts` esiste per evitare.
  //
  // - `cerca`: la scheda Cerca col campo ancora vuoto;
  // - `raccolta`: la Libreria a lista unica, come quella di Spotify —
  //   playlist, cartelle di playlist, album e artisti insieme, con in cima le
  //   voci fissate (`schermate/Raccolta.tsx`);
  // - `cronologia`: gli ascolti dal più recente, che si apre dal pannello
  //   laterale («Recenti»).
  | "cerca"
  | "raccolta"
  | "cronologia";

/**
 * Le destinazioni della libreria, nell'ordine in cui si guardano.
 *
 * La prima non è un elenco e non ha un conteggio: è la porta d'ingresso, e
 * risponde alla domanda che uno si fa aprendo un lettore — «cosa stavo
 * ascoltando» — che nessuno dei quattro elenchi sa fare.
 *
 * Una funzione perché porta testo: una costante di modulo si fisserebbe sulla
 * lingua che c'era al primo `import`, e cambiare lingua dalle impostazioni
 * lascerebbe la barra in quella di prima fino al riavvio.
 */
function destinazioni(): readonly (readonly [Vista, string, NomeIcona])[] {
  return [
    ["home", t("nav.home"), "i-home"],
    ["album", t("nav.albums"), "i-album"],
    ["artisti", t("nav.artists"), "i-artist"],
    ["brani", t("nav.tracks"), "i-track"],
    // Il conteggio qui è il **numero di radici**, non quello dei brani: è
    // l'unica cosa che si sa senza aprire il pannello — l'albero si costruisce
    // alla prima domanda — e per giunta è quella giusta, perché dice quante
    // cartelle sorvegliate ci sono da guardare.
    ["cartelle", t("nav.folders"), "i-folder"],
    ["preferiti", t("nav.favorites"), "i-heart"],
    // Senza conteggio: quel che sta nei cataloghi non si conta, e un numero
    // accanto a questa voce sarebbe il numero dell'ultima ricerca — cioè un
    // numero che parla di una cosa diversa da tutti gli altri della barra.
    // La bussola e non la freccia che esce: Esplora è una pagina dell'app, e
    // `i-external` qui dentro vuol dire «apre il browser».
    ["esplora", t("nav.explore"), "i-bussola"],
  ];
}

export const Navigazione = memo(function Navigazione({
  vista,
  playlistAperta,
  inLibreria,
  conteggi,
  playlist,
  larga = true,
  inFondo = false,
  onVista,
  onPlaylist,
  onMenuPlaylist,
  onNuovaPlaylist,
  onNuovaSmart,
  onImportaFile,
  onDona,
  attivita,
  origine = TUTTI,
  onDispositivo,
  raccolta,
  onMenuCartella,
}: {
  vista: Vista;
  playlistAperta: number | null;
  /** Falso mentre si cerca o si guarda un album: nessuna voce è «quella lì». */
  inLibreria: boolean;
  conteggi: Partial<Record<Vista, number>>;
  playlist: Playlist[];
  /**
   * Comincia larga, con le etichette accanto alle icone.
   *
   * È solo lo stato **iniziale**: il bottone di richiusura continua a
   * possederlo, e la skin dice da dove si parte invece di decidere per sempre.
   */
  larga?: boolean;
  /** In fondo alla finestra invece che di lato: niente marchio, niente playlist. */
  inFondo?: boolean;
  onVista: (vista: Vista) => void;
  onPlaylist: (p: Playlist) => void;
  onMenuPlaylist: (e: React.MouseEvent, p: Playlist) => void;
  onNuovaPlaylist: () => void;
  /** Apre l'editor delle regole per una playlist che si aggiorna da sé. */
  onNuovaSmart: () => void;
  /** Sceglie un file M3U, PLS o XSPF da portare dentro. */
  onImportaFile: () => void;
  /** Apre la pagina delle donazioni nel browser di sistema. */
  onDona: () => void;
  /**
   * La voce «Attività», sopra «Dona»: i lavori lunghi, l'aggiornamento e gli
   * avvisi (`Attivita.tsx`). La disegna chi la apre, che sa leggerne il segno;
   * lo Studio non la passa.
   */
  attivita?: ((stretta: boolean) => ReactNode) | undefined;
  /** Il filtro per dispositivo della libreria: il dispositivo scelto è la voce accesa. */
  origine?: OrigineLibreria | undefined;
  /** Apre la libreria filtrata per un dispositivo collegato. */
  onDispositivo?: ((chiave: string) => void) | undefined;
  /**
   * Le cartelle di playlist e le voci fissate (`righeDellaBarra`): le playlist
   * fissate salgono in cima, quelle in una cartella ci stanno dentro, col
   * segno se sono fissate. Assenti
   * nello Studio, dove l'elenco resta piatto.
   */
  raccolta?: Pick<RaccoltaLibreria, "cartelle" | "fissati"> | undefined;
  /** Il menù di una cartella: fissarla, rinominarla, eliminarla. */
  onMenuCartella?:
    | ((e: React.MouseEvent, cartella: CartellaDiPlaylist, fissata: boolean) => void)
    | undefined;
}) {
  // Sotto `memo` (vedi «I widget sotto `memo`» in `Impaginazione.tsx`): si
  // ridisegna per le sue prop, e per la lingua, che non è una prop — senza
  // l'iscrizione i testi resterebbero quelli del primo disegno.
  useLingua();
  // La finestra conta già all'avvio: aprirsi larga su una finestra da 880 e
  // stringersi al primo `resize` sarebbe un traboccamento che si vede e poi si
  // corregge da solo, cioè la stessa cosa di prima con un fotogramma in più.
  const { misura, anteprima } = useDati();
  const [stretta, setStretta] = useState(
    () => !larga || misura().larghezza < LARGHEZZA_NAV_LARGA,
  );
  const righe = useMemo(
    () => righeDellaBarra(playlist, raccolta?.cartelle ?? [], raccolta?.fissati ?? []),
    [playlist, raccolta],
  );
  /** Le cartelle aperte: si chiudono tutte a ogni avvio, come le altre scelte di vista. */
  const [aperte, setAperte] = useState<ReadonlySet<string>>(() => new Set());
  const alternaCartella = (chiave: string) =>
    setAperte((prima) => {
      const dopo = new Set(prima);
      if (!dopo.delete(chiave)) dopo.add(chiave);
      return dopo;
    });
  const segnoFissata = (
    <span className="segno-fissata" role="img" aria-label={t("library.pinned")}>
      <Icona nome="i-mark" dim={11} />
    </span>
  );
  const vocePlaylist = (p: Playlist, fissata: boolean, dentro: boolean) => {
    const qui = playlistAperta === p.id && inLibreria;
    return (
      <button
        key={p.id}
        type="button"
        className="voce nav-pill playlist"
        aria-current={qui ? "page" : undefined}
        data-active={qui || undefined}
        data-dentro={dentro || undefined}
        title={
          p.isSmart
            ? t("playlist.smart.title", { nome: p.name })
            : p.name
        }
        onClick={() => onPlaylist(p)}
        onContextMenu={(e) => onMenuPlaylist(e, p)}
      >
        {/* L'ingranaggio era un glifo che su alcuni caratteri di sistema
            non esisteva e si vedeva come un rettangolo vuoto. */}
        <Icona nome={p.isSmart ? "i-settings" : "i-list"} dim={16} />
        {/* L'iniziale, al posto dell'icona quando la barra è stretta.
            Sette playlist erano sette icone identiche incolonnate, e
            per trovare quella giusta bisognava passarci sopra una per
            una e leggere il suggerimento. Il foglio decide quale delle
            due si vede; la lettera è `aria-hidden` perché il nome
            intero sta già nell'etichetta. */}
        <span className="iniziale" aria-hidden="true">
          {[...p.name.trim()][0]?.toLocaleUpperCase() ?? "·"}
        </span>
        {/* `dir="auto"`: il nome di una playlist può essere scritto da destra. */}
        <span className="etichetta" dir="auto">
          {p.name}
        </span>
        {fissata && segnoFissata}
        <span className="conteggio nav-count">{numero(p.tracks)}</span>
      </button>
    );
  };

  // Vedi la nota del modulo: si stringe da sé, non si riallarga da sé. Non
  // nell'anteprima dello Studio, dove la finestra che si ridimensiona non è
  // quella che la barra finge di abitare.
  useEffect(() => {
    if (anteprima) return;
    const guarda = () => {
      if (misura().larghezza < LARGHEZZA_NAV_LARGA) setStretta(true);
    };
    window.addEventListener("resize", guarda);
    return () => window.removeEventListener("resize", guarda);
  }, [anteprima, misura]);

  return (
    // Niente `app-shell`: quella classe dice «il contenitore di tutta la
    // finestra», e la porta la zona radice dello scafale. Averla qui e là
    // voleva dire che una skin che la ridipingeva colorava due cose.
    <nav
      className={inFondo ? "navigazione bottom-nav" : "navigazione sidebar"}
      /* L'ancora del giro guidato. Sta sul `nav` e non sulle voci: quel che il
         primo passo racconta è «da qui si va da qualche parte», e illuminare
         una pastiglia sola direbbe un'altra cosa. La porta anche la barra in
         fondo, che è la stessa navigazione in un'altra forma: delle due ne
         esiste una alla volta, e `Giro` prende comunque quella disegnata. */
      data-giro="navigazione"
      data-stretta={(!inFondo && stretta) || undefined}
      // «Aperta» per una skin: la barra laterale distesa, con le etichette.
      // Stretta resta chiusa, e in fondo non si apre né si chiude.
      data-open={(!inFondo && !stretta) || undefined}
      data-fondo={inFondo || undefined}
      aria-label={t("nav.aria")}
    >
      {/* In fondo il marchio non ci sta e non serve: la finestra è già aperta,
          e chi la guarda sa in quale programma si trova. */}
      <div className="marchio brand" hidden={inFondo}>
        <span className="anello" aria-hidden="true">
          <Icona nome="i-mark" dim={20} />
        </span>
        <span className="nome">Rymembra</span>
        <button
          type="button"
          className="tasto icon-btn richiudi"
          aria-label={stretta ? t("nav.expand") : t("nav.collapse")}
          aria-expanded={!stretta}
          title={stretta ? t("nav.expand.short") : t("nav.collapse.short")}
          onClick={() => setStretta((prima) => !prima)}
        >
          <Icona nome={stretta ? "i-chev-r" : "i-chev-l"} dim={15} />
        </button>
      </div>

      <div className="destinazioni">
        {destinazioni().map(([chiave, etichetta, icona]) => {
          const qui = inLibreria && vista === chiave && playlistAperta === null;
          return (
            <button
              key={chiave}
              type="button"
              className="voce nav-pill"
              aria-current={qui ? "page" : undefined}
              data-active={qui || undefined}
              title={stretta ? etichetta : undefined}
              onClick={() => onVista(chiave)}
            >
              <Icona nome={icona} dim={19} />
              <span className="etichetta">{etichetta}</span>
              {/* La Home un conteggio non ce l'ha — lo dice il preambolo di
                  `destinazioni` — e la lineetta che ne prendeva il posto si
                  leggeva come «zero», o come un numero non ancora arrivato.
                  Vale identico per «Esplora»: quel che sta nei cataloghi non si
                  conta, e un trattino lì direbbe «nessun risultato» a chi non ha
                  ancora cercato niente. */}
              {chiave !== "home" && chiave !== "esplora" && (
                <span className="conteggio nav-count">
                  {/* Con i separatori della lingua: «18.534», non «18534». */}
                  {conteggi[chiave] === undefined ? "—" : numero(conteggi[chiave])}
                </span>
              )}
            </button>
          );
        })}
      </div>

      {/* `hidden` in fondo, quindi senza rettangolo: il passo delle playlist
          si salta da sé sulla barra bassa, dove le playlist non ci sono. */}
      <div className="gruppo" hidden={inFondo} data-giro="playlist">
        <div className="titolo-gruppo nav-section-title">
          <span>{t("playlist.group")}</span>
          {/* Tre tasti e non un menù: sono tre cose che si fanno di rado ma
              che, quando si fanno, si sanno già — e un menù a tendina per tre
              voci è un clic in più per ognuna delle tre. L'ordine è quello
              della frequenza. */}
          <button
            type="button"
            className="tasto icon-btn"
            aria-label={t("playlist.importFile")}
            title={t("playlist.importFile.title")}
            onClick={onImportaFile}
          >
            <Icona nome="i-import" dim={14} />
          </button>
          <button
            type="button"
            className="tasto icon-btn"
            aria-label={t("playlist.newSmart")}
            title={t("playlist.newSmart.title")}
            onClick={onNuovaSmart}
          >
            <Icona nome="i-settings" dim={14} />
          </button>
          <button
            type="button"
            className="tasto icon-btn"
            aria-label={t("playlist.new")}
            title={t("playlist.new")}
            onClick={onNuovaPlaylist}
          >
            <Icona nome="i-plus" dim={14} />
          </button>
        </div>
        {righe.length === 0 ? (
          <p className="niente">{t("playlist.none")}</p>
        ) : (
          righe.map((riga) => {
            if (riga.tipo === "playlist") return vocePlaylist(riga.playlist, riga.fissata, false);
            const { cartella } = riga;
            // Aperta anche quando dentro c'è la playlist che si sta guardando:
            // la voce accesa non resta nascosta in una cartella chiusa.
            const aperta =
              aperte.has(cartella.chiave) ||
              (inLibreria && riga.playlist.some((p) => p.id === playlistAperta));
            return (
              <div key={`cartella:${cartella.chiave}`} className="cartella-barra" role="group" aria-label={cartella.nome}>
                <button
                  type="button"
                  className="voce nav-pill playlist"
                  aria-expanded={aperta}
                  title={cartella.nome}
                  onClick={() => alternaCartella(cartella.chiave)}
                  onContextMenu={(e) => onMenuCartella?.(e, cartella, riga.fissata)}
                >
                  <Icona nome="i-folder" dim={16} />
                  <span className="iniziale" aria-hidden="true">
                    {[...cartella.nome.trim()][0]?.toLocaleUpperCase() ?? "·"}
                  </span>
                  <span className="etichetta" dir="auto">
                    {cartella.nome}
                  </span>
                  {riga.fissata && segnoFissata}
                  <span className="conteggio nav-count">{numero(riga.playlist.length)}</span>
                </button>
                {aperta &&
                  riga.playlist.map((p) => vocePlaylist(p, riga.fissate.has(p.key), true))}
              </div>
            );
          })
        )}
      </div>

      {!inFondo && onDispositivo !== undefined && (
        <GruppoDispositivi
          aperto={inLibreria && origine.tipo === "dispositivo" ? origine.chiave : null}
          stretta={stretta}
          onApri={onDispositivo}
        />
      )}

      {/* Lo spaziatore spinge Impostazioni in fondo. Non è una svista di
          allineamento: è la posizione in cui la si cerca. */}
      <div className="spinta" hidden={inFondo} />

      <div className="fondo">
        {/* Anche in fondo, sola icona col suo segno: una skin senza barra
            laterale non aveva altro modo di aprire Attività. */}
        {attivita?.(stretta || inFondo)}
        {/* Sopra Impostazioni e non sotto: è l'ordine in cui si guardano — chi
            scende fin qui sta cercando l'ingranaggio, e una voce *dopo* quella
            che si stava cercando è una voce che non si legge mai. Niente
            `aria-current`: non è una pagina, e un lettore di schermo che la
            annunciasse come «pagina corrente» direbbe una cosa falsa. */}
        <button
          type="button"
          className="voce nav-pill dona"
          hidden={inFondo}
          title={stretta ? t("nav.donate") : t("nav.donate.title")}
          onClick={onDona}
        >
          <Icona nome="i-donate" dim={19} />
          <span className="etichetta">{t("nav.donate")}</span>
        </button>
        <button
          type="button"
          className="voce nav-pill"
          data-giro="impostazioni"
          aria-current={vista === "impostazioni" ? "page" : undefined}
          data-active={vista === "impostazioni" || undefined}
          title={stretta ? t("nav.settings") : undefined}
          onClick={() => onVista("impostazioni")}
        >
          <Icona nome="i-settings" dim={19} />
          <span className="etichetta">{t("nav.settings")}</span>
        </button>
      </div>
    </nav>
  );
});

/**
 * I dispositivi collegati: uno per voce, e la voce apre la libreria filtrata per
 * quel dispositivo (prima apriva «Sfoglia»). Anche quelli che adesso non
 * rispondono — le loro righe restano in libreria, in grigio — e senza
 * dispositivi il gruppo non c'è: il posto dove collegarne uno sta nelle
 * Impostazioni.
 *
 * Legge l'archivio da sé (`lontano.ts`) e non da una prop: la barra è sotto
 * `memo`, e un dispositivo che va e viene non deve ridisegnarla tutta.
 */
function GruppoDispositivi({
  aperto,
  stretta,
  onApri,
}: {
  aperto: string | null | undefined;
  stretta: boolean;
  onApri: (chiave: string) => void;
}) {
  const dispositivi = dispositiviDiLibreria(useArchivio(archivioLontano));
  if (dispositivi.length === 0) return null;
  return (
    <div className="gruppo">
      <div className="titolo-gruppo nav-section-title">
        <span>{t("nav.devices")}</span>
      </div>
      {dispositivi.map((d) => {
        const qui = aperto === d.chiave;
        return (
          <button
            key={d.chiave}
            type="button"
            className="voce nav-pill"
            aria-current={qui ? "page" : undefined}
            data-active={qui || undefined}
            title={stretta ? d.nome : t("library.origin.open", { nome: d.nome })}
            onClick={() => onApri(d.chiave)}
          >
            <Icona nome={d.telefono ? "i-telefono" : "i-computer"} dim={19} />
            <span className="etichetta" dir="auto">
              {d.nome}
            </span>
          </button>
        );
      })}
    </div>
  );
}
