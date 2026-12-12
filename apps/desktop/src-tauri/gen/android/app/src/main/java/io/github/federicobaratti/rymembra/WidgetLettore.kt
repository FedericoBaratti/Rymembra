package io.github.federicobaratti.rymembra

import android.app.PendingIntent
import android.appwidget.AppWidgetManager
import android.appwidget.AppWidgetProvider
import android.content.BroadcastReceiver
import android.content.ComponentName
import android.content.Context
import android.content.Intent
import android.util.Log
import android.widget.RemoteViews

/**
 * Il widget del lettore, come quello di Spotify: la copertina, il titolo e
 * l'artista, e i tasti indietro, riproduci/pausa, avanti. Il tocco sul resto
 * apre Rymembra.
 *
 * # Chi lo ridisegna
 *
 * Nessun timer: la sessione, a ogni scheda di Rust ([aggiorna]), e il nucleo
 * quando è pronto ([rinfresca]). Si ridisegna solo quando cambia quel che
 * mostra (la [firma]): ogni disegno è una chiamata al launcher.
 *
 * # Quando i tasti aprono l'app
 *
 * La regola è quella dei tasti multimediali ([RicevitoreTasti.puoPartireDaFuori]):
 * la ripresa vuole il nucleo e il sottofondo, la pausa e i salti vogliono il
 * nucleo. Il tasto si decide quando si disegna: se la regola non vale, il tasto
 * è «apri Rymembra». Quel che un disegno non può sapere è che Android chiuda
 * il processo dopo: un tocco su un widget disegnato prima arriva allora a
 * [TastiWidget] senza nucleo, e lì si ridisegna e basta — mai il servizio della
 * musica in primo piano senza niente da suonare. Il tocco dopo apre l'app.
 */
class WidgetLettore : AppWidgetProvider() {
  override fun onUpdate(contesto: Context, gestore: AppWidgetManager, ids: IntArray) {
    firma = null
    disegna(contesto, ids)
  }

