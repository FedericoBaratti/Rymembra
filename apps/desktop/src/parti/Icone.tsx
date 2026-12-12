/**
 * Le icone: settantaquattro simboli disegnati apposta, montati una volta sola.
 *
 * # Perché uno sprite e non una libreria
 *
 * L'applicazione non ha dipendenze di componenti, di icone o di animazione, e
 * questo file è il motivo per cui può continuare a non averne: settantaquattro
 * `<symbol>` in un `<defs>` nascosto costano pochi chilobyte e non portano
 * dietro un albero di pacchetti da aggiornare. La CSP è chiusa
 * (`default-src 'self'`), quindi un font di icone remoto non sarebbe nemmeno
 * caricabile.
 *
 * # Perché `currentColor` ovunque
 *
 * Nessuna icona porta un colore proprio: lo eredita dal testo che le sta
 * intorno, che a sua volta viene da un token della skin. È la regola per cui una
 * skin può ridisegnare tutto senza che nessuno debba ricordarsi di aggiornare
 * anche le icone.
 *
 * L'unica eccezione è `i-mark`, il marchio, che ha due archi di due colori
 * diversi: il secondo è il ciano della tavolozza di `plain`, e sta scritto come
 * `var(--skin-color-ciano)` invece che come letterale, perché un colore scritto
 * a mano nel markup è esattamente ciò che il motore delle skin esiste per
 * togliere.
 *
 * # La misura
 *
 * Tutti i simboli hanno `viewBox="0 0 20 20"` e `stroke-width` fra 1.5 e 2.6:
 * sono disegnati per essere resi fra 13 e 20 pixel, che sono le misure che il
 * disegno usa. Ingrandirli molto oltre assottiglia il tratto in proporzione.
 */

/** Il nome di un'icona. Chiuso: un refuso è un errore di compilazione. */
export type NomeIcona =
  | "i-home"
  | "i-album"
  | "i-artist"
  | "i-track"
  | "i-heart"
  | "i-heart-f"
  | "i-donate"
  | "i-list"
  | "i-queue"
  | "i-search"
  | "i-settings"
  | "i-folder"
  | "i-play"
  | "i-pause"
  | "i-prev"
  | "i-next"
  | "i-shuffle"
  | "i-shuffle-smart"
  | "i-repeat"
  | "i-vol"
  | "i-vol-x"
  | "i-x"
  // I tre della barra del titolo, che qui è disegnata e non del sistema. Non
  // sono icone dell'applicazione: sono i glifi che Windows mette in quell'ordine
  // da trent'anni, ridisegnati col tratto delle altre invece che presi da un
  // carattere di sistema che una skin non potrebbe toccare.
  | "i-win-min"
  | "i-win-max"
  | "i-win-restore"
  | "i-plus"
  | "i-dots"
  | "i-grip"
  | "i-chev-d"
  | "i-chev-u"
  | "i-chev-l"
  | "i-chev-r"
  | "i-star"
  | "i-star-o"
  | "i-skin"
  | "i-cloud"
  // Le cartelle dal cloud: una nuvola **senza** la freccia — quella di
  // `i-cloud` dice «carica», ed è il backup — e un server per WebDAV, che è un
  // indirizzo e non un'azienda. Generiche apposta: i marchi dei servizi non
  // sono nostri da disegnare, e il nome scritto accanto basta a distinguerli.
  | "i-nuvola"
  | "i-server"
  | "i-import"
  | "i-scan"
  | "i-check"
  | "i-alert"
  | "i-expand"
  | "i-sort"
  | "i-eq"
  | "i-text"
  | "i-ia"
  | "i-chat"
  | "i-mark"
  // Gli strumenti dello Studio. Annulla e ripeti sono frecce che tornano, non
  // le frecce della navigazione: sulla stessa barra c'è «indietro», e due
  // frecce uguali per due gesti diversi si confondono al primo colpo d'occhio.
  | "i-undo"
  | "i-redo"
  | "i-probe"
  | "i-sun"
  | "i-moon"
  | "i-code"
  | "i-layers"
  | "i-wand"
  | "i-eye"
  | "i-drop"
  | "i-timeline"
  // «Esplora», i cataloghi liberi: una bussola, perché è una pagina dell'app in
  // cui si va a cercare. Aveva la freccia che esce dal riquadro, che qui
  // dentro vuol dire «apre il browser», e Esplora non lo apre.
  | "i-bussola"
  // Il rimando alla pagina pubblica di un brano di catalogo. La freccia che
  // esce dal riquadro è il glifo con cui si dice «questo apre il browser» da
  // sempre, e qui quel che apre è un obbligo di certe licenze.
  | "i-external"
  // «Ascolta insieme»: un punto che suona e due onde per lato. Non due
  // persone, che qui dentro vorrebbero dire «artista»: quel che conta di una
  // sessione è che lo stesso suono arriva da più parti, e le onde dicono
  // proprio quello.
  | "i-insieme"
  // Quelli del telefono. I tre puntini in verticale sono il «di più» di una
  // riga su Android, dove quelli in orizzontale (`i-dots`) dicono «altro» in
  // una barra; la libreria è una fila di dischi e un disco che pende, perché
  // `i-album` è già il disco solo; la selezione è un cerchio, vuoto o con il
  // segno, al posto della copertina della riga scelta.
  | "i-dots-v"
  | "i-libreria"
  | "i-select"
  | "i-select-o"
  | "i-trash"
  // Le due voci dei menu che non avevano un glifo: la radio (un apparecchio
  // con l'antenna, non le onde di «Ascolta insieme») e «Riproduci dopo» (la
  // coda col triangolo in cima: entra davanti agli altri).
  | "i-radio"
  | "i-dopo"
  // I dispositivi collegati via internet: il telefono e il computer, per la
  // barra laterale, Altro e le righe della libreria. Due sagome e non un'icona sola,
  // perché quel che si cerca nell'elenco è proprio «il telefono» o «il PC».
  | "i-telefono"
  | "i-computer"
  // «Collega un dispositivo»: il QR che si inquadra, non la freccia che gira
  // di `i-scan`, che dice «rileggi». E le sezioni delle Impostazioni che
  // avevano tutte la nuvola del backup: la sincronia (due frecce che si
  // rincorrono) e i dispositivi (un computer e un telefono accanto).
  | "i-qr"
  | "i-sync"
  | "i-dispositivi";

