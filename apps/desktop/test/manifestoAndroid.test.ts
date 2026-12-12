/**
 * Il manifesto e le risorse dell'APK: le righe che non danno errori quando
 * mancano, e si scoprono soltanto sul telefono.
 *
 * - **Chi entra nella sessione** (R03-1, D-33, D-34). Un orologio o un
 *   telecomando con l'accesso alle notifiche entra se Media3 lo dice fidato, e
 *   Media3 per dirlo deve vedere il suo pacchetto: con targetSdk ≥ 30 lo vede
 *   solo se `<queries>` lo nomina. L'Assistente entra per pacchetto e
 *   certificato, come Android Auto: anche lui va nominato, o `getPackageUid`
 *   non lo trova.
 * - **Le icone delle schede dell'auto** (R11-5). Si prendono per nome
 *   (`android.resource://…/drawable/auto_*`), e la riduzione delle risorse
 *   della build di rilascio le toglie: `res/raw/keep.xml` le tiene.
 * - **Le metriche della WebView** (R11-7): Rymembra non manda niente a nessuno,
 *   e la WebView di sistema lo farebbe per lei senza l'opt-out del manifesto.
 * - **Il verso** (R14b-13, D-77): il telefono in verticale; tablet e pieghevoli
 *   aperti liberi, coi fogli, le notifiche e la terza colonna dentro i bordi.
 */
import { test } from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";

const APP = "../src-tauri/gen/android/app/";
const leggi = (percorso: string) => readFileSync(new URL(percorso, import.meta.url), "utf8");
const manifesto = leggi(`${APP}src/main/AndroidManifest.xml`).replace(/<!--[\s\S]*?-->/g, "");
const KOTLIN = `${APP}src/main/java/io/github/federicobaratti/rymembra/`;

/** Il blocco `<queries>` del manifesto, senza commenti. */
function interrogazioni(): string {
  const blocco = /<queries>([\s\S]*?)<\/queries>/.exec(manifesto);
  assert.ok(blocco, "il manifesto non ha <queries>");
  return blocco[1] ?? "";
}

test("gli ascoltatori delle notifiche si vedono: gli orologi e i telecomandi entrano (D-33)", () => {
  assert.match(
    interrogazioni(),
    /<intent>\s*<action\s+android:name="android\.service\.notification\.NotificationListenerService"\s*\/>\s*<\/intent>/,
  );
});

test("l'Assistente entra per pacchetto e certificato, come Android Auto (D-34)", () => {
  const controllori = leggi(`${KOTLIN}Controllori.kt`);
  for (const [pacchetto, certificato] of [
    // Dall'elenco dei chiamanti ammessi di UAMP, le chiavi di rilascio.
    [
      "com.google.android.googlequicksearchbox",
      "f0fd6c5b410f25cb25c3b53346c8972fae30f8ee7411df910480ad6b2d60db83",
    ],
    [
      "com.google.android.carassistant",
      "74b6fbf710e8d90d44d340125889b42306a62c4379d0e5a66220e3a68abf90e2",
    ],
  ]) {
    assert.match(interrogazioni(), new RegExp(`<package\\s+android:name="${pacchetto.replace(/\./g, "\\.")}"`));
    assert.ok(controllori.includes(`"${pacchetto}"`), `Controllori non nomina ${pacchetto}`);
    assert.ok(controllori.includes(`"${certificato}"`), `Controllori non conosce il certificato di ${pacchetto}`);
  }
});

test("le icone delle schede dell'auto, prese per nome, restano nella build di rilascio", () => {
  const biblioteca = leggi(`${KOTLIN}Biblioteca.kt`);
  const perNome = [...biblioteca.matchAll(/"(auto_[a-z_]+)"/g)].map((m) => m[1] ?? "");
  assert.ok(perNome.length >= 4, "Biblioteca non prende più icone per nome?");
  const tieni = leggi(`${APP}src/main/res/raw/keep.xml`);
  const regola = /tools:keep="([^"]*)"/.exec(tieni)?.[1] ?? "";
  const voci = regola.split(",").map((v) => v.trim());
  for (const nome of perNome) {
    const tenuta = voci.some((voce) => {
      const [tipo, schema] = voce.replace(/^@/, "").split("/");
      if (tipo !== "drawable" || schema === undefined) return false;
      return new RegExp(`^${schema.replace(/\*/g, ".*")}$`).test(nome);
    });
    assert.ok(tenuta, `drawable/${nome} non è in res/raw/keep.xml: la riduzione delle risorse la toglie`);
  }
});