  companion object {
    private const val ETICHETTA = "RymembraWidget"
    const val AZIONE_RIPRENDI = "io.github.federicobaratti.rymembra.widget.RIPRENDI"
    const val AZIONE_PAUSA = "io.github.federicobaratti.rymembra.widget.PAUSA"
    const val AZIONE_AVANTI = "io.github.federicobaratti.rymembra.widget.AVANTI"
    const val AZIONE_INDIETRO = "io.github.federicobaratti.rymembra.widget.INDIETRO"

    /** Quel che il widget mostra adesso; `null` = da ridisegnare comunque. Filo principale. */
    private var firma: List<Any?>? = null

    /** Una scheda nuova di Rust: il widget si ridisegna se cambia quel che mostra. */
    fun aggiorna(contesto: Context, scheda: Scheda) {
      disegna(contesto, null, scheda)
    }

    /** Il nucleo è pronto, o è cambiato altro che la scheda: si ridisegna da capo. */
    fun rinfresca(contesto: Context) {
      firma = null
      disegna(contesto, null)
    }

    private fun disegna(contesto: Context, ids: IntArray?, arrivata: Scheda? = null) {
      val scheda = arrivata ?: Sessione.schedaOra()
      // Un nucleo senza brano (o che si stacca) mostra l'ultimo, fermo.
      val caricato = scheda?.brano == true
      val mostrata = if (caricato) scheda else Ricordo.scheda(contesto)
      val suona = scheda?.let { it.brano && (it.suona || it.attesa) } == true
      val pronto = Nucleo.pronto
      val riparte = caricato && RicevitoreTasti.puoPartireDaFuori(contesto)
      val nuova = listOf(
        mostrata?.id, mostrata?.titolo, mostrata?.artista, mostrata?.copertina,
        suona, caricato, pronto, riparte,
      )
      if (ids == null && nuova == firma) return
      try {
        val gestore = AppWidgetManager.getInstance(contesto)
        val tutti = ids ?: gestore.getAppWidgetIds(ComponentName(contesto, WidgetLettore::class.java))
        firma = nuova
        if (tutti.isEmpty()) return
        gestore.updateAppWidget(tutti, viste(contesto, mostrata, suona, caricato && pronto, riparte))
      } catch (e: RuntimeException) {
        // Il launcher che non risponde non deve fermare la scheda della musica.
        firma = null
        Log.w(ETICHETTA, "il widget non si ridisegna (${e.javaClass.simpleName})")
      }
    }

    private fun viste(
      contesto: Context,
      scheda: Scheda?,
      suona: Boolean,
      comandi: Boolean,
      riparte: Boolean,
    ): RemoteViews {
      val v = RemoteViews(contesto.packageName, R.layout.widget_lettore)
      if (scheda != null) {
        v.setTextViewText(R.id.widget_titolo, scheda.titolo)
        v.setTextViewText(R.id.widget_artista, scheda.artista)
      } else {
        v.setTextViewText(R.id.widget_titolo, contesto.getString(R.string.app_name))
        v.setTextViewText(R.id.widget_artista, contesto.getString(R.string.widget_niente))
      }
      val copertina = scheda?.copertina
      if (copertina != null) {
        v.setImageViewUri(R.id.widget_copertina, Copertine.indirizzo(copertina))
      } else {
        v.setImageViewResource(R.id.widget_copertina, R.mipmap.ic_launcher)
      }
      v.setImageViewResource(R.id.widget_suona, if (suona) R.drawable.widget_pausa else R.drawable.widget_play)
      v.setContentDescription(
        R.id.widget_suona,
        contesto.getString(if (suona) R.string.widget_pausa else R.string.widget_suona),
      )
      val apri = Sessione.ritorno(contesto)
      v.setOnClickPendingIntent(R.id.widget_corpo, apri)
      val centro = when {
        suona && comandi -> tasto(contesto, AZIONE_PAUSA)
        !suona && riparte -> tasto(contesto, AZIONE_RIPRENDI)
        else -> apri
      }
      v.setOnClickPendingIntent(R.id.widget_suona, centro)
      v.setOnClickPendingIntent(R.id.widget_avanti, if (comandi) tasto(contesto, AZIONE_AVANTI) else apri)
      v.setOnClickPendingIntent(R.id.widget_indietro, if (comandi) tasto(contesto, AZIONE_INDIETRO) else apri)
      return v
    }

    /** Un tasto che va a [TastiWidget], che non è esportato: solo Rymembra lo chiama. */
    private fun tasto(contesto: Context, azione: String): PendingIntent =
      PendingIntent.getBroadcast(
        contesto,
        0,
        Intent(contesto, TastiWidget::class.java).setAction(azione),
        PendingIntent.FLAG_IMMUTABLE or PendingIntent.FLAG_UPDATE_CURRENT,
      )
  }
}

/**
 * I tasti del widget. Non esportato: lo raggiungono solo i `PendingIntent` del
 * widget, che partono a nome di Rymembra. Un tasto arrivato quando la regola
 * non vale più — Android ha chiuso il processo, o il sottofondo è stato spento
 * — non fa niente se non ridisegnare il widget: vedi [WidgetLettore].
 */
class TastiWidget : BroadcastReceiver() {
  override fun onReceive(contesto: Context, intento: Intent) {
    val gesto = when (intento.action) {
      WidgetLettore.AZIONE_RIPRENDI -> "riprendi"
      WidgetLettore.AZIONE_PAUSA -> "pausa"
      WidgetLettore.AZIONE_AVANTI -> "prossimo"
      WidgetLettore.AZIONE_INDIETRO -> "precedente"
      else -> return
    }
    val ammesso =
      if (gesto == "riprendi") RicevitoreTasti.puoPartireDaFuori(contesto) else Nucleo.pronto
    if (!ammesso) {
      WidgetLettore.rinfresca(contesto.applicationContext)
      return
    }
    // La ripresa apre prima la sessione della musica: con la finestra chiusa,
    // senza, si sentiva la musica senza notifica né comandi.
    if (gesto == "riprendi") Sessione.riprendiDaFuori(contesto) else Sessione.gesto(gesto)
  }
}
