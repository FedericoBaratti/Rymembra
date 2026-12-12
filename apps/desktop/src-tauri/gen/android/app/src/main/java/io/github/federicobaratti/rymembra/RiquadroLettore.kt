package io.github.federicobaratti.rymembra

import android.annotation.SuppressLint
import android.content.Intent
import android.graphics.drawable.Icon
import android.os.Build
import android.os.Handler
import android.os.Looper
import android.service.quicksettings.Tile
import android.service.quicksettings.TileService

/**
 * Il riquadro delle Impostazioni rapide: riproduci e pausa, col titolo del
 * brano sotto il nome.
 *
 * # Quando il tocco apre l'app
 *
 * La regola è quella dei tasti multimediali, e sta in un posto solo
 * ([RicevitoreTasti.puoPartireDaFuori]): far partire la musica da fuori vuol
 * dire far nascere il servizio della musica in primo piano, e se il nucleo non
 * c'è non suona niente e Android chiude l'app. Quindi la pausa vuole solo il
 * nucleo; la ripresa vuole il nucleo **e** «Resta attiva in sottofondo», e
 * passa da [Sessione.riprendiDaFuori], che apre prima la sessione della musica:
 * senza, con la finestra chiusa la musica suonava senza notifica. In tutti gli
 * altri casi il tocco apre Rymembra, e da lì si suona.
 *
 * # Come resta in pari
 *
 * Non è un riquadro «attivo»: il sistema lo ascolta ogni volta che si apre il
 * pannello, e lì lo si ridisegna. Finché il pannello è aperto, ogni scheda di
 * Rust che cambia quel che mostra lo ridisegna ([aggiorna]).
 */
class RiquadroLettore : TileService() {
  override fun onStartListening() {
    super.onStartListening()
    inAscolto = this
    disegna()
  }

  override fun onStopListening() {
    if (inAscolto === this) inAscolto = null
    super.onStopListening()
  }

  override fun onClick() {
    super.onClick()
    val suona = Sessione.suonaOra
    val caricato = Sessione.schedaOra()?.brano == true
    when {
      suona && Nucleo.pronto -> Sessione.gesto("pausa")
      !suona && caricato && RicevitoreTasti.puoPartireDaFuori(this) -> Sessione.riprendiDaFuori(this)
      else -> apri()
    }
  }

  /** Apre Rymembra e chiude il pannello; col telefono bloccato, dopo lo sblocco. */
  private fun apri() {
    val esegui = Runnable {
      if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.UPSIDE_DOWN_CAKE) {
        startActivityAndCollapse(Sessione.ritorno(this))
      } else {
        apriPrimaDi14()
      }
    }
    if (isLocked) unlockAndRun(esegui) else esegui.run()
  }

  /**
   * Prima di Android 14 il riquadro apre l'attività solo con un `Intent`: la
   * `PendingIntent` arriva con la 14, che rifiuta l'`Intent` (lo chiama solo
   * [apri], sotto la 14). Il lint non legge il controllo di versione, e senza
   * la soppressione la CI si ferma.
   */
  @SuppressLint("StartActivityAndCollapseDeprecated")
  @Suppress("DEPRECATION")
  private fun apriPrimaDi14() {
    startActivityAndCollapse(
      Intent(this, MainActivity::class.java)
        .addFlags(Intent.FLAG_ACTIVITY_NEW_TASK or Intent.FLAG_ACTIVITY_SINGLE_TOP)
    )
  }

  private fun disegna() {
    val riquadro = qsTile ?: return
    val suona = Sessione.suonaOra
    riquadro.state = if (suona) Tile.STATE_ACTIVE else Tile.STATE_INACTIVE
    riquadro.label = getString(R.string.app_name)
    riquadro.icon = Icon.createWithResource(this, if (suona) R.drawable.widget_pausa else R.drawable.widget_play)
    riquadro.contentDescription = getString(if (suona) R.string.widget_pausa else R.string.widget_suona)
    if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.Q) {
      riquadro.subtitle = Sessione.schedaOra()?.takeIf { it.brano }?.titolo ?: Ricordo.titolo(this)
    }
    riquadro.updateTile()
  }

  companion object {
    /** Il riquadro col pannello aperto, se c'è: solo sul filo principale. */
    private var inAscolto: RiquadroLettore? = null

    private val principale = Handler(Looper.getMainLooper())

    /** La scheda è cambiata: se il pannello è aperto, il riquadro si ridisegna. */
    fun aggiorna() {
      principale.post { inAscolto?.disegna() }
    }
  }
}
