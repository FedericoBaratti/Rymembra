package io.github.federicobaratti.rymembra

import android.Manifest
import android.app.Notification
import android.app.NotificationChannel
import android.app.NotificationManager
import android.app.PendingIntent
import android.content.Context
import android.content.Intent
import android.content.pm.PackageManager
import android.media.AudioDeviceCallback
import android.media.AudioDeviceInfo
import android.media.AudioManager
import android.os.Build
import android.os.Handler
import android.os.Looper
import android.os.SystemClock
import android.util.Log
import androidx.core.app.NotificationManagerCompat
import androidx.core.content.ContextCompat

/**
 * La ripartenza dopo uno stacco, come Spotify: le cuffie o l'auto si staccano
 * mentre la musica suona, la musica va in pausa (`Sessione.rumore`), e quando
 * un'uscita audio esterna torna la musica riparte da sola — entro
 * [DA_SOLA_MS] — o, più tardi e fino a [CON_LA_NOTIFICA_MS], arriva una
 * notifica «Riprendi su …» che la fa ripartire al tocco.
 *
 * # Solo se si era fermata per lo stacco
 *
 * Il segno nasce soltanto con la pausa dello stacco, e muore con la musica che
 * riparte per qualunque ragione (`Sessione.applica`): una pausa chiesta da chi
 * ascolta non lascia niente, e dopo un play il segno non c'è più.
 *
 * # Senza permessi nuovi
 *
 * Non si guarda il Bluetooth — servirebbe `BLUETOOTH_CONNECT` da Android 12 —
 * ma le uscite audio, con un `AudioDeviceCallback`: Android dice quando ne
 * arriva una e come si chiama, a ogni app e senza chiedere niente. Vale per le
 * cuffie col filo, quelle USB, quelle Bluetooth e l'auto. Il richiamo resta
 * acceso solo finché c'è un segno.
 *
 * # Finché il processo vive
 *
 * Il segno sta in memoria e il richiamo nel processo: se Android chiude l'app,
 * nessuno riparte e nessuna notifica arriva. Con «Resta attiva in sottofondo» il
 * processo resta. Un ricevitore nel manifesto, per il dopo, vorrebbe proprio il
 * permesso del Bluetooth.
 *
 * # Da sola solo con la regola di widget e tasti
 *
 * Ripartire da soli è far partire la musica da fuori dell'app, come il play di
 * una cuffia, il widget e il riquadro, e vuole la stessa regola
 * ([RicevitoreTasti.puoPartireDaFuori]): il nucleo **e** «Resta attiva in
 * sottofondo». Senza, Android può chiudere l'app nel momento in cui la musica
 * dovrebbe partire. Quando la regola non vale arriva la notifica, che è un
 * gesto. E si riparte da [Sessione.riprendiDaFuori], che apre prima la sessione
 * della musica, come per il widget.
 *
 * # Il permesso delle notifiche, prima che serva
 *
 * Senza il permesso delle notifiche (Android 13 e dopo) «Riprendi su …» non
 * arriva, e nessuno lo saprebbe. Lo si chiede una volta sola, a finestra
 * aperta, la prima volta che la musica parte con le cuffie o l'auto collegate
 * ([partita]): è il momento in cui la domanda si capisce.
 *
 * # Sul Play, solo la notifica
 *
 * Ripartire da soli quando l'auto si ricollega è quel che la regola `MA-1` di
 * Google per le app delle auto vieta. Sul Play non si sa distinguere l'auto
 * da una cuffia — per Android sono tutte e due `TYPE_BLUETOOTH_A2DP` —, e si
 * lascia solo la notifica, che è un gesto di chi ascolta. La costante è quella
 * di «Parti con l'auto», `BuildConfig.PARTENZA_CON_AUTO`, l'unica che toglie le
 * partenze senza gesto.
 */
object Ripartenza {
  private const val ETICHETTA = "RymembraPausa"

  /** Entro quanto dallo stacco la musica riparte da sola. */
  private const val DA_SOLA_MS = 10 * 60_000L

  /** Fino a quanto dallo stacco arriva la notifica; dopo, il segno si scorda. */
  private const val CON_LA_NOTIFICA_MS = 60 * 60_000L

  /** Fra quelli di `AggiornamentoPronto`, `ConsensoInAttesa`, `ScaricoInCorso` e `Presenza`. */
  private const val ID = 7435
  private const val CANALE = "ripartenza"
  private const val CODICE = 7435

