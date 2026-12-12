//! Il catalogo: una riga per errore, e tutto ciò che lo riguarda su quella riga.
//!
//! La macro genera cinque cose da un'unica dichiarazione — il tipo con i
//! parametri, il tipo senza, l'elenco completo, i metadati e la mappa inversa
//! dai codici del vecchio albero. È l'unico modo per cui «aggiungere un errore»
//! non possa voler dire «e dimenticarne una delle cinque»: era esattamente così
//! che nascevano le chiavi i18n orfane.

/// Raggruppamento per area di responsabilità: guida il routing dei log e la UI.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Domain {
    /// Rete.
    Net,
    /// Database.
    Db,
    /// Filesystem.
    Fs,
    /// Riproduzione.
    Playback,
    /// Libreria e scansione.
    Library,
    /// Metadati e arricchimento.
    Metadata,
    /// Scaricamento.
    Download,
    /// L'archivio che Spotify manda per posta a chi lo chiede.
    Spotify,
    /// Lettura di un catalogo libero: **importare**, non prendere i byte.
    ///
    /// Separato da [`Self::Download`], che è la coda che preleva un file. Qui si
    /// legge un elenco, e i modi in cui quella lettura fallisce — «l'item non
    /// esiste», «la risposta è arrivata monca» — non somigliano a quelli di un
    /// trasferimento.
    Catalogo,
    /// Skin.
    Skin,
    /// «Ascolta insieme»: la sessione d'ascolto fra PC della stessa rete.
    ///
    /// Le frasi che rimediano — «controlla il firewall del PC che ospita»,
    /// «chiedi a chi ospita di invitarti di nuovo» — sono di questa sessione, e
    /// non somigliano a quelle del collegamento via internet ([`Self::Lontano`]).
    Insieme,
    /// Il collegamento via internet fra i propri dispositivi
    /// (`rymembra-lontano`): associazione col QR, «Sfoglia», i brani
    /// dell'altro.
    ///
    /// Non `Insieme`, benché i due si parlino: là si ascolta la stessa
    /// musica in una sessione, qui un dispositivo legge la libreria di un
    /// altro, e i rimedi — «apri Rymembra sul telefono», «rifai il QR» — sono
    /// altri.
    Lontano,
    /// Sincronizzazione con Drive.
    Sync,
    /// Le cartelle della libreria che stanno su un servizio cloud.
    ///
    /// Non `Sync`, benché Google Drive stia in tutti e due: là si parla del
    /// backup e della sincronia fra dispositivi, qui della musica letta da
    /// OneDrive, Drive, Dropbox, MEGA o WebDAV, e i rimedi — «ricollega
    /// OneDrive», «la quota di trasferimento di MEGA torna fra un'ora» — sono
    /// altri. Le frasi di `Sync` nominano Google e la sezione Backup.
    Cloud,
    /// Impostazioni e segreti.
    Settings,
    /// I modelli di linguaggio.
    ///
    /// Non `Net` e non `Settings`, benché passi da tutti e due: quel che va
    /// storto qui — una chiave rifiutata, un modello che non esiste, una
    /// risposta che non contiene quel che si era chiesto — si racconta a chi
    /// legge in un modo che non somiglia né a «la rete non c'è» né a «questa
    /// impostazione è illeggibile».
    Ia,
    /// Confine fra interfaccia e nucleo.
    Ipc,
    /// Guasti interni.
    Internal,
}

/// Quanto è grave.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Severity {
    /// Esito atteso, non un guasto — «nessun risultato», «annullato».
    Info,
    /// L'operazione è fallita ma l'app è integra. È il caso normale.
    Warning,
    /// Una funzionalità è compromessa finché non si interviene.
    Error,
    /// Lo stato del processo non è più affidabile.
    Fatal,
}

/// Come si decide se ritentare.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RetryRule {
    /// Sempre.
    Always,
    /// Mai.
    Never,
    /// Dipende dallo stato HTTP.
    HttpStatus,
}

/// Un 5xx, un 408 o un 429 valgono un altro tentativo; un 4xx «colpa nostra» no.
#[must_use]
pub(crate) const fn http_retryable(status: u16) -> bool {
    status == 408 || status == 429 || status >= 500
}

