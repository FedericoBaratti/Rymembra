package io.github.federicobaratti.rymembra

import android.content.Context
import android.content.Intent
import android.content.pm.ShortcutInfo
import android.content.pm.ShortcutManager
import android.graphics.drawable.Icon
import android.util.Log
import org.json.JSONArray

/**
 * Le scorciatoie dell'icona (l'icona di Rymembra tenuta premuta), come quelle
 * di Spotify: «Cerca», e l'ultima playlist e l'ultimo artista ascoltati, che
 * Rust riscrive quando cambiano (`sistema.scorciatoie`, vedi
 * `telefono::rifai_le_scorciatoie`).
 *
 * Il tocco apre [MainActivity] con l'azione [AZIONE] e la voce negli extra;
 * l'attività la passa a Rust ([Sessione.apri]) e la finestra ci va. Non suona
 * niente: apre e basta.
 *
 * # Perché anche «Cerca» è dinamica
 *
 * Una scorciatoia dichiarata nel manifesto parte sempre con
 * `FLAG_ACTIVITY_CLEAR_TASK`, e le sue bandiere non si cambiano: con Rymembra
 * aperta distruggerebbe l'attività, e la finestra ripartirebbe da capo. Le
 * dinamiche portano le bandiere che si vuole: `SINGLE_TOP` e `CLEAR_TOP`, e
 * l'attività arriva a `onNewIntent` così com'è. «Cerca» la pubblica l'attività
 * appena nasce ([pubblicaCerca]), prima che Rust abbia un contesto.
 *
 * L'identificativo di una scorciatoia è la sua voce (`playlist:12`), non il
 * suo tipo: una scorciatoia fissata sulla schermata con lo stesso id di una
 * dinamica la seguirebbe, e la playlist fissata diventerebbe un'altra.
 */
object Scorciatoie {
  const val AZIONE = "io.github.federicobaratti.rymembra.APRI"
  const val VOCE = "voce"

  /** La voce, e l'identificativo, di «Cerca». */
  private const val CERCA = "cerca"

  /** Più lunga di così una voce non la scrive Rymembra: il resto si ignora. */
  const val VOCE_MASSIMA = 4096

  /** Il nome di una scorciatoia, al più: il menu dell'icona lo taglia comunque. */
  private const val NOME_MASSIMO = 64

  private const val ETICHETTA = "RymembraScorciatoie"

  /**
   * Rifà le scorciatoie dinamiche. Lancia se Android non le accetta — le
   * chiamate di un'app in sottofondo sono contate —: Rust lo sa, e ci riprova
   * col prossimo contesto.
   */
  fun imposta(contesto: Context, voci: JSONArray) {
    val gestore = contesto.getSystemService(ShortcutManager::class.java) ?: return
    val elenco = (0 until voci.length()).mapNotNull { posto ->
      val v = voci.optJSONObject(posto) ?: return@mapNotNull null
      val voce = v.optString("voce")
      val nome = v.optString("nome").take(NOME_MASSIMO)
      val icona = when (v.optString("tipo")) {
        "playlist" -> R.drawable.scorciatoia_playlist
        "artista" -> R.drawable.scorciatoia_artista
        else -> return@mapNotNull null
      }
      if (voce.isEmpty() || voce.length > VOCE_MASSIMA || nome.isEmpty() || voce == CERCA) {
        return@mapNotNull null
      }
      ShortcutInfo.Builder(contesto, voce)
        .setShortLabel(nome)
        .setLongLabel(nome)
        .setIcon(Icon.createWithResource(contesto, icona))
        .setIntent(intento(contesto, voce))
        .setRank(posto + 1)
        .build()
    }
    check(gestore.setDynamicShortcuts(listOf(cerca(contesto)) + elenco)) {
      "Android non accetta le scorciatoie adesso"
    }
  }

  /**
   * «Cerca», se non c'è ancora, o col nome nella lingua di adesso: dall'attività
   * appena nata o che ha cambiato lingua (`locale` è fra i suoi `configChanges`,
   * quindi non rinasce), in primo piano e senza limiti di chiamate. Prima una
   * scorciatoia già pubblicata restava col nome della lingua di allora. Non
   * lancia mai.
   */
  fun pubblicaCerca(contesto: Context) {
    try {
      val gestore = contesto.getSystemService(ShortcutManager::class.java) ?: return
      val adesso = cerca(contesto)
      val pubblicata = gestore.dynamicShortcuts.firstOrNull { it.id == CERCA }
      if (pubblicata == null) {
        gestore.addDynamicShortcuts(listOf(adesso))
      } else if (pubblicata.shortLabel?.toString() != adesso.shortLabel?.toString() ||
        pubblicata.longLabel?.toString() != adesso.longLabel?.toString()
      ) {
        gestore.updateShortcuts(listOf(adesso))
      }
    } catch (e: RuntimeException) {
      Log.w(ETICHETTA, "«Cerca» non si pubblica (${e.javaClass.simpleName})")
    }
  }

  private fun cerca(contesto: Context): ShortcutInfo =
    ShortcutInfo.Builder(contesto, CERCA)
      .setShortLabel(contesto.getString(R.string.scorciatoia_cerca))
      .setLongLabel(contesto.getString(R.string.scorciatoia_cerca_lunga))
      .setIcon(Icon.createWithResource(contesto, R.drawable.scorciatoia_cerca))
      .setIntent(intento(contesto, CERCA))
      .setRank(0)
      .build()

  /** Senza `CLEAR_TASK`: l'attività che c'è riceve la voce in `onNewIntent`. */
  private fun intento(contesto: Context, voce: String): Intent =
    Intent(contesto, MainActivity::class.java)
      .setAction(AZIONE)
      .putExtra(VOCE, voce)
      .addFlags(Intent.FLAG_ACTIVITY_SINGLE_TOP or Intent.FLAG_ACTIVITY_CLEAR_TOP)

  /** Una scorciatoia toccata: il launcher impara quali si usano. Non lancia mai. */
  fun usata(contesto: Context, voce: String) {
    try {
      contesto.getSystemService(ShortcutManager::class.java)?.reportShortcutUsed(voce)
    } catch (e: RuntimeException) {
      Log.w(ETICHETTA, "la scorciatoia usata non si segna (${e.javaClass.simpleName})")
    }
  }
}
