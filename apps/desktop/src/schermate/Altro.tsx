/**
 * Il contenuto del pannello laterale del telefono.
 *
 * Quel che sul computer sta ai margini della finestra — «Ascolta insieme» nella
 * barra del lettore, la cronologia nella colonna di destra, le Impostazioni e
 * le donazioni in fondo alla barra laterale, le importazioni dietro un toast —
 * sul telefono non ha un margine in cui stare. È stato una quarta scheda,
 * «Altro»; adesso le schede sono tre, come quelle di Spotify, e queste righe
 * stanno nel pannello che entra da sinistra toccando il segno di Rymembra in
 * alto a sinistra (`parti/PannelloLaterale.tsx`), raggruppate per cosa fanno.
 *
 * Le righe sono grandi — cinquantasei pixel, un'icona su una tessera, una riga
 * che dice a cosa serve — perché qui si viene di rado, e chi ci viene deve
 * riconoscere la porta senza doverla aprire.
 */
import type { ReactNode } from "react";

import { useArchivio } from "../archivio";
import { t } from "../lingue";
import { sottotitoloDispositivo } from "../dispositivoLontano";
import { archivioLontano, archivioSpecchio, eTelefono, ordinaDispositivi } from "../lontano";
import { Icona, type NomeIcona } from "../parti/Icone";
import { ConImportazioni } from "../parti/Importazioni";

function Riga({
  icona,
  nome,
  sotto,
  esce = false,
  onClick,
}: {
  icona: NomeIcona;
  nome: string;
  sotto?: ReactNode;
  /** Porta fuori dall'app (il browser): la freccia lo dice al posto del `>`. */
  esce?: boolean | undefined;
  onClick: () => void;
}) {
  return (
    <button type="button" className="riga-altro" onClick={onClick}>
      <span className="tessera-altro" aria-hidden="true">
        <Icona nome={icona} dim={20} />
      </span>
      <span className="testi-altro">
        <span className="nome-altro">{nome}</span>
        {sotto !== undefined && <span className="sotto-altro">{sotto}</span>}
      </span>
      <span className="freccia-altro" aria-hidden="true">
        <Icona nome={esce ? "i-external" : "i-chev-r"} dim={18} />
      </span>
    </button>
  );
}

function Gruppo({ titolo, children }: { titolo: string; children: ReactNode }) {
  return (
    <section className="gruppo-altro" aria-label={titolo}>
      <h2 className="titolo-gruppo-altro">{titolo}</h2>
      <div className="righe-altro">{children}</div>
    </section>
  );
}

/** Quel che fanno le righe del pannello. */
export interface AzioniAltro {
  onInsieme: () => void;
  /** Apre «Recenti»: gli ascolti, dal più recente. */
  onRecenti: () => void;
  onImportazioni: () => void;
  onIncollaLink: () => void;
  onCartelle: () => void;
  onImpostazioni: () => void;
  onDona: () => void;
  /** Apre la libreria filtrata per un dispositivo collegato. */
  onDispositivo: (chiave: string) => void;
  /** Porta alla scheda «Dispositivi» delle Impostazioni, dove si collega. */
  onCollega: () => void;
  /**
   * Apre Connect, il lettore degli altri dispositivi. Assente mentre si
   * ascolta insieme, come il tasto di «In riproduzione»: la riga non c'è.
   */
  onConnect?: (() => void) | undefined;
}

export function Altro({
  onInsieme,
  onRecenti,
  onImportazioni,
  onIncollaLink,
  onCartelle,
  onImpostazioni,
  onDona,
  onDispositivo,
  onCollega,
  onConnect,
}: AzioniAltro) {
  // I collegati che non ci hanno dimenticati, anche quelli che adesso non
  // rispondono: la pagina dice da quando, e il telefono è proprio il posto
  // da cui si guarda il PC rimasto a casa.
  const stato = useArchivio(archivioLontano);
  const avanzamenti = useArchivio(archivioSpecchio);
  const dispositivi = ordinaDispositivi(stato?.dispositivi ?? []).filter((d) => !d.revocato);
  return (
    <div className="altro">
      <Gruppo titolo={t("more.group.listen")}>
        <Riga
          icona="i-insieme"
          nome={t("together.title")}
          sotto={t("more.together.sub")}
          onClick={onInsieme}
        />
        <Riga
          icona="i-timeline"
          nome={t("more.recents")}
          sotto={t("more.recents.sub")}
          onClick={onRecenti}
        />
      </Gruppo>
      <Gruppo titolo={t("more.group.devices")}>
        {onConnect !== undefined && (
          <Riga
            icona="i-dispositivi"
            nome={t("connect.open")}
            sotto={t("more.connect.sub")}
            onClick={onConnect}
          />
        )}
        {dispositivi.map((d) => (
          <Riga
            key={d.chiave}
            icona={eTelefono(d.piattaforma) ? "i-telefono" : "i-computer"}
            nome={d.nome}
            sotto={
              avanzamenti[d.chiave]?.fase === "nonSupportato" ? (
                // Una versione di Rymembra che non sa mandare la sua libreria: la
                // riga lo dice, e dice cosa fare.
                <>
                  {sottotitoloDispositivo(d)}
                  <br />
                  {t("devices.mirror.unsupported", { nome: d.nome })}
                </>
              ) : (
                sottotitoloDispositivo(d)
              )
            }
            onClick={() => onDispositivo(d.chiave)}
          />
        ))}
        <Riga
          icona="i-qr"
          nome={t("more.devices.link")}
          sotto={t("more.devices.link.sub")}
          onClick={onCollega}
        />
      </Gruppo>
      <Gruppo titolo={t("more.group.library")}>
        <ConImportazioni>
          {(importazioni) => (
            <Riga
              icona="i-import"
              nome={t("more.imports")}
              sotto={
                importazioni.brano !== null
                  ? t("more.imports.running", { titolo: importazioni.brano.titolo })
                  : importazioni.elenco.length > 0
                    ? t("more.imports.count", { n: importazioni.elenco.length })
                    : t("more.imports.sub")
              }
              onClick={onImportazioni}
            />
          )}
        </ConImportazioni>
        <Riga
          icona="i-external"
          nome={t("imports.pasteLink")}
          sotto={t("more.link.sub")}
          onClick={onIncollaLink}
        />
        <Riga
          icona="i-folder"
          nome={t("more.folders")}
          sotto={t("more.folders.sub")}
          onClick={onCartelle}
        />
      </Gruppo>
      <Gruppo titolo={t("more.group.app")}>
        <Riga
          icona="i-settings"
          nome={t("nav.settings")}
          sotto={t("more.settings.sub")}
          onClick={onImpostazioni}
        />
        <Riga
          icona="i-donate"
          nome={t("nav.donate")}
          sotto={t("more.donate.sub")}
          esce
          onClick={onDona}
        />
      </Gruppo>
    </div>
  );
}
