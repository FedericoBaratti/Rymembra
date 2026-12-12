package io.github.federicobaratti.rymembra

import android.Manifest
import android.content.ComponentName
import android.content.Context
import android.content.Intent
import android.content.pm.PackageInfo
import android.content.pm.PackageManager
import android.content.pm.Signature
import android.net.Uri
import android.os.Build
import android.provider.Settings
import androidx.core.content.FileProvider
import org.json.JSONArray
import java.io.File
import java.security.MessageDigest
import java.util.concurrent.CompletableFuture
import java.util.concurrent.TimeUnit
import java.util.concurrent.TimeoutException

/**
 * La consegna di un aggiornamento all'installatore di Android.
 *
 * Rymembra scarica l'APK nella sua cache (`src/mobile/aggiornamenti.rs`) e lo
 * passa qui. Prima di consegnarlo lo si apre, e si pretende che sia **questa**
 * app: lo stesso pacchetto, firmato con lo stesso certificato della Rymembra
 * installata ([verifica]). L'installatore di Android controlla la firma da sé,
 * ma solo sopra un pacchetto che c'è già: un APK con un altro nome di
 * pacchetto per lui è un'app nuova, e la propone da installare — col nome e
 * l'icona che l'APK si è dato — a chi ha appena chiesto un aggiornamento. Un
 * APK che non passa si cancella, e all'installatore non arriva.
 *
 * La prima volta Android vuole che si permetta a Rymembra di installare app:
 * allora si apre la pagina delle impostazioni dove lo si concede, e il secondo
 * «Aggiorna» trova l'APK già sceso.
 *
 * Un APK firmato con un'altra chiave non è un guasto ma un esito
 * (`altraChiave`): è quel che succede a una copia di prova, firmata con la
 * chiave di debug, davanti all'APK pubblico. Rust se lo ricorda, non lo
 * riscarica a ogni tocco, e la finestra spiega come passare alla versione
 * pubblica senza perdere la libreria (vedi `src/mobile/aggiornamenti.rs`).
 */
object Installatore {
  /** La cartella della cache dove Rust scarica l'APK. */
  private const val CARTELLA = "aggiornamenti"

  /**
   * Il controllo del certificato, **senza** consegnare niente: `buono` o
   * `altraChiave`; un APK che non è questa app — un altro pacchetto, un
   * archivio illeggibile — si cancella e arriva a Rust come errore. È il passo
   * «Verifico» dell'aggiornamento: l'APK si scarica, si verifica, e solo al
   * tocco su «Installa» si apre l'installatore di Android ([installa], che
   * ripete questo controllo: costa poco, e il file ha aspettato nella cache).
   * Vedi `sistema::controlla_apk` in Rust.
   */
  fun controlla(contesto: Context, percorso: String): String {
    soloFuoriDalPlay()
    return if (verifica(contesto, apk(contesto, percorso))) "buono" else "altraChiave"
  }

  /**
   * L'aggiornatore APK c'è solo nella distribuzione `github`: nel Play Store gli
   * aggiornamenti passano dal Play, e il manifesto non ha nemmeno il permesso
   * `REQUEST_INSTALL_PACKAGES` (`app/build.gradle.kts`, la proprietà
   * `distribuzione`). Rust non lo chiama, e qui se arrivasse è un errore, non
   * un'installazione. Lo stesso controllo lo fa la notifica «Pronto da
   * installare» ([AggiornamentoPronto]).
   */
  internal fun soloFuoriDalPlay() {
    check(BuildConfig.AGGIORNATORE_APK) { "l'aggiornatore APK non c'è nella distribuzione play" }
  }