test("i metodi che wry chiama per nome e nessuna regola teneva restano", () => {
  const regole = leggi(`${APP}proguard-rules.pro`).replace(/#.*$/gm, "");
  assert.match(regole, /void clearAllBrowsingData\(\);/);
  assert.match(regole, /java\.lang\.String getCookies\(java\.lang\.String\);/);
  assert.match(regole, /-keepattributes[^\n]*RuntimeVisibleAnnotations/);
});

test("la WebView di sistema non manda metriche d'uso a nome di Rymembra", () => {
  assert.match(
    manifesto,
    /<meta-data\s+android:name="android\.webkit\.WebView\.MetricsOptOut"\s+android:value="true"\s*\/>/,
  );
});

test("il telefono resta in verticale, tablet e pieghevoli aperti girano (D-77)", () => {
  // Il manifesto dice «verticale»: un telefono non parte mai di lato.
  const attivita = /<activity\b[^>]*android:name="\.MainActivity"[^>]*>/.exec(manifesto)?.[0] ?? "";
  assert.ok(attivita, "MainActivity non c'è");
  assert.match(attivita, /android:screenOrientation="portrait"/);
  // Un pieghevole che si apre non ricrea l'attività: il verso si rifà nel cambio di configurazione.
  assert.match(attivita, /android:configChanges="[^"]*\bsmallestScreenSize\b/);
  // Lo scanner del QR resta in verticale ovunque.
  const scanner = /<activity\b[^>]*android:name="\.ScansioneQr"[^>]*>/.exec(manifesto)?.[0] ?? "";
  assert.match(scanner, /android:screenOrientation="portrait"/);

  // Libero da 600 dp sul lato corto, la soglia di Android per gli schermi grandi.
  const codice = leggi(`${KOTLIN}MainActivity.kt`).replace(/\/\*[\s\S]*?\*\/|\/\/.*$/gm, "");
  assert.match(codice, /SCHERMO_GRANDE_DP = 600\b/);
  assert.match(
    codice,
    /smallestScreenWidthDp >= SCHERMO_GRANDE_DP\) ActivityInfo\.SCREEN_ORIENTATION_UNSPECIFIED\s+else ActivityInfo\.SCREEN_ORIENTATION_PORTRAIT/,
  );
  // Prima di disegnare, e a ogni cambio di configurazione.
  const nascita = /override fun onCreate\(savedInstanceState: Bundle\?\) \{[\s\S]*?super\.onCreate\(/.exec(codice)?.[0] ?? "";
  assert.match(nascita, /scegliIlVerso\(resources\.configuration\)/);
  assert.match(
    codice,
    /override fun onConfigurationChanged\(newConfig: Configuration\) \{\s*super\.onConfigurationChanged\(newConfig\)\s*scegliIlVerso\(newConfig\)/,
  );

  // Di lato il ritaglio della fotocamera sta su un fianco: chi galleggia ne tiene conto.
  const fogli = leggi("../src/stile/telefono-fogli.css");
  const foglio = /:root\[data-forma="telefono"\] \.foglio \{[^}]*\}/.exec(fogli)?.[0] ?? "";
  assert.match(foglio, /left: var\(--riquadro-sinistra, 0px\)/);
  assert.match(foglio, /right: var\(--riquadro-destra, 0px\)/);
  assert.match(foglio, /max-width: 640px/);
  const telefono = leggi("../src/stile/telefono.css");
  const pila = /:root\[data-forma="telefono"\] \.pila-toast \{[^}]*\}/.exec(telefono)?.[0] ?? "";
  assert.match(pila, /left: calc\(var\(--riquadro-sinistra, 0px\)/);
  assert.match(pila, /right: calc\(var\(--riquadro-destra, 0px\)/);
  // La terza colonna, sul tablet, è il lettore: fissa a destra, fuori dalle barre.
  const colonna = /:root\[data-forma="telefono"\] \.posto-column \{[^}]*\}/.exec(telefono)?.[0] ?? "";
  assert.match(colonna, /position: fixed/);
  assert.match(colonna, /var\(--riquadro-alto, 0px\) var\(--riquadro-destra, 0px\) var\(--riquadro-basso, 0px\)/);
});

// ── «Resta attiva in sottofondo» (F6, `Presenza.kt`) ─────────────────────────

/** Un sorgente Kotlin, senza commenti: i commenti nominano quel che il codice non usa. */
const kotlin = (nome: string) =>
  leggi(`${KOTLIN}${nome}`).replace(/\/\*[\s\S]*?\*\/|\/\/.*$/gm, "");

/** I permessi che il manifesto chiede, per nome corto. */
function permessiChiesti(): Set<string> {
  return new Set(
    [...manifesto.matchAll(/<uses-permission\s+android:name="android\.permission\.([A-Z_]+)"/g)].map(
      (m) => m[1] ?? "",
    ),
  );
}

test("il servizio del sottofondo è connectedDevice, interno, e ha tutto quel che Android 14 vuole", () => {
  const servizio = /<service\b[^>]*android:name="\.Presenza"[^>]*>/.exec(manifesto)?.[0] ?? "";
  assert.ok(servizio, "il servizio .Presenza non c'è");
  assert.match(servizio, /android:foregroundServiceType="connectedDevice"/);
  assert.match(servizio, /android:exported="false"/, "lo avvia solo l'app");

  const permessi = permessiChiesti();
  assert.ok(permessi.has("FOREGROUND_SERVICE"));
  assert.ok(
    permessi.has("FOREGROUND_SERVICE_CONNECTED_DEVICE"),
    "senza il permesso del tipo, da Android 14 startForeground dà SecurityException",
  );
  // Uno dei prerequisiti di `connectedDevice` (developer.android.com, «Foreground
  // service types»): senza, ancora SecurityException, e solo sul telefono.
  const prerequisiti = ["CHANGE_NETWORK_STATE", "CHANGE_WIFI_STATE", "CHANGE_WIFI_MULTICAST_STATE", "NFC", "TRANSMIT_IR"];
  assert.ok(
    prerequisiti.some((p) => permessi.has(p)),
    `connectedDevice vuole uno fra ${prerequisiti.join(", ")}`,
  );
});

test("Presenza passa il tipo giusto a startForeground e risorge da sola", () => {
  const presenza = kotlin("Presenza.kt");
  assert.match(presenza, /startForeground\(ID, notifica, ServiceInfo\.FOREGROUND_SERVICE_TYPE_CONNECTED_DEVICE\)/);
  assert.match(presenza, /return START_STICKY/);
  // Il tasto «Spegni» e la notifica minima: canale a bassa importanza.
  assert.match(presenza, /IMPORTANCE_LOW/);
  assert.match(presenza, /addAction\(/);
});

test("il risparmio batteria si toglie dalla pagina di sistema, non con la richiesta diretta", () => {
  // La policy di Google Play vieta `REQUEST_IGNORE_BATTERY_OPTIMIZATIONS` a chi
  // non rompe il proprio compito senza (developer.android.com, «Doze e App
  // Standby»): il pulsante apre l'elenco, e basta.
  assert.ok(!permessiChiesti().has("REQUEST_IGNORE_BATTERY_OPTIMIZATIONS"));
  assert.doesNotMatch(manifesto, /REQUEST_IGNORE_BATTERY_OPTIMIZATIONS/);
  for (const nome of ["Presenza.kt", "Ponte.kt", "Permessi.kt", "MainActivity.kt"]) {
    assert.doesNotMatch(kotlin(nome), /ACTION_REQUEST_IGNORE_BATTERY_OPTIMIZATIONS/, nome);
  }
  assert.match(kotlin("Presenza.kt"), /Settings\.ACTION_IGNORE_BATTERY_OPTIMIZATION_SETTINGS/);
});

test("tolta dalle recenti, con il sottofondo acceso, la musica ferma non si spegne", () => {
  const musica = kotlin("ServizioMusica.kt");
  const da = musica.indexOf("override fun onTaskRemoved");
  assert.ok(da >= 0, "manca onTaskRemoved");
  const corpo = musica.slice(da, musica.indexOf("override fun onDestroy"));
  assert.ok(
    corpo.indexOf("Presenza.voluto(this)") >= 0 &&
      corpo.indexOf("Presenza.voluto(this)") < corpo.indexOf("stopSelf()"),
    "onTaskRemoved deve guardare il sottofondo prima di fermarsi",
  );
});

test("la notifica del sottofondo ha le sue frasi in inglese e in italiano, e la sua icona", () => {
  const nomi = [
    "presenza_canale",
    "presenza_titolo",
    "presenza_titolo_uno",
    "presenza_titolo_piu",
    "presenza_titolo_riposo",
    "presenza_testo_riposo",
    "presenza_spegni",
  ];
  for (const cartella of ["values", "values-it"]) {
    const frasi = leggi(`${APP}src/main/res/${cartella}/strings.xml`);
    for (const nome of nomi) {
      assert.match(frasi, new RegExp(`<string name="${nome}">`), `${cartella}: manca ${nome}`);
    }
  }
  const icona = leggi(`${APP}src/main/res/drawable/notifica_presenza.xml`);
  assert.match(icona, /<vector\b/);
});

// ── il ricevitore dei tasti multimediali (F7, #5) ───────────────────────────

test("il ricevitore dei tasti è dichiarato, spento di serie, e fa partire il servizio solo col nucleo", () => {
  const ricevitore =
    /<receiver\b[^>]*android:name="\.RicevitoreTasti"[^>]*>[\s\S]*?<\/receiver>/.exec(manifesto)?.[0] ?? "";
  assert.ok(ricevitore, "il ricevitore .RicevitoreTasti non c'è nel manifesto");
  // Spento di serie: a nucleo spento il play farebbe nascere il servizio in
  // primo piano senza che suoni niente, e Android chiude l'app.
  assert.match(ricevitore, /android:enabled="false"/);
  // Esportato: il tasto lo manda il sistema.
  assert.match(ricevitore, /android:exported="true"/);
  assert.match(ricevitore, /<action\s+android:name="android\.intent\.action\.MEDIA_BUTTON"\s*\/>/);

  // È quello di Media3, con un solo punto cambiato: il guardiano. Lo stato di
  // un componente sopravvive al riavvio e il sottofondo no.
  const classe = kotlin("RicevitoreTasti.kt");
  assert.match(classe, /import androidx\.media3\.session\.MediaButtonReceiver/);
  assert.match(classe, /class RicevitoreTasti : MediaButtonReceiver\(\)/);
  assert.match(
    classe,
    /override fun shouldStartForegroundService\(context: Context, intent: Intent\): Boolean =\s*puoPartireDaFuori\(context\)/,
  );
  // La regola sta lì, una volta sola: la usano anche il widget e il riquadro.
  assert.match(
    classe,
    /fun puoPartireDaFuori\(contesto: Context\): Boolean = Nucleo\.pronto && Presenza\.voluto\(contesto\)/,
  );
});

// ── widget e riquadro delle Impostazioni rapide (tappa 5) ──────────────────

test("il widget è dichiarato col suo provider, e i suoi tasti vanno a un ricevitore non esportato", () => {
  const widget = ricevitore("WidgetLettore");
  assert.match(widget, /android:exported="true"/);
  assert.match(widget, /<action android:name="android\.appwidget\.action\.APPWIDGET_UPDATE" \/>/);
  assert.match(widget, /android:resource="@xml\/widget_lettore"/);
  // Un'altra app non deve poter comandare la musica: i tasti li riceve un
  // componente che solo i `PendingIntent` di Rymembra raggiungono.
  assert.doesNotMatch(widget, /widget\.(RIPRENDI|PAUSA|AVANTI|INDIETRO)/);
  const tasti = ricevitore("TastiWidget");
  assert.match(tasti, /android:exported="false"/);
  assert.doesNotMatch(tasti, /<intent-filter/);

  const codice = kotlin("WidgetLettore.kt");
  // Niente servizio in primo piano da un tasto senza nucleo: la lezione di `RicevitoreTasti`.
  assert.doesNotMatch(codice, /startForegroundService|startService/);
  assert.match(codice, /RicevitoreTasti\.puoPartireDaFuori\(contesto\)/);
  assert.match(codice, /PendingIntent\.FLAG_IMMUTABLE/);
  assert.doesNotMatch(codice, /FLAG_MUTABLE/);
  // Nessun timer: lo ridisegnano la sessione e il nucleo.
  assert.match(leggi(`${APP}src/main/res/xml/widget_lettore.xml`), /android:updatePeriodMillis="0"/);
  assert.match(kotlin("Sessione.kt"), /WidgetLettore\.aggiorna\(contesto, scheda\)/);
  assert.match(kotlin("Nucleo.kt"), /WidgetLettore\.rinfresca\(contesto\)/);
});

test("le scorciatoie dell'icona sono tutte dinamiche, e arrivano all'attività che c'è", () => {
  // Una scorciatoia del manifesto parte sempre con `CLEAR_TASK`: distruggerebbe la finestra.
  assert.doesNotMatch(manifesto, /android\.app\.shortcuts/);
  const scorciatoie = kotlin("Scorciatoie.kt");
  assert.match(scorciatoie, /addFlags\(Intent\.FLAG_ACTIVITY_SINGLE_TOP or Intent\.FLAG_ACTIVITY_CLEAR_TOP\)/);
  assert.doesNotMatch(scorciatoie, /CLEAR_TASK/);
  // «Cerca» in testa, sempre, e pubblicata dall'attività appena nasce.
  assert.match(scorciatoie, /setDynamicShortcuts\(listOf\(cerca\(contesto\)\) \+ elenco\)/);
  const attivita = kotlin("MainActivity.kt");
  assert.match(attivita, /Scorciatoie\.pubblicaCerca\(this\)/);
  // Come un link: una volta all'avvio, e a ogni intento nuovo che non viene dalle Recenti.
  const nuovo = /override fun onNewIntent[\s\S]*?\n  }\n/.exec(attivita)?.[0] ?? "";
  assert.ok(nuovo.indexOf("if (dalleRecenti(sano)) return") < nuovo.indexOf("apriDaIntento(sano)"));
  assert.match(attivita, /if \(savedInstanceState == null && !dalleRecenti\(intent\)\) \{[\s\S]*?apriDaIntento\(intent\)/);
  for (const lingua of ["values", "values-it"]) {
    const testi = leggi(`${APP}src/main/res/${lingua}/strings.xml`);
    for (const nome of ["scorciatoia_cerca", "scorciatoia_cerca_lunga"]) {
      assert.match(testi, new RegExp(`<string name="${nome}">[^<]+</string>`), `${lingua}: manca ${nome}`);
    }
  }
});

test("il riquadro delle Impostazioni rapide lo lega solo il sistema, e segue la stessa regola", () => {
  const servizio =
    /<service\b[^>]*android:name="\.RiquadroLettore"[^>]*>[\s\S]*?<\/service>/.exec(manifesto)?.[0] ?? "";
  assert.ok(servizio, "il servizio .RiquadroLettore non c'è nel manifesto");
  assert.match(servizio, /android:permission="android\.permission\.BIND_QUICK_SETTINGS_TILE"/);
  assert.match(servizio, /<action android:name="android\.service\.quicksettings\.action\.QS_TILE" \/>/);
  const codice = kotlin("RiquadroLettore.kt");
  assert.match(codice, /RicevitoreTasti\.puoPartireDaFuori\(this\)/);
  // Da Android 14 l'intento semplice non si accetta più: il `PendingIntent`.
  assert.match(codice, /SDK_INT >= Build\.VERSION_CODES\.UPSIDE_DOWN_CAKE\)[\s\S]*?startActivityAndCollapse\(Sessione\.ritorno\(this\)\)/);
  assert.match(codice, /if \(isLocked\) unlockAndRun\(esegui\)/);
  for (const lingua of ["values", "values-it"]) {
    const testi = leggi(`${APP}src/main/res/${lingua}/strings.xml`);
    for (const nome of ["widget_descrizione", "widget_niente", "widget_suona", "widget_pausa", "widget_avanti", "widget_indietro"]) {
      assert.match(testi, new RegExp(`<string name="${nome}">[^<]+</string>`), `${lingua}: manca ${nome}`);
    }
    // Un apostrofo senza la barra rovescia davanti non si compila: aapt ferma la build, come è successo alla frase inglese del widget.
    assert.doesNotMatch(testi, /<string name="[^"]+">(?!")[^<]*?(?<!\\)'/, `${lingua}: un apostrofo senza barra`);
  }
});

