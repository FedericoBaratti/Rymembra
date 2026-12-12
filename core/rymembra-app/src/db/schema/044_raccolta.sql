-- La raccolta: le cartelle di playlist, le voci fissate in cima alla
-- libreria, e i contesti da cui si è ascoltato.
--
-- # Il modello
--
-- La libreria del telefono è una lista sola, come quella di Spotify: playlist,
-- cartelle di playlist, album e artisti insieme, con in cima le voci fissate.
--
-- `playlist_cartelle`: le cartelle di playlist. Piatte: una cartella contiene
-- playlist, non altre cartelle. La chiave è casuale e non il nome, perché due
-- dispositivi possono creare due cartelle con lo stesso nome, e rinominarne
-- una non deve cambiarle identità. Una cartella tolta resta come lapide
-- (`tolta = 1`) perché la sincronia porti la cancellazione: senza, un
-- dispositivo che la ha ancora la rimanderebbe indietro.
--
-- `playlists.cartella`: la chiave della cartella in cui sta la playlist;
-- `NULL` è la radice. Senza chiave esterna, come `tracks.copia_di` nella 043:
-- `ALTER TABLE … DROP COLUMN` rifiuta una colonna che ne ha una, e la ricetta
-- di ritorno qui sotto deve poterla togliere. Una chiave che non porta a una
-- cartella viva vale la radice.
--
-- `raccolta_fissati`: le voci fissate. `tipo` è `playlist`,
-- `cartella_playlist`, `album`, `artista` o `preferiti`; `chiave` è quella
-- che resta uguale su ogni dispositivo — la `playlist_key`, la chiave della
-- cartella, la `album_key`, il nome dell'artista, la stringa vuota per «Brani
-- preferiti». `fissato = 0` è uno «sfissa», che resta per viaggiare come una
-- lapide. Una voce che qui non porta a niente — la playlist non è ancora
-- arrivata, l'album non è in questa libreria — resta nascosta, non si
-- cancella. «Brani preferiti» nasce fissato con la data **zero**: qualunque
-- scelta vera, fatta qui o altrove, vince su di lui, e un dispositivo appena
-- aggiornato non rifissa quel che l'utente ha sfissato su un altro.
--
-- `contesti_ascoltati`: da dove è partita la musica — un album, una playlist,
-- un artista, i preferiti, una cartella del disco — e quando l'ultima volta.
-- Ne escono i recenti in cima alla Home e l'ordine «Recenti» della libreria.
-- Le playlist sono per `id`, e un trigger toglie il contesto di quella che si
-- cancella.
--
-- # Fatti di questa macchina
--
-- Le cartelle di playlist, le voci fissate e la copertina propria di una
-- playlist (`playlists.cover_art_hash`, che c'era già) viaggiano con la
-- sincronia delle playlist. I contesti ascoltati no: dicono cosa si è
-- ascoltato **qui**, come la cronologia.
--
-- # Tornare indietro
--
-- Una versione che si ferma a una migrazione di prima rifiuta un database alla
-- 044 con `db.versionAhead`. La strada di serie è la copia che l'apertura fa da
-- sé prima di migrare, `rymembra.db.schema-043.bak`: in Impostazioni › Libreria
-- e dati, «Torna alla copia di prima dell'aggiornamento» la rimette al suo
-- posto. A mano: chiudi Rymembra, anche dall'icona vicino all'orologio; togli
-- `rymembra.db-wal` e `rymembra.db-shm`; **copia**, non rinominare, la `.bak` al
-- posto di `rymembra.db`; e apri la versione di prima.
--
-- Senza la copia, per tornare alla 043, a Rymembra chiusa e in quest'ordine:
--   `DROP TRIGGER contesti_della_playlist_tolta;
--    DROP TABLE contesti_ascoltati; DROP TABLE raccolta_fissati;
--    ALTER TABLE playlists DROP COLUMN cartella; DROP TABLE playlist_cartelle;
--    PRAGMA user_version = 43;`
-- Si perdono le cartelle di playlist (le playlist tornano tutte alla radice),
-- le voci fissate e i recenti della Home. Le playlist, i loro brani e le loro
-- copertine restano. Per tornare ancora più indietro, dopo questa vale la
-- ricetta scritta in testa alla 043.

CREATE TABLE playlist_cartelle (
  chiave TEXT    PRIMARY KEY CHECK (length(chiave) BETWEEN 1 AND 64),
  nome   TEXT    NOT NULL,
  -- Quando è stata creata, rinominata o tolta, ms: decide la sincronia.
  at_ms  INTEGER NOT NULL DEFAULT 0,
  tolta  INTEGER NOT NULL DEFAULT 0 CHECK (tolta IN (0, 1))
) WITHOUT ROWID;

ALTER TABLE playlists ADD COLUMN cartella TEXT;

CREATE TABLE raccolta_fissati (
  tipo    TEXT    NOT NULL
                  CHECK (tipo IN ('playlist', 'cartella_playlist', 'album', 'artista', 'preferiti')),
  chiave  TEXT    NOT NULL,
  fissato INTEGER NOT NULL CHECK (fissato IN (0, 1)),
  -- Quando è stata fissata o sfissata, ms: decide la sincronia, e fra le
  -- fissate la più recente sta più in alto.
  at_ms   INTEGER NOT NULL DEFAULT 0,
  PRIMARY KEY (tipo, chiave)
) WITHOUT ROWID;

INSERT INTO raccolta_fissati (tipo, chiave, fissato, at_ms) VALUES ('preferiti', '', 1, 0);

CREATE TABLE contesti_ascoltati (
  tipo      TEXT    NOT NULL,
  chiave    TEXT    NOT NULL,
  ultimo_ms INTEGER NOT NULL,
  PRIMARY KEY (tipo, chiave)
) WITHOUT ROWID;

-- I recenti si leggono dal più nuovo, e se ne tengono pochi.
CREATE INDEX idx_contesti_ascoltati_ultimo ON contesti_ascoltati(ultimo_ms);

CREATE TRIGGER contesti_della_playlist_tolta AFTER DELETE ON playlists
BEGIN
  DELETE FROM contesti_ascoltati
   WHERE tipo = 'playlist' AND chiave = CAST(OLD.id AS TEXT);
END;