  /**
   * `installatore`, `permesso` o `altraChiave`: vedi `sistema::Installazione`
   * in Rust. Se Android non apre la schermata è un'eccezione, e arriva a Rust come
   * errore ([apri]).
   */
  fun installa(attivita: MainActivity, percorso: String): String {
    soloFuoriDalPlay()
    val file = apk(attivita, percorso)
    // Prima del permesso: un APK che non è Rymembra non vale la domanda.
    if (!verifica(attivita, file)) return "altraChiave"
    if (!attivita.packageManager.canRequestPackageInstalls()) {
      apri(
        attivita,
        Intent(Settings.ACTION_MANAGE_UNKNOWN_APP_SOURCES, Uri.parse("package:${attivita.packageName}")),
      )
      return "permesso"
    }
    val indirizzo = FileProvider.getUriForFile(attivita, "${attivita.packageName}.fileprovider", file)
    val intento = Intent(Intent.ACTION_VIEW)
      .setDataAndType(indirizzo, TIPO_APK)
      .addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION)
    intento.component = installatoreDiSistema(attivita.packageManager, intento)
    apri(attivita, intento)
    return "installatore"
  }

  /** Quanto si aspetta che il filo dell'interfaccia dica com'è andata l'apertura. */
  private const val ATTESA_APERTURA_MS = 10_000L

  /**
   * Apre una schermata del sistema — l'installatore, o la pagina in cui si
   * permette a Rymembra di installare app — dal filo dell'interfaccia, e **dice
   * com'è andata** a chi aspetta (S5-9).
   *
   * `startActivity` può lanciare: l'installatore sparito o che rifiuta l'intento
   * fra la ricerca e l'apertura (`ActivityNotFoundException`), una pagina di
   * impostazioni che un telefono non ha, un `SecurityException` di una ROM. Lanciata
   * dentro un `runOnUiThread` l'eccezione nasce sul filo principale, fuori dal
   * `try` di [Ponte.chiama] che ha già risposto, e nessun gestore la prende: il
   * processo muore, con la musica e il collegamento con i PC, e Rust crede che
   * l'installatore sia aperto. Qui si prende dove nasce, si porta a chi aspetta e
   * torna a Rust come errore (`consegna`), che la finestra racconta.
   *
   * Chi chiama sta su un filo di Rust. Se fosse il principale `runOnUiThread`
   * esegue subito, e l'attesa non si blocca.
   */
  private fun apri(attivita: MainActivity, intento: Intent) {
    val esito = CompletableFuture<Exception?>()
    attivita.runOnUiThread {
      try {
        attivita.startActivity(intento)
        esito.complete(null)
      } catch (e: Exception) {
        esito.complete(e)
      }
    }
    val errore = try {
      esito.get(ATTESA_APERTURA_MS, TimeUnit.MILLISECONDS)
    } catch (e: TimeoutException) {
      throw IllegalStateException("l'interfaccia non ha aperto la schermata dell'installazione in tempo", e)
    }
    if (errore != null) {
      throw IllegalStateException("la schermata dell'installazione non si apre: ${errore.javaClass.simpleName}", errore)
    }
  }

  private const val TIPO_APK = "application/vnd.android.package-archive"

  /**
   * L'installatore del sistema, per nome. Con l'intento implicito di prima
   * ogni app che dichiara di aprire gli APK compariva fra le scelte, e
   * riceveva il permesso di leggerlo: un finto installatore in mezzo ai veri.
   * Qui si guardano solo le app di sistema che aprono un APK, e fra loro si
   * preferisce quella che può installare pacchetti (l'installatore vero, non
   * un gestore file di sistema che l'APK lo mostra soltanto). Senza nessuna
   * app di sistema che lo apra è un errore, non l'intento implicito: vedere
   * la richiesta serve il `<queries>` del manifesto.
   */
  @Suppress("DEPRECATION")
  private fun installatoreDiSistema(pm: PackageManager, intento: Intent): ComponentName {
    val bandiere = PackageManager.MATCH_SYSTEM_ONLY or PackageManager.MATCH_DEFAULT_ONLY
    val candidati =
      if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.TIRAMISU) {
        pm.queryIntentActivities(intento, PackageManager.ResolveInfoFlags.of(bandiere.toLong()))
      } else {
        pm.queryIntentActivities(intento, bandiere)
      }
    val scelto = candidati.firstOrNull {
      pm.checkPermission(Manifest.permission.INSTALL_PACKAGES, it.activityInfo.packageName) ==
        PackageManager.PERMISSION_GRANTED
    } ?: candidati.firstOrNull() ?: error("sul telefono non c'è l'installatore di sistema")
    return ComponentName(scelto.activityInfo.packageName, scelto.activityInfo.name)
  }

  /**
   * Il file da installare: un APK della cartella degli aggiornamenti, e nessun
   * altro. È anche il solo file che [verifica] può cancellare.
   */
  private fun apk(contesto: Context, percorso: String): File {
    val cartella = File(contesto.cacheDir, CARTELLA).canonicalFile
    val file = File(percorso).canonicalFile
    check(file.parentFile == cartella) { "l'APK non sta nella cartella degli aggiornamenti: $percorso" }
    check(file.isFile) { "l'APK non c'è: $percorso" }
    return file
  }

  /**
   * L'APK è questa app, firmata come questa app; se no si cancella. Chiusa per
   * difetto: un archivio che non si legge, o che non porta firme, vale come
   * un archivio sbagliato.
   *
   * `false` se è questa app ma firmata con un'altra chiave: l'esito che Rust
   * distingue (vedi [installa]). Gli altri rifiuti — un archivio illeggibile,
   * un altro pacchetto — sono un'eccezione, e arrivano a Rust come errore.
   */
  private fun verifica(contesto: Context, file: File): Boolean {
    fun rifiuta(perche: String): Nothing {
      file.delete()
      throw SecurityException("l'aggiornamento scaricato non è questa Rymembra: $perche")
    }
    val pm = contesto.packageManager
    val archivio = leggi(pm, file.path) ?: rifiuta("l'APK non si legge")
    if (archivio.packageName != contesto.packageName) {
      rifiuta("è il pacchetto ${archivio.packageName}")
    }
    if (!stessaFirma(archivio, installata(pm, contesto.packageName))) {
      file.delete()
      return false
    }
    return true
  }

  /**
   * Le impronte SHA-256 dei certificati con cui è firmata la Rymembra
   * installata, adesso: in esadecimale minuscolo, senza separatori. Con un
   * firmatario solo è l'ultimo della storia della rotazione, cioè quello che
   * un aggiornamento deve avere; con più firmatari, tutti.
   *
   * Rust le confronta con l'impronta della chiave di rilascio prima di
   * scaricare (`rilasci::copia_di_prova`): una copia firmata con un'altra
   * chiave non scarica quaranta megabyte che Android rifiuterebbe.
   */
  @Suppress("DEPRECATION")
  fun firmatari(contesto: Context): JSONArray {
    val info = installata(contesto.packageManager, contesto.packageName)
    val certificati: List<Signature> =
      if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.P) {
        val firma = info.signingInfo ?: return JSONArray()
        if (firma.hasMultipleSigners()) {
          firma.apkContentsSigners?.toList().orEmpty()
        } else {
          listOfNotNull(firma.signingCertificateHistory?.lastOrNull())
        }
      } else {
        info.signatures?.toList().orEmpty()
      }
    return JSONArray(
      certificati.map { certificato ->
        MessageDigest.getInstance("SHA-256").digest(certificato.toByteArray())
          .joinToString("") { "%02x".format(it) }
      }
    )
  }

  /**
   * Le firme, chieste in modo che arrivino davvero.
   *
   * Da Android 9 la forma nuova è `GET_SIGNING_CERTIFICATES`; ma per un
   * **archivio** Android 9, 10 e 13 raccolgono i certificati solo se c'è anche
   * `GET_SIGNATURES` (`PackageManager.getPackageArchiveInfo` di AOSP: `if
   * ((flags & GET_SIGNATURES) != 0) collectCertificates(…)`). Con la sola forma
   * nuova `signingInfo` torna nullo, e [verifica], chiusa per difetto,
   * rifiuterebbe ogni aggiornamento. `GET_SIGNATURES` non va tolto.
   *
   * Fino ad Android 8.1 basta `GET_SIGNATURES`: `collectCertificates` legge le
   * firme (v1 e v2) dal file stesso. `applicationInfo.sourceDir` e
   * `publicSourceDir` servono solo a caricare l'icona e il nome di un archivio,
   * non le sue firme.
   */
  @Suppress("DEPRECATION")
  private val FIRME: Int =
    if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.P) {
      PackageManager.GET_SIGNING_CERTIFICATES or PackageManager.GET_SIGNATURES
    } else {
      PackageManager.GET_SIGNATURES
    }

  @Suppress("DEPRECATION")
  private fun leggi(pm: PackageManager, percorso: String): PackageInfo? =
    if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.TIRAMISU) {
      pm.getPackageArchiveInfo(percorso, PackageManager.PackageInfoFlags.of(FIRME.toLong()))
    } else {
      pm.getPackageArchiveInfo(percorso, FIRME)
    }

  @Suppress("DEPRECATION")
  private fun installata(pm: PackageManager, pacchetto: String): PackageInfo =
    if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.TIRAMISU) {
      pm.getPackageInfo(pacchetto, PackageManager.PackageInfoFlags.of(FIRME.toLong()))
    } else {
      pm.getPackageInfo(pacchetto, FIRME)
    }

  /**
   * Lo stesso firmatario. Con un firmatario solo vale anche quello nuovo che
   * dimostra di discendere da questo (la rotazione della chiave dello schema
   * v3): è la regola con cui Android accetta l'aggiornamento, e rifiutarlo qui
   * vorrebbe dire bloccarne uno legittimo.
   */
  @Suppress("DEPRECATION")
  private fun stessaFirma(archivio: PackageInfo, installata: PackageInfo): Boolean {
    if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.P) {
      val sua = archivio.signingInfo ?: return false
      val mia = installata.signingInfo ?: return false
      if (sua.hasMultipleSigners() || mia.hasMultipleSigners()) {
        val suoi = sua.apkContentsSigners?.toSet().orEmpty()
        return suoi.isNotEmpty() && suoi == mia.apkContentsSigners?.toSet().orEmpty()
      }
      val attuale = mia.signingCertificateHistory?.lastOrNull() ?: return false
      return sua.signingCertificateHistory?.contains(attuale) == true
    }
    val suoi = archivio.signatures?.toSet().orEmpty()
    return suoi.isNotEmpty() && suoi == installata.signatures?.toSet().orEmpty()
  }
}

/**
 * Il foglio di condivisione di Android, per un file della cache — il diario da
 * mandare con una segnalazione, la copia di un brano — o per un testo: la riga
 * «Titolo – Artista · Album» del menù «Condividi».
 */
object Condividi {
  fun testo(attivita: MainActivity, testo: String, titolo: String) {
    val intento = Intent(Intent.ACTION_SEND)
      .setType("text/plain")
      .putExtra(Intent.EXTRA_TEXT, testo)
    attivita.runOnUiThread { attivita.startActivity(Intent.createChooser(intento, titolo)) }
  }

  fun file(attivita: MainActivity, percorso: String, tipo: String, titolo: String) {
    val file = File(percorso)
    check(file.isFile) { "il file da condividere non c'è: $percorso" }
    val indirizzo = FileProvider.getUriForFile(attivita, "${attivita.packageName}.fileprovider", file)
    val intento = Intent(Intent.ACTION_SEND)
      .setType(tipo)
      .putExtra(Intent.EXTRA_STREAM, indirizzo)
      .putExtra(Intent.EXTRA_SUBJECT, file.name)
      .addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION)
    attivita.runOnUiThread { attivita.startActivity(Intent.createChooser(intento, titolo)) }
  }
}