  /** Le preferenze della ripartenza: se il permesso delle notifiche si è già chiesto. */
  private const val FILE = "ripartenza"
  private const val NOTIFICHE_CHIESTE = "notifiche_chieste"

  /** L'azione dell'intento della notifica, letta da `MainActivity`. */
  const val AZIONE = "io.github.federicobaratti.rymembra.RIPRENDI_DOPO_LO_STACCO"

  /** Le uscite che contano: quelle che si staccano, non l'altoparlante. */
  private val ESTERNE = setOf(
    AudioDeviceInfo.TYPE_BLUETOOTH_A2DP,
    AudioDeviceInfo.TYPE_WIRED_HEADSET,
    AudioDeviceInfo.TYPE_WIRED_HEADPHONES,
    AudioDeviceInfo.TYPE_USB_HEADSET,
    AudioDeviceInfo.TYPE_BLE_HEADSET,
    AudioDeviceInfo.TYPE_BLE_SPEAKER,
  )

  private val principale = Handler(Looper.getMainLooper())

  /** Quando la musica si è fermata per lo stacco (`elapsedRealtime`), o `null`. */
  @Volatile private var staccatoAlle: Long? = null

  /** Le uscite che c'erano già quando il richiamo si è acceso: non sono un ritorno. */
  private var presenti: Set<Int> = emptySet()

  private var richiamo: AudioDeviceCallback? = null

  /** C'è un segno ancora valido: la notifica può far ripartire. */
  fun vale(): Boolean {
    val alle = staccatoAlle ?: return false
    return SystemClock.elapsedRealtime() - alle <= CON_LA_NOTIFICA_MS
  }

  /**
   * Le cuffie o l'auto si sono staccate e la musica è andata in pausa: si
   * segna, e si comincia a guardare le uscite. Sul filo principale.
   */
  fun staccato(contesto: Context) {
    val app = contesto.applicationContext
    staccatoAlle = SystemClock.elapsedRealtime()
    val audio = app.getSystemService(AudioManager::class.java) ?: return
    if (richiamo != null) return
    presenti = audio.getDevices(AudioManager.GET_DEVICES_OUTPUTS).map { it.id }.toSet()
    val nuovo = object : AudioDeviceCallback() {
      override fun onAudioDevicesAdded(aggiunte: Array<out AudioDeviceInfo>) {
        val tornata = aggiunte.firstOrNull { it.isSink && it.type in ESTERNE && it.id !in presenti }
        if (tornata != null) ritorno(app, tornata)
      }

      // Lo stacco arriva prima che l'uscita se ne vada davvero: quella che si
      // stacca può essere ancora fra le `presenti`, e se Android, quando torna,
      // le ridà lo stesso numero, non sarebbe mai un ritorno.
      override fun onAudioDevicesRemoved(tolte: Array<out AudioDeviceInfo>) {
        presenti = presenti - tolte.map { it.id }.toSet()
      }
    }
    richiamo = nuovo
    audio.registerAudioDeviceCallback(nuovo, principale)
  }

  /**
   * La musica è ripartita, o non c'è più niente da riprendere: il segno se ne
   * va, con il richiamo e la notifica. Sul filo principale.
   */
  fun dimentica(contesto: Context) {
    if (staccatoAlle == null && richiamo == null) return
    val app = contesto.applicationContext
    staccatoAlle = null
    richiamo?.let { app.getSystemService(AudioManager::class.java)?.unregisterAudioDeviceCallback(it) }
    richiamo = null
    presenti = emptySet()
    try {
      app.getSystemService(NotificationManager::class.java)?.cancel(ID)
    } catch (e: Exception) {
      Log.w(ETICHETTA, "la notifica della ripartenza non si toglie", e)
    }
  }

  private fun ritorno(contesto: Context, uscita: AudioDeviceInfo) {
    val alle = staccatoAlle ?: return
    val passati = SystemClock.elapsedRealtime() - alle
    val nome = uscita.productName?.toString()?.trim().orEmpty()
    when {
      passati > CON_LA_NOTIFICA_MS -> {
        Log.i(ETICHETTA, "ripartenza: l'uscita è tornata dopo più di un'ora, si lascia")
        dimentica(contesto)
      }
      passati <= DA_SOLA_MS && BuildConfig.PARTENZA_CON_AUTO -> {
        Log.i(ETICHETTA, "ripartenza: l'uscita è tornata, si riprende da soli")
        riprendiDaSola(contesto, nome)
      }
      else -> notifica(contesto, nome)
    }
  }

