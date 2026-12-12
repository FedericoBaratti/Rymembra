/**
 * Parte del contratto con il nucleo: il collegamento via internet fra i
 * dispositivi di una persona, e la musica che ne arriva. La riesporta `ipc.ts`:
 * si importa da lì.
 *
 * Come in `servizi.ts`, nessun campo è facoltativo: un
 * `#[serde(rename_all = "camelCase")]` dimenticato di là deve diventare un
 * errore di `tsc`, non un `undefined` in silenzio.
 */

/**
 * «Download con rete mobile»: gli scaricamenti dagli altri dispositivi usano
 * anche i dati mobili, o aspettano il Wi-Fi. Il «chiedi» delle versioni di prima
 * il nucleo lo legge come «no», e non lo manda mai.
 */
export type DatiMobili = "si" | "no";

/**
 * Un livello di «Qualità in streaming» (`dispositivi::Livello`): «automatica»
 * fa quel che faceva la 3.3.0, i quattro fissi chiedono una copia Opus a 64,
 * 96, 160 e 256 kbit/s, «originale» il file com'è.
 */
export type LivelloQualita =
  | "automatica"
  | "bassa"
  | "normale"
  | "alta"
  | "altissima"
  | "originale";

/**
 * La cache dei brani degli altri dispositivi, sul telefono (`lontano/cache.rs`):
 * i byte usati e il tetto di adesso, che lo spazio libero può abbassare.
 */
export interface CacheDeiBrani {
  usati: number;
  tetto: number;
}

/** «Qualità in streaming»: il livello sul Wi-Fi e quello sui dati mobili. */
export interface QualitaInStreaming {
  wifi: LivelloQualita;
  mobile: LivelloQualita;
}

/** Quel che si può tenere scaricato, come su Spotify (`rymembra_app::scaricati`). */
export type TipoScaricabile = "playlist" | "album" | "preferiti";

/**
 * Una raccolta con «Scarica» acceso: la `playlist_key`, la `album_key`, o la
 * stringa vuota per i preferiti.
 */
export interface RaccoltaScaricata {
  tipo: TipoScaricabile;
  chiave: string;
}

/** Un dispositivo collegato (`lontano/ipc.rs`, `DispositivoIpc`). */
export interface DispositivoLontano {
  /** La sua chiave pubblica: il suo nome nei comandi. */
  chiave: string;
  nome: string;
  /** `windows`, `android`. */
  piattaforma: string;
  /** L'id che ha nella sincronia, per unire le voci della pagina. */
  dispositivo: string;
  /** Risponde adesso. */
  online: boolean;
  /** L'ultima volta che ha risposto. */
  vistoMs: number | null;
  /** Quando ci si è collegati. */
  associatoMs: number;
  /** Dall'altra parte l'hanno dimenticato. */
  revocato: boolean;
  /** La versione di Rymembra che dice di avere, quando risponde. */
  versione: string | null;
  insiemeAcceso: boolean;
  insiemeOspita: boolean;
  /** Dichiara Connect: il suo lettore si può guardare e comandare da qui. */
  connect: boolean;
  /** La riga fra i PC fidati di «Ascolta insieme» con la sua chiave, se c'è. */
  insieme: number | null;
  /** Da dove passa adesso la connessione; `null` senza una connessione viva. */
  via: "diretto" | "relay" | null;
}

/** Il QR da mostrare: il link, e la matrice. */
export interface InvitoLontano {
  /** `rymembra://collega/…`, da copiare. */
  link: string;
  /** Moduli per lato. */
  lato: number;
  /** I moduli riga per riga, `1` scuro e `0` chiaro. */
  moduli: string;
  /** Quando non vale più. */
  scadeMs: number;
}

/** Qualcuno ha letto il QR e aspetta un sì o un no. */
export interface RichiestaLontano {
  id: number;
  /** Il nome che **dichiara**: lo sceglie lui. */
  nome: string;
  piattaforma: string;
  /** L'impronta della sua chiave: lui la mostra mentre aspetta. */
  impronta: string;
}

/**
 * Un link di collegamento esaminato prima di collegarsi (`lontanoLinkEsamina`):
 * con chi ci si collegherebbe.
 */
export interface LinkLontano {
  /** Da ripetere a `lontanoCollega`. */
  link: string;
  /** Il nome che chi mostra il QR dichiara; `null` se il link non ne porta. */
  nome: string | null;
  /** L'impronta della sua chiave: la stessa che lui mostra accanto al QR. */
  impronta: string;
}

