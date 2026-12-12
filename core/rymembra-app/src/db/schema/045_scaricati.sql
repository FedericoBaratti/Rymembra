-- I download come Spotify: le raccolte che il telefono tiene scaricate, e i
-- file che Rymembra ha scritto per loro.
--
-- # Il modello
--
-- `raccolte_scaricate`: una playlist, un album o «Brani preferiti» con
-- «Scarica» acceso. `tipo` è `playlist`, `album` o `preferiti`; `chiave` è la
-- `playlist_key`, la `album_key`, o la stringa vuota per i preferiti. Dopo
-- ogni giro dello specchio, e quando si accende, i brani della raccolta che
-- stanno solo su un altro dispositivo scendono qui, come con «Scarica qui»:
-- file veri nella cartella dei download, che la scansione mette in libreria.
--
-- `file_scaricati`: i file che Rymembra ha scritto **per una raccolta**, col
-- brano dell'altro da cui vengono (`dispositivo`, `id_remoto`), e com'erano
-- quando li ha scritti (`dimensione`, `modificato_ms`). Quando un brano non sta
-- più in nessuna raccolta scaricata — la si spegne, o il brano esce dalla
-- playlist — il suo file si toglie, ma solo se è ancora come Rymembra l'ha
-- scritto: uno ritoccato, spostato o rinominato resta dov'è, ed esce da qui.
-- Quel che scende con «Scarica qui» non passa di qui e non si toglie mai.
--
-- # Fatti di questa macchina
--
-- Tutte e due: non viaggiano con la sincronia, non stanno nel profilo né nel
-- backup. Quel che un dispositivo tiene scaricato è suo, come su Spotify.
--
-- # Tornare indietro
--
-- Una versione che si ferma a una migrazione di prima rifiuta un database alla
-- 045 con `db.versionAhead`. La strada di serie è la copia che l'apertura fa da
-- sé prima di migrare, `rymembra.db.schema-044.bak`: in Impostazioni › Libreria
-- e dati, «Torna alla copia di prima dell'aggiornamento» la rimette al suo
-- posto. A mano: chiudi Rymembra, anche dall'icona vicino all'orologio; togli
-- `rymembra.db-wal` e `rymembra.db-shm`; **copia**, non rinominare, la `.bak` al
-- posto di `rymembra.db`; e apri la versione di prima.
--
-- Senza la copia, per tornare alla 044, a Rymembra chiusa:
--   `DROP TABLE file_scaricati; DROP TABLE raccolte_scaricate;
--    PRAGMA user_version = 44;`
-- Si perde quali raccolte erano scaricate e quali file Rymembra aveva scritto
-- per loro. I file restano nella cartella dei download e in libreria, come se
-- fossero scesi con «Scarica qui». Per tornare ancora più indietro, dopo questa
-- vale la ricetta scritta in testa alla 044.

CREATE TABLE raccolte_scaricate (
  tipo  TEXT    NOT NULL CHECK (tipo IN ('playlist', 'album', 'preferiti')),
  chiave TEXT   NOT NULL,
  -- Quando si è acceso «Scarica», ms.
  at_ms INTEGER NOT NULL DEFAULT 0,
  PRIMARY KEY (tipo, chiave)
) WITHOUT ROWID;

CREATE TABLE file_scaricati (
  percorso      TEXT    PRIMARY KEY,
  dispositivo   TEXT    NOT NULL,
  id_remoto     INTEGER NOT NULL CHECK (id_remoto > 0),
  dimensione    INTEGER NOT NULL CHECK (dimensione >= 0),
  modificato_ms INTEGER NOT NULL,
  at_ms         INTEGER NOT NULL DEFAULT 0
) WITHOUT ROWID;

-- Chi è già sceso si cerca per brano dell'altro.
CREATE INDEX idx_file_scaricati_brano ON file_scaricati(dispositivo, id_remoto);
