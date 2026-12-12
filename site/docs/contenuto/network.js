/* Capitolo 8 — la rete: il client HTTP, la cadenza e la cache, i flussi posizionabili, OAuth e il portachiavi. */
(window.RYMEMBRA_DOCS = window.RYMEMBRA_DOCS || []).push({
  id: "network",
  title: "Network",
  lead: "One blocking HTTP client for every service, per-service pacing with a circuit breaker, seekable HTTP streams, and the OAuth pieces that do not depend on the provider. The LAN transport of «Listen together» is a separate crate, `rymembra-insieme`: see [Listen together](#together).",
  entries: [
    {
      id: "http",
      title: "The HTTP client",
      src: ["core/rymembra-net/src/http.rs", "core/rymembra-net/src/http/richieste.rs", "core/rymembra-net/src/immagine.rs", "core/rymembra-net/src/lib.rs"],
      body: [
        "`rymembra_net::Rete` wraps a `ureq` 3 agent (cheap to clone; clones share the connection pool). It sees only the error catalog — never the database — which is what makes «a lock held during a request» impossible to write.",
        {
          ul: [
            "**Status is not an error**: `http_status_as_error(false)` keeps 4xx/5xx bodies, because the body is the information (`invalid_grant` vs `invalid_client` from Google). `stato_a_errore` translates when the caller wants the default mapping (`net.http { status }`, `net.rateLimited`, …).",
            "**TLS** uses the operating system's trust store (`rustls-platform-verifier`), so a corporate proxy with a root installed in Windows works, and revoked roots go away with Windows updates. `https_only` everywhere.",
            "**User-Agent**: `Rymembra/<version> (+https://github.com/federicobaratti/rymembra)` — MusicBrainz policy asks for a contact. The update check is the exception and sends no Rymembra user agent ([Updates](#update)).",
            "**Body cap**: `TETTO_CORPO_DI_SERIE` = 10 MiB unless a client raises it (`con_tetto_corpo`). `preleva` takes its own cap from the caller — 4 GiB for a catalog track, 512 MiB for the Android update, 8 MiB for a cover read into memory — refuses a declared `Content-Length` above it before reading, and stops at the first block that would cross it, before writing it (`net.badSchema`, «la risposta supera il tetto di N MB»). Images are recognized by magic bytes (`immagine::tipo`), never by `Content-Type`.",
          ],
        },
        {
          table: {
            head: ["Constructor", "Timeouts", "Redirects", "Used by"],
            rows: [
              ["`Rete::nuova(service, t)`", "global `t`", "`Liberi(10)`", "metadata, catalogs, most clients"],
              ["`Rete::per_prelievo`", "DNS 10 s, connect 15 s, headers 30 s, body 30 min", "default", "downloads"],
              ["`Rete::per_flusso`", "as above, body 90 s", "none until a gate is given", "`FlussoHttp`"],
              ["`Rete::verso(service, t, url)`", "global `t`", "none", "language models: plain `http` allowed only to `127.0.0.1`/`localhost`"],
            ],
          },
        },
        { h: "Redirect policy" },
        "`ureq`'s own redirects are disabled; each client declares `Rimandi`: `Nessuno` (a 3xx is a response — for every request that carries a secret or a body: OAuth, scrobbling, language models), `Liberi(n)` (followed by `ureq`, `Authorization` stripped), or `Sorvegliati { quanti, cancello }` — followed by hand, GET only, each hop approved by a `Cancello` (`Arc<dyn Fn(&str) -> bool>`) supplied by the caller: Drive allows at most 2 hops to Google hosts, streams 5 hops within the same catalog. Redirect statuses are 301, 302, 303, 307, 308.",
        { h: "Retries" },
        "`ritenta` / `ritenta_finche` retry only errors whose catalog rule says so (`AppError::is_retryable`: network down, timeouts, 408, 429, 5xx), backing off from 1 s and doubling up to `ATTESA_MASSIMA` = 30 s, honoring `Retry-After` and `X-RateLimit-Reset-In` — on a 429 (`net.rateLimited`) and on a 503 that sends it (`net.unavailable`; a 503 without it stays `net.http`). A wait asked for that is longer than `ATTESA_MASSIMA` is not retried early: the error goes back at once with its time, for the account thread or the scan to wait out. A certificate the system does not recognize is `net.untrustedCertificate`, never accepted; a read that breaks in the middle of a stream is translated like any transport error (`net.timeout` for the deadline). A 400 or 401 is never retried. `preleva` streams a body to a file in 64 KiB blocks with a cancel check; `flusso` streams a POST response (SSE); `intervallo_finche` fetches a byte range with 3 attempts inside a 45 s budget, checking cancellation every 50 ms, and refuses a `206` whose `Content-Range` starts elsewhere (`download.badResponse`); `intervallo_tradotto` is the same with the error status translated by the caller, with the start of the body (Google Drive's `403` reasons); `di_fila` reads a whole `GET` in order, for a server that ignores `Range`. A client built `con_permesso_in_casa` lets `Authorization` and `Cookie` follow a supervised redirect while it stays on the same origin; by default they stay at the first hop.",
      ],
      see: ["rate-limits", "http-streams", "oauth"],
    },
    {
      id: "rate-limits",
      title: "Pacing, circuit breaker and response cache",
      src: ["core/rymembra-meta/src/cadenza.rs", "core/rymembra-meta/src/deposito.rs", "core/rymembra-meta/src/lib.rs", "core/rymembra-app/src/enrich.rs"],
      body: [
        "Retrying after a 503 is a second request that arrives too early. `rymembra_meta::Cadenza` is a gate **before** each request: one per service, it reserves the next slot under a short lock and sleeps outside it.",
        {
          table: {
            head: ["Service", "Minimum spacing"],
            rows: [
              ["MusicBrainz", "`RITMO_MUSICBRAINZ` = 1,100 ms (their limit is 1 req/s per IP)"],
              ["Cover Art Archive", "250 ms"],
              ["iTunes Search (off by default)", "`RITMO_ITUNES` = 3,100 ms (Apple documents about 20 a minute)"],
              ["Deezer (off by default)", "220 ms"],
              ["LRCLIB", "250 ms"],
              ["ListenBrainz Labs", "1,000 ms"],
            ],
          },
        },
        "**Circuit breaker**: after `GUASTI_PER_APRIRE` = 3 consecutive transport failures the service is considered down for `RAFFREDDAMENTO` = 5 min and calls fail at once with `net.circuitOpen`; a 404 counts as success. There is no half-open state: services are queried in bursts, and the next burst after the cooldown is the probe. Without it, an enrichment pass on an offline laptop would wait through 120 twenty-second timeouts.",
        "**Cache**: `Fornitori` remembers answers through the `Deposito` trait, implemented in `rymembra-app` by `DepositoSqlite` over the `enrich_cache` table on a secondary connection. Expired rows are deleted on open and every 64 writes, and the bodies are capped at `TETTO_DEPOSITO_BYTE` = 32 MiB: past it, the entries that expire first go. The key of an iTunes or Deezer search is the term exactly as it goes into the URL (lower case, spaces collapsed), so «Song (Live)» and «Song» are two questions. Lifetimes: search 7 days, release 30 days, «not found» 3 days, affinity 90 days, affinity «not found» 30 days. `json()` distinguishes `Ok(None)` («they don't have it», cacheable) from `Err` («unknown», not cached).",
      ],
      see: ["http", "enrich", "lyrics"],
    },
    {
      id: "http-streams",
      title: "Seekable HTTP streams",
      src: ["core/rymembra-net/src/flusso.rs", "core/rymembra-net/src/flusso/deposito.rs", "core/rymembra-net/src/flusso/politica.rs", "core/rymembra-net/src/flusso/misure.rs", "core/rymembra-net/src/http/richieste.rs", "apps/desktop/src-tauri/src/riproduzione/flusso.rs"],
      body: [
        "`FlussoHttp` is a `Read + Seek + Send + Sync` over ranged requests, so the decoder can probe the head, look at the end, return to the first frame and seek — without any file on disk. It is a cursor over a store (`Deposito`): `read` takes what is there and waits for what is not, `seek` moves a number and never touches the network. The bytes are fetched by carrier threads (`flusso-portatore`, one per request) that hand them over **while they arrive** (`Sorgente::pezzo_a_tratti`), so the first kilobyte of an answer is used without waiting for the last.",
        "How much to keep is a `Politica` given at construction, and it is the only difference between sources:",
        {
          ul: [
            "**Catalogs** (`Politica::catalogo`, what `FlussoHttp::nuovo` and `da` use): one request in flight and at most two windows in memory, `FINESTRA` = 256 KiB doubling on sequential reads up to `FINESTRA_MASSIMA` = 2 MiB; what has been played is overwritten. Jamendo's terms forbid caching (`TERMS.md` § 2), and the test `un_catalogo_non_tiene_mai_piu_di_due_finestre` fails if the bytes held or the requests in flight ever exceed that, seeks included.",
            "**The listener's own files** (`Politica::ampia`, through `FlussoHttp::da_con`) — another device, a cloud folder: several requests in flight, the head of the file kept, and seconds of music ahead of the cursor within a maximum and a byte budget chosen by whoever opens the track (see [Playing from the network](#streaming)).",
            "`pianifica` decides after every read, arrival and finished request, always in this order: is the byte the reader wants now here or on its way? If not it is asked for at once and the requests that no longer serve are abandoned — that is a seek, or the opening. Then: is there enough ahead? If not, and there is room among the requests in flight and in the budget, one more piece is asked for.",
            "While the decoder is **searching** for a point (the engine raises a flag around its seek) reads are small probes — `SONDA` = 16 KiB, with `INTORNO` = 128 KiB kept around recent ones — and nothing is read ahead until the reads become sequential again: a bisection must not download a window per step.",
            "A read-ahead request that fails is retried after a pause that doubles from 1 s to 16 s; the failure reaches the decoder only when the missing byte is the one needed now. The constructor makes one request immediately to learn the total length (`Content-Range`) and remembers the node a redirect led to (`DaRete`), saving ≈ 900 ms per request on the Internet Archive.",
            "`ascolta_annullo` takes the engine's cancel flag, so a new command interrupts a read waiting on the network; dropping the stream closes the store and abandons what is in flight, without joining any thread.",
            "Each stream keeps its own counters (`flusso/misure.rs`: requests, bytes, time to first byte, the reader's waits, bytes ahead) — numbers only, which the app turns into one diary line per track.",
          ],
        },
        "`Rete::intervallo_verso` is the ranged request underneath, with the same retries and `Retry-After` as every other request; a `Consegna` either collects the body or passes it on in pieces, and a retry resumes from the byte already delivered instead of starting the range again.",
        "**Errors must look like the network.** Symphonia only sees `io::Error`s; `da_app` maps `net.offline` to OS error 1231, `net.timeout` to 121, everything else to 64 (`ERROR_NETNAME_DELETED`) — numbers `errors::rete::e_di_rete` recognizes — so a dropped stream becomes a retryable `playback.streamInterrupted` instead of «file damaged».",
      ],
      see: ["streaming", "http", "together"],
    },
    {
      id: "oauth",
      title: "OAuth and the keychain",
      src: ["core/rymembra-oauth/src/lib.rs", "core/rymembra-oauth/src/pkce.rs", "core/rymembra-oauth/src/loopback.rs", "core/rymembra-oauth/src/portachiavi.rs", "core/rymembra-oauth/src/scadenza.rs", "core/rymembra-cloud/src/oauth.rs", "core/rymembra-cloud/src/portachiavi.rs"],
      body: [
        "`rymembra-oauth` holds the parts of OAuth 2.0 that are the same for every provider, and no HTTP; provider details (endpoints, scopes, form fields) stay with the provider's crate. In `rymembra-cloud`, `oauth.rs` keeps them as a table, `Fornitore`, with four rows: Google for the backup (`drive.appdata`), Google for the Drive folders (`drive.readonly`), Microsoft (`/consumers`: personal accounts) and Dropbox. The client ID is never in the binary: it comes from the user's own app ([Cloud folders](#cloud-folders)).",
        {
          ul: [
            "**PKCE** (RFC 7636): verifier = base64url of 32 random bytes (43 characters), challenge S256; plus a random `state`.",
            "**Loopback** (`Attesa`): `Attesa::apri` binds `127.0.0.1:0` — a port chosen by the OS, not guessable, and never `0.0.0.0` (the LAN); Google's «Desktop app» clients accept any loopback port. `Attesa::apri_con` serves the two providers that do not follow those rules: Microsoft registers `http://localhost`, so the redirect names `localhost` (`Ospite::Localhost`) with an OS-chosen port, which Entra ignores for `localhost`; Dropbox compares the whole address, so the redirect is `http://127.0.0.1` on the first free one of `PORTE_DROPBOX` = 53682, 53683, 53684, the three addresses the user registers. The socket is always on `127.0.0.1`. Non-blocking accept polled every 100 ms; request line ≤ 8 KiB, ≤ 64 headers; a wrong `state` gets a 400 and the wait continues; cancellable; replies with a small localized page. Consent always happens in the **system browser**: a webview able to draw `accounts.google.com` would be a phishing surface.",
            "**Keychain** (`Portachiavi` trait): `DiSistema` uses `keyring` (Windows Credential Manager) under the service `io.github.federicobaratti.rymembra`; `InMemoria` for tests; `Guasto` when the keychain is unreachable. It **never falls back** to `settings`. Entries written by the previous version under its own service name are read as a fallback: the first read copies the value under the current name and, only if that succeeded, removes the old entry; disconnecting removes both, so a forgotten account does not come back.",
            "**Expiry**: tokens are refreshed `ANTICIPO` = 60 s before they expire.",
          ],
        },
        "Never written into an error (and therefore never into the log): the code verifier, authorization codes, access and refresh tokens. Keys stored in the keychain include `google.refresh_token` (the backup), `nuvola.<account>.refresh` and `nuvola.<account>.password` (cloud accounts, WebDAV), `nuvola.app.<app>.segreto` (the client secret of a Google app the user registered; `google.client_secret` is the 3.1 entry, still read for the app migration 037 carried over until the secret is typed again), `lastfm.api_key`, `lastfm.segreto`, `lastfm.sessione`, `listenbrainz.token`, the per-profile language-model keys, and `insieme.chiave.<device id>`, the private key with which this PC identifies itself to the PCs it is paired with.",
      ],
      see: ["cloud", "cloud-folders", "scrobbling", "models"],
    },
  ],
});