  private fun riprendiDaSola(contesto: Context, nome: String) {
    if (Sessione.suonaOra) {
      dimentica(contesto)
      return
    }
    if (!RicevitoreTasti.puoPartireDaFuori(contesto)) {
      Log.i(ETICHETTA, "ripartenza: senza nucleo o senza sottofondo non si parte da fuori, si mostra la notifica")
      notifica(contesto, nome)
      return
    }
    if (!Sessione.fuocoPerPartire(contesto)) {
      Log.i(ETICHETTA, "ripartenza: Android non ha concesso il fuoco audio, si mostra la notifica")
      notifica(contesto, nome)
      return
    }
    dimentica(contesto)
    Sessione.riprendiDaFuori(contesto)
  }

  /**
   * La musica è partita: se esce dalle cuffie o dall'auto, e il permesso delle
   * notifiche manca, lo si chiede — una volta sola, e solo a finestra aperta.
   * Vedi «Il permesso delle notifiche, prima che serva» in testa. Sul filo
   * principale.
   */
  fun partita(contesto: Context) {
    if (Build.VERSION.SDK_INT < Build.VERSION_CODES.TIRAMISU) return
    val app = contesto.applicationContext
    val concesso = ContextCompat.checkSelfPermission(app, Manifest.permission.POST_NOTIFICATIONS) ==
      PackageManager.PERMISSION_GRANTED
    if (concesso) return
    val preferenze = app.getSharedPreferences(FILE, Context.MODE_PRIVATE)
    if (preferenze.getBoolean(NOTIFICHE_CHIESTE, false)) return
    val audio = app.getSystemService(AudioManager::class.java) ?: return
    val fuori = audio.getDevices(AudioManager.GET_DEVICES_OUTPUTS).any { it.isSink && it.type in ESTERNE }
    if (!fuori) return
    val attivita = Ponte.attivitaInVista() ?: return
    preferenze.edit().putBoolean(NOTIFICHE_CHIESTE, true).apply()
    Permessi.notificheAlBisogno(attivita, aspetta = false)
  }

  private fun notifica(contesto: Context, nome: String) {
    if (!NotificationManagerCompat.from(contesto).areNotificationsEnabled()) {
      Log.i(ETICHETTA, "ripartenza: le notifiche sono spente")
      return
    }
    try {
      val gestore = contesto.getSystemService(NotificationManager::class.java)
      gestore.createNotificationChannel(
        NotificationChannel(
          CANALE,
          contesto.getString(R.string.ripartenza_canale),
          NotificationManager.IMPORTANCE_DEFAULT,
        ).apply {
          setShowBadge(false)
          setSound(null, null)
        },
      )
      val riprendi = PendingIntent.getActivity(
        contesto,
        CODICE,
        Intent(contesto, MainActivity::class.java)
          .setAction(AZIONE)
          .addFlags(Intent.FLAG_ACTIVITY_SINGLE_TOP),
        PendingIntent.FLAG_IMMUTABLE or PendingIntent.FLAG_UPDATE_CURRENT,
      )
      val titolo = if (nome.isEmpty()) {
        contesto.getString(R.string.ripartenza_titolo_senza_nome)
      } else {
        contesto.getString(R.string.ripartenza_titolo, nome)
      }
      gestore.notify(
        ID,
        Notification.Builder(contesto, CANALE)
          .setSmallIcon(R.drawable.auto_suona)
          .setContentTitle(titolo)
          .setContentText(contesto.getString(R.string.ripartenza_testo))
          .setContentIntent(riprendi)
          .setAutoCancel(true)
          .setOnlyAlertOnce(true)
          .setTimeoutAfter(CON_LA_NOTIFICA_MS)
          .build(),
      )
    } catch (e: Exception) {
      Log.w(ETICHETTA, "la notifica della ripartenza non si mostra", e)
    }
  }

  /**
   * L'intento con cui si è aperta l'attività è il tocco sulla notifica: si
   * riprende, se il segno vale ancora. L'attività è esportata, e un'altra app
   * può mandarle la stessa azione: senza un segno non succede niente.
   */
  fun daIntento(contesto: Context, intento: Intent?) {
    if (intento?.action != AZIONE) return
    if (!vale()) return
    dimentica(contesto)
    Sessione.gesto("riprendi")
  }
}
