/**
 * Il tasto «Scarica» di una playlist, di un album o dei Brani preferiti, sul
 * telefono: come quello di Spotify, un cerchio con la freccia, pieno quando la
 * raccolta è scaricata. È un interruttore (`aria-pressed`): accenderlo mette in
 * coda i brani che stanno solo su un altro dispositivo, spegnerlo — dopo una
 * conferma, che chiede chi lo usa — toglie i file che Rymembra aveva scritto
 * per lei. Vedi `scaricati.ts`.
 */
import { t } from "../lingue";
import { Icona } from "./Icone";

export function TastoScarica({
  acceso,
  nome,
  onCambia,
}: {
  acceso: boolean;
  /** Il nome della raccolta, per chi ascolta lo schermo. */
  nome: string;
  onCambia: () => void;
}) {
  return (
    <button
      type="button"
      className="scarica-dettaglio"
      aria-pressed={acceso}
      aria-label={t(acceso ? "download.toggle.on.aria" : "download.toggle.off.aria", { nome })}
      title={t(acceso ? "download.toggle.on" : "download.toggle.off")}
      onClick={onCambia}
    >
      <Icona nome={acceso ? "i-check" : "i-import"} dim={20} />
    </button>
  );
}
