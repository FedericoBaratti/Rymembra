/**
 * Gli avvisi della finestra: uno alla volta, e per quanto.
 *
 * # Perché uno alla volta
 *
 * Prima ogni avviso si disegnava da sé, nel posto e per il tempo che sceglieva
 * lui: le notizie in una pila in basso per otto secondi, gli «Annulla» in cima
 * alla pagina per dieci, gli errori finché qualcuno non premeva la ×, i lavori
 * lunghi finché non finivano. Sul telefono la pila prendeva tutta la larghezza
 * sopra il mini lettore e cresceva verso l'alto: con una scansione, un download
 * e un errore insieme copriva mezzo elenco. Qui c'è la regola di Spotify: **una
 * riga sola**, e la più nuova prende il posto delle altre.
 *
 * # Di passaggio e stati
 *
 * Non tutti gli avvisi sono uguali davanti a uno più nuovo:
 *
 * - **di passaggio** — «Aggiunto alla coda», un errore che si legge e basta:
 *   uno più nuovo lo **supera**, e se ne va (`superate`);
 * - **stati** — il database danneggiato, l'audio perso, un conto da
 *   ricollegare, un errore con il suo «Riprova»: durano finché la cosa non è
 *   risolta. Uno più nuovo li copre, e quando quello se ne va tornano. Chi li
 *   scorre via li **silenzia** (`silenzia`): spariscono dalla riga e restano in
 *   Attività, finché la cosa dura — anche se intanto vanno e vengono. Solo una
 *   volta nuova della stessa cosa torna nella riga.
 *
 * La regola sta qui, in funzioni pure e in un archivio; la forma sta in
 * `parti/RigaAvviso.tsx`, e cosa dire lo decide chi avvisa.
 *
 * # L'identità di un avviso
 *
 * Un avviso è una **chiave** (chi parla: `"notizia"`, `"coda"`, `"database"`)
 * e un'**identità** (quale volta: un contatore che cresce a ogni nuova
 * notizia). Due «In coda» di fila sono lo stesso testo, ma sono due avvisi: la
 * seconda identità lo rimette in cima e fa ripartire il conto. Un avviso che si
 * ridisegna — il conto alla rovescia di un invito, ogni secondo — tiene la sua
 * identità, e il suo posto.
 */
import { creaArchivio, type Archivio } from "./archivio";

/** Come si dice: riuscito, neutro, o guasto. */
export type Tono = "fatto" | "neutro" | "errore";

/** Una conferma: si legge e basta. */
export const DURATA_BREVE = 3_000;
/** Una conferma con un tasto (Annulla, Cambia): il tempo di decidere. */
export const DURATA_CON_GESTO = 5_000;
/** Un errore senza rimedio: un po' più di una conferma, perché si legge. */
export const DURATA_ERRORE = 6_000;

/**
 * Quanto resta un avviso nella riga; `null` vuol dire finché la cosa dura.
 *
 * Un errore con un gesto che ripara (Riprova, Ricollega) resta: sparire prima
 * del gesto vorrebbe dire nascondere l'unico posto dove si rimedia. Un errore
 * senza gesto si legge e se ne va, e lo si ritrova in Attività.
 */
export function durataDi({
  tono,
  conGesto = false,
  resta = false,
}: {
  tono: Tono;
  conGesto?: boolean;
  resta?: boolean;
}): number | null {
  if (resta) return null;
  if (tono === "errore") return conGesto ? null : DURATA_ERRORE;
  return conGesto ? DURATA_CON_GESTO : DURATA_BREVE;
}

/** Un avviso iscritto alla riga. */
export interface VoceAvviso {
  chiave: string;
  identita: string | number;
  /** L'ordine d'arrivo: più grande, più nuovo. */
  nato: number;
  /** Uno stato: uno più nuovo lo copre, ma non lo manda via. */
  resta: boolean;
}

/** Uno stato scorso via: quale volta, e se Attività l'ha già mostrato. */
export interface Silenzio {
  identita: string | number;
  /** Attività è stata aperta da allora: non accende più il punto rosso. */
  visto: boolean;
}