macro_rules! catalogo {
    ($(
        $(#[$meta:meta])*
        $variant:ident = $code:literal, $domain:ident, $severity:ident, $retry:ident, $legacy:expr
        $(, { $($field:ident : $ty:ty),* $(,)? })? ;
    )+) => {
        /// Cosa è andato storto, con i suoi parametri.
        ///
        /// I parametri sono nel tipo e non in una mappa: sono i dati che l'i18n
        /// interpola, e se un messaggio dice «manca yt-dlp» il nome del binario
        /// deve essere un valore, non una stringa concatenata che nessuna
        /// traduzione può riordinare.
        // I singoli campi non hanno una riga di documentazione propria, e non è
        // una dimenticanza: sono i parametri del codice, il loro significato sta
        // nella descrizione della variante, e centocinquanta commenti «il
        // percorso» sopra un campo che si chiama `path` sono rumore che rende
        // più difficile leggere il catalogo — cioè l'unica cosa che questo file
        // deve permettere di fare bene.
        //
        // Resta un `allow` e non diventa un `expect`: l'attributo esce
        // dall'espansione della macro una volta per ogni invocazione di
        // `catalogo!`, e un'espansione che non generasse nessun campo — o una
        // futura in cui i campi arrivassero già documentati — lascerebbe
        // l'aspettativa inevasa, cioè un `unfulfilled_lint_expectations` che
        // con `-D warnings` è un errore di compilazione.
        #[allow(missing_docs)]
        #[derive(Debug, Clone, PartialEq, Eq)]
        #[non_exhaustive]
        pub enum ErrorCode {
            $( $(#[$meta])* $variant $({ $($field: $ty),* })? , )+
        }

        /// Lo stesso catalogo senza parametri: serve a contare, aggregare i log
        /// e attraversare la mappa dei codici del vecchio albero.
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
        #[non_exhaustive]
        pub enum ErrorCodeKind {
            $( $(#[$meta])* $variant , )+
        }

        impl ErrorCode {
            /// Il codice senza i suoi parametri.
            #[must_use]
            pub const fn kind(&self) -> ErrorCodeKind {
                match self { $( Self::$variant { .. } => ErrorCodeKind::$variant, )+ }
            }
        }

        impl ErrorCodeKind {
            /// Ogni codice del catalogo, in ordine di dichiarazione.
            pub const ALL: &'static [Self] = &[ $( Self::$variant, )+ ];

            /// Il nome stabile, es. `net.offline`. Attraversa FFI e database.
            #[must_use]
            pub const fn code(self) -> &'static str {
                match self { $( Self::$variant => $code, )+ }
            }

            /// La chiave di traduzione, **derivata** dal codice.
            ///
            /// Derivata e non scritta a mano: è il meccanismo per cui non
            /// possono più esistere chiavi orfane.
            #[must_use]
            pub const fn i18n_key(self) -> &'static str {
                match self { $( Self::$variant => concat!("errors.", $code), )+ }
            }

            /// L'area di responsabilità.
            #[must_use]
            pub const fn domain(self) -> Domain {
                match self { $( Self::$variant => Domain::$domain, )+ }
            }

            /// La gravità.
            #[must_use]
            pub const fn severity(self) -> Severity {
                match self { $( Self::$variant => Severity::$severity, )+ }
            }

            /// Come si decide se ritentare.
            #[must_use]
            pub const fn retry_rule(self) -> RetryRule {
                match self { $( Self::$variant => RetryRule::$retry, )+ }
            }

            /// Il codice stringa che il vecchio albero mandava sul filo, dove
            /// esisteva. Le righe `downloads` già salvate lo contengono.
            #[must_use]
            pub const fn legacy_code(self) -> Option<&'static str> {
                match self { $( Self::$variant => $legacy, )+ }
            }
        }
    };
}

catalogo! {
    // ── net ─────────────────────────────────────────────────────────────────
    /// Nessuna connessione.
    NetOffline = "net.offline", Net, Warning, Always, None, { url: Option<String> };
    /// Il nome non si risolve: o non esiste, o il DNS non risponde.
    ///
    /// Distinto da [`ErrorCode::NetOffline`] perché il rimedio è un altro. «Non
    /// c'è rete» manda a guardare il cavo; qui la rete quasi sempre c'è, ed è
    /// l'indirizzo a essere scritto male — il caso normale di un endpoint
    /// personalizzato battuto a mano nelle impostazioni dei modelli.
    ///
    /// Prima cadeva in [`ErrorCode::NetBadSchema`], che è il ripiego di
    /// `Rete::trasporto` per «un guasto di trasporto che non è la rete giù»:
    /// gravità `Error`, non ritentabile, e la frase «la risposta del servizio
    /// non ha la forma attesa» per un servizio che non aveva risposto affatto.
    /// Ritentabile perché un DNS che non risponde è quasi sempre una cosa di
    /// pochi secondi.
    NetHostUnknown = "net.hostUnknown", Net, Warning, Always, None, { host: Option<String> };
    /// Scaduto il tempo massimo.
    NetTimeout = "net.timeout", Net, Warning, Always, None, { url: Option<String>, timeout_ms: Option<u64> };
    /// Risposta con stato di errore.
    NetHttp = "net.http", Net, Warning, HttpStatus, None, { status: u16, url: Option<String> };
    /// Il servizio ha chiesto di rallentare.
    NetRateLimited = "net.rateLimited", Net, Warning, Always, None, { service: Option<String>, retry_after_ms: Option<u64> };
    /// Il servizio è momentaneamente giù (`503`) e ha detto quando riprovare
    /// (`Retry-After`). Un `503` che non lo dice resta [`ErrorCode::NetHttp`]:
    /// questo esiste perché quel tempo arrivi a chi ritenta, come per
    /// [`ErrorCode::NetRateLimited`], senza un campo in più in `net.http`.
    NetUnavailable = "net.unavailable", Net, Warning, Always, None, { service: Option<String>, retry_after_ms: Option<u64> };
    /// La risposta non ha la forma attesa.
    NetBadSchema = "net.badSchema", Net, Error, Never, None, { service: Option<String>, detail: Option<String> };
    /// Il server presenta un certificato che questo dispositivo non riconosce:
    /// il NAS di casa col certificato di serie, una CA privata che il telefono
    /// non conosce, un proxy che ispeziona TLS.
    ///
    /// Si rifiuta, come sempre (D-109): nessuna accettazione silenziosa e, per
    /// ora, nessun consenso per impronta. Un codice suo e non
    /// [`ErrorCode::NetBadSchema`], perché il rimedio è dalla parte di chi
    /// legge — un certificato riconosciuto, o la cartella di rete — e non
    /// «è cambiato qualcosa dalla loro parte». Mai ritentabile: lo stesso
    /// certificato dà lo stesso rifiuto.
    NetUntrustedCertificate = "net.untrustedCertificate", Net, Warning, Never, None, { host: Option<String> };
    /// Il server degli aggiornamenti ha risposto con un errore, e non si sa
    /// quale: la release non c'è, o non ha il manifesto (`latest.json`).
    ///
    /// È il `ReleaseNotFound` di `tauri-plugin-updater`, che lo stato non lo
    /// dice. Non è [`ErrorCode::NetHttp`], che lo vuole; non è
    /// [`ErrorCode::NetBadSchema`], perché una risposta da leggere non c'era;
    /// non è [`ErrorCode::NetOffline`], perché il server ha risposto (R20-10).
    /// Non si ritenta presto: quasi sempre è chi pubblica, e il controllo
    /// dopo lo rivede da sé.
    NetReleaseMissing = "net.releaseMissing", Net, Warning, Never, None, { service: Option<String> };
    /// L'aggiornamento scaricato non è firmato con la chiave di Rymembra, e non
    /// si installa: la firma non torna, è di un'altra versione, o non si legge.
    ///
    /// Era [`ErrorCode::InternalUnexpected`] — «qualcosa è andato storto in un
    /// modo che non era previsto» — per un caso previsto, con una frase vera da
    /// dire (collaudo in Windows Sandbox, D3). Succede con un pacchetto cambiato
    /// per strada, con una release pubblicata male, o in sviluppo con una build
    /// firmata con un'altra chiave. Vale sul computer (`tauri-plugin-updater`) e
    /// sul telefono (`rilasci::verifica_la_firma`).
    ///
    /// Mai ritentabile da sé: la stessa firma darebbe lo stesso rifiuto, e un
    /// pacchetto rifiutato non si riprova a ripetizione. A riprovare, più tardi,
    /// o a scaricarlo dal sito, è chi legge — lo dice la frase. Non è
    /// [`ErrorCode::NetBadSchema`]: là è la risposta del server a non avere la
    /// forma attesa, qui il pacchetto è arrivato e **non è quello firmato**.
    UpdateSignatureInvalid = "update.signatureInvalid", Net, Warning, Never, None;
    /// Interruttore aperto: il servizio ha fallito troppe volte di seguito.
    NetCircuitOpen = "net.circuitOpen", Net, Warning, Always, None, { service: String, retry_after_ms: Option<u64> };
    /// Android non lascia vedere la rete di casa: da Android 17 serve il
    /// permesso «Dispositivi nelle vicinanze», e non è stato concesso.
    ///
    /// Lo dice il telefono a sé stesso, prima di parlare con un indirizzo
    /// della rete di casa — «Ascolta insieme», un server WebDAV, un modello di
    /// linguaggio su un altro PC. Senza, i pacchetti si fermerebbero nel
    /// sistema senza un errore che dica perché.
    NetLocalNetwork = "net.localNetwork", Net, Warning, Never, None;

    // ── db ──────────────────────────────────────────────────────────────────
    // `Fatal`: senza database l'app non ha una libreria. Non deve però impedire
    // la registrazione dei canali verso l'interfaccia — era il difetto per cui
    // il renderer restava appeso sugli scheletri di caricamento per sempre.
    /// Il database non si apre.
    DbOpenFailed = "db.openFailed", Db, Fatal, Never, None, { path: Option<String> };
    /// Il file del database è corrotto.
    DbCorrupt = "db.corrupt", Db, Fatal, Never, None, { path: Option<String>, quarantined_as: Option<String> };
    /// Una migrazione è fallita.
    DbMigrationFailed = "db.migrationFailed", Db, Fatal, Never, None, { from: u32, to: u32, step: Option<String> };
    /// Il database è stato scritto da una versione più nuova: indietro non si torna.
    DbVersionAhead = "db.versionAhead", Db, Fatal, Never, None, { db_version: u32, app_version: u32 };
    /// Database occupato da un altro scrittore.
    ///
    /// `Always` non è generosità: è il senso per cui questo codice esiste. Un
    /// `SQLITE_BUSY` dice «qualcuno sta scrivendo adesso», ed è l'unico guasto
    /// del database che passa da sé — di solito è la scansione che commette.
    DbLocked = "db.locked", Db, Warning, Always, None;
    /// Il database non si lascia scrivere: permessi, cartella di sola lettura,
    /// supporto protetto.
    ///
    /// Separato da [`Self::DbLocked`] perché la reazione è opposta: là si
    /// aspetta, qui aspettare non serve a niente finché qualcuno non cambia i
    /// permessi. Nel vecchio comportamento arrivavano entrambi come
    /// «il database ha rifiutato una richiesta».
    DbReadOnly = "db.readOnly", Db, Error, Never, None;
    /// La cartella dei dati sta su una condivisione di rete, e SQLite non ce la fa.
    ///
    /// È il guasto per cui questo codice è nato: un `disk I/O error` su un
    /// percorso SMB non vuol dire «il disco è rotto», vuol dire «questo
    /// database non può stare qui». Il giornale WAL ha bisogno di un file di
    /// memoria condivisa (`-shm`) mappato in memoria, e una condivisione di
    /// rete non lo offre; il ripiego su `TRUNCATE` fa funzionare la libreria,
    /// ma serializza letture e scritture.
    ///
    /// `Always` per la stessa ragione di [`Self::FsNetworkUnavailable`]: il
    /// Wi-Fi che cade torna, e il tentativo dopo riesce. Quel che *non* passa
    /// da sé è la lentezza, e di quella parla il messaggio — che consiglia di
    /// spostare la cartella dei dati su un disco locale.
    DbNetworkPath = "db.networkPath", Db, Error, Always, None, { path: Option<String> };
    /// Il disco ha rifiutato una lettura o una scrittura del database.
    ///
    /// Lo stesso `SQLITE_IOERR` di [`Self::DbNetworkPath`], ma su un percorso
    /// locale: lì la colpa è del posto dove sta il file, qui del supporto.
    /// `Never`, e non per pessimismo: un disco che sbaglia a leggere non
    /// guarisce ritentando, e un ritentativo automatico nasconderebbe l'unico
    /// momento in cui conviene fare un backup.
    DbIoFailed = "db.ioFailed", Db, Error, Never, None, { detail: Option<String> };
    /// Quel che si stava scrivendo nel database c'è già.
    ///
    /// È un vincolo `UNIQUE` (o una chiave primaria) che rifiuta una riga. Fino
    /// alla 3.0 finiva in [`Self::DbQueryFailed`], cioè «il difetto è quasi
    /// sempre di Rymembra», e per una parte dei casi era falso: la causa più
    /// comune non è una riga sbagliata, è **un'altra operazione che l'ha
    /// scritta un attimo prima** — una scansione che finisce mentre si importa,
    /// due aggiunte alla stessa playlist che si contendono l'ultima posizione.
    /// Chi la rifà rilegge lo stato e passa.
    ///
    /// `Always` per quella ragione, e non per ottimismo: ogni operazione di
    /// questa cassa che può scontrarsi con un vincolo di unicità rilegge prima
    /// di scrivere, quindi il secondo tentativo parte da una fotografia in cui
    /// la riga c'è già. Se torna sempre uguale nello stesso punto, allora sì è
    /// un difetto — e il `detail`, con il codice esteso di SQLite nella causa,
    /// è quel che serve per trovarlo.
    DbDuplicate = "db.duplicate", Db, Warning, Always, None, { detail: Option<String> };
    /// Una query è fallita, e non si è saputo dire di più.
    ///
    /// Il ripiego di [`crate::errors::ErrorCode`] per il database: ci arriva
    /// quel che `sqlite_error_code()` non sa classificare. Fino alla 2.3.1 ci
    /// arrivava **tutto**, compresi i casi che i cinque codici qui sopra
    /// distinguono — ed è il motivo per cui chi teneva la libreria su una share
    /// leggeva «riavvia Rymembra» per un guasto che nessun riavvio risolveva.
    DbQueryFailed = "db.queryFailed", Db, Error, Never, None, { detail: Option<String> };

    // ── fs ──────────────────────────────────────────────────────────────────
    /// Il file non c'è.
    FsNotFound = "fs.notFound", Fs, Warning, Never, None, { path: String };
    /// Permesso negato.
    FsPermissionDenied = "fs.permissionDenied", Fs, Error, Never, None, { path: String };
    /// Disco pieno.
    FsDiskFull = "fs.diskFull", Fs, Error, Never, None, { path: Option<String> };
    /// Il file è in uso da un altro processo.
    FsInUse = "fs.inUse", Fs, Warning, Always, None, { path: String };
    /// Il Cestino non ha voluto prendere questo file.
    ///
    /// Un codice suo e non [`Self::FsWriteFailed`] perché non è una scrittura
    /// andata male, ed è l'unico guasto del programma che ha **due** cause
    /// comuni e nessun modo di distinguerle: su Windows `IFileOperation`
    /// riporta un'operazione «interrotta» senza dire da cosa. La prima causa è
    /// un file aperto da qualcun altro; la seconda è che quel disco un Cestino
    /// non ce l'ha — una chiavetta, una cartella di rete — dove Esplora risorse
    /// propone di cancellare e basta, e Rymembra non lo fa al posto di nessuno.
    /// Il messaggio le dice tutte e due, perché indovinare quale sia vorrebbe
    /// dire mandare metà delle persone a chiudere un programma che non c'entra.
    ///
    /// `Always`: chiudere l'altro programma e riprovare funziona, e per l'altra
    /// causa il tentativo non costa niente.
    FsTrashFailed = "fs.trashFailed", Fs, Warning, Always, None, { path: String, detail: Option<String> };
    /// Il file sta dove un Cestino non c'è, e nessuno ha detto di cancellarlo
    /// per sempre.
    ///
    /// Il gemello onesto di [`Self::FsTrashFailed`]. Su un'unità di rete — un
    /// percorso `\\server\…` o una lettera mappata — il Cestino di Windows non
    /// esiste, e `IFileOperation` con «annullabile» **cancella lo stesso**,
    /// definitivamente, riportando successo. «Elimina dal disco» su un NAS
    /// voleva dire quindi una cancellazione senza ritorno raccontata come un
    /// viaggio nel Cestino.
    ///
    /// Adesso lì il file non si manda al Cestino: si cancella con
    /// `remove_file`, e solo dopo una conferma che dice «per sempre». Questo
    /// codice è la guardia del nucleo per chi arrivasse senza quella conferma —
    /// una finestra vecchia, una chiamata scritta a mano — e non è un guasto:
    /// `Warning` e `Never`, perché la stessa richiesta senza conferma riceve la
    /// stessa risposta.
    FsNoRecycleBin = "fs.noRecycleBin", Fs, Warning, Never, None, { path: String };
    /// Percorso non valido per questo sistema.
    FsPathInvalid = "fs.pathInvalid", Fs, Error, Never, None, { path: String };
    /// Un file che la finestra chiede di scrivere ha un'estensione che non è
    /// quella del suo formato.
    ///
    /// Un codice suo e non [`Self::FsPathInvalid`] perché la frase di quello
    /// manda a cercare una cartella, e qui la cartella va benissimo: è il nome
    /// del file che non torna. Prima non si rifiutava niente — una playlist
    /// salvata come `serata.txt` usciva M3U in silenzio, un `.ryskin` poteva
    /// finire sopra un `.dll` — e la regola adesso è che si scrive solo con le
    /// estensioni del formato, cioè quelle che il dialogo propone.
    ///
    /// `Warning` e `Never`: non è un guasto, e riprovare con lo stesso nome dà
    /// la stessa risposta. `allowed` è l'elenco, senza punto, per il diario.
    FsExtensionRefused = "fs.extensionRefused", Fs, Warning, Never, None, { path: String, allowed: Vec<String> };
    /// Lettura fallita.
    FsReadFailed = "fs.readFailed", Fs, Warning, Always, None, { path: String, detail: Option<String> };
    /// Scrittura fallita.
    FsWriteFailed = "fs.writeFailed", Fs, Error, Always, None, { path: String, detail: Option<String> };
    /// La condivisione di rete che ospita il file non risponde: server spento,
    /// VPN caduta, lettera mappata senza più niente dietro. Ritentabile sempre,
    /// perché la rete torna — a differenza di un file danneggiato.
    FsNetworkUnavailable = "fs.networkUnavailable", Fs, Warning, Always, None, { path: Option<String> };

    // ── playback ────────────────────────────────────────────────────────────
    // Nel vecchio albero TUTTO questo arrivava come una stringa opaca: Howler
    // passava un numero (in interfaccia si leggeva «2») e il codice d'errore di
    // ExoPlayer veniva scartato. Ritentare la stessa traccia con lo stesso
    // decodificatore non cambia esito: la macchina a stati la salta, non la riprova.
    /// La decodifica è fallita.
    PlaybackDecodeFailed = "playback.decodeFailed", Playback, Warning, Never, None, { track_id: Option<i64>, format: Option<String> };
    /// La sorgente non è raggiungibile.
    PlaybackSourceUnavailable = "playback.sourceUnavailable", Playback, Warning, Never, None, { track_id: Option<i64>, path: Option<String> };
    /// Formato non supportato dal motore audio.
    PlaybackFormatUnsupported = "playback.formatUnsupported", Playback, Warning, Never, None, { format: Option<String> };
    /// Il dispositivo audio è sparito (cuffie staccate, scheda cambiata).
    PlaybackDeviceLost = "playback.deviceLost", Playback, Error, Always, None;
    /// La riproduzione si è impantanata.
    PlaybackStalled = "playback.stalled", Playback, Warning, Always, None, { track_id: Option<i64>, position_ms: Option<u64> };
    /// Un brano che arriva dalla rete si è interrotto a metà: la connessione
    /// con il catalogo è caduta, o è troppo lenta per quel brano.
    ///
    /// Esiste accanto a [`Self::FsNetworkUnavailable`] e non al suo posto,
    /// anche se la strada da cui arriva è la stessa — un numero di sistema che
    /// `errors::rete::e_di_rete` riconosce. Quella frase parla di **una
    /// cartella di rete**: server spento, VPN caduta, cavo staccato. Per un
    /// brano dell'Internet Archive non c'è nessuna cartella, e chi la legge va
    /// a controllare un NAS che non ha. Ritentabile per la stessa ragione: la
    /// rete torna, e «Riprova» riparte dal punto in cui si era fermato.
    PlaybackStreamInterrupted = "playback.streamInterrupted", Playback, Warning, Always, None;
    /// Nessun motore audio disponibile.
    PlaybackEngineUnavailable = "playback.engineUnavailable", Playback, Fatal, Never, None;
    /// L'uscita audio si sta ancora aprendo.
    ///
    /// Il dispositivo si apre su un filo suo, dopo la libreria e fuori dal
    /// `setup`: un driver che si prende venti secondi non tiene più ferma la
    /// finestra (R23-9). Fino ad allora il lettore risponde questo, che non è
    /// un guasto: `Info` e ritentabile, e la finestra non accende la fascia.
    /// Se l'apertura fallisce, al suo posto arriva `playback.engineUnavailable`.
    PlaybackEngineOpening = "playback.engineOpening", Playback, Info, Always, None;

    // ── library ─────────────────────────────────────────────────────────────
    /// La scansione è fallita.
    LibraryScanFailed = "library.scanFailed", Library, Warning, Always, None, { path: Option<String>, detail: Option<String> };
    /// Una scansione è già in corso.
    ///
    /// `Info` e ritentabile, come `sync.busy` e `metadata.enrichBusy`: non è un
    /// guasto, è che due scansioni non devono intrecciarsi. La ragione qui è più
    /// dura che altrove: `tracks.path` è UNIQUE, e due passate che leggono lo
    /// stesso disco nello stesso istante si contendono l'inserimento della
    /// stessa riga — una delle due lo vedrebbe fallire su un vincolo, cioè un
    /// brano che esiste sul disco e non entra in libreria senza che nessuno
    /// abbia sbagliato niente.
    ///
    /// La seconda scansione è spesso quella **automatica**, quella che parte da
    /// sé quando la coda dei download ha finito: chi la riceve non ha fatto
    /// niente di strano, e il messaggio glielo dice.
    LibraryScanBusy = "library.scanBusy", Library, Info, Always, None;
    /// La libreria si sta ancora aprendo, o aggiornando.
    ///
    /// Si apre su un filo suo, fuori dal `setup`, così la finestra compare
    /// subito anche durante una migrazione lunga (R06b-5). Chi lavora su un
    /// filo di sottofondo aspetta che finisca; questo lo riceve chi non può
    /// aspettare — il filo della finestra, chi ha una scadenza — ed è `Info` e
    /// ritentabile come `library.scanBusy`: fra un momento la libreria c'è.
    LibraryOpening = "library.opening", Library, Info, Always, None;
    /// Il brano non è in libreria.
    LibraryTrackNotFound = "library.trackNotFound", Library, Warning, Never, Some("TRACK_NOT_FOUND"), { track_id: Option<i64> };
    /// Si è chiesto di eliminare dal disco una parte dei brani di
    /// un'immagine CD, e non tutti.
    ///
    /// Un brano d'immagine non ha un file suo: il file è l'immagine di tutto il
    /// disco, accanto al `.cue` che la taglia. Cancellarla per togliere un
    /// brano vorrebbe dire togliere anche gli altri, che nessuno ha scelto; e
    /// tagliare via un pezzo dall'immagine non si fa. Quindi o si scelgono
    /// tutti i brani di quel disco — e allora vanno nel Cestino l'immagine e il
    /// suo `.cue` — o non si tocca niente.
    ///
    /// `Warning` e `Never`, come [`Self::FsNoRecycleBin`]: non è un guasto, e la
    /// stessa richiesta riceve la stessa risposta. `path` è l'immagine, per il
    /// diario.
    LibraryImageTrackPartialDelete = "library.imageTrackPartialDelete", Library, Warning, Never, None, { path: String };
    /// La playlist non esiste.
    LibraryPlaylistNotFound = "library.playlistNotFound", Library, Warning, Never, None, { playlist_id: Option<i64> };
    /// Una playlist con questo nome c'è già.
    ///
    /// Non è un dettaglio di database: l'identità di una playlist **è** il suo
    /// nome normalizzato (`PlaylistKey`), quindi due playlist con lo stesso nome
    /// sono la stessa playlist. Dirlo come conflitto, e non come violazione di
    /// vincolo, è la differenza fra «scegline un altro» e «errore SQL».
    LibraryPlaylistExists = "library.playlistExists", Library, Warning, Never, None, { name: String };
    /// Il nome della playlist non identifica niente.
    ///
    /// Vuoto, o fatto di sola punteggiatura: la normalizzazione lo riduce a una
    /// chiave vuota, che scontrerebbe con qualunque altro nome altrettanto
    /// vuoto.
    LibraryPlaylistNameInvalid = "library.playlistNameInvalid", Library, Warning, Never, None, { name: String };
    /// La playlist è automatica: la sua appartenenza la decidono le regole.
    ///
    /// Aggiungere un brano a mano a una playlist automatica non è vietato per
    /// principio: è che non avrebbe effetto. Ogni dispositivo la ricalcola dalle
    /// regole, e la riga aggiunta sparirebbe al primo ricalcolo senza che
    /// nessuno abbia sbagliato niente.
    LibraryPlaylistIsSmart = "library.playlistIsSmart", Library, Warning, Never, None, { playlist_id: Option<i64> };
    /// In cima alla libreria ci sono già `massimo` voci fissate.
    ///
    /// Venti, come Spotify: oltre, la cima smetterebbe di essere una
    /// scorciatoia. Per fissarne un'altra se ne sfissa una.
    LibraryTooManyPins = "library.tooManyPins", Library, Warning, Never, None, { massimo: u32 };
    /// L'immagine scelta come copertina di una playlist pesa troppo.
    ///
    /// Il tetto è sull'originale, prima di decodificarlo: un file da cento
    /// megabyte scelto per sbaglio non si legge tutto in memoria per scoprire
    /// che non serviva.
    LibraryCoverTooLarge = "library.coverTooLarge", Library, Warning, Never, None, { limite_mib: u32 };
    /// Le regole della playlist automatica non sono valide.
    LibrarySmartRulesInvalid = "library.smartRulesInvalid", Library, Warning, Never, Some("SMART_RULES_INVALID");
    /// Campo non valido in una regola.
    LibrarySmartFieldInvalid = "library.smartFieldInvalid", Library, Warning, Never, Some("SMART_FIELD_INVALID"), { value: String };
    /// Operatore non valido in una regola.
    LibrarySmartOpInvalid = "library.smartOpInvalid", Library, Warning, Never, Some("SMART_OP_INVALID"), { value: String };

    // ── metadata ────────────────────────────────────────────────────────────
    /// I tag non si leggono.
    ///
    /// `Never`: il lettore ha avuto i byte e ha detto di no, e lo ridirà finché
    /// il file non cambia — è la regola con cui la scansione lo ricorda in
    /// `file_illeggibili`. Ritentarlo non è un rimedio, e un «Riprova» qui
    /// prometterebbe una lettura diversa che non arriverà.
    MetadataTagReadFailed = "metadata.tagReadFailed", Metadata, Warning, Never, None, { path: Option<String> };
    /// I tag non si scrivono.
    MetadataTagWriteFailed = "metadata.tagWriteFailed", Metadata, Error, Always, None, { path: Option<String>, detail: Option<String> };
    /// Riletti dopo la scrittura, i tag non corrispondono.
    MetadataTagVerifyFailed = "metadata.tagVerifyFailed", Metadata, Error, Never, Some("TAG_VERIFY_FAILED"), { fields: String };
    /// Nessuna corrispondenza trovata.
    MetadataEnrichNoMatch = "metadata.enrichNoMatch", Metadata, Info, Never, Some("ENRICH_NO_MATCH");
    /// Trovata, ma incerta: decide una persona.
    MetadataEnrichNeedsReview = "metadata.enrichNeedsReview", Metadata, Info, Never, Some("ENRICH_NEEDS_REVIEW");
    /// Trovata e applicata.
    MetadataEnrichFound = "metadata.enrichFound", Metadata, Info, Never, Some("ENRICH_FOUND"), { what: String };
    /// MusicBrainz non risponde.
    MetadataMusicbrainzUnavailable = "metadata.musicbrainzUnavailable", Metadata, Warning, Always, Some("ENRICH_MB_UNAVAILABLE");
    /// Una passata di arricchimento è già in corso.
    ///
    /// `Info` e ritentabile, come `sync.busy`: non è un guasto, è che una
    /// passata automatica e un annullamento non devono intrecciarsi — il secondo
    /// riporterebbe indietro dei tag che la prima sta riscrivendo nello stesso
    /// istante, e quale dei due vincerebbe dipenderebbe dall'ordine in cui i due
    /// fili arrivano al file.
    MetadataEnrichBusy = "metadata.enrichBusy", Metadata, Info, Always, None;
    /// L'impronta acustica non è disponibile.
    MetadataFingerprintUnavailable = "metadata.fingerprintUnavailable", Metadata, Info, Never, None;
    /// Il catalogo dei testi non ha questo brano.
    ///
    /// `Info` e non ritentabile: è un fatto sul brano, non sulla rete, e chi
    /// chiama lo ricorda per non richiederlo a ogni passata. La distinzione fra
    /// questo e un guasto di rete attraversa tutto il modulo dei testi.
    MetadataLyricsNoMatch = "metadata.lyricsNoMatch", Metadata, Info, Never, Some("LYRICS_NO_MATCH");
    /// Il catalogo ha rifiutato il testo che gli si è mandato.
    ///
    /// `Never` ritentabile perché il rifiuto è sul contenuto — un timestamp
    /// storto, un campo mancante — e rimandare lo stesso testo darebbe lo stesso
    /// rifiuto. Il caso in cui invece **si** ritenta è il token scaduto, e
    /// quello si vede prima, come errore di trasporto.
    MetadataLyricsPublishRefused = "metadata.lyricsPublishRefused", Metadata, Warning, Never, Some("LYRICS_PUBLISH_REFUSED"), { detail: Option<String> };

    // ── download ────────────────────────────────────────────────────────────
    // La ritentabilità qui SOSTITUISCE `classifyDownloadFailure`, che nel vecchio
    // albero aveva default divergenti fra desktop (`permanent`) e mobile
    // (`transient`). Ora è esplicita per ogni codice, una volta sola.
    /// URL non riconosciuto.
    DownloadUnrecognizedUrl = "download.unrecognizedUrl", Download, Warning, Never, Some("DL_UNRECOGNIZED_URL");
    /// URL malformato.
    DownloadInvalidUrl = "download.invalidUrl", Download, Warning, Never, Some("DL_INVALID_URL");
    /// Contenuto non più disponibile.
    DownloadUnavailable = "download.unavailable", Download, Warning, Never, Some("DL_UNAVAILABLE");
    /// Contenuto riservato: c'è, e non è per chiunque.
    DownloadPrivate = "download.private", Download, Warning, Never, Some("DL_PRIVATE");
    /// La licenza di questo brano non permette di tenerne una copia.
    ///
    /// Non è un guasto ed è **terminale**: ritentare non cambierà la licenza. È
    /// il codice che esiste perché la domanda «lo posso prendere?» abbia una
    /// risposta diversa da «la richiesta è fallita» — vedi
    /// [`crate::esterno::Disponibilita`]. Chi lo riceve non deve riprovare: deve
    /// dire dove si compra.
    DownloadNotPermitted = "download.notPermitted", Download, Info, Never, None, { licenza: Option<String> };
    /// La sorgente ha chiesto di rallentare.
    DownloadRateLimited = "download.rateLimited", Download, Warning, Always, Some("DL_RATE_LIMITED");
    /// Rallentamento, con ritentativo già programmato.
    DownloadRateLimitedRetry = "download.rateLimitedRetry", Download, Info, Always, Some("DL_RATE_LIMITED_RETRY");
    /// Accesso negato dalla sorgente.
    ///
    /// Ritentabile, contro l'istinto. Un `403` non è una proprietà del file —
    /// quelle hanno un codice loro (non disponibile, riservato, licenza che non
    /// lo permette) — ma del momento: arriva a ondate, legato all'indirizzo IP e
    /// al ritmo delle richieste. Con `Never` il brano resterebbe perduto per
    /// sempre, e il vecchio albero faceva proprio questo — non per scelta, ma
    /// perché il 403 cadeva nel default «permanente» mentre il commento tre
    /// righe sopra dichiarava di volerlo trattare come passeggero.
    DownloadForbidden = "download.forbidden", Download, Warning, Always, Some("DL_FORBIDDEN");
    /// Guasto di rete durante il prelievo.
    DownloadNetwork = "download.network", Download, Warning, Always, Some("DL_NETWORK");
    /// Fallito senza una causa più precisa.
    DownloadFailed = "download.failed", Download, Warning, Always, Some("DL_FAILED");
    /// La ricerca non ha prodotto risultati.
    ///
    /// Terminale, e va detto bene a chi guarda: vuol dire «nessun catalogo
    /// lecito ce l'ha», non «non esiste». È la riga che finisce nella lista di
    /// quel che resta da comprare.
    DownloadNoResults = "download.noResults", Download, Info, Never, Some("DL_NO_RESULTS");
    /// I file prodotti non sono validi.
    DownloadInvalidFiles = "download.invalidFiles", Download, Warning, Never, Some("DL_INVALID_FILES");
    /// Il catalogo ha risposto in un modo che non si sa leggere.
    ///
    /// Senza codice storico: quello che c'era nominava lo strumento che non
    /// esiste più, e un ponte verso un albero che non emette più quella stringa
    /// è solo il nome vecchio che sopravvive al motivo per cui esisteva.
    DownloadBadResponse = "download.badResponse", Download, Warning, Always, None;
    /// La ricerca in un catalogo è fallita.
    DownloadExternalSearchFailed = "download.externalSearchFailed", Download, Warning, Always, Some("EXT_SEARCH_FAILED");
    /// Il catalogo ha respinto la ricerca: è la frase che non va, non il servizio.
    ///
    /// Distinto da [`Self::DownloadExternalSearchFailed`] per una cosa sola, che
    /// è però quella che conta: **non si ritenta**. Una frase respinta dal
    /// guardiano di un catalogo, o troppo lunga per il suo motore di ricerca,
    /// torna respinta identica tutte le volte; offrire «riprova» vuol dire
    /// mandare chi cerca a premere un tasto che non può funzionare, e
    /// raccontargli intanto che il catalogo è giù — quando il catalogo sta
    /// benissimo e il problema è nelle parole.
    ///
    /// Senza parametri: quel che attraversa l'IPC di un errore è il codice, non
    /// i suoi campi (vedi `ErroreIpc`), quindi il nome del catalogo che ha
    /// respinto starebbe in un posto che nessuno legge. Sta nella causa, che
    /// invece passa ed è la riga che la finestra mostra sotto il messaggio.
    ///
    /// Senza codice storico: prima questo caso non si distingueva, quindi non
    /// c'è nessuna riga già salvata che lo nomini.
    DownloadSearchRejected = "download.searchRejected", Download, Warning, Never, None;

    // ── spotify ─────────────────────────────────────────────────────────────
    // Un dominio a sé e non `Download`: da qui non si scarica niente. Si legge
    // l'archivio che Spotify manda per posta a chi lo chiede — dati che sono già
    // dell'utente, consegnati dal servizio stesso — e i modi in cui quella
    // lettura fallisce sono quelli di un file, non quelli di una rete.
    //
    // Qui non c'è più nessun codice per il lettore keyless né per il consenso
    // OAuth, e non è una potatura: quelle due strade parlavano con punti che
    // Spotify non ha mai promesso a nessuno, e sono state tolte.
    /// L'archivio non si apre: non è uno zip, o è troncato.
    ///
    /// Non ritentabile. Un file scaricato a metà non si completa riprovando ad
    /// aprirlo, e la risposta utile è «riscaricalo», non «aspetta».
    SpotifyArchiveUnreadable = "spotify.archiveUnreadable", Spotify, Error, Never, None, { path: String, detail: Option<String> };
    /// Lo zip si apre, ma dentro non c'è niente che Rymembra sappia leggere.
    ///
    /// È il caso di chi sbaglia archivio — quello dei dati dell'account e quello
    /// della cronologia estesa arrivano separati, e in mezzo Spotify ne manda
    /// altri che non riguardano la musica. Porta l'elenco di quel che c'era
    /// dentro: senza, «archivio non riconosciuto» non dice a nessuno quale dei
    /// due file scaricati sia quello giusto.
    SpotifyArchiveEmpty = "spotify.archiveEmpty", Spotify, Warning, Never, None, { trovati: Vec<String> };
    /// L'elenco dei brani è arrivato più corto di quanto l'archivio dichiari.
    ///
    /// Porta i due numeri perché il messaggio possa dire «142 su 300» invece di
    /// «alcuni brani»: una playlist importata a metà in silenzio è il guasto
    /// peggiore possibile qui, e la differenza fra saperlo e non saperlo è tutta
    /// in questi due valori.
    SpotifyTracklistTruncated = "spotify.tracklistTruncated", Spotify, Warning, Never, None, { letti: u32, attesi: u32 };

    // ── catalogo ────────────────────────────────────────────────────────────
    // La **lettura** di un catalogo libero, non il prelievo: quello resta
    // `download.*`. Qui si legge un elenco, e i guasti sono quelli di un
    // servizio pubblico che risponde male — non quelli di un trasferimento.
    //
    // Il riconoscimento del link riusa `download.unrecognizedUrl` e
    // `download.invalidUrl`, che dicono già esattamente questo e hanno già la
    // loro traduzione: un secondo codice per la stessa frase sarebbe la cosa che
    // poi diverge.
    /// Nessun catalogo è riuscito a leggere il contenuto.
    ///
    /// Non ritentabile: prima di arrivare qui i cataloghi attivi hanno già
    /// risposto tutti. Se hanno detto di no tutti, dirlo una volta in più non
    /// cambia la risposta.
    CatalogoResolveFailed = "catalogo.resolveFailed", Catalogo, Warning, Never, None;
    /// Il contenuto non c'è, o non è pubblico.
    ///
    /// Distinto da quello sopra perché è l'unico caso in cui chi ascolta può
    /// fare qualcosa: controllare il link.
    CatalogoNotPublic = "catalogo.notPublic", Catalogo, Warning, Never, None;
    /// L'elenco è arrivato più corto di quanto il catalogo dichiari.
    ///
    /// Il gemello di [`Self::SpotifyTracklistTruncated`], e porta i due numeri
    /// per la stessa ragione: un elenco importato a metà **in silenzio** è il
    /// guasto peggiore che questo sottosistema possa produrre. Qui ha una causa
    /// in più: una paginazione che si interrompe a metà produce esattamente
    /// questo, e senza il totale dichiarato passerebbe per un elenco corto.
    CatalogoListTruncated = "catalogo.listTruncated", Catalogo, Warning, Never, None, { letti: u32, attesi: u32 };
    /// Il catalogo ha risposto, ma il brano non è ascoltabile da qui.
    ///
    /// Succede su Audius quando l'artista ha tolto l'accesso via API, e su un
    /// item dell'Internet Archive marcato come solo consultabile. Terminale.
    CatalogoNotAvailable = "catalogo.notAvailable", Catalogo, Info, Never, None;

    // ── skin ────────────────────────────────────────────────────────────────
    // Nessuno è ritentabile: un pacchetto non valido resta non valido. Portano
    // invece un dettaglio preciso, perché chi crea una skin deve sapere COSA è
    // stato rifiutato, non solo che è stato rifiutato.
    /// Il manifesto non è valido.
    SkinManifestInvalid = "skin.manifestInvalid", Skin, Warning, Never, None, { detail: Option<String> };
    /// Versione di formato non supportata.
    SkinFormatUnsupported = "skin.formatUnsupported", Skin, Warning, Never, None, { found: u32, supported: u32 };
    /// L'archivio è corrotto.
    SkinPackageCorrupt = "skin.packageCorrupt", Skin, Warning, Never, None, { detail: Option<String> };
    /// Una risorsa dell'archivio è stata rifiutata.
    SkinAssetRejected = "skin.assetRejected", Skin, Warning, Never, None, { asset: String, reason: String };
    /// L'archivio supera la dimensione ammessa.
    SkinTooLarge = "skin.tooLarge", Skin, Warning, Never, None, { bytes: u64, limit_bytes: u64 };
    /// Esiste già una skin con questo identificativo.
    SkinIdConflict = "skin.idConflict", Skin, Warning, Never, None, { id: String };
    /// Effetto sconosciuto.
    SkinUnknownEffect = "skin.unknownEffect", Skin, Warning, Never, None, { effect_type: String };
    /// Valore non valido per un token.
    SkinTokenInvalid = "skin.tokenInvalid", Skin, Warning, Never, None, { token: String, value: String };
    /// Lo scafale della skin non monta un widget senza il quale l'app non è usabile.
    SkinLayoutIncomplete = "skin.layoutIncomplete", Skin, Warning, Never, None, { widget: String };
    /// La skin non è installata.
    SkinNotFound = "skin.notFound", Skin, Warning, Never, None, { id: String };
    /// Le skin di serie non si modificano.
    SkinBuiltinReadOnly = "skin.builtinReadOnly", Skin, Info, Never, None, { id: String };
    /// La skin è valida ma costa più del doppio di un suo budget: non si installa.
    ///
    /// Aveva il codice del manifest non valido, e la frase che quel codice
    /// porta — «il manifesto non si legge» — era falsa: il manifesto si legge,
    /// si apre nello Studio e si prova; è troppo caro per indossarlo.
    SkinOverBudget = "skin.overBudget", Skin, Warning, Never, None, { costo: u32, budget: u32 };

    // ── insieme ─────────────────────────────────────────────────────────────
    //
    // Sono anche i soli codici che attraversano la rete fra due PC: in un
    // rifiuto viaggia `code()` e nient'altro, mai un testo libero. Chi lo riceve
    // lo traduce nella propria lingua, e un PC estraneo non può far comparire
    // una frase sua sullo schermo di un altro.
    /// L'altro PC non risponde: spento, su un'altra rete, o un firewall che
    /// non lo lascia raggiungere.
    InsiemeIrraggiungibile = "insieme.irraggiungibile", Insieme, Warning, Always, None;
    /// Quel PC non è fra quelli associati, o non lo è più.
    ///
    /// `Never`: aspettare non lo rende fidato. Si rifà l'associazione.
    InsiemeNonAssociato = "insieme.nonAssociato", Insieme, Warning, Never, None;
    /// I due codici non coincidevano, o una delle due persone ha detto di no.
    ///
    /// Un codice solo per i due casi di proposito: dire a un estraneo quale
    /// dei due è successo gli direbbe se il suo tentativo era andato vicino.
    InsiemeCodiceRifiutato = "insieme.codiceRifiutato", Insieme, Warning, Never, None;
    /// Troppe associazioni tentate in poco tempo.
    InsiemeTroppiTentativi = "insieme.troppiTentativi", Insieme, Warning, Always, None, { riprova_fra_ms: Option<u64> };
    /// L'associazione è cominciata, ma il codice non è stato confermato su
    /// tutti e due i PC entro il suo tempo (due minuti).
    ///
    /// Separato da `insieme.codiceRifiutato`, che fino alla revisione del 26
    /// ottobre copriva anche questo caso: a chi si era solo distratto diceva
    /// che i codici non coincidevano, cioè che forse c'era qualcuno nel mezzo.
    /// `Info`: non è un guasto, è un tempo scaduto; e si conta fra i tentativi
    /// come un no.
    InsiemeAssociazioneScaduta = "insieme.associazioneScaduta", Insieme, Info, Never, None;
    /// Il PC che ospita sta già associando un altro PC: una sola associazione
    /// alla volta, per tutto l'host.
    ///
    /// `Always`: fra poco l'altra sarà finita. Non chiude la connessione e
    /// non conta fra i tentativi: è un «non adesso», non un no.
    InsiemeAssociazioneOccupata = "insieme.associazioneOccupata", Insieme, Info, Always, None;
    /// Una connessione con un PC non associato è rimasta aperta per il tempo
    /// che chi ospita concede agli estranei (due minuti) senza cominciare ad
    /// associarsi, e chi ospita l'ha chiusa.
    ///
    /// `Info` e `Always`: ricollegarsi basta, e il desktop lo fa da sé con gli
    /// host che vede. Fino alla revisione del 26 ottobre la chiusura arrivava
    /// senza un perché, e non si distingueva da un host che smette di
    /// ospitare.
    InsiemeEstraneoScaduto = "insieme.estraneoScaduto", Insieme, Info, Always, None;
    /// La sessione ha già il numero massimo di persone.
    InsiemeSessionePiena = "insieme.sessionePiena", Insieme, Info, Never, None, { massimo: u32 };
    /// L'altro PC parla una versione del protocollo che questa non capisce.
    ///
    /// Il rimedio è aggiornare il più vecchio dei due, e la frase lo dice: per
    /// questo le due versioni viaggiano nel codice.
    InsiemeVersione = "insieme.versione", Insieme, Warning, Never, None, { loro: u32, nostra: u32 };
    /// Nessuna porta libera per ospitare.
    InsiemePortaOccupata = "insieme.portaOccupata", Insieme, Error, Never, None, { porta: u16 };
    /// Il file è cambiato sul disco del PC che lo condivide mentre lo si leggeva.
    ///
    /// Si ferma la lettura invece di cucire metà del file vecchio e metà del
    /// nuovo: il decodificatore non saprebbe distinguerle.
    InsiemeFileCambiato = "insieme.fileCambiato", Insieme, Warning, Never, None;
    /// Il permesso di leggere quel brano non vale più: tolto dalla coda, o la
    /// sessione è finita.
    InsiemeGettoneScaduto = "insieme.gettoneScaduto", Insieme, Warning, Never, None;
    /// La connessione con l'altro PC è caduta.
    InsiemeConnessioneCaduta = "insieme.connessioneCaduta", Insieme, Warning, Always, None;
    /// L'identità di questo PC non si legge o non si scrive nel portachiavi.
    ///
    /// `Error`: senza la chiave di questo PC nessuna associazione vale, e
    /// ripiegare su una chiave nuova a ogni avvio vorrebbe dire rifarle tutte
    /// in silenzio. Vedi `Portachiavi` per la stessa regola sui token.
    InsiemeIdentitaPersa = "insieme.identitaPersa", Insieme, Error, Never, None;
    /// Un gesto che in sessione non si può fare: la radio, lo shuffle, il
    /// timer, o svuotare la coda da chi segue.
    InsiemeGestoNonDisponibile = "insieme.gestoNonDisponibile", Insieme, Info, Never, None, { gesto: String };
    /// Un brano di un altro dispositivo collegato — una riga della libreria unica
    /// che sta solo là — in una sessione di «Ascolta insieme», quando quel
    /// dispositivo non lo può offrire: non è nella sessione, non è collegato a
    /// chi la ospita, o chi lo nomina segue e il brano non è di chi ospita.
    ///
    /// Chi ospita non offre mai agli altri un file che raggiunge solo
    /// attraverso un terzo dispositivo (§4.7): un brano di un membro lo offre il
    /// membro stesso, quando chi ospita glielo chiede. Separato da
    /// `insieme.gestoNonDisponibile`, che dice solo «questo non si può fare»:
    /// qui la frase dice perché, e cosa fare.
    InsiemeBraniAltrui = "insieme.braniAltrui", Insieme, Info, Never, None;
    /// Chi ospita voleva chiedere dei brani al membro della sessione sul cui
    /// dispositivo stanno, e quel dispositivo ha una versione che la richiesta
    /// non la capisce: lo dice il collegamento, che non gli vede dichiarare
    /// `insieme-offerte`. Si risponde subito invece di aspettare per niente.
    InsiemeBraniVersione = "insieme.braniVersione", Insieme, Info, Never, None;
    /// Chi ospita ha chiesto dei brani al membro sul cui dispositivo stanno, e
    /// la risposta non è arrivata in tempo: una rete lenta, il dispositivo
    /// addormentato, o una versione di prima che il collegamento non ha potuto
    /// riconoscere perché è spento. Riprovare può bastare.
    InsiemeBraniSenzaRisposta = "insieme.braniSenzaRisposta", Insieme, Info, Always, None;
    /// Un gesto di chi segue che chi ospita non gli ha concesso: chi è entrato
    /// per ascoltare non comanda, e chi comanda non tocca la coda.
    ///
    /// Separato da `insieme.gestoNonDisponibile`, che è un no per tutti: questo
    /// lo decide una persona, e la cambia quando vuole.
    InsiemeNonConcesso = "insieme.nonConcesso", Insieme, Info, Never, None;
    /// Il gesto di un membro (avanti, indietro, un salto) nominava la voce che
    /// lui vedeva suonare, e sull'host suonava già un'altra: qualcuno l'aveva
    /// fatto prima di lui, e ripeterlo avrebbe saltato un brano di troppo.
    ///
    /// `Info`: non è un guasto. Prima arrivava come un «fatto» muto, e chi
    /// aveva premuto non capiva perché non fosse successo niente.
    InsiemeSuperato = "insieme.superato", Insieme, Info, Never, None;
    /// L'invito o la richiesta è stata rifiutata, o è scaduta senza risposta.
    InsiemeRifiutato = "insieme.rifiutato", Insieme, Info, Never, None;
    /// La coda della sessione è al suo tetto: i brani in più sono rimasti fuori.
    ///
    /// `Info`: non è un guasto, è un tetto del protocollo — uno stato con più
    /// voci ogni membro lo rifiuterebbe — detto invece di tacerlo.
    InsiemeCodaPiena = "insieme.codaPiena", Insieme, Info, Never, None, { massimo: u32, fuori: u32 };
    /// Questo PC è già in una sessione: prima se ne esce.
    InsiemeGiaInSessione = "insieme.giaInSessione", Insieme, Info, Never, None;
    /// «Ascolta insieme» è spento nelle impostazioni di questo PC.
    InsiemeSpenta = "insieme.spenta", Insieme, Info, Never, None;
    /// L'altro PC ha mandato qualcosa che il protocollo non ammette.
    ///
    /// Una cornice troppo grande, un messaggio fuori posto, un valore oltre i
    /// tetti: la connessione si chiude. Non dice di più, perché più di così lo
    /// sa solo il diario di chi l'ha mandato.
    InsiemeProtocollo = "insieme.protocollo", Insieme, Warning, Never, None;

    // ── lontano ─────────────────────────────────────────────────────────────
    //
    // Come quelli di `insieme`, attraversano la rete: in un rifiuto viaggia il
    // codice e nient'altro, e chi lo riceve lo dice nella propria lingua.
    /// L'altro dispositivo non risponde: spento, Rymembra chiuso, o nessuna
    /// strada fra i due (nemmeno il relay).
    LontanoIrraggiungibile = "lontano.irraggiungibile", Lontano, Warning, Always, None;
    /// Quel dispositivo non è fra quelli collegati, o non lo è più.
    LontanoNonAssociato = "lontano.nonAssociato", Lontano, Warning, Never, None;
    /// Il QR, o il link, non vale più: scaduto, già usato, o sostituito da
    /// uno nuovo.
    LontanoGettoneScaduto = "lontano.gettoneScaduto", Lontano, Info, Never, None;
    /// Il testo incollato, o il QR letto, non è un link di collegamento di
    /// Rymembra (o è di una versione che questa non sa leggere).
    LontanoLinkNonValido = "lontano.linkNonValido", Lontano, Info, Never, None;
    /// Sull'altro dispositivo hanno detto di no.
    LontanoRifiutato = "lontano.rifiutato", Lontano, Info, Never, None;
    /// Il brano è cambiato sull'altro dispositivo mentre lo si leggeva.
    LontanoFileCambiato = "lontano.fileCambiato", Lontano, Warning, Never, None;
    /// Si è sui dati mobili, e «Solo Wi-Fi» dice di aspettare.
    LontanoReteAConsumo = "lontano.reteAConsumo", Lontano, Info, Never, None;
    /// Il collegamento via internet è spento su questo dispositivo.
    LontanoSpento = "lontano.spento", Lontano, Info, Never, None;
    /// L'altro ha risposto qualcosa che non si capisce: un'altra versione, o
    /// un messaggio rotto.
    LontanoProtocollo = "lontano.protocollo", Lontano, Warning, Never, None;
    /// L'altro dispositivo sta ascoltando insieme: Connect non lo comanda
    /// finché la sessione non finisce. Viaggia: è la risposta di chi è in
    /// sessione a una domanda di Connect. Prima viaggiava
    /// `insieme.gestoNonDisponibile`, che non è di questo dominio e arrivava
    /// come `lontano.protocollo` — «aggiorna Rymembra», a torto.
    LontanoInSessione = "lontano.inSessione", Lontano, Info, Never, None;
    /// Il brano sta su un altro dispositivo: qui non se ne può toccare il file
    /// (riscrivere i tag, spostarlo, eliminarlo, mostrarlo nella cartella),
    /// né togliere la riga dalla libreria. Non viaggia: lo dice questo
    /// dispositivo a chi ha chiesto il gesto.
    LontanoNonQui = "lontano.nonQui", Lontano, Info, Never, None;
    /// La chiave di questo dispositivo non si legge o non si scrive nel
    /// portachiavi. `Error` per la stessa ragione di `insieme.identitaPersa`:
    /// una chiave nuova al suo posto scollegherebbe in silenzio ogni
    /// dispositivo. Non viaggia: è un fatto di questa macchina.
    LontanoIdentitaPersa = "lontano.identitaPersa", Lontano, Error, Never, None;

    // ── sync ────────────────────────────────────────────────────────────────
    /// L'autorizzazione Google è scaduta.
    SyncAuthExpired = "sync.authExpired", Sync, Warning, Never, None;
    /// Il file remoto non è leggibile.
    SyncRemoteCorrupt = "sync.remoteCorrupt", Sync, Error, Never, None;
    /// Conflitto irrisolvibile in automatico.
    SyncConflict = "sync.conflict", Sync, Warning, Never, None, { detail: Option<String> };
    /// C'è già un salvataggio o un ripristino in corso.
    ///
    /// `Info` e ritentabile, come `IaBusy`: non è un guasto, è che
    /// due operazioni che parlano con Drive non devono intrecciarsi. Chi la
    /// riceve riprova fra poco e trova il turno libero.
    SyncBusy = "sync.busy", Sync, Info, Always, None;
    /// Lo spazio del Google Drive dell'utente è pieno.
    ///
    /// Drive lo dice con un `403` e `reason: storageQuotaExceeded`, e fino alla
    /// 2.4.0 arrivava come un `net.http` qualunque — «il server ha risposto con
    /// un errore» — ogni quarto d'ora. Non passa da sé e non è colpa di Rymembra:
    /// `Never`, e una frase che dice dove liberare spazio.
    SyncQuotaExceeded = "sync.quotaExceeded", Sync, Warning, Never, None;
    /// Google non riconosce il client OAuth: `invalid_client`.
    ///
    /// L'identificativo o il segreto scritti nelle Impostazioni non vanno —
    /// uno sbaglio di copia, un client cancellato dalla Console. Separato da
    /// `sync.authExpired` perché il rimedio è un altro: lì si ricollega
    /// l'account, qui si correggono le credenziali, e ricollegare non serve.
    SyncClientInvalid = "sync.clientInvalid", Sync, Warning, Never, None;
    /// Google riconosce il client ma non gli permette questo accesso:
    /// `unauthorized_client`.
    ///
    /// Succede con un client che non è di tipo «App desktop», o con un token di
    /// aggiornamento emesso per un **altro** client — il caso di chi ha cambiato
    /// le credenziali senza ricollegare l'account. Per questo cambiare le
    /// credenziali adesso scollega.
    SyncClientUnauthorized = "sync.clientUnauthorized", Sync, Warning, Never, None;

    // ── cloud ───────────────────────────────────────────────────────────────
    /// La cartella è di un account che su questo PC non è collegato.
    ///
    /// Il caso normale di una cartella arrivata con la sincronia o col backup:
    /// le righe ci sono, ma i byte stanno dietro un consenso che questo PC non
    /// ha dato. Si collega l'account e si ritrova tutto.
    CloudNotConnected = "cloud.notConnected", Cloud, Info, Never, None, { servizio: String };
    /// Il servizio non accetta più il consenso dato: revocato, scaduto, o
    /// cambiata la password.
    CloudAuthExpired = "cloud.authExpired", Cloud, Warning, Never, None, { servizio: String };
    /// Chi era nel browser ha detto di no, o ha chiuso la pagina.
    CloudConsentDenied = "cloud.consentDenied", Cloud, Info, Never, None;
    /// Per quel servizio non c'è un'app dell'utente: va registrata presso la
    /// piattaforma e il suo identificativo scritto in Rymembra. Vale anche per
    /// un conto la cui app è stata tolta.
    CloudClientMissing = "cloud.clientMissing", Cloud, Info, Never, None, { servizio: String };
    /// La piattaforma non accetta l'app: l'identificativo non esiste, il
    /// segreto non è il suo, o l'app non è registrata come serve (piattaforma
    /// desktop, account personali, permessi). `invalid_client` e, durante il
    /// consenso, `unauthorized_client`. Si correggono i dati dell'app;
    /// ricollegare non serve finché non è a posto.
    CloudAppRejected = "cloud.appRejected", Cloud, Warning, Never, None, { servizio: String };
    /// Il conto era stato collegato con un'app che nel frattempo ha cambiato
    /// identificativo: il suo consenso appartiene all'app di prima. Si
    /// ricollega, e cartelle e brani restano dove sono.
    CloudAppChanged = "cloud.appChanged", Cloud, Info, Never, None, { servizio: String };
    /// «Ricollega» con un altro account dello stesso servizio: il consenso è
    /// di un account diverso da quello che si ricollegava. Non si salva
    /// niente e il conto di prima resta com'era (D-92): nominare i due
    /// account è compito della finestrella, che li ha tutti e due. Quello con
    /// cui si è entrati arriva come dato (`account`, vedi
    /// [`ErrorCode::valori_della_frase`]), non come una frase.
    CloudOtherAccount = "cloud.otherAccount", Cloud, Warning, Never, None, { servizio: String, account: String };
    /// L'identificativo dell'app scritto a mano non ha la forma che la
    /// piattaforma gli dà (o il nome dell'app è vuoto o troppo lungo).
    CloudAppIdInvalid = "cloud.appIdInvalid", Cloud, Info, Never, None;
    /// Un'app con lo stesso identificativo c'è già.
    CloudAppDuplicate = "cloud.appDuplicate", Cloud, Info, Never, None;
    /// All'app Google manca il segreto, che il suo client «App desktop»
    /// chiede. Il caso di chi, fino alla 3.1, aveva scritto l'identificativo e
    /// lasciato vuoto il segreto: l'app c'è, e va completata.
    CloudAppSecretMissing = "cloud.appSecretMissing", Cloud, Info, Never, None;
    /// Un gesto che su un brano del cloud non si può fare: Rymembra ha solo il
    /// permesso di leggere.
    CloudReadOnly = "cloud.readOnly", Cloud, Info, Never, None;
    /// Il file non c'è più sul servizio.
    CloudNotFound = "cloud.notFound", Cloud, Warning, Never, None;
    /// Il file è cambiato sul servizio dopo che lo specchio l'ha visto: i byte
    /// che arriverebbero sono di un'altra versione, e sotto la chiave di quella
    /// vecchia la cache mescolerebbe le due (R28-5, D-111). Non si servono: il
    /// brano si ferma invece di finire con l'altra versione, e il prossimo
    /// giro del conto porta la versione nuova. Non ritentabile: fino ad allora
    /// la stessa domanda dà lo stesso rifiuto.
    CloudFileChanged = "cloud.fileChanged", Cloud, Warning, Never, None;
    /// Il servizio ha finito la quota di trasferimento dell'account (MEGA lo
    /// fa a ore). Non si ritenta da soli: passa col tempo, non con un secondo
    /// tentativo.
    CloudQuotaExceeded = "cloud.quotaExceeded", Cloud, Warning, Never, None, { servizio: String, riprova_fra_ms: Option<u64> };
    /// Il servizio non lascia scaricare questo file: su Drive chi l'ha
    /// condiviso ha tolto lo scaricamento, o il file è bloccato
    /// (`cannotDownloadFile`). Non passa riprovando, né ricollegando.
    CloudDownloadForbidden = "cloud.downloadForbidden", Cloud, Warning, Never, None, { servizio: String };
    /// Email, utente o password non accettati (MEGA, WebDAV).
    CloudWrongCredentials = "cloud.wrongCredentials", Cloud, Warning, Never, None;
    /// L'account MEGA ha la verifica in due passaggi: serve il codice.
    CloudTwoFactorRequired = "cloud.twoFactorRequired", Cloud, Info, Never, None;
    /// Il link della cartella MEGA non è un link, o la chiave non apre la
    /// cartella.
    CloudLinkInvalid = "cloud.linkInvalid", Cloud, Warning, Never, None;
    /// Il server non sa servire un pezzo di file (`Range`): senza, ogni salto
    /// sarebbe il brano intero da capo.
    CloudRangeUnsupported = "cloud.rangeUnsupported", Cloud, Warning, Never, None;
    /// Un server WebDAV in `http://`: la password viaggerebbe in chiaro.
    CloudInsecureServer = "cloud.insecureServer", Cloud, Warning, Never, None;
    /// Un indirizzo WebDAV con utente e password dentro
    /// (`https://utente:password@server/…`): tenuto, la password finirebbe in
    /// chiaro nel database e nel diario. Utente e password vanno nei campi.
    CloudCredentialsInAddress = "cloud.credentialsInAddress", Cloud, Warning, Never, None;
    /// Il brano del cloud non ha una copia completa in cache, e l'analisi non
    /// scarica niente apposta. Non è un guasto del file: si misura dopo un
    /// ascolto.
    CloudNotInCache = "cloud.notInCache", Cloud, Info, Never, None;
    /// Un file di una cartella sincronizzata (OneDrive, Dropbox, Google Drive per
    /// desktop) che sta solo in rete: un segnaposto, col contenuto sul server.
    /// Leggerlo lo farebbe scaricare dal client di sincronizzazione — e la
    /// scansione e l'analisi lo farebbero per ogni brano della cartella. Non lo
    /// leggono, e lo dicono (D-101, R25-2). Chi lo suona lo scarica: è il
    /// gesto di chi ascolta.
    CloudOnlineOnly = "cloud.onlineOnly", Cloud, Info, Never, None, { path: String };

    // ── settings ────────────────────────────────────────────────────────────
    /// Le impostazioni salvate sono illeggibili.
    SettingsCorrupt = "settings.corrupt", Settings, Error, Never, None, { quarantined_as: Option<String> };
    /// Un segreto non è recuperabile dal portachiavi.
    SettingsSecretUnavailable = "settings.secretUnavailable", Settings, Warning, Never, None, { key: String };
    /// Last.fm non è configurato.
    SettingsLastfmNotConfigured = "settings.lastfmNotConfigured", Settings, Info, Never, Some("LASTFM_NOT_CONFIGURED");
    /// Nessuna richiesta Last.fm in attesa.
    ///
    /// Il consenso di Last.fm è a due tempi — si chiede un token, l'utente lo
    /// approva nel browser, poi lo si scambia per una sessione — e in mezzo
    /// l'applicazione può essere stata chiusa. Questo codice è quel «in mezzo»:
    /// non è un guasto, è che il primo tempo va rifatto.
    SettingsLastfmNoPendingToken = "settings.lastfmNoPendingToken", Settings, Info, Never, Some("LASTFM_NO_PENDING_TOKEN");
    /// ListenBrainz non è configurato.
    ///
    /// Un codice suo e non uno condiviso con Last.fm: quel che manca è diverso —
    /// là una chiave, un segreto e un consenso nel browser, qui un token
    /// incollato da una pagina — e il messaggio che porta l'utente a rimediare
    /// non può essere lo stesso.
    SettingsListenbrainzNotConfigured = "settings.listenbrainzNotConfigured", Settings, Info, Never, None;
    /// Il servizio di scrobbling ha rifiutato le credenziali.
    ///
    /// Non ritentabile, e qui è la distinzione che conta: una coda di ascolti
    /// che riprova all'infinito con una sessione revocata è una coda che non si
    /// svuota più. Chi lo riceve **scollega** e lo dice.
    SettingsScrobbleAuthRejected = "settings.scrobbleAuthRejected", Settings, Warning, Never, None, { service: String };
    /// Il servizio di scrobbling ha rifiutato l'ascolto.
    ///
    /// L'ascolto, non le credenziali: un artista vuoto, una data fuori
    /// dall'intervallo ammesso, un documento troppo grande. Rimandarlo darebbe
    /// lo stesso rifiuto per sempre, quindi non si rimanda — si dice quale e
    /// perché.
    SettingsScrobbleRejected = "settings.scrobbleRejected", Settings, Warning, Never, None, { service: String, detail: Option<String> };
    /// Il profilo da esportare supera i limiti che la sua lettura ammette: su un
    /// altro computer nessuna versione lo saprebbe riaprire.
    ///
    /// Un codice suo e non `fs.writeFailed`: il disco non c'entra, e la frase
    /// di quello («controlla lo spazio libero e i permessi») manderebbe a
    /// cercare il guasto nel posto sbagliato. Non si scrive niente, e il profilo
    /// di prima resta com'è. `voce` è la voce dell'archivio troppo grande, con i
    /// suoi `byte` e il `limite`; quando a sforare è il **numero** delle voci,
    /// `voce` è vuota e `byte`/`limite` contano voci, non byte. Il dettaglio per
    /// esteso sta nella causa. Mai ritentabile: lo stesso profilo dà lo stesso
    /// rifiuto.
    ProfileTooLarge = "profile.tooLarge", Settings, Warning, Never, None, { voce: String, byte: u64, limite: u64 };

    // ── ia ──────────────────────────────────────────────────────────────────
    /// Nessun modello configurato.
    ///
    /// `Info` e non `Warning`: non è un guasto, è la condizione di chiunque non
    /// sia mai passato da Impostazioni › Modelli IA — cioè quella normale.
    IaNotConfigured = "ia.notConfigured", Ia, Info, Never, None;
    /// Il profilo c'è, ma manca l'indirizzo o il nome del modello.
    ///
    /// I quattro codici che seguono erano tutti [`ErrorCode::IaNotConfigured`],
    /// cioè «nessun modello è configurato» a schermo anche quando il modello
    /// c'era e la pagina dei modelli lo mostrava (R10-6): il motivo vero stava
    /// solo nel messaggio tecnico, che non si traduce.
    IaProfileIncomplete = "ia.profileIncomplete", Ia, Info, Never, None;
    /// Il fornitore vuole una chiave, e il profilo non ce l'ha.
    IaKeyMissing = "ia.keyMissing", Ia, Info, Never, None;
    /// La chiave del profilo è stata scritta per un altro indirizzo: dopo un
    /// cambio d'origine non parte verso quello nuovo, e va scritta di nuovo.
    IaKeyForOtherOrigin = "ia.keyForOtherOrigin", Ia, Info, Never, None;
    /// I profili salvati sono già quanti se ne possono tenere.
    IaTooManyProfiles = "ia.tooManyProfiles", Ia, Info, Never, None;
    /// Il fornitore ha rifiutato la chiave.
    ///
    /// Un codice suo invece del `net.http` con dentro un 401, perché è l'unico
    /// guasto di questa famiglia che ha un rimedio preciso: la chiave si
    /// riscrive, e la frase deve dire quella e non «errore 401».
    IaUnauthorized = "ia.unauthorized", Ia, Warning, Never, None, { provider: String };
    /// Il fornitore non conosce quel modello.
    IaModelUnknown = "ia.modelUnknown", Ia, Warning, Never, None, { model: String };
    /// La risposta non ha la forma attesa.
    ///
    /// Un servizio che dice di parlare come OpenAI e non lo fa, oppure un flusso
    /// che finisce a metà di un evento. Il dettaglio porta il pezzo che non si è
    /// capito, accorciato: è l'unica informazione che permetta di distinguere un
    /// difetto del servizio da uno nostro.
    IaBadResponse = "ia.badResponse", Ia, Warning, Never, None, { detail: Option<String> };
    /// Un indirizzo in chiaro che non è questo computer.
    ///
    /// `Error` e non `Warning`: non è un tentativo andato male, è una
    /// configurazione che chiederebbe di mandare il documento di una skin in
    /// chiaro a un estraneo. Non parte, e lo dice nominando l'ospite.
    IaNotLoopback = "ia.notLoopback", Ia, Error, Never, None, { host: String };
    /// Il servizio locale non risponde.
    ///
    /// Ollama e LM Studio non sono servizi remoti: sono programmi che girano su
    /// questo computer e che possono semplicemente non essere accesi. Dirlo con
    /// `net.offline` — «non c'è rete» — manderebbe a controllare il router chi
    /// deve invece premere Avvia in un'altra finestra. `Always` perché il rimedio
    /// è accendere e riprovare, e allora funziona davvero.
    IaLocalServerDown = "ia.localServerDown", Ia, Warning, Always, None, { url: String };
    /// C'è già una conversazione in corso.
    ///
    /// Una alla volta di proposito: due generazioni sullo stesso documento si
    /// scriverebbero addosso a vicenda, e chi guarda non saprebbe quale delle due
    /// ha vinto. `Info` e `Always`: non è un guasto, è un «aspetta che finisca», e
    /// appena la prima finisce la stessa richiesta passa.
    IaBusy = "ia.busy", Ia, Info, Always, None;

    /// Il servizio ha accettato la richiesta e ha chiuso senza rispondere.
    ///
    /// Distinto da [`ErrorCode::IaBadResponse`] perché il rimedio è l'opposto.
    /// `badResponse` vuol dire che dall'altra parte non c'era un flusso — un
    /// indirizzo che punta a una pagina web, un servizio che parla un altro
    /// protocollo — ed è inutile riprovare finché non si cambia qualcosa.
    /// Questo vuol dire che il flusso c'era, ben formato, e dentro non è
    /// arrivato niente: succede sui modelli gratuiti quando la coda del
    /// fornitore a valle scade, e la stessa richiesta un minuto dopo funziona.
    /// `Always`, quindi: è la differenza fra «riprova» e «cambia indirizzo».
    IaNoAnswer = "ia.noAnswer", Ia, Warning, Always, None;
    /// Il servizio ha risposto con un rimando (`3xx`), e il client non lo segue.
    ///
    /// Il profilo manda la chiave e la conversazione all'indirizzo che l'utente
    /// ha scritto, e a nessun altro: un rimando che portasse altrove porterebbe
    /// altrove la chiave. Quel che si corregge è l'indirizzo di base — scritto
    /// senza la barra, o col dominio di prima —, e il posto dove il servizio
    /// voleva mandare la richiesta sta nella causa, per il diario. Prima usciva
    /// come `net.http`: «il server ha risposto con un errore», con una riga
    /// italiana sotto. Mai ritentabile: lo stesso indirizzo dà lo stesso rimando.
    IaAddressMoved = "ia.addressMoved", Ia, Warning, Never, None;

    // ── ipc ─────────────────────────────────────────────────────────────────
    /// Nessun gestore registrato per questo canale.
    IpcHandlerMissing = "ipc.handlerMissing", Ipc, Error, Never, None, { channel: String };
    /// Il nucleo non risponde.
    IpcBackendUnreachable = "ipc.backendUnreachable", Ipc, Error, Always, Some("BACKEND_UNREACHABLE");
    /// Gli argomenti non hanno la forma attesa.
    IpcPayloadInvalid = "ipc.payloadInvalid", Ipc, Error, Never, None, { channel: String, detail: Option<String> };

    // ── internal ────────────────────────────────────────────────────────────
    /// Il ripiego universale.
    ///
    /// Esiste perché la promessa del nucleo è che QUALSIASI guasto abbia una
    /// rappresentazione valida. Se compare nei log, è un candidato a diventare
    /// un codice proprio.
    InternalUnexpected = "internal.unexpected", Internal, Error, Never, None, { detail: Option<String> };
    /// Un'invariante è stata violata: da qui in poi lo stato non è affidabile.
    InternalInvariantViolated = "internal.invariantViolated", Internal, Fatal, Never, None, { what: String };
    /// Operazione annullata.
    ///
    /// `Info`, non `Error`: un annullamento voluto non deve inquinare la
    /// diagnostica. E non è ritentabile — ritentare ciò che è stato annullato è
    /// il contrario di quello che è stato chiesto. Nel vecchio albero arrivava
    /// come `new Error('Aborted')` e finiva nei log accanto ai guasti veri.
    InternalAborted = "internal.aborted", Internal, Info, Never, None, { what: Option<String> };
    /// Scadenza superata da un'operazione con limite di tempo.
    InternalTimeout = "internal.timeout", Internal, Warning, Always, None, { what: String, timeout_ms: u64 };
}

impl ErrorCode {
    /// Ritentare ha senso?
    ///
    /// Quasi sempre è una proprietà del solo codice. L'unica eccezione è HTTP,
    /// dove dipende dallo stato: e sta scritta qui, in un posto, invece che
    /// nella funzione di classificazione di ciascun chiamante — che è come il
    /// vecchio albero è finito con due default opposti.
    #[must_use]
    pub fn is_retryable(&self) -> bool {
        match self.kind().retry_rule() {
            RetryRule::Always => true,
            RetryRule::Never => false,
            RetryRule::HttpStatus => match self {
                Self::NetHttp { status, .. } => http_retryable(*status),
                _ => false,
            },
        }
    }

    /// La chiave di traduzione del messaggio da mostrare.
    #[must_use]
    pub const fn i18n_key(&self) -> &'static str {
        self.kind().i18n_key()
    }

    /// I dati del codice che la sua frase, o la finestra, possono nominare.
    ///
    /// # Perché un elenco scritto a mano
    ///
    /// Un errore porta molti parametri (un percorso, un indirizzo, due
    /// versioni) e quasi tutti sono per il diario: un indirizzo firmato, il nome
    /// di un file dell'utente. Quel che attraversa il confine verso la finestra
    /// è solo quel che questo elenco dice, codice per codice — gli altri non
    /// partono, e un codice nuovo non fa partire niente finché qualcuno non lo
    /// scrive qui. I nomi sono quelli dei segnaposto `{nome}` delle frasi, e
    /// la finestra li passa a `tSe`.
    ///
    /// Mai nel diario: un dato che ha un posto qui può essere l'indirizzo di
    /// posta di un account, e il diario si allega alle segnalazioni.
    #[must_use]
    pub fn valori_della_frase(&self) -> Vec<(&'static str, String)> {
        match self {
            Self::CloudOtherAccount { account, .. } if !account.trim().is_empty() => {
                vec![("ottenuto", account.trim().to_owned())]
            }
            // Due numeri fissi di Rymembra, non dati dell'utente.
            Self::LibraryTooManyPins { massimo } => vec![("massimo", massimo.to_string())],
            Self::LibraryCoverTooLarge { limite_mib } => vec![("limite", limite_mib.to_string())],
            _ => Vec::new(),
        }
    }
}

impl ErrorCodeKind {
    /// Ritrova il codice a partire da quello che usava il vecchio albero.
    ///
    /// I codici a parametro viaggiavano come `PREFISSO:payload` (per esempio
    /// `BINARY_MISSING:yt-dlp:resources/bin`), quindi dopo il confronto esatto
    /// si prova anche la sola parte prima dei due punti. L'ordine conta: un
    /// codice esatto non deve essere scavalcato da un prefisso.
    #[must_use]
    pub fn from_legacy_code(raw: &str) -> Option<Self> {
        if let Some(exact) = Self::ALL.iter().find(|k| k.legacy_code() == Some(raw)) {
            return Some(*exact);
        }
        let prefix = raw.split(':').next().unwrap_or(raw);
        Self::ALL
            .iter()
            .find(|k| k.legacy_code() == Some(prefix))
            .copied()
    }
}

#[cfg(test)]
mod prove {
    use super::*;

    #[test]
    fn db_locked_e_ritentabile() {
        // Non è una tautologia sul catalogo: `db.locked` era dichiarato qui e
        // **non prodotto da nessuna riga** — ogni `rusqlite::Error` diventava
        // `db.queryFailed`, che è `Never`. Il risultato era che un database
        // occupato per mezzo secondo dalla scansione si raccontava come un
        // guasto definitivo con il consiglio di riavviare l'applicazione.
        //
        // Da qui passa la sola proprietà che giustifica l'esistenza del codice:
        // chi lo riceve può ritentare. Se qualcuno lo portasse a `Never`, la
        // distinzione introdotta da `codice_da_sqlite` non servirebbe più a
        // niente e questa prova è l'unica cosa che se ne accorge.
        assert!(ErrorCode::DbLocked.is_retryable());
        assert_eq!(ErrorCodeKind::DbLocked.severity(), Severity::Warning);

        // E i suoi tre vicini nuovi, che non sono ritentabili alla stessa
        // maniera: sono i tre casi in cui aspettare non cambia l'esito.
        assert!(!ErrorCode::DbReadOnly.is_retryable());
        assert!(
            !ErrorCode::DbIoFailed { detail: None }.is_retryable(),
            "un disco che sbaglia a leggere non guarisce ritentando"
        );
        assert!(
            !ErrorCode::DbQueryFailed { detail: None }.is_retryable(),
            "il ripiego resta quel che era"
        );
        // La rete invece torna, ed è la stessa scelta di `fs.networkUnavailable`.
        assert!(ErrorCode::DbNetworkPath { path: None }.is_retryable());
        assert!(ErrorCode::FsNetworkUnavailable { path: None }.is_retryable());
        // E il doppione: chi rifà l'operazione rilegge, e la riga che si
        // contendeva c'è già. È la differenza con il ripiego, che resta `Never`.
        assert!(ErrorCode::DbDuplicate { detail: None }.is_retryable());
    }

    #[test]
    fn senza_cestino_non_si_ritenta_da_soli() {
        // La guardia di «Elimina dal disco» su un'unità di rete: la stessa
        // richiesta senza conferma riceve la stessa risposta, e un ritentativo
        // automatico sarebbe il modo di ripeterla all'infinito. Chi la riceve
        // deve **chiedere**, non riprovare.
        let senza = ErrorCode::FsNoRecycleBin {
            path: r"\\nas\musica\a.flac".to_owned(),
        };
        assert!(!senza.is_retryable());
        assert_eq!(senza.kind().domain(), Domain::Fs);
        assert_eq!(senza.i18n_key(), "errors.fs.noRecycleBin");
    }

    #[test]
    fn un_profilo_troppo_grande_ha_il_suo_codice() {
        // Un profilo che la lettura rifiuterebbe (troppe voci, o una voce oltre
        // il tetto) non è un disco pieno: `fs.writeFailed` diceva «controlla lo
        // spazio libero e i permessi», cioè il rimedio sbagliato. Ritentare dà
        // lo stesso rifiuto, e la frase è la sua.
        let troppo = ErrorCode::ProfileTooLarge {
            voce: "biblioteca.json".to_owned(),
            byte: 300 * 1024 * 1024,
            limite: 256 * 1024 * 1024,
        };
        assert!(!troppo.is_retryable());
        assert_eq!(troppo.kind().severity(), Severity::Warning);
        assert_eq!(troppo.kind().code(), "profile.tooLarge");
        assert_eq!(troppo.i18n_key(), "errors.profile.tooLarge");
    }

    #[test]
    fn un_rifiuto_del_lettore_non_si_riprova() {
        // La scansione tratta `metadata.tagReadFailed` come un rifiuto **del
        // file** — lo ricorda in `file_illeggibili` e non riapre il file finché
        // non cambia — e il catalogo lo diceva ritentabile. La regola della
        // finestra è «avviso ritentabile = tasto Riprova»: il primo comando che
        // lo mostrasse offrirebbe di rileggere un file che il lettore rifiuterà
        // identico. Un lettore che cade invece è un'altra cosa, e la scansione
        // lo tratta a parte (`Mancato::Caduto`), non da questa regola.
        assert!(!ErrorCode::MetadataTagReadFailed { path: None }.is_retryable());
        assert_eq!(
            ErrorCodeKind::MetadataTagReadFailed.severity(),
            Severity::Warning
        );
    }

    #[test]
    fn i_guasti_del_database_stanno_tutti_nel_dominio_del_database() {
        // Il dominio guida il routing dei log e il raggruppamento nella UI: un
        // codice `db.*` classificato `Fs` comparirebbe sotto «file» in ogni
        // cruscotto, ed è il genere di svista che si nota un anno dopo.
        for kind in ErrorCodeKind::ALL {
            if kind.code().starts_with("db.") {
                assert_eq!(
                    kind.domain(),
                    Domain::Db,
                    "{} non è nel dominio del database",
                    kind.code()
                );
            }
        }
    }
}
