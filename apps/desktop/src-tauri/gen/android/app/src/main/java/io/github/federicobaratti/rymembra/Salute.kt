package io.github.federicobaratti.rymembra

import android.content.Context
import android.content.Intent
import android.content.IntentFilter
import android.net.ConnectivityManager
import android.net.NetworkCapabilities
import android.os.BatteryManager
import android.os.Build
import android.os.PowerManager
import org.json.JSONObject

/**
 * Come sta il telefono adesso, per il battito di salute delle build di prova
 * (`sonda` nel nucleo, una volta al minuto): la batteria, la temperatura, lo
 * stato termico, lo schermo, il Doze, il risparmio energetico e la rete. Solo
 * numeri e bandiere — nessun nome di rete, nessun indirizzo.
 *
 * Non registra niente e non tiene niente: ogni domanda legge lo stato di
 * adesso. La batteria dall'intent «appiccicoso» `ACTION_BATTERY_CHANGED`, che
 * con un ricevitore nullo restituisce l'ultimo stato senza registrare nessuno.
 */
object Salute {
  fun adesso(contesto: Context): JSONObject {
    val app = contesto.applicationContext
    val batteria = app.getSystemService(BatteryManager::class.java)
    val potenza = app.getSystemService(PowerManager::class.java)
    val connessioni = app.getSystemService(ConnectivityManager::class.java)
    val stato = app.registerReceiver(null, IntentFilter(Intent.ACTION_BATTERY_CHANGED))
    val livello = batteria
      ?.getIntProperty(BatteryManager.BATTERY_PROPERTY_CAPACITY)
      ?.takeIf { it in 0..100 }
    val temperatura = stato
      ?.getIntExtra(BatteryManager.EXTRA_TEMPERATURE, Int.MIN_VALUE)
      ?.takeIf { it != Int.MIN_VALUE }
    val termico = if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.Q) {
      potenza?.currentThermalStatus
    } else {
      null
    }
    val capacita = connessioni?.activeNetwork?.let { connessioni.getNetworkCapabilities(it) }
    val rete = when {
      capacita == null -> "nessuna"
      capacita.hasTransport(NetworkCapabilities.TRANSPORT_WIFI) -> "wifi"
      capacita.hasTransport(NetworkCapabilities.TRANSPORT_CELLULAR) -> "dati"
      capacita.hasTransport(NetworkCapabilities.TRANSPORT_ETHERNET) -> "cavo"
      else -> "altro"
    }
    return JSONObject()
      .put("batteria", livello ?: JSONObject.NULL)
      // La stessa risposta che vede l'analisi: vedi `Corrente.kt`.
      .put("inCarica", Corrente.inCarica(app))
      .put("temperatura", temperatura ?: JSONObject.NULL)
      .put("termico", termico ?: JSONObject.NULL)
      .put("schermo", potenza?.isInteractive ?: false)
      .put("doze", potenza?.isDeviceIdleMode ?: false)
      .put("risparmio", potenza?.isPowerSaveMode ?: false)
      .put("rete", rete)
      // Senza rete `isActiveNetworkMetered` dice di sì: vedi `Rete.aConsumo`.
      .put("consumo", capacita != null && connessioni?.isActiveNetworkMetered == true)
  }
}