export interface StatoAvvisi {
  voci: readonly VoceAvviso[];
  /**
   * Le chiavi scorse via, con la volta: fuori dalla riga, ancora in Attività.
   *
   * Restano anche quando l'avviso si smonta. Uno stato va e viene da sé — la
   * lettura interrotta di un dispositivo che esce dalla rete e ci rientra,
   * l'audio che si riapre e si riperde — e chi l'ha mandato via non deve
   * vederselo tornare in cima a ogni giro. Solo una volta **nuova** della
   * stessa cosa si fa vedere di nuovo.
   */
  silenziati: ReadonlyMap<string, Silenzio>;
  /**
   * L'ultima volta di ogni chiave e quando è arrivata: uno stato che torna con
   * la stessa identità riprende il suo posto nell'ordine, invece di passare
   * davanti a una conferma arrivata nel frattempo (e mandarla via).
   */
  nati: ReadonlyMap<string, { identita: string | number; nato: number }>;
  /** Il contatore degli arrivi. */
  contatore: number;
}

export const NESSUN_AVVISO: StatoAvvisi = {
  voci: [],
  silenziati: new Map(),
  nati: new Map(),
  contatore: 0,
};

/** Un avviso che arriva, o che cambia identità: va in cima. */
export function conIscritto(
  stato: StatoAvvisi,
  chiave: string,
  identita: string | number,
  resta: boolean,
): StatoAvvisi {
  const prima = stato.voci.find((v) => v.chiave === chiave);
  if (prima !== undefined && prima.identita === identita) {
    if (prima.resta === resta) return stato;
    return {
      ...stato,
      voci: stato.voci.map((v) => (v === prima ? { ...v, resta } : v)),
    };
  }
  // Solo uno stato riprende il suo posto: è lui che va e viene da sé. Una
  // conferma che torna con un numero già visto è una conferma nuova — chi la
  // manda può ricominciare a contare da uno dopo averla chiusa.
  const ricordo = stato.nati.get(chiave);
  const torna = resta && ricordo !== undefined && ricordo.identita === identita;
  const nato = torna ? ricordo.nato : stato.contatore + 1;
  const nati = new Map(stato.nati);
  nati.set(chiave, { identita, nato });
  // Una volta nuova della stessa cosa si fa vedere di nuovo; la stessa volta
  // che torna resta dov'era, anche scorsa via.
  let silenziati = stato.silenziati;
  const zitto = silenziati.get(chiave);
  if (zitto !== undefined && zitto.identita !== identita) {
    const nuovi = new Map(silenziati);
    nuovi.delete(chiave);
    silenziati = nuovi;
  }
  return {
    voci: [...stato.voci.filter((v) => v.chiave !== chiave), { chiave, identita, nato, resta }],
    silenziati,
    nati,
    contatore: Math.max(stato.contatore, nato),
  };
}

/**
 * Un avviso che se ne va.
 *
 * Solo se è ancora quella volta: la pulizia di una volta vecchia, che React fa
 * girare dopo che la nuova si è già iscritta, non deve portarsi via la nuova.
 * Il silenzio e il posto restano: vedi `silenziati` e `nati`.
 */
export function senzaIscritto(
  stato: StatoAvvisi,
  chiave: string,
  identita: string | number,
): StatoAvvisi {
  const prima = stato.voci.find((v) => v.chiave === chiave);
  if (prima === undefined || prima.identita !== identita) return stato;
  return { ...stato, voci: stato.voci.filter((v) => v !== prima) };
}

/** Uno stato scorso via: fuori dalla riga finché è quella volta. */
export function conSilenziato(stato: StatoAvvisi, chiave: string): StatoAvvisi {
  const voce = stato.voci.find((v) => v.chiave === chiave);
  if (voce === undefined || zittita(stato, voce)) return stato;
  const silenziati = new Map(stato.silenziati);
  silenziati.set(chiave, { identita: voce.identita, visto: false });
  return { ...stato, silenziati };
}

/** Attività aperta: gli stati scorsi via ci sono, e sono stati visti. */
export function conSilenziVisti(stato: StatoAvvisi): StatoAvvisi {
  if ([...stato.silenziati.values()].every((z) => z.visto)) return stato;
  const silenziati = new Map(
    [...stato.silenziati].map(([chiave, z]) => [chiave, { ...z, visto: true }] as const),
  );
  return { ...stato, silenziati };
}

/** Questa volta di questo avviso è stata scorsa via. */
function zittita(stato: StatoAvvisi, voce: VoceAvviso): boolean {
  return stato.silenziati.get(voce.chiave)?.identita === voce.identita;
}

/**
 * Uno stato scorso via, ancora in piedi, che Attività non ha ancora mostrato:
 * il punto rosso. Uno che si è già visto lì non lo riaccende — un conto che
 * non si vuole ricollegare non deve tenere il punto acceso per sempre.
 */