/** Il pannello del collegamento (`StatoLontanoIpc`). */
export interface StatoLontano {
  /** «Raggiungibile da internet». */
  attivo: boolean;
  /** Il nodo è acceso adesso: sul telefono può essere spento con l'interruttore acceso. */
  acceso: boolean;
  /** La chiave di questo dispositivo, a nodo acceso. */
  chiave: string | null;
  /**
   * La sua impronta, a nodo acceso: accanto al QR, e mentre si aspetta una
   * conferma, perché sull'altro schermo la si confronti.
   */
  impronta: string | null;
  /** Il relay proprio, se c'è. */
  relay: string | null;
  datiMobili: DatiMobili;
  /**
   * «Qualità in streaming» (dalla 3.3.1, al posto di «Qualità originale anche
   * sulle linee lente»): «automatica» di serie. Lo decide chi ascolta, su ogni
   * piattaforma.
   */
  qualita: QualitaInStreaming;
  /** «Resta attiva in sottofondo» (solo il telefono): il servizio che tiene il nodo acceso. */
  sottofondo: boolean;
  /**
   * «Parti con l'auto» (solo il telefono): quando l'auto si collega, Rymembra
   * riprende da sola la coda salvata. Si accende solo col sottofondo acceso, e
   * con lui si spegne.
   */
  partiConAuto: boolean;
  /**
   * Questa build offre «Parti con l'auto». Falso dove la costante di build
   * `PARTENZA_CON_AUTO` lo toglie — la variante per Google Play, che chiede alle
   * app per l'auto di non partire da sole — e sul computer: lì la riga non si
   * disegna.
   */
  partenzaConAuto: boolean;
  /** Perché il nodo non si accende: la chiave del testo. */
  errore: string | null;
  dispositivi: DispositivoLontano[];
  invito: InvitoLontano | null;
  richieste: RichiestaLontano[];
}

/** A che punto è «Scarica qui» (`lontano/scarico.rs`, `StatoScaricoIpc`). */
export interface ScaricoLontano {
  /** Il brano che sta scendendo; `null` a coda ferma. */
  titolo: string | null;
  byte: number;
  totale: number;
  /** I brani che aspettano dopo quello in corso. */
  inCoda: number;
  /** Da quando la coda è ripartita. */
  fatti: number;
  /** C'erano già, o sono brani di un'immagine CD. */
  saltati: number;
  falliti: number;
  /** Il codice dell'ultimo guasto. */
  errore: string | null;
}

/**
 * Quanto è grande un «Scarica qui», prima di farlo (`lontano/scarico.rs`,
 * `AnteprimaScarico`): quel che la coda chiederebbe davvero, non quel che la
 * finestra ha in mano.
 */
export interface AnteprimaScarico {
  /** Quanti brani scenderebbero: senza le righe che il proprietario non manda più e le tracce di un CD. */
  brani: number;
  /** La somma delle dimensioni che si sanno, in byte. */
  byte: number;
  /** Quanti di quei brani non hanno una dimensione nota. */
  senzaDimensione: number;
}

/** In che punto è la lettura del catalogo di un dispositivo. */
export type FaseSpecchio = "inattivo" | "leggo" | "fine" | "errore" | "nonSupportato";

/**
 * Quel che la finestra sa del catalogo di un dispositivo collegato
 * (`lontano/specchio.rs`, `AvanzamentoSpecchio`). Arriva con l'evento
 * `lontano:specchio` a ogni passo, e `lontanoSpecchioStato` dà l'ultimo di
 * ciascuno a chi arriva dopo.
 */
export interface AvanzamentoSpecchio {
  /** La chiave del dispositivo. */
  dispositivo: string;
  fase: FaseSpecchio;
  /** Righe lette in questo giro, su `totali`. */
  fatti: number;
  totali: number;
  /** Righe di questo dispositivo in libreria, a giro finito. */
  righe: number;
  /** Righe che il dispositivo non manda più, in attesa di una conferma per sparire. */
  inAttesa: number;
  /** Quando è finito l'ultimo giro riuscito, in millisecondi. */
  ultimoMs: number | null;
  /** Il codice dell'errore, se il giro non è riuscito. */
  errore: string | null;
}

/** Cosa succederebbe alle playlist dimenticando un dispositivo. */
export interface AnteprimaDimentica {
  righe: number;
  voci: number;
  rimappabili: number;
  perse: number;
  /** In quante playlist si perde qualcosa: il numero da dire a chi conferma. */
  playlistChePerdono: number;
  /**
   * Quanti ascolti, in «Cronologia», si perdono: quelli dei brani che non hanno
   * un'altra copia. Gli altri passano alla copia di qui.
   */
  ascoltiPersi: number;
}

/** L'esito dello scanner del QR (solo telefono). */
export interface Scansione {
  /** Il link letto; `null` se si è annullato. */
  link: string | null;
  /** La fotocamera non è stata concessa. */
  negato: boolean;
}

/**
 * Un brano per Connect: di quale dispositivo è, e il suo id nella libreria di
 * quel dispositivo. Vedi `lontano/connect.rs`.
 */
export interface BranoConnect {
  dispositivo: string;
  id: number;
}

/** Un tasto del lettore di un altro dispositivo. */
export type ComandoConnect =
  | { tipo: "riprendi" }
  | { tipo: "pausa" }
  | { tipo: "prossimo" }
  | { tipo: "precedente" }
  | { tipo: "vaiA"; ms: number };

/** Il brano che suona su un altro dispositivo. */
export interface SchedaConnect {
  titolo: string;
  artista: string;
  album: string;
  durataMs: number;
  /** Il suo nome per Connect; `null` per un brano che di qui non si saprebbe suonare. */
  nome: BranoConnect | null;
}

/** Cosa suona su un altro dispositivo, per il telecomando. */
export interface StatoConnect {
  brano: SchedaConnect | null;
  suona: boolean;
  posizioneMs: number;
  /** La coda da lì in avanti, il corrente per primo. */
  coda: BranoConnect[];
}