test("solo il sottofondo accende il ricevitore, da un posto solo, e Biblioteca non dice più che manca", () => {
  const presenza = kotlin("Presenza.kt");
  // Un solo punto in tutto il codice che cambia lo stato del componente.
  assert.equal([...presenza.matchAll(/setComponentEnabledSetting\(/g)].length, 1);
  assert.match(presenza, /setComponentEnabledSetting\(nome, voluto, PackageManager\.DONT_KILL_APP\)/);
  assert.match(presenza, /if \(acceso\) PackageManager\.COMPONENT_ENABLED_STATE_ENABLED/);
  // Spento torna a quello del manifesto, non a «disabilitato per sempre».
  assert.match(presenza, /else PackageManager\.COMPONENT_ENABLED_STATE_DEFAULT/);
  // Si chiama da dove il sottofondo cambia: l'interruttore e «Spegni».
  assert.ok(presenza.includes("ricevitoreTasti(app, acceso)"), "imposta non lo allinea");
  assert.ok(presenza.includes("ricevitoreTasti(this, false)"), "«Spegni» non lo spegne");
  for (const nome of ["Ponte.kt", "MainActivity.kt", "ServizioMusica.kt", "Sessione.kt", "Biblioteca.kt"]) {
    assert.ok(!kotlin(nome).includes("setComponentEnabledSetting"), `${nome} cambia il ricevitore`);
  }
  // Il commento di Biblioteca raccontava un ricevitore «non dichiarato apposta»:
  // adesso c'è, e il commento dice quando.
  const biblioteca = leggi(`${KOTLIN}Biblioteca.kt`);
  assert.doesNotMatch(biblioteca, /Rymembra non lo dichiara apposta/);
  assert.match(biblioteca, /`RicevitoreTasti`/);
});

// ── «Parti con l'auto» (F7, #5) ─────────────────────────────────────────────

const GRADLE = leggi(`${APP}build.gradle.kts`);

test("CarConnection viene dalla Car App Library stabile, con la sua voce negli avvisi di licenza", () => {
  // La 1.7.0 è l'ultima stabile (la 1.8.0 è in release candidate): il suo
  // minSdk è 21, e il nostro 26.
  assert.match(GRADLE, /implementation\("androidx\.car\.app:app:1\.7\.0"\)/);
  assert.match(GRADLE, /minSdk = 26/);
  // Apache-2.0 vuole l'avviso: l'elenco generato da `strumenti/licenze.js` e il
  // file che esce da lì (la CI li confronta) nominano la libreria.
  const generatore = leggi("../../../strumenti/licenze.js");
  const avvisi = leggi("../../../THIRD-PARTY-NOTICES.md");
  for (const testo of [generatore, avvisi]) {
    assert.match(testo, /\*\*Car App Library\*\* \(`app`: only/);
    assert.match(testo, /`CarConnection`, to know when the phone is connected to Android Auto\)/);
  }
});

test("una sola costante di build toglie «Parti con l'auto», di serie accesa, e Kotlin la passa alla finestra", () => {
  // Di serie, nel `defaultConfig`, una volta sola e vera. La variante per Play
  // (F9) la riscrive nel suo `productFlavors`: lì, e solo lì, con `"false"`.
  const config = /defaultConfig \{([\s\S]*?)\n    \}/.exec(GRADLE)?.[1] ?? "";
  const diSerie = [...config.matchAll(/buildConfigField\("boolean", "PARTENZA_CON_AUTO", "(true|false)"\)/g)];
  assert.equal(diSerie.length, 1, "la costante dev'essere dichiarata una volta sola nel defaultConfig");
  assert.equal(diSerie[0]?.[1], "true", "di serie la funzione c'è: la toglie solo la variante per Play");
  const tutte = [...GRADLE.matchAll(/buildConfigField\("boolean", "PARTENZA_CON_AUTO", "(true|false)"\)/g)];
  for (const altra of tutte.slice(1)) {
    assert.equal(altra[1], "false", "fuori dal defaultConfig la costante può solo togliere la funzione");
  }
  assert.match(GRADLE, /buildConfig = true/);
  // La guida e la ragione stanno scritte accanto: le linee guida di Google.
  assert.match(GRADLE, /MA-1/);

  // Kotlin la legge in due punti soli: la scelta (e con lei l'osservazione
  // dell'auto) e la risposta alla finestra.
  assert.match(kotlin("Presenza.kt"), /BuildConfig\.PARTENZA_CON_AUTO && preferenze\(contesto\)\.getBoolean\(PARTI_CON_AUTO, false\)/);
  assert.match(kotlin("Ponte.kt"), /"sistema\.partenzaConAuto" -> BuildConfig\.PARTENZA_CON_AUTO/);
  for (const nome of ["Biblioteca.kt", "Sessione.kt", "Nucleo.kt", "MainActivity.kt", "ServizioMusica.kt"]) {
    assert.ok(!kotlin(nome).includes("PARTENZA_CON_AUTO"), `${nome} legge la costante da sé`);
  }
  // E Rust la chiede col nome che Kotlin risponde.
  assert.ok(leggi("../rymembra-android/src/sistema.rs").includes('chiama("sistema.partenzaConAuto", &())'));
});

test("Presenza guarda l'auto solo se serve, parte solo quando diventa collegata, e prende il fuoco prima", () => {
  const presenza = kotlin("Presenza.kt");
  assert.match(presenza, /val serve = voluto\(this\) && partiConAuto\(this\)/);
  assert.match(presenza, /CarConnection\(this\)\.also \{ it\.type\.observeForever\(osservatore\) \}/);
  assert.match(presenza, /tipo == CarConnection\.CONNECTION_TYPE_PROJECTION/);
  // La prima notizia è un punto di partenza: parte solo chi vede l'auto
  // **diventare** collegata, mai con l'auto già lì.
  assert.match(presenza, /autoCollegata = null/);
  assert.match(presenza, /if \(prima == false\) riprendiConLAuto\(\)/);
  // L'osservatore si toglie quando non serve più e quando il servizio muore.
  assert.match(presenza, /collegamentoAuto\?\.type\?\.removeObserver\(it\)/);
  const distruzione = presenza.slice(presenza.indexOf("override fun onDestroy"));
  assert.ok(
    distruzione.indexOf("smettiDiGuardareLAuto()") >= 0 &&
      distruzione.indexOf("smettiDiGuardareLAuto()") < distruzione.indexOf("super.onDestroy()"),
    "onDestroy non smette di guardare l'auto",
  );
  // Le ragioni per non partire, e l'ordine: prima il fuoco, poi il gesto.
  const corpo = presenza.slice(presenza.indexOf("private fun riprendiConLAuto()"));
  for (const ragione of ["!Nucleo.pronto", "Sessione.suonaOra", "Ricordo.voce(this) == null"]) {
    assert.ok(corpo.includes(ragione), `manca il controllo «${ragione}»`);
  }
  const fuoco = corpo.indexOf("Sessione.fuocoPerPartire(this)");
  const gesto = corpo.indexOf('Sessione.gesto("riprendi")');
  assert.ok(fuoco >= 0 && gesto > fuoco, "il «riprendi» parte prima di aver chiesto il fuoco audio");
  // Il Bluetooth dell'auto non si fa: né il permesso né l'intento.
  assert.doesNotMatch(manifesto, /BLUETOOTH/);
  assert.doesNotMatch(presenza, /BluetoothA2dp|ACTION_CONNECTION_STATE_CHANGED/);
});

test("il fuoco per partire si lascia se la musica non parte, e il nome del gesto è quello che Rust legge", () => {
  const sessione = kotlin("Sessione.kt");
  assert.match(sessione, /fun fuocoPerPartire\(contesto: Context\): Boolean/);
  assert.match(sessione, /if \(!suonaOra && !riprendiDopo\) lasciaIlFuoco\(audio\)/);
  // Il fuoco di sempre e quello per partire passano dalla stessa richiesta: una
  // sola `AudioFocusRequest` nel sorgente.
  assert.equal([...sessione.matchAll(/AudioFocusRequest\.Builder\(/g)].length, 1);
  // «riprendi» è il nome che il filo dei gesti conosce (`rymembra-android`).
  assert.match(leggi("../rymembra-android/src/sessione.rs"), /"riprendi"/);
});

test("un fuoco audio negato non si spiega con «un'altra app lo tiene»: da Android 17 può essere il sistema (S6-3)", () => {
  // Con targetSdk 37 un servizio in primo piano partito dallo sfondo (l'accensione, un
  // aggiornamento, un `kill` e la ripartenza) non ha la capacità «while-in-use», e
  // `requestAudioFocus` torna `AUDIOFOCUS_REQUEST_FAILED` — lo stesso esito di una chiamata in
  // corso: l'API non li distingue (developer.android.com/about/versions/17/changes/bg-audio).
  // Il codice e i documenti non devono dire la causa che non sanno: né «un'altra app»
  // né «il sistema». Dicono l'esito, il livello di Android e dove guardare.
  const sessione = kotlin("Sessione.kt");
  const nega = /if \(esito != AudioManager\.AUDIOFOCUS_REQUEST_GRANTED\) \{[\s\S]*?return false/.exec(sessione)?.[0] ?? "";
  assert.ok(nega.length > 0, "il ramo del fuoco negato non si trova");
  assert.match(nega, /esito \$esito/);
  assert.match(nega, /Build\.VERSION\.SDK_INT/);
  assert.match(nega, /AudioHardening/);
  assert.match(kotlin("Presenza.kt"), /Android non ha concesso il fuoco audio/);
  // I commenti e i documenti che lo davano per certo.
  for (const [nome, testo] of [
    ["Sessione.kt", leggi(`${KOTLIN}Sessione.kt`)],
    ["Presenza.kt", leggi(`${KOTLIN}Presenza.kt`)],
    ["site/docs/contenuto/devices.js", leggi("../../../site/docs/contenuto/devices.js")],
  ] as const) {
    // A capo e asterischi dei commenti si tolgono: la frase può andare a capo dove vuole.
    const piatto = testo.replace(/\s*\n\s*(?:\*\s*)?/g, " ");
    assert.doesNotMatch(piatto, /se un'altra app lo tiene e non lo cede/i, `${nome}: dice che a negare è un'altra app`);
    assert.doesNotMatch(piatto, /if another app keeps the focus, nothing starts/i, `${nome}: dice che a negare è un'altra app`);
  }
});

test("Ponte passa a Presenza se «Parti con l'auto» è accesa, e Rust la porta a ogni chiamata", () => {
  assert.match(kotlin("Ponte.kt"), /a\.optBoolean\("partiConAuto", false\)/);
  assert.match(kotlin("Presenza.kt"), /dallaPersona: Boolean,\s*partiConAuto: Boolean,/);
  // Vera solo col sottofondo: lo scrive `imposta`, e «Spegni» la porta giù.
  assert.match(kotlin("Presenza.kt"), /val guardare = acceso && partiConAuto/);
  assert.match(kotlin("Presenza.kt"), /\.putBoolean\(PARTI_CON_AUTO, false\)\s*\.putBoolean\(SPENTO_DALLA_NOTIFICA, true\)/);
});

// ── il fornitore delle copertine (F1, #1) ───────────────────────────────────

const COPERTINE_KT = leggi(`${KOTLIN}Copertine.kt`);

/**
 * Un `Regex("…")` di `Copertine.kt`, come espressione di JavaScript che deve
 * combaciare per intero (come `Regex.matches` in Kotlin). Il sorgente porta le
 * barre rovesce raddoppiate (`\\.`): in memoria ne resta una.
 */
function regolaKotlin(nome: string): RegExp {
  const riga = new RegExp(`^\\s*private val ${nome} = Regex\\("(.*)"\\)\\s*$`, "m");
  const letterale = riga.exec(COPERTINE_KT)?.[1];
  assert.ok(letterale, `Copertine.kt non ha più ${nome}`);
  return new RegExp(`^(?:${letterale.replace(/\\\\/g, "\\")})$`);
}

const DISPOSITIVO = "a".repeat(64);

test("il fornitore apre le copertine della cache dei dispositivi solo nella forma lontane/<64 hex>/<hex 2-128>.jpg", () => {
  // Kotlin riconosce la forma che Rust scrive: i due non si parlano, e un
  // disaccordo si scopre solo sul telefono, con un'auto senza immagine. Dopo
  // la fine di «Sfoglia» (FR2) l'unica che Rust scrive è quella delle copertine
  // di sessione, `insieme/su_file.rs`: la prova qui sotto la guarda per intero.
  // Le copertine dei dispositivi collegati stanno nello store, e passano di lì.
  assert.match(COPERTINE_KT, /private const val LONTANE = "lontane"/);
  const dispositivo = regolaKotlin("DISPOSITIVO");
  const impronta = regolaKotlin("IMPRONTA_LONTANA");

  assert.ok(dispositivo.test(DISPOSITIVO));
  for (const buona of ["0123456789abcdef.jpg", "ab.jpg", `${"f".repeat(128)}.jpg`]) {
    assert.ok(impronta.test(buona), buona);
  }
  // Il dispositivo: 64 cifre esadecimali minuscole, né una di più né una di meno.
  for (const cattivo of ["a".repeat(63), "a".repeat(65), "A".repeat(64), "g".repeat(64), `${"a".repeat(63)}/`, ".."]) {
    assert.ok(!dispositivo.test(cattivo), cattivo);
  }
  // L'impronta: esadecimale minuscolo, da 2 a 128, e `.jpg` e basta (niente
  // `.m`/`.t` dello store, niente trattini del vecchio nome della cache).
  for (const cattiva of [
    "a.jpg",
    `${"f".repeat(129)}.jpg`,
    "ABCDEF.jpg",
    "0123456789abcdeg.jpg",
    "0123456789abcdef.m.jpg",
    "0123456789abcdef.png",
    "0123456789abcdef.jpg/",
    `${DISPOSITIVO}-0123456789abcdef.jpg`,
    "../0123456789abcdef.jpg",
    "..%2F..%2Fx.jpg",
    "..jpg",
    ".jpg",
    "",
  ]) {
    assert.ok(!impronta.test(cattiva), cattiva);
  }
});

test("il fornitore tiene i due controlli: la forma del percorso e il percorso canonico dentro la radice", () => {
  // Due radici, tre segmenti per la seconda: la forma si guarda prima di
  // costruire un File, e il percorso canonico dopo.
  assert.match(COPERTINE_KT, /parti\.size == 3 && parti\[0\] == LONTANE && DISPOSITIVO\.matches\(parti\[1\]\)/);
  assert.match(COPERTINE_KT, /IMPRONTA_LONTANA\.matches\(parti\[2\]\)/);
  assert.match(COPERTINE_KT, /parti\.size == 2 && SOTTOCARTELLA\.matches\(parti\[0\]\) && NOME\.matches\(parti\[1\]\)/);
  // Il controllo è su `canonicalFile`, con la radice canonicalizzata ogni
  // volta (`/data/user/0` e `/data/data` sono lo stesso posto), e col
  // separatore: `…/copertine-lontane-altra` non è dentro `…/copertine-lontane`.
  assert.match(COPERTINE_KT, /file\.canonicalFile/);
  assert.match(COPERTINE_KT, /canonico\.path\.startsWith\(radice\.canonicalPath \+ File\.separator\)/);
  // Una seconda radice che Rust non ha detto non apre niente.
  assert.match(COPERTINE_KT, /cartellaLontane\(contesto\)\s*\?: throw FileNotFoundException/);
  // E sempre in sola lettura.
  assert.match(COPERTINE_KT, /mode != "r"\) throw SecurityException/);
});

test("Rust dice a Kotlin la seconda radice in sessione.pronta, e Kotlin la ricorda o la toglie", () => {
  const ponte = leggi(`${KOTLIN}Ponte.kt`);
  assert.match(
    ponte,
    /"sessione\.pronta"\s*->\s*Nucleo\.pronta\(contesto\(\), a\.getString\("copertine"\), a\.optString\("lontane", ""\)\.ifEmpty \{ null \}\)/,
  );
  const nucleo = leggi(`${KOTLIN}Nucleo.kt`);
  assert.match(nucleo, /fun pronta\(contesto: Context, copertine: String, lontane: String\?\)/);
  assert.match(nucleo, /Copertine\.ricorda\(contesto, copertine, lontane\)/);
  // `putString(…, null)` toglie la voce: una cache che non c'è più non resta.
  assert.match(COPERTINE_KT, /\.putString\("lontane", lontane\)/);
});

test("le copertine di sessione «Ascolta insieme» passano dal fornitore di prima, che non si è allargato", () => {
  // Rust le scrive in `lontane/<64 zeri>/<impronta del gettone>.jpg`
  // (`insieme/su_file.rs`): la cartella riservata non è la chiave di nessun
  // dispositivo, e il nome sta dentro quel che il fornitore già accetta.
  const suFile = leggi("../src-tauri/src/insieme/su_file.rs");
  const cartella = /pub\(super\) const CARTELLA: &str =\s*"([0-9a-f]+)";/.exec(suFile)?.[1];
  assert.ok(cartella, "su_file.rs non ha più la cartella riservata");
  assert.equal(cartella, "0".repeat(64));
  assert.ok(regolaKotlin("DISPOSITIVO").test(cartella), "Kotlin non apre la cartella riservata");
  assert.ok(suFile.includes('format!("lontane/{CARTELLA}/{nome}")'), "Rust non scrive più lontane/<zeri>/<nome>");
  assert.ok(suFile.includes('format!("{}.jpg", gettone.impronta())'), "il nome non viene più dall'impronta");
  // L'impronta del gettone: gli otto byte di blake3, sedici cifre esadecimali.
  const messaggi = leggi("../../../core/rymembra-insieme/src/messaggi.rs");
  assert.match(messaggi, /pub fn impronta\(&self\) -> String \{[\s\S]*?let mut byte = \[0_u8; 8\];/);
  assert.ok(regolaKotlin("IMPRONTA_LONTANA").test("0123456789abcdef.jpg"));
  // Il fornitore è quello di F1: le due regole, parola per parola.
  assert.match(COPERTINE_KT, /private val DISPOSITIVO = Regex\("\[0-9a-f\]\{64\}"\)/);
  assert.match(COPERTINE_KT, /private val IMPRONTA_LONTANA = Regex\("\[0-9a-f\]\{2,128\}\\\\\.jpg"\)/);
  // E le schede del sistema la chiedono prima dello store, da un posto solo.
  const android = leggi("../src-tauri/src/media/android.rs");
  assert.match(android, /if crate::insieme::e_una_chiave_di_sessione\(hash\) \{\s*let file = crate::insieme::copertina_su_file\(app, hash\)\?;\s*return crate::insieme::percorso_per_android\(&file\);/);
  const smtc = leggi("../src-tauri/src/media/smtc.rs");
  assert.match(smtc, /if crate::insieme::e_una_chiave_di_sessione\(hash\) \{\s*return crate::insieme::copertina_su_file\(app, hash\);/);
});

test("il ricordo dell'ultimo brano si riscrive anche quando cambia solo la copertina", () => {
  // La copertina di un brano di un altro dispositivo arriva dopo il brano: con
  // l'id uguale e la copertina nuova il ricordo restava senza immagine.
  const nucleo = leggi(`${KOTLIN}Nucleo.kt`);
  assert.match(nucleo, /if \(scheda\.id != scritto \|\| scheda\.copertina != copertinaScritta\)/);
  assert.match(nucleo, /copertinaScritta = scheda\.copertina/);
});

// ── F8: il nucleo che parte da solo, e l'accensione del telefono ──────────────

/** Il tag `<receiver>` di un componente del manifesto, con le sue figlie. */
function ricevitore(nome: string): string {
  const blocco = new RegExp(`<receiver\\b[^>]*android:name="\\.${nome}"[^>]*?(?:/>|>[\\s\\S]*?</receiver>)`).exec(manifesto);
  return blocco?.[0] ?? "";
}

test("all'accensione riparte BOOT_COMPLETED, e non LOCKED_BOOT_COMPLETED: dopo lo sblocco, non directBootAware, non esportato", () => {
  const avvio = ricevitore("AvvioAccensione");
  assert.ok(avvio, "il ricevitore .AvvioAccensione non c'è");
  assert.match(avvio, /<action\s+android:name="android\.intent\.action\.BOOT_COMPLETED"\s*\/>/);
  // Il database, le preferenze e il Keystore stanno nello storage con le
  // credenziali: prima dello sblocco non si aprono, e non c'è niente da avviare.
  assert.doesNotMatch(avvio, /LOCKED_BOOT_COMPLETED/);
  assert.doesNotMatch(avvio, /directBootAware/);
  assert.doesNotMatch(manifesto, /directBootAware="true"/, "nessun componente dell'app è directBootAware");
  // A mandare la notizia è il sistema, che raggiunge anche un componente non esportato.
  assert.match(avvio, /android:exported="false"/);
  assert.ok(permessiChiesti().has("RECEIVE_BOOT_COMPLETED"), "senza il permesso il sistema non manda la notizia");
  // E il servizio che avvia è quello che può partire da lì su Android 15: connectedDevice.
  assert.match(manifesto, /android:name="\.Presenza"[^>]*android:foregroundServiceType="connectedDevice"/);
});

test("il ricevitore dell'accensione avvia Presenza solo se il sottofondo è voluto", () => {
  const avvio = kotlin("AvvioAccensione.kt");
  const corpo = /override fun onReceive\([\s\S]*?\n  }\n/.exec(avvio)?.[0] ?? "";
  assert.ok(corpo, "onReceive non si trova");
  // Le due notizie che il sistema manda e che permettono di avviare un servizio in
  // primo piano dallo sfondo (S6-2): l'accensione e l'aggiornamento dell'app. Ogni
  // altra azione, e un intento senza azione, non fa niente.
  assert.match(
    corpo,
    /intento\.action != Intent\.ACTION_BOOT_COMPLETED &&\s*intento\.action != Intent\.ACTION_MY_PACKAGE_REPLACED\) return/,
  );
  const voluto = corpo.indexOf("Presenza.voluto(contesto)");
  const parte = corpo.indexOf("startForegroundService(");
  assert.ok(voluto > 0 && parte > voluto, "il servizio parte prima di sapere se il sottofondo è voluto");
  assert.match(corpo, /if \(!Presenza\.voluto\(contesto\)\) return/);
  // Non fa altro: niente nucleo, niente libreria, niente attività.
  assert.doesNotMatch(corpo, /Ponte\.|Nucleo\.|startActivity/);
});

test("l'aggiornamento dell'app riavvia il sottofondo: .AvvioAccensione ascolta MY_PACKAGE_REPLACED (S6-2)", () => {
  // Android ferma il processo quando sostituisce l'app, e con lui il servizio, il
  // nucleo e il collegamento con i PC: senza questa notizia nessuno li fa
  // ripartire finché la persona non apre l'app. È fra le esenzioni dal divieto di
  // avviare un servizio in primo piano dallo sfondo, accanto a BOOT_COMPLETED
  // (developer.android.com/develop/background-work/services/fgs/restrictions-bg-start).
  const avvio = ricevitore("AvvioAccensione");
  assert.ok(avvio, "il ricevitore .AvvioAccensione non c'è");
  assert.match(avvio, /<action\s+android:name="android\.intent\.action\.MY_PACKAGE_REPLACED"\s*\/>/);
  // Il sistema la manda solo all'app sostituita, e a un componente non esportato:
  // nessun'altra app può mandarla, e non serve nessun permesso.
  assert.match(avvio, /android:exported="false"/);
  assert.doesNotMatch(avvio, /directBootAware/);
  // La guardia resta una sola: il sottofondo voluto, come per l'accensione.
  const corpo = /override fun onReceive\([\s\S]*?\n  }\n/.exec(kotlin("AvvioAccensione.kt"))?.[0] ?? "";
  assert.ok(corpo.indexOf("ACTION_MY_PACKAGE_REPLACED") > 0, "il ricevitore non guarda l'aggiornamento");
  assert.ok(
    corpo.indexOf("ACTION_MY_PACKAGE_REPLACED") < corpo.indexOf("Presenza.voluto(contesto)"),
    "l'azione si controlla prima del sottofondo",
  );
});

test("il servizio avvia il nucleo da sé, e l'attività toglie il contesto del servizio prima di nascere", () => {
  const presenza = kotlin("Presenza.kt");
  // A ogni partenza del servizio, dopo `startForeground` e dopo aver visto che è voluto.
  const parte = presenza.indexOf("override fun onStartCommand");
  const corpo = presenza.slice(parte, presenza.indexOf("override fun onDestroy"));
  assert.ok(corpo.indexOf("startForeground(") > 0);
  assert.ok(
    corpo.indexOf("Ponte.avviaIlNucleo(applicationContext)") > corpo.indexOf("if (!voluto(this))"),
    "il servizio avvia il nucleo anche se il sottofondo è spento",
  );

  const ponte = kotlin("Ponte.kt");
  // A decidere se `ndk-context` lo mette il servizio è Kotlin, sul filo principale:
  // la seconda `initialize_android_context` abortisce l'attività.
  assert.match(ponte, /private var attivitaGiaNata = false/);
  assert.match(ponte, /check\(Looper\.myLooper\(\) == Looper\.getMainLooper\(\)\)/);
  assert.match(ponte, /if \(attivitaGiaNata \|\| nucleoAvviatoDalServizio\) return/);
  assert.match(ponte, /avviaNucleo\(applicazione, applicazione\.dataDir\.absolutePath, true\)/);
  // Il rilascio non dipende dalla riuscita dell'avvio: se Rust ha messo il contesto e
  // poi la chiamata è fallita, la prima attività deve rilasciarlo lo stesso, o
  // abortisce in `Rust.onCreate`. Il flag si alza dopo il caricamento e prima della
  // chiamata che può metterlo.
  const carica = ponte.indexOf('System.loadLibrary("rymembra_lib")');
  const alza = ponte.indexOf("nativaDelServizio = true");
  const chiama = ponte.indexOf("avviaNucleo(applicazione, applicazione.dataDir");
  assert.ok(carica > 0 && carica < alza && alza < chiama, "il flag della libreria nativa si alza fra il caricamento e la chiamata");
  assert.match(ponte, /if \(!nativaDelServizio\) return\s+rilasciaIlContestoDelServizio\(\)/);
  assert.match(ponte, /if \(nativaDelServizio\) contestoDiTaoPronto\(\)/);
  assert.doesNotMatch(
    /fun preparaLAttivita\(\)[\s\S]*?\n  }\n/.exec(ponte)?.[0] ?? "",
    /nucleoAvviatoDalServizio/,
    "il rilascio dipende dalla riuscita dell'avvio",
  );

  const attivita = kotlin("MainActivity.kt");
  const prepara = attivita.indexOf("Ponte.preparaLAttivita()");
  const super_ = attivita.indexOf("super.onCreate(savedInstanceState)");
  const nata = attivita.indexOf("Ponte.attivitaNata()");
  assert.ok(prepara > 0 && prepara < super_, "il contesto del servizio si toglie prima di super.onCreate");
  assert.ok(nata > super_, "il cancello si riapre dopo super.onCreate");
});

test("la sveglia dell'auto avvia il nucleo da qui, e non apre più l'attività", () => {
  const nucleo = kotlin("Nucleo.kt");
  const sveglia = /fun sveglia\([\s\S]*?\n  }\n/.exec(nucleo)?.[0] ?? "";
  assert.match(sveglia, /Ponte\.avviaIlNucleo\(applicazione\)/);
  assert.doesNotMatch(sveglia, /startActivity|MainActivity/);
  assert.doesNotMatch(kotlin("MainActivity.kt"), /Nucleo\.SFONDO|moveTaskToBack\(true\)\s*\n\s*}\s*\n\s*cercaDaIntento/);
  // La notifica dice la verità: si sta avviando finché il nucleo non c'è.
  const presenza = kotlin("Presenza.kt");
  // E il nucleo che c'è vince su un tentativo fallito di prima: ma non su uno caduto a
  // metà (FC5, C1), che può aver detto «pronto» prima di cadere (`media::avvia` lo dice a
  // metà dell'avvio) e deve dirlo lo stesso, nel titolo e nel testo.
  assert.match(
    /private fun nucleoManca\(\)[^\n]*/.exec(presenza)?.[0] ?? "",
    /Ponte\.nucleoRotto \|\| !Nucleo\.pronto/,
  );
  const titolo = /private fun titolo\([\s\S]*?\n    }\n/.exec(presenza)?.[0] ?? "";
  assert.match(
    titolo,
    /if \(nucleoManca\(\)\) \{[\s\S]*?Ponte\.nucleoRotto -> R\.string\.presenza_titolo_rotto\s*Ponte\.nucleoNonParte -> R\.string\.presenza_titolo_riposo\s*else -> R\.string\.presenza_titolo_avvio/,
  );
  assert.doesNotMatch(titolo, /if \(!Nucleo\.pronto\)/, "un nucleo rotto che ha detto «pronto» dà il titolo «è attiva»");
  const notifica = /private fun notifica\([\s\S]*?\n    }\n/.exec(presenza)?.[0] ?? "";
  assert.match(notifica, /if \(nucleoManca\(\)\) \{\s*when \{\s*Ponte\.nucleoRotto -> costruttore\.setContentText/);
  assert.doesNotMatch(notifica, /if \(!Nucleo\.pronto\)/, "un nucleo rotto che ha detto «pronto» non ha il suo testo");
  assert.match(kotlin("Nucleo.kt"), /Presenza\.rinfresca\(contesto\)/);
  assert.match(kotlin("Nucleo.kt"), /Ponte\.segnaNucleoParte\(\)/);
  // Rust dice a Kotlin che il nucleo non è partito, e se riprovare ha senso; Kotlin lo mette
  // sulla notifica, dal filo principale.
  assert.match(
    kotlin("Ponte.kt"),
    /"nucleo\.nonParte" -> \{\s*segnaNucleoNonParte\(a\.optBoolean\("riprovabile", true\)\)\s*val app = contesto\(\)\s*principale\.post \{ Presenza\.rinfresca\(app\) \}/,
  );
  assert.match(
    leggi("../rymembra-android/src/sistema.rs"),
    /chiama\("nucleo\.nonParte", &NonParte \{ riprovabile \}\)/,
  );
});

test("un avvio dal servizio fallito si può rifare, e un nucleo caduto a metà non si rifà", () => {
  const ponte = kotlin("Ponte.kt");
  // Il segno «già avviato» si toglie solo se l'avvio non ha lasciato niente (riprovabile), dal
  // filo principale che lo possiede: così `Nucleo.sveglia` rilancia davvero l'avvio.
  const segna = /fun segnaNucleoNonParte\([\s\S]*?\n  }\n/.exec(ponte)?.[0] ?? "";
  assert.match(segna, /nucleoRotto = !riprovabile/);
  assert.match(segna, /if \(riprovabile\) principale\.post \{ nucleoAvviatoDalServizio = false \}/);
  // E il segno del tentativo di prima si toglie **prima** di entrare in Rust, che può rispondere
  // «non parte» da un filo suo prima che la chiamata torni.
  const avvia = /fun avviaIlNucleo\([\s\S]*?\n  }\n/.exec(ponte)?.[0] ?? "";
  const toglie = avvia.indexOf("nucleoNonParte = false");
  const entra = avvia.indexOf("avviaNucleo(applicazione");
  assert.ok(toglie > 0 && toglie < entra, "il segno di prima si toglie dopo essere entrati in Rust");
  assert.doesNotMatch(
    avvia.slice(entra),
    /nucleoNonParte = false/,
    "il segno si toglie dopo la chiamata: cancellerebbe un «non parte» detto nel frattempo",
  );
  // Niente cicli: Kotlin non riprova da solo, né con un timer né da `onStartCommand` in un giro.
  assert.doesNotMatch(ponte, /postDelayed|Timer|schedule/);
  // Un nucleo caduto a metà ha la sua frase, in tutte e due le lingue.
  const presenza = kotlin("Presenza.kt");
  assert.match(presenza, /Ponte\.nucleoRotto -> costruttore\.setContentText\(contesto\.getString\(R\.string\.presenza_testo_rotto\)\)/);
  for (const lingua of ["values", "values-it"]) {
    const testi = leggi(`${APP}src/main/res/${lingua}/strings.xml`);
    for (const nome of ["presenza_titolo_rotto", "presenza_testo_rotto", "presenza_titolo_riposo", "presenza_testo_riposo"]) {
      assert.match(testi, new RegExp(`<string name="${nome}">[^<]+</string>`), `${lingua}: manca ${nome}`);
    }
  }
});

test("un avvio che cade in Kotlin lo dice alla notifica: non resta «si sta avviando» per sempre (S6-4)", () => {
  // Il servizio crea la notifica con `startForeground` **prima** di `avviaIlNucleo`: il nucleo non
  // c'è ancora e non è «non parte», quindi la frase è «si sta avviando». Se `loadLibrary` o la
  // chiamata JNI cadono, Rust non è mai entrato e non dirà mai `nucleo.nonParte`: l'unico
  // che può rifare la notifica è questo ramo, come fa `nucleo.nonParte` per i guasti di Rust.
  const avvia = /fun avviaIlNucleo\([\s\S]*?\n  }\n/.exec(kotlin("Ponte.kt"))?.[0] ?? "";
  assert.ok(avvia.length > 0, "avviaIlNucleo non si trova");
  const presa = avvia.indexOf("catch (e: Throwable)");
  assert.ok(presa > 0, "avviaIlNucleo non prende i guasti di loadLibrary e del JNI");
  const gestore = avvia.slice(presa);
  const segno = gestore.indexOf("nucleoNonParte = true");
  const rifa = gestore.search(/principale\.post \{\s*Presenza\.rinfresca\(applicazione\)\s*\}/);
  assert.ok(segno >= 0, "il guasto non alza il segno «non parte»");
  assert.ok(rifa > segno, "la notifica non si rifà dopo aver alzato il segno");
  // Dal ramo di Rust arriva alla stessa notifica per la stessa strada.
  assert.match(kotlin("Ponte.kt"), /"nucleo\.nonParte" -> \{[\s\S]*?principale\.post \{ Presenza\.rinfresca\(app\) \}/);
});

test("«Installa» non chiude l'app se Android non apre la schermata: l'errore torna a Rust (S5-9)", () => {
  // `startActivity` dentro `runOnUiThread` senza `try`: se la schermata non si apre
  // (`ActivityNotFoundException`, `SecurityException`) l'eccezione nasce sul filo
  // dell'interfaccia, fuori dal `try` di `Ponte.chiama` che ha già risposto, e il
  // processo muore con la musica e il collegamento con i PC. Qui l'esito torna a chi
  // aspetta, e a Rust come errore.
  const sorgente = kotlin("Installatore.kt");
  const inizio = sorgente.indexOf("object Installatore");
  const installatore = sorgente.slice(inizio, sorgente.indexOf("object Condividi", inizio));
  assert.ok(inizio >= 0 && installatore.length > 0, "object Installatore non si trova");
  assert.doesNotMatch(
    installatore,
    /runOnUiThread\s*\{\s*attivita\.startActivity/,
    "una schermata si apre sul filo dell'interfaccia senza prendere l'eccezione",
  );
  const apri = /private fun apri\([\s\S]*?\n  }\n/.exec(installatore)?.[0] ?? "";
  assert.ok(apri.length > 0, "manca la funzione che apre la schermata e riporta l'esito");
  assert.match(apri, /runOnUiThread \{\s*try \{\s*attivita\.startActivity\(intento\)[\s\S]*?\} catch \(e: Exception\) \{[\s\S]*?\.complete\(e\)/);
  assert.match(apri, /\.get\([A-Z_\d]+, TimeUnit\.MILLISECONDS\)/, "chi chiama non aspetta l'esito");
  assert.match(apri, /throw IllegalStateException\(/, "l'errore non arriva a Rust");
  // La pagina del permesso e l'installatore passano tutte e due di qui.
  assert.equal([...installatore.matchAll(/\bapri\(\s*attivita,/g)].length, 2);
});

test("un nucleo caduto a metà resta caduto: né un «pronto» né un «non parte» in ritardo lo cancellano", () => {
  // FC5, C1. `sessione.pronta` parte a metà di `avvia_il_nucleo` (`media::avvia`), e Kotlin lo
  // posta sul filo principale; `nucleo.nonParte` arriva da un filo di Rust e agisce subito. Un
  // panico dopo `media::avvia` dà Rotto, e il «pronto» ancora in coda non deve rimettere a
  // posto una notifica che il nucleo caduto ha già corretto.
  const ponte = kotlin("Ponte.kt");
  const parte = /fun segnaNucleoParte\([\s\S]*?\n  }\n/.exec(ponte)?.[0] ?? "";
  assert.ok(parte.length > 0, "segnaNucleoParte non si trova");
  assert.doesNotMatch(parte, /nucleoRotto = false/, "un nucleo che dice «pronto» cancella il «rotto»");
  assert.match(parte, /if \(nucleoRotto\) return/);
  // E un «non parte» riprovabile che arriva dopo — il «fallito» della guardia del servizio, che
  // chiude l'avvio prima di avvisare (C2), dopo un «rotto» già detto dalla finestra — non lo
  // declassa, né rimette in gioco il segno «già avviato».
  const segna = /fun segnaNucleoNonParte\([\s\S]*?\n  }\n/.exec(ponte)?.[0] ?? "";
  const salta = segna.indexOf("if (nucleoRotto) return");
  assert.ok(
    salta >= 0 && salta < segna.indexOf("nucleoRotto = !riprovabile"),
    "un «non parte» riprovabile arrivato dopo un «rotto» lo toglie",
  );
});

test("le funzioni native di Ponte tengono il loro nome nella build di rilascio", () => {
  // La build di rilascio non include le regole di serie di Android, che tengono i
  // metodi `native`: senza questa, R8 rinomina `avviaNucleo` e JNI non la trova
  // (`UnsatisfiedLinkError`), solo sul rilascio.
  const regole = leggi(`${APP}proguard-rules.pro`);
  assert.match(
    regole,
    /-keepclasseswithmembernames class io\.github\.federicobaratti\.rymembra\.Ponte \{\s*native <methods>;\s*\}/,
  );
  assert.doesNotMatch(
    leggi(`${APP}build.gradle.kts`),
    /proguard-android(-optimize)?\.txt/,
    "se la build comincia a includere le regole di serie, questa prova e la regola sopra si possono togliere",
  );
});

test("Rust esporta le tre funzioni di Ponte, e l'unsafe sta solo in jvm.rs", () => {
  const jvm = leggi("../rymembra-android/src/jvm.rs");
  for (const nome of ["rilasciaIlContestoDelServizio", "contestoDiTaoPronto", "avviaNucleo"]) {
    assert.ok(
      jvm.includes(`Java_io_github_federicobaratti_rymembra_Ponte_${nome}`),
      `jvm.rs non esporta Ponte.${nome}`,
    );
    assert.match(kotlin("Ponte.kt"), new RegExp(`external fun ${nome}\\(`));
  }
  // La macro che scrive `avviaNucleo` la invoca una volta il crate dell'app, che di
  // `unsafe` non ne ha.
  const lib = leggi("../src-tauri/src/lib.rs");
  assert.match(lib, /rymembra_android::esporta_il_nucleo!\(crate::avvia_dal_servizio\);/);
  assert.doesNotMatch(lib.split("#[cfg(test)]\nmod prove")[0] ?? "", /\bunsafe\b\s*[{(]|unsafe\s+fn|unsafe\(no_mangle\)/);
});

// ── Gli aggiornamenti del telefono (`mobile/aggiornamenti.rs`) ─────────────────
//
// Il modulo si compila solo per `cfg(mobile)`: `cargo test` sul computer non lo
// raggiunge, e una prova scritta lì dentro non girerebbe mai. Queste leggono il
// sorgente come le prove di sopra leggono il Kotlin.

/** `mobile/aggiornamenti.rs` senza i commenti: nominano quel che il codice non fa. */
const aggiornamentiTelefono = () =>
  leggi("../src-tauri/src/mobile/aggiornamenti.rs").replace(/\/\/.*$/gm, "");

/** Il corpo di una funzione di primo livello, fino alla sua graffa che chiude. */
function funzioneRust(sorgente: string, nome: string): string {
  const inizio = new RegExp(`\\bfn ${nome}\\b`).exec(sorgente)?.index ?? -1;
  assert.ok(inizio >= 0, `fn ${nome} non si trova`);
  const fine = sorgente.indexOf("\n}\n", inizio);
  assert.ok(fine > inizio, `fn ${nome} non finisce`);
  return sorgente.slice(inizio, fine + 3);
}

test("un APK in attesa si riverifica con minisign prima di consegnarlo (S5-4)", () => {
  // SECURITY.md promette che il file si ricontrolla contro la firma prima di ogni
  // consegna, anche se già in cache. Per l'APK in attesa («Installa» dopo «Aggiorna»)
  // `lavora` chiamava direttamente `consegna`, e Kotlin rifaceva solo «è questa app».
  const sorgente = aggiornamentiTelefono();
  const lavora = funzioneRust(sorgente, "lavora");
  const inizio = lavora.search(/if let Some\([\s\S]*?\) = pronto \{/);
  const fine = lavora.indexOf("} else {", inizio);
  assert.ok(inizio >= 0 && fine > inizio, "il ramo dell'APK in attesa non si trova");
  const ramo = lavora.slice(inizio, fine);
  const verifica = ramo.indexOf("verifica(");
  const consegna = ramo.indexOf("consegna(");
  assert.ok(verifica >= 0, "il ramo dell'APK in attesa non verifica la firma");
  assert.ok(consegna > verifica, "l'APK in attesa si consegna prima di verificarne la firma");
  // La firma si tiene con l'APK: senza, non c'è niente da ricontrollare.
  assert.match(/struct Pronto \{[\s\S]*?\n\}/.exec(sorgente)?.[0] ?? "", /\bfirma: String,/);
  assert.match(funzioneRust(sorgente, "installa_ora"), /pronto\.firma\.clone\(\)/);
});

test("un APK finito dopo lo spegnimento del controllo non resta in attesa né accende la notifica (S5-3)", () => {
  const sorgente = aggiornamentiTelefono();
  // La generazione si legge **prima** di far partire il filo: spegnere l'interruttore
  // mentre l'APK scende la fa cambiare, e il filo la confronta con questa.
  const installa = funzioneRust(sorgente, "installa_ora");
  const legge = installa.indexOf("generazione.load(");
  const parte = installa.indexOf("std::thread::Builder");
  assert.ok(legge >= 0 && legge < parte, "la generazione di partenza non si legge prima del filo");
  assert.match(installa, /lavora\(&suo, &trovato, pronto, partenza\)/);
  assert.match(sorgente, /fn lavora\([\s\S]*?partenza: u64[\s\S]*?\) \{/);

  // Il deposito guarda la generazione sotto lo stesso lucchetto del posto: lo spegnimento
  // alza la generazione e poi svuota il posto, e fra i due un deposito non può sfuggire.
  const deposita = funzioneRust(sorgente, "deposita_pronto_se_vale");
  const lucchetto = deposita.indexOf(".lock()");
  const guarda = deposita.indexOf("generazione.load(");
  const scrive = deposita.search(/\*\w+ = Some\(/);
  assert.ok(lucchetto >= 0 && lucchetto < guarda && guarda < scrive, "il deposito non guarda la generazione sotto il lucchetto");
  assert.match(funzioneRust(sorgente, "tieni_per_installa"), /deposita_pronto_se_vale\(/);

  // La notifica «Pronto da installare» si accende solo se il pacchetto è stato tenuto, e
  // si rispegne se nel frattempo l'interruttore è stato spento (il posto era già vuoto, e
  // `scarta_pronto` non avrebbe niente da buttare né da spegnere).
  const lavora = funzioneRust(sorgente, "lavora");
  assert.match(lavora, /if tieni_per_installa\([\s\S]*?\) \{\s*notifica_pronto\(true, &trovato\.versione\);/);
  assert.match(lavora, /generazione\s*\.load\(Ordering::Acquire\) != partenza[\s\S]*?notifica_pronto\(false, ""\)/);

  // E spegnere il controllo ferma anche lo scaricamento in corso, non solo il suo esito.
  const attivo = funzioneRust(sorgente, "aggiornamenti_attivo");
  assert.match(attivo, /installazione\s*\.load\(Ordering::Acquire\)[\s\S]*?annulla\s*\.store\(true, Ordering::Release\)/);
});
