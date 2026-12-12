package io.github.federicobaratti.rymembra

import android.content.Context
import android.content.Intent
import android.content.IntentFilter
import android.os.BatteryManager

/**
 * Se il telefono è in carica adesso: per le passate dell'analisi sonora, che
 * sul telefono girano solo così, e per il battito di salute.
 *
 * In carica vuol dire un caricatore attaccato **e** la batteria che lo dice:
 * si carica, o è piena. Non basta «collegato»: un caricatore troppo debole
 * lascia scendere la batteria (`DISCHARGING`), e un telefono troppo caldo
 * smette di caricare col cavo attaccato (`NOT_CHARGING`) — proprio quando
 * un core pieno di analisi non deve aggiungersi.
 *
 * Lo stato viene dall'intent «appiccicoso» `ACTION_BATTERY_CHANGED`, cioè da
 * quel che dice la batteria adesso. Prima si chiedeva `BatteryManager.isCharging`,
 * che è un riassunto delle statistiche di Android e arriva in ritardo: nel
 * diario del 1° dicembre la batteria è salita dal 54 al 67% in un quarto d'ora
 * mentre `isCharging` diceva ancora di no.
 */
object Corrente {
  fun inCarica(contesto: Context): Boolean {
    val stato = contesto.applicationContext
      .registerReceiver(null, IntentFilter(Intent.ACTION_BATTERY_CHANGED))
      ?: return false
    val attaccato = stato.getIntExtra(BatteryManager.EXTRA_PLUGGED, 0) != 0
    return attaccato && when (stato.getIntExtra(BatteryManager.EXTRA_STATUS, -1)) {
      BatteryManager.BATTERY_STATUS_CHARGING, BatteryManager.BATTERY_STATUS_FULL -> true
      else -> false
    }
  }
}