/** Le proprietà comuni ai simboli col tratto. */
const TRATTO = {
  fill: "none",
  stroke: "currentColor",
  strokeWidth: 1.6,
  strokeLinecap: "round",
  strokeLinejoin: "round",
} as const;

/** Le proprietà comuni ai simboli pieni. */
const PIENO = { fill: "currentColor" } as const;

/**
 * Il foglio dei simboli.
 *
 * Va montato **una volta** vicino alla radice: `<use href="#i-play">` cerca il
 * simbolo nello stesso documento, quindi basta che esista, non importa dove.
 */
export function Simboli() {
  return (
    <svg width="0" height="0" style={{ position: "absolute" }} aria-hidden="true" focusable="false">
      <defs>
        <symbol id="i-home" viewBox="0 0 20 20" {...TRATTO}>
          <path d="M3.2 8.6 10 3.2l6.8 5.4v7.2a1 1 0 0 1-1 1h-3.4v-4.6H7.6v4.6H4.2a1 1 0 0 1-1-1Z" />
        </symbol>
        <symbol id="i-album" viewBox="0 0 20 20" {...TRATTO}>
          <circle cx="10" cy="10" r="6.8" />
          <circle cx="10" cy="10" r="1.9" />
        </symbol>
        <symbol id="i-artist" viewBox="0 0 20 20" {...TRATTO}>
          <circle cx="10" cy="6.6" r="3" />
          <path d="M4.2 16.6c0-3 2.6-4.7 5.8-4.7s5.8 1.7 5.8 4.7" />
        </symbol>
        <symbol id="i-track" viewBox="0 0 20 20" {...TRATTO}>
          <path d="M7.4 14.6V5.2l8-1.6v9.2" />
          <circle cx="5.4" cy="14.6" r="2" />
          <circle cx="13.4" cy="12.8" r="2" />
        </symbol>
        <symbol id="i-heart" viewBox="0 0 20 20" {...TRATTO}>
          <path d="M10 16.3S3.4 12.4 3.4 8a3.5 3.5 0 0 1 6.6-1.8A3.5 3.5 0 0 1 16.6 8c0 4.4-6.6 8.3-6.6 8.3Z" />
        </symbol>
        <symbol id="i-heart-f" viewBox="0 0 20 20" {...PIENO}>
          <path d="M10 16.3S3.4 12.4 3.4 8a3.5 3.5 0 0 1 6.6-1.8A3.5 3.5 0 0 1 16.6 8c0 4.4-6.6 8.3-6.6 8.3Z" />
        </symbol>
        {/* Un cuore **offerto**: lo stesso disegno degli altri due rimpicciolito,
            sopra l'arco di una mano aperta. Il cuore da solo non bastava — nella
            barra ce n'è già uno, due righe più su, e vuol dire «preferiti». */}
        <symbol id="i-donate" viewBox="0 0 20 20" {...TRATTO}>
          <path d="M10 10.6S6.4 8.5 6.4 6.1a1.9 1.9 0 0 1 3.6-1A1.9 1.9 0 0 1 13.6 6.1c0 2.4-3.6 4.5-3.6 4.5Z" />
          <path d="M4.4 12.4a7 7 0 0 0 11.2 0" />
        </symbol>
        <symbol id="i-list" viewBox="0 0 20 20" {...TRATTO}>
          <path d="M4 6h12M4 10h12M4 14h8" />
        </symbol>
        <symbol id="i-queue" viewBox="0 0 20 20" {...TRATTO}>
          <path d="M3.6 6h8.4M3.6 10h8.4M3.6 14h5.2" />
          <path d="M16.4 5.2v7.6" />
          <circle cx="14.8" cy="13.4" r="1.7" />
        </symbol>
        <symbol id="i-search" viewBox="0 0 20 20" {...TRATTO}>
          <circle cx="9" cy="9" r="5" />
          <path d="m12.8 12.8 3.6 3.6" />
        </symbol>
        <symbol id="i-settings" viewBox="0 0 20 20" {...TRATTO}>
          <path d="M3.6 6.4h7.4M16.2 6.4h.2M3.6 13.6h2.4M11.2 13.6h5.2" />
          <circle cx="13.3" cy="6.4" r="2.3" />
          <circle cx="8.4" cy="13.6" r="2.3" />
        </symbol>
        <symbol id="i-folder" viewBox="0 0 20 20" {...TRATTO}>
          <path d="M3.4 15.2V5.8a1 1 0 0 1 1-1h3.1l1.6 2h6.5a1 1 0 0 1 1 1v7.4a1 1 0 0 1-1 1H4.4a1 1 0 0 1-1-1Z" />
        </symbol>
        <symbol id="i-play" viewBox="0 0 20 20" {...PIENO}>
          <path d="M6.6 4.3 15.8 10l-9.2 5.7V4.3Z" />
        </symbol>
        <symbol id="i-pause" viewBox="0 0 20 20" {...PIENO}>
          <rect x="5.6" y="4.4" width="3.1" height="11.2" rx="1.1" />
          <rect x="11.3" y="4.4" width="3.1" height="11.2" rx="1.1" />
        </symbol>
        <symbol id="i-prev" viewBox="0 0 20 20" {...PIENO}>
          <path d="M15.2 4.8v10.4L7.4 10l7.8-5.2Z" />
          <rect x="4.2" y="4.8" width="1.9" height="10.4" rx=".95" />
        </symbol>
        <symbol id="i-next" viewBox="0 0 20 20" {...PIENO}>
          <path d="M4.8 4.8v10.4L12.6 10 4.8 4.8Z" />
          <rect x="13.9" y="4.8" width="1.9" height="10.4" rx=".95" />
        </symbol>
        <symbol id="i-shuffle" viewBox="0 0 20 20" {...TRATTO}>
          <path d="M3.4 5.6h2.8l7.2 8.8h3.2M3.4 14.4h2.8l2.1-2.6M12 7.7l1.4-2.1h3.2" />
          <path d="m14.4 3.4 2.2 2.2-2.2 2.2M14.4 12.2l2.2 2.2-2.2 2.2" />
        </symbol>
        {/* Smart Shuffle: lo shuffle, con la scintilla della bacchetta in alto. */}
        <symbol id="i-shuffle-smart" viewBox="0 0 20 20" {...TRATTO}>
          <path d="M3.4 7.4h2.2l6.2 7h3.6M3.4 14.4h2.2l2-2.2M10.8 9.2l1-1.8h3.6" />
          <path d="m13.8 5.4 1.8 2-1.8 2M13.8 12.4l1.8 2-1.8 2" />
          <path d="M6.2 1.6v3.2M4.6 3.2h3.2" />
        </symbol>
        <symbol id="i-repeat" viewBox="0 0 20 20" {...TRATTO}>
          <path d="M5.2 8.6V7.4a2 2 0 0 1 2-2h7.4" />
          <path d="m12.4 3.2 2.4 2.2-2.4 2.2" />
          <path d="M14.8 11.4v1.2a2 2 0 0 1-2 2H5.4" />
          <path d="m7.6 16.8-2.4-2.2 2.4-2.2" />
        </symbol>
        <symbol id="i-vol" viewBox="0 0 20 20" {...TRATTO}>
          <path d="M3.6 7.8h2.7L10.2 4.8v10.4L6.3 12.2H3.6V7.8Z" />
          <path d="M12.9 7.7a3.3 3.3 0 0 1 0 4.6M15.2 5.6a6.2 6.2 0 0 1 0 8.8" />
        </symbol>
        <symbol id="i-vol-x" viewBox="0 0 20 20" {...TRATTO}>
          <path d="M3.6 7.8h2.7L10.2 4.8v10.4L6.3 12.2H3.6V7.8Z" />
          <path d="m13.2 8.2 3.4 3.6M16.6 8.2l-3.4 3.6" />
        </symbol>
        <symbol id="i-x" viewBox="0 0 20 20" {...TRATTO}>
          <path d="m5.6 5.6 8.8 8.8M14.4 5.6l-8.8 8.8" />
        </symbol>
        <symbol id="i-win-min" viewBox="0 0 20 20" {...TRATTO}>
          <path d="M5.4 10h9.2" />
        </symbol>
        <symbol id="i-win-max" viewBox="0 0 20 20" {...TRATTO}>
          <rect x="5.4" y="5.4" width="9.2" height="9.2" rx="1.6" />
        </symbol>
        {/* Due riquadri sfalsati: quello davanti è la finestra che torna
            piccola, quello dietro il posto che lascia. */}
        <symbol id="i-win-restore" viewBox="0 0 20 20" {...TRATTO}>
          <rect x="4.4" y="7.6" width="8" height="8" rx="1.5" />
          <path d="M7.6 7.6V6a1.6 1.6 0 0 1 1.6-1.6h4.4A1.6 1.6 0 0 1 15.6 6v4.4a1.6 1.6 0 0 1-1.6 1.6h-1.6" />
        </symbol>
        <symbol id="i-plus" viewBox="0 0 20 20" {...TRATTO}>
          <path d="M10 4.4v11.2M4.4 10h11.2" />
        </symbol>
        <symbol id="i-dots" viewBox="0 0 20 20" {...PIENO}>
          <circle cx="5" cy="10" r="1.35" />
          <circle cx="10" cy="10" r="1.35" />
          <circle cx="15" cy="10" r="1.35" />
        </symbol>
        <symbol id="i-dots-v" viewBox="0 0 20 20" {...PIENO}>
          <circle cx="10" cy="5" r="1.45" />
          <circle cx="10" cy="10" r="1.45" />
          <circle cx="10" cy="15" r="1.45" />
        </symbol>
        <symbol id="i-libreria" viewBox="0 0 20 20" {...TRATTO}>
          <path d="M4.4 4.2v11.6M8 4.2v11.6" />
          <path d="m11.4 4.9 3.9 10.9" />
        </symbol>
        <symbol id="i-select" viewBox="0 0 20 20" {...TRATTO}>
          <circle cx="10" cy="10" r="7" fill="currentColor" stroke="none" />
          <path d="m6.8 10.2 2.2 2.2 4.3-4.6" stroke="var(--color-surface-0)" strokeWidth={1.9} />
        </symbol>
        <symbol id="i-select-o" viewBox="0 0 20 20" {...TRATTO}>
          <circle cx="10" cy="10" r="6.6" />
        </symbol>
        <symbol id="i-trash" viewBox="0 0 20 20" {...TRATTO}>
          <path d="M4.2 6h11.6M8.2 6V4.4h3.6V6" />
          <path d="m5.6 6 .8 9.6h7.2l.8-9.6" />
          <path d="M8.6 9v4M11.4 9v4" />
        </symbol>
        <symbol id="i-radio" viewBox="0 0 20 20" {...TRATTO}>
          <rect x="3" y="7.4" width="14" height="9" rx="2" />
          <circle cx="7.6" cy="11.9" r="1.9" />
          <path d="M11.6 10.6h2.8M11.6 13.2h2.8M6 7.4l7.4-3.8" />
        </symbol>
        <symbol id="i-dopo" viewBox="0 0 20 20" {...TRATTO}>
          <path d="m4 3.8 4 2.4-4 2.4Z" />
          <path d="M11 6.2h5M4 11.2h12M4 15.2h8" />
        </symbol>
        <symbol id="i-telefono" viewBox="0 0 20 20" {...TRATTO}>
          <rect x="5.6" y="2.8" width="8.8" height="14.4" rx="1.8" />
          <path d="M8.8 14.6h2.4" />
        </symbol>
        <symbol id="i-computer" viewBox="0 0 20 20" {...TRATTO}>
          <rect x="3" y="4" width="14" height="9.4" rx="1.3" />
          <path d="M7.4 16.4h5.2M10 13.4v3" />
        </symbol>
        <symbol id="i-qr" viewBox="0 0 20 20" {...TRATTO}>
          <rect x="3.4" y="3.4" width="5" height="5" rx="1" />
          <rect x="11.6" y="3.4" width="5" height="5" rx="1" />
          <rect x="3.4" y="11.6" width="5" height="5" rx="1" />
          <path d="M11.6 11.6h2.2v2.2M16.6 11.6v.01M11.6 16.6h.01M13.8 16.6h2.8v-2.8" />
        </symbol>
        <symbol id="i-sync" viewBox="0 0 20 20" {...TRATTO}>
          <path d="M15.4 8.4A5.7 5.7 0 0 0 5.2 6.4" />
          <path d="M4.8 3.6v3.2H8" />
          <path d="M4.6 11.6a5.7 5.7 0 0 0 10.2 2" />
          <path d="M15.2 16.4v-3.2H12" />
        </symbol>
        <symbol id="i-dispositivi" viewBox="0 0 20 20" {...TRATTO}>
          <rect x="2.4" y="4.2" width="9.8" height="7.4" rx="1.2" />
          <path d="M5.4 15h3.8M7.3 11.6V15" />
          <rect x="13.4" y="6" width="4.4" height="9" rx="1.1" />
          <path d="M15.2 13.2h.8" />
        </symbol>
        <symbol id="i-grip" viewBox="0 0 20 20" {...PIENO}>
          <circle cx="7.6" cy="5.4" r="1.25" />
          <circle cx="12.4" cy="5.4" r="1.25" />
          <circle cx="7.6" cy="10" r="1.25" />
          <circle cx="12.4" cy="10" r="1.25" />
          <circle cx="7.6" cy="14.6" r="1.25" />
          <circle cx="12.4" cy="14.6" r="1.25" />
        </symbol>
        <symbol id="i-chev-d" viewBox="0 0 20 20" {...TRATTO}>
          <path d="m5.6 7.8 4.4 4.4 4.4-4.4" />
        </symbol>
        <symbol id="i-chev-u" viewBox="0 0 20 20" {...TRATTO}>
          <path d="m5.6 12.2 4.4-4.4 4.4 4.4" />
        </symbol>
        <symbol id="i-chev-l" viewBox="0 0 20 20" {...TRATTO}>
          <path d="M12.2 5.6 7.8 10l4.4 4.4" />
        </symbol>
        <symbol id="i-chev-r" viewBox="0 0 20 20" {...TRATTO}>
          <path d="M7.8 5.6 12.2 10l-4.4 4.4" />
        </symbol>
        <symbol id="i-star" viewBox="0 0 20 20" {...PIENO}>
          <path d="m10 3.4 2.06 4.18 4.61.67-3.34 3.25.79 4.59L10 13.92l-4.12 2.17.79-4.59L3.33 8.25l4.61-.67L10 3.4Z" />
        </symbol>
        <symbol
          id="i-star-o"
          viewBox="0 0 20 20"
          fill="none"
          stroke="currentColor"
          strokeWidth={1.5}
          strokeLinejoin="round"
        >
          <path d="m10 3.9 1.87 3.79 4.18.61-3.02 2.95.71 4.16L10 13.44l-3.74 1.97.71-4.16L3.95 8.3l4.18-.61L10 3.9Z" />
        </symbol>
        <symbol id="i-skin" viewBox="0 0 20 20" {...TRATTO}>
          <path d="M10 3.4s5 5.3 5 8.1a5 5 0 0 1-10 0c0-2.8 5-8.1 5-8.1Z" />
        </symbol>
        <symbol id="i-cloud" viewBox="0 0 20 20" {...TRATTO}>
          <path d="M6.1 15.4a3.3 3.3 0 0 1-.5-6.56 4.4 4.4 0 0 1 8.34-1.3 3.5 3.5 0 0 1 .36 6.96" />
          <path d="M10 15.9V9.4" />
          <path d="m7.6 11.4 2.4-2.4 2.4 2.4" />
        </symbol>
        <symbol id="i-nuvola" viewBox="0 0 20 20" {...TRATTO}>
          <path d="M5.8 15.6h8.6a3.3 3.3 0 0 0 .4-6.58A4.6 4.6 0 0 0 6 8.1a3.75 3.75 0 0 0-.2 7.5Z" />
        </symbol>
        <symbol id="i-server" viewBox="0 0 20 20" {...TRATTO}>
          <rect x="3.6" y="3.8" width="12.8" height="5" rx="1.4" />
          <rect x="3.6" y="11.2" width="12.8" height="5" rx="1.4" />
          <path d="M6.6 6.3h.01M6.6 13.7h.01M9.6 6.3h3.8M9.6 13.7h3.8" />
        </symbol>
        <symbol id="i-import" viewBox="0 0 20 20" {...TRATTO}>
          <path d="M10 3.6v8" />
          <path d="m6.6 8.2 3.4 3.4 3.4-3.4" />
          <path d="M3.8 13.4v2a1 1 0 0 0 1 1h10.4a1 1 0 0 0 1-1v-2" />
        </symbol>
        <symbol id="i-scan" viewBox="0 0 20 20" {...TRATTO}>
          <path d="M16.3 8.6A6.5 6.5 0 1 0 16 12.4" />
          <path d="M16.6 4.4v4.2h-4.2" />
        </symbol>
        <symbol
          id="i-check"
          viewBox="0 0 20 20"
          fill="none"
          stroke="currentColor"
          strokeWidth={1.8}
          strokeLinecap="round"
          strokeLinejoin="round"
        >
          <path d="m4.6 10.4 3.6 3.6 7.2-7.8" />
        </symbol>
        <symbol id="i-alert" viewBox="0 0 20 20" {...TRATTO}>
          <path d="M10 4.2 3.6 15.4h12.8L10 4.2Z" />
          <path d="M10 8.6v3.1M10 13.7v.1" />
        </symbol>
        <symbol id="i-expand" viewBox="0 0 20 20" {...TRATTO}>
          <path d="M11.8 4.4h3.8v3.8M8.2 15.6H4.4v-3.8" />
          <path d="M15.6 4.4 11 9M4.4 15.6 9 11" />
        </symbol>
        <symbol id="i-external" viewBox="0 0 20 20" {...TRATTO}>
          <path d="M15.6 11v3.4a1.2 1.2 0 0 1-1.2 1.2H5.6a1.2 1.2 0 0 1-1.2-1.2V5.6a1.2 1.2 0 0 1 1.2-1.2H9" />
          <path d="M12.2 4.4h3.4v3.4M15.6 4.4 9.4 10.6" />
        </symbol>
        <symbol id="i-insieme" viewBox="0 0 20 20" {...TRATTO}>
          <circle cx="10" cy="10" r="1.7" />
          <path d="M6.9 6.9a4.4 4.4 0 0 0 0 6.2M13.1 6.9a4.4 4.4 0 0 1 0 6.2" />
          <path d="M4.3 4.3a8 8 0 0 0 0 11.4M15.7 4.3a8 8 0 0 1 0 11.4" />
        </symbol>
        <symbol id="i-sort" viewBox="0 0 20 20" {...TRATTO}>
          <path d="M4.4 5.8h11.2M4.4 10h7M4.4 14.2h4" />
        </symbol>
        <symbol
          id="i-eq"
          viewBox="0 0 20 20"
          fill="none"
          stroke="currentColor"
          strokeWidth={1.6}
          strokeLinecap="round"
        >
          <path d="M6 15.6V8.4M10 15.6V4.4M14 15.6v-5.2" />
        </symbol>
        <symbol
          id="i-text"
          viewBox="0 0 20 20"
          fill="none"
          stroke="currentColor"
          strokeWidth={1.6}
          strokeLinecap="round"
        >
          <path d="M4 5.4h12M4 9h9M4 12.6h11M4 16.2h6" />
        </symbol>
        {/*
          * I modelli di linguaggio: la stella a quattro punte, che è il glifo
          * che tutti hanno imparato a leggere come «questo lo fa un modello».
          * Due e non una, di misure diverse: una sola sembra un preferito.
          */}
        <symbol id="i-ia" viewBox="0 0 20 20" {...TRATTO}>
          <path d="M9 4.4 10.3 8.6 14.5 9.9 10.3 11.2 9 15.4 7.7 11.2 3.5 9.9 7.7 8.6Z" />
          <path d="M15.2 3.4 15.8 5.2 17.6 5.8 15.8 6.4 15.2 8.2 14.6 6.4 12.8 5.8 14.6 5.2Z" />
        </symbol>
        <symbol id="i-chat" viewBox="0 0 20 20" {...TRATTO}>
          <path d="M17 11.4a1.6 1.6 0 0 1-1.6 1.6H8.2L5 16v-3h-.4A1.6 1.6 0 0 1 3 11.4V5a1.6 1.6 0 0 1 1.6-1.6h10.8A1.6 1.6 0 0 1 17 5Z" />
          <path d="M6.6 6.8h6.8M6.6 9.6h4.4" />
        </symbol>
        {/*
         * Il marchio: due archi che non si chiudono, uno del colore del testo e
         * uno del ciano della tavolozza. Il secondo è l'unico colore scritto in
         * un simbolo, e viene dal token, non da un letterale.
         */}
        <symbol id="i-mark" viewBox="0 0 20 20" fill="none" stroke="currentColor" strokeWidth={2.6}>
          <path d="M10 2.4a7.6 7.6 0 0 1 0 15.2" stroke="currentColor" />
          <path d="M10 17.6a7.6 7.6 0 0 1 0-15.2" stroke="var(--skin-color-ciano)" />
        </symbol>
        <symbol id="i-undo" viewBox="0 0 20 20" {...TRATTO}>
          <path d="M7.6 4.6 4 8.2l3.6 3.6" />
          <path d="M4 8.2h7.4a4.4 4.4 0 0 1 0 8.8H9" />
        </symbol>
        <symbol id="i-redo" viewBox="0 0 20 20" {...TRATTO}>
          <path d="M12.4 4.6 16 8.2l-3.6 3.6" />
          <path d="M16 8.2H8.6a4.4 4.4 0 0 0 0 8.8H11" />
        </symbol>
        <symbol id="i-probe" viewBox="0 0 20 20" {...TRATTO}>
          <path d="M4.4 3.4 15.2 9l-4.6 1.4-2.2 4.4Z" />
          <path d="m10.6 10.4 4 4" />
        </symbol>
        <symbol id="i-sun" viewBox="0 0 20 20" {...TRATTO}>
          <circle cx="10" cy="10" r="3.2" />
          <path d="M10 2.6v1.6M10 15.8v1.6M2.6 10h1.6M15.8 10h1.6M4.8 4.8l1.1 1.1M14.1 14.1l1.1 1.1M4.8 15.2l1.1-1.1M14.1 5.9l1.1-1.1" />
        </symbol>
        <symbol id="i-moon" viewBox="0 0 20 20" {...TRATTO}>
          <path d="M15.8 12.2A6.4 6.4 0 0 1 7.8 4.2a6.4 6.4 0 1 0 8 8Z" />
        </symbol>
        <symbol id="i-code" viewBox="0 0 20 20" {...TRATTO}>
          <path d="M7.4 6 3.4 10l4 4M12.6 6l4 4-4 4" />
        </symbol>
        <symbol id="i-layers" viewBox="0 0 20 20" {...TRATTO}>
          <path d="M10 3 17 6.6l-7 3.6-7-3.6Z" />
          <path d="m3 10.2 7 3.6 7-3.6M3 13.6l7 3.6 7-3.6" />
        </symbol>
        <symbol id="i-wand" viewBox="0 0 20 20" {...TRATTO}>
          <path d="M3.6 16.4 12.4 7.6M11.2 6.4l2.4 2.4" />
          <path d="M15.4 2.8v2.4M14.2 4h2.4M16.6 8.6v1.6M15.8 9.4h1.6M8.6 2.6v1.6M7.8 3.4h1.6" />
        </symbol>
        <symbol id="i-eye" viewBox="0 0 20 20" {...TRATTO}>
          <path d="M2.6 10S5.4 4.8 10 4.8s7.4 5.2 7.4 5.2-2.8 5.2-7.4 5.2S2.6 10 2.6 10Z" />
          <circle cx="10" cy="10" r="2.4" />
        </symbol>
        <symbol id="i-drop" viewBox="0 0 20 20" {...TRATTO}>
          <path d="M10 3.2s-4.8 5.4-4.8 8.6a4.8 4.8 0 0 0 9.6 0C14.8 8.6 10 3.2 10 3.2Z" />
        </symbol>
        <symbol id="i-bussola" viewBox="0 0 20 20" {...TRATTO}>
          <circle cx="10" cy="10" r="7" />
          <path d="M12.8 7.2 11 11l-3.8 1.8L9 9Z" />
        </symbol>
        <symbol id="i-timeline" viewBox="0 0 20 20" {...TRATTO}>
          <path d="M2.8 10h14.4" />
          <path d="M7 7.4 9.6 10 7 12.6 4.4 10ZM14 8.2l1.8 1.8-1.8 1.8-1.8-1.8Z" />
        </symbol>
      </defs>
    </svg>
  );
}

