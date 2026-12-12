/* Capitolo 6 — suonare: il lettore nell'app, la coda, gli ascolti, l'autoplay, la settimana, i flussi, il timer, Windows. */
(window.RYMEMBRA_DOCS = window.RYMEMBRA_DOCS || []).push({
  id: "playing",
  title: "Playing music",
  lead: "How the desktop app drives the engine: the player state and its threads, the queue, what counts as a listen, what plays when the queue ends, streams, the sleep timer and the Windows media controls.",
  entries: [
    {
      id: "player",
      title: "The player in the desktop app",
      src: ["apps/desktop/src-tauri/src/riproduzione/mod.rs", "apps/desktop/src-tauri/src/riproduzione/seguito.rs", "apps/desktop/src-tauri/src/riproduzione/fili.rs", "core/rymembra-app/src/playback.rs", "core/rymembra-app/src/playback/sorgente.rs", "apps/desktop/src/riproduzione.ts"],
      body: [
        "`riproduzione` introduces three parties that do not know each other: the queue (`rymembra_domain::queue`, pure), the engine (`rymembra-play`, no library) and the database (`rymembra_app::playback`). `StatoLettore` holds the `Lettore` behind its own mutex — engine handle, queue, `ListenTracker`, volume, EQ, normalization, autoplay, crossfade, latency, the prepared track (`in_canna`), the «Listen together» session if there is one (`sessione`), and three things about gestures that arrive while a track opens (`pausa_chiesta`, `puntina_a_vuoto`, `annuncio_atteso`, below) — plus atomics outside it for things read without the lock (spectrum on/off, sleep timer, resume point, save flags, «opening» guard).",
        "Lock order: **player, then library, never the reverse**; and no lock is held while waiting for a disk or the network.",
        { h: "Opening a track" },
        {
          ol: [
            "`brano_di` reads the row under the library lock (`playback::scheda_da_suonare`, which also picks the gain level from the queue neighbors) and releases it.",
            "On a deadline thread (`rymembra-scadenza-apertura-brano`) it opens the bytes: a file through `MusicFiles`, or an HTTP stream for catalog rows — see [Streaming](#streaming) — then probes the codec (`BranoAperto::apri`). Deadline: `APERTURA_BRANO` = 5 s, or `APERTURA_FLUSSO` = 15 s for streams and for paths that may be on the network.",
            "Back under the player lock, if the queue and output format did not change meanwhile, **one** engine command opens the track at its point: `apri_fermo(brano, da_ms)` if it should stay paused, otherwise `insieme::parti`, which is `suona_da` (or, while hosting a session, `apri_fermo` plus a start scheduled for everyone — [sync](#together-sync)). The state goes out at once with the requested position (`manda_stato_con_posizione`), because the engine reports zero until the decoder has seeked. `Aprendo` deduplicates concurrent opens of the same track and is released at that hand-off; `avvia_corrente` tries twice.",
          ],
        },
        "An open from a network share can take seconds, and the title changes at the click. What is pressed meanwhile is kept for the track that is opening: the latest pause or resume wins (`pausa_chiesta`, a gesture counter plus whether it was a pause; whoever decides to start a track reads the counter once, in the same lock that decides, and carries it to the delivery — `avvia_corrente(…, gesti_prima)` — so a pause pressed while the library or the file is slow is never read as already counted; the media keys' turn between pauses and resumes ends when the resume has counted itself, not when it has finished opening), and a seek — `vai_a` decides «opening» from the `aprendo` slot, not from the engine, which still holds the old track for a few ms — goes to `puntina_a_vuoto` and becomes that track's starting point. In a session this used to lose six seeks out of ten made right after a voice chosen from the queue.",
        "A network failure (`fs.networkUnavailable`, `playback.streamInterrupted`) **stops** with a retryable `riproduzione:errore` and keeps the position, so «Retry» (`riprova_corrente`) resumes at the same millisecond; other failures skip to the next track. A stream's read errors reach the decoder as the numbers 64, 121 and 1231 (`rete::NUMERI_DEI_FLUSSI`), which count as network errors on every platform, the phone included. The listen in progress is paused, not closed, and «Retry» (or play) continues it, so a long track is counted once. A cloud track interrupted mid-way says the track comes from the network, as a catalog stream does, not that a network folder is down. On a member of a session «Retry» only reopens that PC's own output, if it was lost: a play would be sent to the host and resume everybody, and the regulator already reopens the host's track whenever the member has nothing playing.",
        { h: "Events and the ordered thread" },
        "Engine announcements arrive on `rymembra-eventi` and are handled by `su_evento` (ignored if the engine was replaced or a newer command superseded them). `iniziato` closes the previous listen, advances the queue if the engine already moved to the prepared track (`dopo_l_annuncio`: the start of the track handed to the engine on purpose, `annuncio_atteso`, never moves it — when that start is announced late, after a programmed start in a session or on a Bluetooth output, a second choice may already have moved the queue, and reading it as gapless would step one voice past that choice), starts a new `ListenTracker`, sends «now playing» to scrobbling and preloads the next lyrics on their own threads. All slow follow-up — composing `StatoRiproduzione`, updating SMTC, tray and taskbar buttons — is snapshotted under the lock and executed **in order** on `rymembra-seguito`, so the window sees states in the order they happened and nobody waits. The database writes born under the lock — the finished listen (with the scrobble queue), the resume mark set to zero, the position saved on exit — go, in the same order, to a thread of their own, `rymembra-scritture` (`da_scrivere`): a write waits for the library as long as it takes, and the next track's state no longer waits behind it. The snapshot records how many writes were queued, and `pubblica` waits for them only within `ATTESA_SCHEDA` (1 s), so the history still finds the previous listen written in the normal case.",
        {
          table: {
            head: ["Event", "Payload", "Cadence"],
            rows: [
              ["`riproduzione:stato`", "`StatoRiproduzione`: track summary, paused, position, duration, shuffle, repeat, volume, mute, the queue's version and — only when it changed since the last event sent — its ids (`riproduzione_coda` gives the pair to a window that missed one), queue index, EQ, normalization name, sleep timer, autoplay, crossfade, latency, output, format, the session (`insieme`)", "on change"],
              ["`riproduzione:tempo`", "`{ posizione_ms, durata_ms, in_pausa, in_attesa }`", "every 250 ms while playing"],
              ["`riproduzione:audio`", "device lost / decoder stalled", "once per failure"],
              ["`riproduzione:errore`", "`ErroreIpc`", "on failure"],
              ["`riproduzione:dispositivi`, `:volume`, `:eq`, `:spettro`", "device list, volume, EQ, bands", "on change / 33 ms"],
            ],
          },
        },
        "The clock thread `rymembra-orologio` (250 ms) also saves what is dirty (queue, volume, EQ; 2 s lock budget — on exit `salva_uscendo` makes the last pass, 400 ms per lock wait), detects device loss, fires the sleep timer, saves the resume position every 20 beats (5 s) in `player.position`, and sets `in_attesa` after two «dry» beats in which a stream did not advance — the window then says «Waiting for data…». The window interpolates the playhead between beats ([Frontend](#frontend)).",
        "At startup the output device opens off the UI thread (`apri_il_primo_motore`, on `rymembra-audio-avvio`), after the library: the player is `playback.engineOpening` until then, and the never-opened-engine path of `riapri_davvero` builds it complete with yesterday's queue and position (`leggi_il_salvato`, `rimetti_il_salvato`, the same functions as `riprendi_coda`), without playing, and sends the first state to the window, SMTC, tray and taskbar.",
      ],
      see: ["queue", "engine", "output", "listens", "together"],
    },
    {
      id: "queue",
      title: "The queue",
      src: ["core/rymembra-domain/src/queue.rs", "apps/desktop/src-tauri/src/riproduzione/coda.rs", "core/rymembra-app/src/playback.rs", "apps/desktop/src/Coda.tsx"],
      body: [
        "`Queue` keeps `tracks: Vec<i64>` in insertion order and never reorders it; shuffle permutes a separate `order` vector. Turning shuffle off returns to the identity permutation, and the queue panel does not change under your fingers. Shuffling is Fisher–Yates with a SplitMix64 seed passed by the caller (the domain has no randomness), with the current track moved first.",
        {
          ul: [
            "`RepeatMode` cycles off → all → one. `advance(manual)`: «repeat one» restarts only at the natural end, not when Next is pressed.",
            "`previous(position)` restarts the track when position ≥ `RIAVVIO_SOTTO_MS` = 3 s, otherwise goes back (wrapping with repeat-all).",
            "`remove_tracks` keeps the current track consistent; `snapshot`/`restore` validate the permutation and rebuild it if a saved one is invalid.",
          ],
        },
        "Commands: `suona` (replace and play), `coda_accoda` (append), `coda_dopo` (play next), `coda_vai`, `coda_togli`, `coda_riordina`, `coda_svuota`, `ripeti`, `mescola`, `brani_per_id` (rows for the panel; the state carries ids only), `coda_prepara` (fill without playing, used by the tour). Replacing a queue of at least `SOGLIA_DI_UNA_SESSIONE` = 25 tracks (or a curated/emptied one) keeps the old queue and emits `coda:sostituita`, so `coda_ripristina` can undo it.",
        { h: "Two parts, like the streaming apps (3.3.1)" },
        "Each track carries an `Origine`, aligned with `tracks`: `Contesto` (what was started), `Utente` (added with «Add to queue» or «Play next»), `Consigliata` (Smart Shuffle) and `Autoplay`. The invariant: the pending `Utente` tracks are contiguous right after the current one, and the current one is never `Utente` (`consuma_il_corrente`) — it becomes context once it plays. `accoda` appends at the end of that block, `metti_dopo` at its head; after every move `ricompatta` puts it back, and a drag that crosses a section relabels the track. `play_tracks` keeps the pending user block and drops suggestions and autoplay; shuffle mixes only what follows the block. «Listen together» and the late successor use the flat `enqueue`/`play_next`. A test runs 40 seeds × 250 random gestures against the invariants.",
        "Smart Shuffle (`accendi_smart`) inserts one `Consigliata` every `CONSIGLIATI_OGNI` = 3 tracks after the user block, at most `autoplay::RADIO` = 30, chosen by `autoplay::radio` seeded by the current track — in three steps: snapshot under the lock, choice outside it, applied only if the current track did not change. The shuffle button cycles off → shuffle → smart → off; not during a session. Turning shuffle off removes the pending suggestions.",
        "The panel's headings come from `StatoRiproduzione.parti` — positions, not one origin per track, because the queue itself travels only when it changes — and from `ContestoCoda { tipo, chiave, nome }` («Next from: …»), stored in `player.queue.context` and set by `contesto_ascoltato` only if no newer gesture replaced the queue (`numero_del_contesto`). Both are machine-local.",
        "The queue is persisted as JSON in `player.queue` (ids, order, index, shuffle, repeat, and since 3.3.1 the optional `origini` — one letter per track, absent when all context — and `smart`; older builds ignore them, and a length mismatch reads as all context). Saving only sets a flag; the clock thread writes it within 250 ms. It does not travel in a profile: ids name rows of this library.",
      ],
      see: ["player", "autoplay", "together"],
    },
    {
      id: "listens",
      title: "What counts as a listen",
      src: ["core/rymembra-domain/src/listen.rs", "core/rymembra-app/src/playback.rs", "core/rymembra-app/src/sincronia.rs", "core/rymembra-app/src/scrobble.rs"],
      body: [
        "One rule, used for the play count, the history, the weekly collections and scrobbling: `counts_as_play(listened, duration)` —",
        {
          ul: [
            "duration unknown (0): counts at ≥ 4 min (`SOGLIA_ASSOLUTA_MS`);",
            "duration < 30 s (`DURATA_MINIMA_MS`): never;",
            "otherwise: ≥ 4 min **or** at least half the duration (`listened × 2 ≥ duration`).",
          ],
        },
        "`ListenTracker` (`begin`, `pause`, `resume`, `finish`) accumulates only time actually played; a clock going backwards adds nothing. A device change pauses the tracker instead of discarding it, so switching to headphones mid-song keeps the listen.",
        { h: "Recording" },
        "`playback::record_play(conn, &Listen, device)` writes nothing if the listen does not count. Otherwise, in one Immediate transaction: `last_played_at` and `stats_updated_at` = the **start** time; `sincronia::conta_ascolto` increments this device's counter in `sync_ascolti` and sets `play_count` to the sum over devices on every row with the same `track_key`; a `play_history` row (unique on `(track_id, played_at)`, so re-imports cannot double it). Only then are scrobbles queued for each enabled service ([Scrobbling](#scrobbling)).",
      ],
      see: ["sync", "scrobbling", "together"],
    },
    {
      id: "autoplay",
      title: "When the queue ends",
      src: ["core/rymembra-app/src/autoplay.rs", "core/rymembra-domain/src/affinita.rs", "core/rymembra-app/src/vicinanza.rs", "core/rymembra-app/src/sonora.rs", "core/rymembra-meta/src/listenbrainz.rs"],
      body: [
        "With `player.autoplay` on (and repeat off), `autoplay::prossimo` picks the next track when the queue runs out. It runs on the preparer thread while the last track still plays, so it **never** asks the network: everything it needs is already in the database.",
        { h: "The cascade" },
        {
          ol: [
            "the rest of the album being played — never reordered;",
            "another album by the same artist;",
            "the same genre, not played in the last 30 days;",
            "a liked track never played;",
            "any track.",
          ],
        },
        "From rung 2 down, up to 200 candidates are **re-ranked** by affinity; the first rung that yields something wins. The reason (`Motivo`: album, artist, genre, liked, random, sound, listens, taste, long-unplayed) crosses IPC as a code and the queue shows it.",
        { h: "Affinity" },
        "`rymembra_domain::affinita::punteggio` combines three layers with default weights sound 0.40, neighbors 0.25, taste 0.35, minus a repetition penalty 0.50:",
        {
          ul: [
            "**Sound** — distance between 47-number fingerprints, normalized by the library's own scale (needs at least `MINIMO_BRANI` = 50 measured tracks).",
            "**Neighbors** — `brano_vicino`, filled by the enrichment thread from ListenBrainz Labs «similar recordings/artists», with their own switch (`enrich.vicini`; never touched, it follows `enrich.auto`) and also on passes with no album to enrich (25 MBIDs per request, at most 20 kept per track, artist-level neighbors ×0.7, refreshed every 90 days); only neighbors already in your library are stored.",
            "**Taste** — play count and likes with a half-life of 180 days; **repetition** — a penalty with a 7-day half-life, so something heard an hour ago cannot win.",
          ],
        },
        "A missing layer redistributes its weight instead of counting as zero; with no layer at all the cascade order stands. Thresholds for naming a reason: sound ≥ 0.68, listens ≥ 0.5, taste ≥ 0.6, «long unplayed» = 180 days.",
        { h: "Radio" },
        "`radio` seeds a queue of `RADIO` = 30 tracks similar to one track, with at most `TETTO_ARTISTA` = 3 in a row by the same artist; when they end, autoplay continues as usual.",
      ],
      see: ["analysis", "weekly", "queue"],
    },
    {
      id: "weekly",
      title: "The Monday collections",
      src: ["core/rymembra-domain/src/settimana.rs", "core/rymembra-app/src/settimana.rs", "apps/desktop/src/schermate/Home.tsx"],
      body: [
        "Every week Home offers up to four collections of `QUANTI` = 20 tracks (at least `MINIMO` = 8), generated locally and frozen for seven days: one «rediscovered» and up to `ANCORA` = 3 «more like this».",
        {
          ul: [
            "**Rediscovered** (`ripescati`): score = affection × oblivion. Oblivion grows from 60 to 365 days since the last play; affection is full at 6 plays, a heart adds one third.",
            "**More like this** (`ancora`): deterministic «seed and grow» clustering on fingerprints over up to 2,000 candidates — fixed-size groups, next seed = the farthest point — named after the most frequent genre or artist when it covers at least half the group (`MAGGIORANZA` = 0.5), otherwise «Mix N».",
            "The week starts at local Monday midnight (`lunedi(now, utc_offset)`); 4 weeks are kept. «Rediscovered» excludes every track shown in the kept weeks, «more like this» the tracks of last week; weeks dated after the one being generated (a clock that was set ahead) are pruned and never count.",
          ],
        },
        "Generated once, in one transaction, and recorded in `settimana.ultimo_lunedi`: recomputing mid-week would change the collections as soon as you played them. A week that came out **empty** records its material in `settimana.vuota` (is there a fingerprint scale, how many rediscovery candidates) and is generated again when the scale arrives or the candidates grow — an imported listening history, a finished analysis. Home asks again at local Monday midnight, when the window becomes visible and after a scan, and does not latch an empty week. Commands `settimana` and `settimana_apri` (marks a collection as opened, so Home stops announcing it).",
      ],
      see: ["autoplay", "analysis"],
    },
    {
      id: "streaming",
      title: "Playing from the network",
      src: ["apps/desktop/src-tauri/src/riproduzione/flusso.rs", "apps/desktop/src-tauri/src/riproduzione/tampone.rs", "apps/desktop/src-tauri/src/riproduzione/misure.rs", "core/rymembra-net/src/flusso.rs", "core/rymembra-net/src/flusso/deposito.rs", "core/rymembra-net/src/flusso/politica.rs", "core/rymembra-play/src/decodifica/demultiplatore.rs", "core/rymembra-catalogo/src/riferimento.rs", "core/rymembra-catalogo/src/archivio_org.rs", "core/rymembra-catalogo/src/audius.rs", "core/rymembra-app/src/catalogo.rs"],
      body: [
        "A catalog row (`path IS NULL`, see [Explore](#explore)) plays without ever being written to disk.",
        {
          ol: [
            "`riferimento_di` accepts only `https` URLs whose `rymembra_catalogo::riconosci` source equals the row's declared source (Audius paths must start with `/v1/tracks/`).",
            "`apri_flusso`: for the Internet Archive, `da_ascoltare` swaps a FLAC for its MP3 sibling (cached per session); for Audius, `prepara` picks a content node (one per session, re-picked once on failure). Jamendo only with the `jamendo` feature.",
            "`FlussoHttp` (in `rymembra-net`) is a `Read + Seek` over ranged requests with no disk cache. For a catalog it keeps **one** request in flight and at most two windows in memory — `FINESTRA` = 256 KiB, doubling on sequential reads up to 2 MiB — whatever the buffer setting below says; the bytes are used while they arrive. The first request learns the total length (needed to seek) and the node a redirect pointed to, which is then reused.",
          ],
        },
        "**Redirects** go through a gate (`cancello_di`): at most `RIMANDI_FLUSSO` = 5, `https` only, and the target host must still be recognized by `riconosci` for the same catalog (so `archive.org/download/…` → `ia800305.us.archive.org` passes, `evilarchive.org` does not). Audius nodes cannot be allow-listed, so a redirect must at least go to a **public DNS name** — never an IP literal, `localhost` or a home-network suffix.",
        "**Seeking** in a stream uses symphonia's coarse mode and `riallinea_segno` corrects the shown position from the first decoded block. An MP3 without a seek table must be scanned, i.e. downloaded up to the target; while that lasts the scrubber says so. A seek or a new command raises the cancel flag of the read in progress, so it stops waiting for the network (`internal.aborted`, silent). Network errors are mapped to raw Windows codes 64/121/1231 so the decoder classifies them as network failures and playback stops with «Retry».",
        { h: "Your own tracks: the buffer" },
        "A row of another device, a voice of «Listen together» over the internet and a cloud track go through the same reader with a wide policy (`tampone::politica`). The head of the file is kept, so going back to the start asks nothing; several requests fly together — two towards a device or a cloud service, one for «Listen together» and for a WebDAV server that serves one read at a time; and ahead of the playhead it keeps **seconds of music** instead of windows: 10 s to begin with, three times the longest stall seen on the line, and the whole maximum when the line carries less than twice the track's bitrate. A seek inside what is in memory asks the network nothing.",
        "*Settings › Playback › Buffer for network tracks* has two controls, stored as `player.tampone_rete`: «Automatic» (on by default; off, the maximum is always kept) and the maximum — 30 seconds, 1, 2 or 5 minutes, 1 minute by default, clamped to 10 s–10 min on read. The key is **not** in the profile: it describes this machine's line, not a taste. It applies from the next track opened. A memory cap that is not a setting always wins: 48 MiB per track on a computer, 16 MiB on a phone (`TETTO_COMPUTER`, `TETTO_TELEFONO`). It is memory only and is freed when the track closes; nothing is written to disk (the cloud cache is a separate thing, see [Folders in the cloud](#cloud-folders)).",
        "The track prepared ahead for gapless reads only its head until it plays (`LETTI_PER_ANTICIPARE` = 256 KiB read before any read-ahead), and the preparer opens it only once the playing network track has its buffer, or is paused, or is 30 s from its end (`VICINO_ALLA_FINE_MS`) — and, only for a track whose duration is unknown, after waiting 20 s (`ATTESA_DEL_COMODO`, in `aspetta_che_il_corrente_sia_comodo`): one more request on a thin line was enough to starve the track that had just started.",
        { h: "Picking up after a network gap (3.3.1)" },
        "When a playing track of another device stops with `fs.networkUnavailable`, `riapertura::riprendi_da_sola` starts one thread (`rymembra-ripresa`) that calls `riprova_corrente_ora` after 2, 4, 8 and 16 s, then every 30 s, for `RIPRESA_DA_SOLA` = 10 min, and at once when Android reports a network change (`lontano::cambio_di_rete` → `sveglia_la_ripresa`). It stops on a pause or play gesture, another track, a session, or when the engine plays. Meanwhile `StatoRiproduzione.in_attesa_della_rete` makes the Android session say `STATE_BUFFERING` with play-when-ready, so the foreground service and audio focus stay. A failed start is not retried. Diary: `[riproduzione] ripresa da sola tentativi=N` or `lasciata tentativi=N`.",
        "On the phone, a pause caused by headphones or a car disconnecting (`ACTION_AUDIO_BECOMING_NOISY`) leaves a mark in memory (`Ripartenza`), and an `AudioDeviceCallback` — no Bluetooth permission — watches the outputs while the mark lives: an external output that comes back within 10 min resumes by itself (not in the Play build, rule `MA-1`, `BuildConfig.PARTENZA_CON_AUTO`), within an hour it posts «Resume on <name>», which resumes with a tap. Any playback clears the mark. Only while the process is alive.",
        { h: "Commands never wait for the network" },
        "The engine's thread decodes **and** executes commands, so a read waiting for the network used to hold back volume, pause and seek for as long as it lasted. A stream that declares `Flusso::in_rete()` now has its demultiplexer on a thread of its own (`rymembra-demux`): it reads packets into a short queue (8 packets or 32 KiB) and the engine's thread takes what is there. An empty queue means «not yet», not «finished»: the track is *hungry* (`affamato`), the scrubber says «Waiting for data…», and commands go on being executed. A seek is a request to that thread carrying a turn number: a later seek replaces it and the answer to an older one is dropped; the ring is emptied when the seek starts and the position is marked when it lands. A crossfade waits for the entering track's first block instead of fading into silence. And a network track counts as started — the turn is counted and the pause in course lifted (`svolta_sospesa`) — only when its first block is in hand, or when the seek it was started with has landed: counted at once, the callback played an empty ring for the tens of milliseconds the first packet takes to arrive, and the track looked started before its first sample. Local files keep the demultiplexer on the engine's thread, exactly as before.",
        { h: "What the diary says" },
        "One line when a network track ends — `[flusso] brano in rete finito:` with the kind of path, the route (direct or relay) and its round trip, requests made, left and failed, bytes, time to first byte, how often and how long the reader waited, the smallest buffer seen, samples played as silence and the longest delay of a command — and, at most 8 per track, `la musica aspetta i dati`, `la musica riprende` and `la strada è cambiata`. The device that serves writes `[lontano] un pezzo servito lentamente` (a read that took 250 ms or more, at most one line every 30 s), and a «Listen together» stream over the internet writes how long it took to open. The time played and the samples played as silence are counted across an output change, which replaces the engine and used to bring both back to zero; a track that a copy on this device replaces after its network copy opened no longer inherits that copy's requests and bytes (`misure::motore_rifatto`, `misure::si_riapre`). For the light version, the device that listens writes `[lontano] versione leggera: si chiede` or `non si chiede` with its four reasons (heavy, relay, metered, original quality always) and then what arrived; the device that serves writes, once per opening, whether it sends the copy or the original and why (`motivo=non_un_file`, `durata`, `cartella`, `non_riuscita`, `non_partita`, `non_pronta`, `illeggibile`). When a track has both a copy here and a better one on another device, `[lontano] copia di qui e in rete:` says which one plays and, for the copy here, whether it is because of the relay or of a metered network. Numbers and codes only: no address, no device key, nothing about what is playing.",
      ],
      see: ["http-streams", "catalogs", "devices", "cloud-folders", "player"],
    },
    {
      id: "sleep",
      title: "Sleep timer",
      src: ["apps/desktop/src-tauri/src/riproduzione/fili.rs", "core/rymembra-play/src/motore.rs", "core/rymembra-play/src/motore/maniglia.rs", "core/rymembra-play/src/motore/comandi.rs"],
      body: [
        "`spegnimento(minuti)`: 0 switches off, `FINE_DEL_BRANO` (−1) stops at the end of the current track, any positive value is minutes from now, clamped to 1…1,440 (24 h). Minutes rather than a timestamp, so the window's and the core's clocks never have to agree.",
        "When the timer is due, the clock thread asks the engine to fade (`Motore::sfuma`) over `SFUMATURA_SPEGNIMENTO` = 6 s — linear in dB down to −60 dB (`SFUMATURA_DB`) — and then pauses, checking again 500 ms after the fade should have ended. The position is kept, so resuming continues from there. «End of track» simply does not prepare a next track. The timer is not saved and does not travel in a profile: it is tonight's decision. The remaining time is part of `StatoRiproduzione` (`spegnimento_ms`, `0` meaning «end of track»).",
        "On the phone the timer is also in the ⋮ menu of Now Playing, as a sheet: 5, 10, 15, 30, 45 or 60 minutes (`DURATE_FOGLIO`) or the end of the track, with the time left in its title and «Turn off» while it runs. When a «Listen together» session does not allow the timer (`gestoPermesso`), the sheet has a single disabled entry that says why. Settings keep their shorter list.",
      ],
      see: ["crossfade", "player", "together"],
    },
    {
      id: "os-media",
      title: "Windows media controls and taskbar buttons",
      src: ["apps/desktop/src-tauri/src/media/mod.rs", "apps/desktop/src-tauri/src/media/smtc.rs", "apps/desktop/src-tauri/src/media/android.rs", "apps/desktop/src-tauri/src/barra.rs", "apps/desktop/rymembra-barra/src/lib.rs", "apps/desktop/rymembra-barra/src/finestra.rs", "apps/desktop/rymembra-barra/src/aspetto.rs", "apps/desktop/src-tauri/src/vassoio.rs"],
      body: [
        "**SMTC** (`media.rs`, through `souvlaki`): registering `SystemMediaTransportControls` gives the Windows 11 volume flyout card **and** routes media keys and Bluetooth headset buttons to Rymembra — no global shortcut is registered, so the keys are never stolen from other apps. It is updated from one place only, `manda_stato`, with the cover as a real `file://` path. Presses go to two lazily started threads: `rymembra-tasti` runs them in order, `rymembra-tasti-pausa` runs a pause — and a toggle while playing — at once, so it never waits behind a «next» that is still opening a track; a resume pressed before that pause and still queued is dropped. Every press runs inside `sorvegliato`, and with no thread a press is lost with a diary line instead of running on the system's thread. Seek steps are 5 s.",
        "**Taskbar thumbnail buttons** (previous, play/pause, next under the window preview) live in the crate `rymembra-barra`, one of the two crates with `unsafe` in Rymembra (the thumbnail buttons are in `finestra.rs`; the drive type, the background mode and the eject notification are in `unita.rs`, `sottofondo.rs` and `espulsione.rs`): `ITaskbarList3::ThumbBarAddButtons` plus a window subclass (`SetWindowSubclass`) that handles `TaskbarButtonCreated` (Explorer restarting recreates the buttons with the last remembered look), `THBN_CLICKED` and a private update message. Icons are drawn procedurally at the small-icon size (`glifi.rs`); button logic is pure (`aspetto.rs`). `Barra::mostra` can be called from any thread.",
        "The tray icon's transport items use the same `media::premi` path. All three surfaces get their first state from `primo_stato_fuori` at startup, and `media::stacca` / `vassoio::stacca` remove them on exit.",
        "On Android the session's «Next» is on when something comes next (`c_e_un_dopo`): a later track in the queue, repeat-all, or autoplay **in effect** (`StatoRiproduzione::continua_da_solo`: off during «Listen together» and with the «end of track» timer). On the last track with autoplay, «Next» asks `prossimo_ora`, which queues the autoplay track first if the preparer has not done it yet (`accoda_l_autoplay_se_serve`), so the skip always finds a track. The like button of the notification and of Android Auto is a «+» / check (`ICON_PLUS_CIRCLE_UNFILLED`, `ICON_CHECK_CIRCLE_FILLED`) that toggles the like: a notification cannot open «Saved in».",
        "**Widget, Quick Settings tile and app-icon shortcuts** (Android). The player widget (`WidgetLettore.kt`: cover, title, artist, previous / play-pause / next; a tap elsewhere opens Rymembra) is redrawn by the session on every card from Rust and by the core when it is ready — never on a timer — and only when what it shows changes. The Quick Settings tile (`RiquadroLettore.kt`) is play / pause with the track title underneath. Both follow the media-button rule, kept in one place (`RicevitoreTasti.puoPartireDaFuori`): resuming from outside the app needs the core **and** «Stay active in the background», pause and skip need the core; otherwise the tap opens Rymembra. The widget's buttons go to a receiver that is not exported (`TastiWidget`), so no other app can drive playback through them. Long-pressing the icon offers «Search» and the last playlist and artist played (`raccolta::per_le_scorciatoie`, rewritten by Rust only when they change). All three are dynamic shortcuts (`Scorciatoie.kt`): a shortcut declared in the manifest always starts with `FLAG_ACTIVITY_CLEAR_TASK`, which would destroy the running window; a dynamic one carries `SINGLE_TOP | CLEAR_TOP` and reaches `onNewIntent`. «Search» is published by the activity as soon as it starts; a tap opens the page through the gesture path (`Gesto::Apri`) and a pending slot the window takes when it is ready (`telefono_scorciatoia_in_attesa`); a pinned shortcut whose playlist is gone lands on Library.",
      ],
      see: ["background", "player", "together"],
    },
  ],
});