export function silenziDaVedere(stato: StatoAvvisi): boolean {
  return stato.voci.some((v) => zittita(stato, v) && stato.silenziati.get(v.chiave)?.visto === false);
}

/** L'avviso che si vede: il più nuovo fra quelli non scorsi via. */
export function inCima(stato: StatoAvvisi): string | null {
  let cima: VoceAvviso | null = null;
  for (const v of stato.voci) {
    if (zittita(stato, v)) continue;
    if (cima === null || v.nato > cima.nato) cima = v;
  }
  return cima?.chiave ?? null;
}

/**
 * Gli avvisi di passaggio arrivati prima di quello in cima: se ne vanno.
 *
 * È la regola di Spotify — la conferma nuova prende il posto della vecchia — e
 * non la pila di prima. Gli stati non ci sono mai: aspettano il loro turno.
 */
export function superate(stato: StatoAvvisi): string[] {
  const cima = inCima(stato);
  if (cima === null) return [];
  const nato = stato.voci.find((v) => v.chiave === cima)?.nato ?? 0;
  return stato.voci.filter((v) => !v.resta && v.nato < nato).map((v) => v.chiave);
}

/** Dove sta un avviso nella riga. */
export type Turno = "cima" | "superato" | "attesa";

export function turnoDi(stato: StatoAvvisi, chiave: string): Turno {
  if (inCima(stato) === chiave) return "cima";
  return superate(stato).includes(chiave) ? "superato" : "attesa";
}

/** La riga degli avvisi: una per finestra. */
export const RIGA: Archivio<StatoAvvisi> = creaArchivio(NESSUN_AVVISO);

/** Iscrive un avviso alla riga; restituisce come lo si toglie. */
export function iscrivi(
  chiave: string,
  identita: string | number,
  resta: boolean,
  riga: Archivio<StatoAvvisi> = RIGA,
): () => void {
  riga.scrivi((s) => conIscritto(s, chiave, identita, resta));
  return () => riga.scrivi((s) => senzaIscritto(s, chiave, identita));
}

export function silenzia(chiave: string, riga: Archivio<StatoAvvisi> = RIGA): void {
  riga.scrivi((s) => conSilenziato(s, chiave));
}

// ── gli errori di poco fa ───────────────────────────────────────────────────

/** Un errore che è passato dalla riga: Attività lo ricorda. */
export interface ErroreRecente {
  id: number;
  testo: string;
  dettaglio: string | null;
  /** `Date.now()` di quando è comparso. */
  quando: number;
}

/** Quanti se ne ricordano: gli ultimi, non la storia. */
export const ERRORI_RICORDATI = 10;

export interface Recenti {
  errori: readonly ErroreRecente[];
  /** Quanti sono arrivati da quando Attività è stata aperta l'ultima volta. */
  nonVisti: number;
}

export const NESSUN_RECENTE: Recenti = { errori: [], nonVisti: 0 };

/**
 * Un errore in più, in testa. Lo stesso testo appena detto non si ripete: un
 * guasto che il lettore ridice a ogni tentativo riempirebbe l'elenco di copie.
 */
export function conErrore(recenti: Recenti, errore: ErroreRecente): Recenti {
  const ultimo = recenti.errori[0];
  if (ultimo !== undefined && ultimo.testo === errore.testo && ultimo.dettaglio === errore.dettaglio) {
    return { ...recenti, errori: [{ ...ultimo, quando: errore.quando }, ...recenti.errori.slice(1)] };
  }
  return {
    errori: [errore, ...recenti.errori].slice(0, ERRORI_RICORDATI),
    nonVisti: recenti.nonVisti + 1,
  };
}

export const RECENTI: Archivio<Recenti> = creaArchivio(NESSUN_RECENTE);

let ultimoErrore = 0;

export function ricordaErrore(testo: string, dettaglio: string | null): void {
  ultimoErrore += 1;
  const id = ultimoErrore;
  RECENTI.scrivi((r) => conErrore(r, { id, testo, dettaglio, quando: Date.now() }));
}

/** Attività è aperta: gli errori e gli stati scorsi via sono visti. */
export function segnaVisti(riga: Archivio<StatoAvvisi> = RIGA): void {
  RECENTI.scrivi((r) => (r.nonVisti === 0 ? r : { ...r, nonVisti: 0 }));
  riga.scrivi(conSilenziVisti);
}

export function dimenticaErrori(): void {
  RECENTI.scrivi(NESSUN_RECENTE);
}