/** Cosa serve per disegnare un'icona. */
type Proprieta = {
  /** Quale. */
  nome: NomeIcona;
  /** Quanti pixel di lato. Il disegno usa 13, 15, 16, 17, 19 e 20. */
  dim?: number;
  /**
   * Cosa legge un lettore di schermo.
   *
   * Assente per difetto: la stragrande maggioranza delle icone di questa
   * interfaccia sta **dentro** un bottone che ha già la sua etichetta, e
   * ripeterla la farebbe leggere due volte. Si passa solo quando l'icona è
   * l'unico contenuto e non c'è un `aria-label` intorno.
   */
  titolo?: string;
};

/**
 * Un'icona.
 *
 * `focusable="false"` non è superfluo: Internet Explorer non c'entra, ma alcuni
 * motori mettono comunque gli `<svg>` nell'ordine di tabulazione, e un'icona
 * dentro un bottone raddoppierebbe le fermate del tasto Tab.
 */
export function Icona({ nome, dim = 17, titolo }: Proprieta) {
  return (
    <svg
      width={dim}
      height={dim}
      viewBox="0 0 20 20"
      className="icona"
      focusable="false"
      {...(titolo === undefined ? { "aria-hidden": true } : { role: "img", "aria-label": titolo })}
    >
      <use href={`#${nome}`} />
    </svg>
  );
}
