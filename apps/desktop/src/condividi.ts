/**
 * «Condividi», sul telefono: che cosa si manda.
 *
 * Come su Spotify si sceglie ogni volta: **il testo** — una riga, «Titolo –
 * Artista · Album» per un brano, «Album – Artista» per un disco — o **il
 * file** del brano. Un link non c'è: Rymembra non ha un posto pubblico dove
 * un brano abbia un indirizzo.
 *
 * Il file solo per un brano di qui e tutto suo: non del cloud, non di un altro
 * dispositivo, non un brano di catalogo, non il pezzo di un'immagine CD (il
 * cui file è il disco intero). Lo controlla anche il nucleo
 * (`file_da_condividere`): la finestra spegne la voce e dice perché.
 */
import { eNuvola } from "./cartelleNuvola";
import { dispositivoDellaRiga } from "./ipc/libreria";

/** Le parti che ci sono, unite: un campo vuoto non lascia un trattino solo. */
function unite(prima: string, dopo: readonly string[], separatore: string): string {
  const resto = dopo.map((p) => p.trim()).filter((p) => p !== "");
  const testa = prima.trim();
  return [testa, ...resto].filter((p) => p !== "").join(separatore);
}

/** «Titolo – Artista · Album». */
export function rigaDiBrano(brano: { title: string; artist: string; album: string }): string {
  const chi = unite(brano.artist, [brano.album], " · ");
  return unite(brano.title, chi === "" ? [] : [chi], " – ");
}

/** «Album – Artista». */
export function rigaDiAlbum(album: { title: string; artist: string }): string {
  return unite(album.title, [album.artist], " – ");
}

/** Il file di questo brano si può mandare a un'altra app? */
export function fileCondivisibile(percorso: string | null): boolean {
  if (percorso === null) return false;
  if (eNuvola(percorso) || dispositivoDellaRiga(percorso) !== null) return false;
  // Il pezzo di un'immagine CD: `…/Album.cue|03`, un percorso che non è un file.
  return !percorso.includes("|");
}
