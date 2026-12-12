/**
 * La strisciata verso destra su una riga del telefono.
 *
 * Su un brano mette in coda, su una voce della Libreria la fissa o la sfissa: lo
 * stesso gesto, e la stessa forma — la riga segue il dito, e lasciata torna al
 * suo posto; se la strisciata vale (`esitoVersoDestra`), il telefono vibra e il
 * gesto fa il suo mestiere.
 *
 * Lo spostamento si scrive in `--striscia-x` sulla riga e non nello stato: un
 * ridisegno per ogni fotogramma del dito su un elenco lungo è quel che rende un
 * gesto pesante.
 */
import { useRef } from "react";

import { useDito } from "./dito";
import { BORDO_DI_SISTEMA, esitoVersoDestra } from "./gesti";
import { vibra } from "./vibra";

export function useStrisciaADestra<T extends HTMLElement>(
  onFatto: () => void,
  spento = false,
): {
  ref: React.RefObject<T | null>;
  onPointerDown: (e: React.PointerEvent<HTMLElement>) => void;
} {
  const riga = useRef<T | null>(null);
  const partenza = useRef(0);
  const pulisci = () => {
    riga.current?.style.removeProperty("--striscia-x");
    riga.current?.removeAttribute("data-strisciando");
  };
  const dito = useDito({
    assi: "x",
    spento,
    onParte: () => riga.current?.setAttribute("data-strisciando", ""),
    onMuovi: (dx) => riga.current?.style.setProperty("--striscia-x", `${Math.max(0, dx)}px`),
    onFine: ({ dx, vx }) => {
      const larghezza = riga.current?.offsetWidth ?? 0;
      pulisci();
      if (esitoVersoDestra({ dx, vx, larghezza, partenzaX: partenza.current })) {
        vibra("scatto");
        onFatto();
      }
    },
    onAnnulla: pulisci,
  });
  return {
    ref: riga,
    onPointerDown: (e) => {
      // Dal bordo sinistro il dito è del gesto Indietro di Android.
      if (e.clientX < BORDO_DI_SISTEMA) return;
      partenza.current = e.clientX;
      dito.onPointerDown(e);
    },
  };
}
