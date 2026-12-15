package com.music.spotui.data.preferences

import android.content.Context
import android.content.SharedPreferences
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableFloatStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.graphics.Color

/**
 * How the app looks, chosen in Ajustes → Apariencia. Every value is Compose state, so the whole
 * app follows a change straight away; each setter also saves it. [load] runs in
 * MyApplication.onCreate, before any screen reads these.
 */
object Appearance {

    /** A named choice in one of the option lists below. */
    data class Choice<T>(val id: String, val label: String, val value: T)

    /** "Original" keeps the app's blue plus Spotify's green; the others colour both alike. */
    val accents = listOf(
        Choice("original", "Original", Color(0xFF618DFF)),
        Choice("azul", "Azul", Color(0xFF618DFF)),
        Choice("lavanda", "Lavanda", Color(0xFFBAA6F6)),
        Choice("morado", "Morado", Color(0xFFB14CFF)),
        Choice("verde", "Verde", Color(0xFF1ED760)),
        Choice("cian", "Cian", Color(0xFF3CD3E6)),
        Choice("amarillo", "Amarillo", Color(0xFFFFC531)),
        Choice("naranja", "Naranja", Color(0xFFD97757)),
        Choice("rosa", "Rosa", Color(0xFFFF5FA2)),
        Choice("rojo", "Rojo", Color(0xFFFF4D4F)),
    )

    val backgrounds = listOf(
        Choice("neo", "Neo", Color(0xFF08090C)),
        Choice("original", "Original", Color(0xFF0B0B0F)),
        Choice("negro", "Negro puro", Color(0xFF000000)),
        Choice("grafito", "Grafito", Color(0xFF17171C)),
        Choice("azul_noche", "Azul noche", Color(0xFF0A1024)),
        Choice("morado_noche", "Morado noche", Color(0xFF140C22)),
        Choice("verde_noche", "Verde noche", Color(0xFF07140E)),
    )

    /** Font ids; the families themselves live in ui/theme/Type.kt. */
    val fonts = listOf(
        Choice("neo", "Neo (Inter + Space Grotesk)", Unit),
        Choice("sistema", "Sistema", Unit),
    )

    /** How much rounder or squarer every corner gets. */
    val corners = listOf(
        Choice("rectas", "Rectas", 0.25f),
        Choice("normales", "Normales", 1f),
        Choice("suaves", "Suaves (Neo)", 1.4f),
        Choice("redondas", "Muy redondas", 1.8f),
    )

    val navigations = listOf(
        Choice("auto", "Automática", Unit),
        Choice("lateral", "Barra lateral", Unit),
        Choice("inferior", "Barra inferior", Unit),
    )

    val playerBackgrounds = listOf(
        Choice("auto", "Vídeo o color", Unit),
        Choice("color", "Color de la carátula", Unit),
        Choice("negro", "Negro", Unit),
    )

    val focusColors = listOf(
        Choice("acento", "Color de acento", Unit),
        Choice("blanco", "Blanco", Unit),
    )

    const val SCALE_MIN = 0.8f
    const val SCALE_MAX = 1.5f

    var accentId by mutableStateOf("verde"); private set
    var backgroundId by mutableStateOf("neo"); private set
    var fontId by mutableStateOf("neo"); private set
    var cornersId by mutableStateOf("suaves"); private set
    var navigationId by mutableStateOf("auto"); private set
    var playerBackgroundId by mutableStateOf("auto"); private set
    var focusColorId by mutableStateOf("acento"); private set
    // Named apart from setUiScale() below, which also saves it
    @set:JvmName("assignUiScale") var uiScale by mutableFloatStateOf(1f); private set
    // Named apart from setTextScale() below, which also saves it
    @set:JvmName("assignTextScale") var textScale by mutableFloatStateOf(1f); private set
    // Named apart from setInlineLyrics() below, which also saves it
    @set:JvmName("assignInlineLyrics") var inlineLyrics by mutableStateOf(true); private set
    // Named apart from setVinylPlayer() below, which also saves it
    @set:JvmName("assignVinylPlayer") var vinylPlayer by mutableStateOf(false); private set
    // Named apart from setIntro() below, which also saves it
    @set:JvmName("assignIntro") var intro by mutableStateOf(true); private set

    val accentColor: Color get() = valueOf(accents, accentId)
    /** Where the app used Spotify's green: still green with "Original", the accent otherwise. */
    val greenColor: Color get() = if (accentId == "original") Color(0xFF1ED760) else accentColor
    val backgroundColor: Color get() = valueOf(backgrounds, backgroundId)
    val cornerScale: Float get() = valueOf(corners, cornersId)

    private var prefs: SharedPreferences? = null

    fun load(context: Context) {
        val p = context.getSharedPreferences("appearance_prefs", Context.MODE_PRIVATE)
        prefs = p
        accentId = p.getString("accent", accentId)!!
        backgroundId = p.getString("background", backgroundId)!!
        fontId = p.getString("font", fontId)!!
        cornersId = p.getString("corners", cornersId)!!
        navigationId = p.getString("navigation", navigationId)!!
        playerBackgroundId = p.getString("player_background", playerBackgroundId)!!
        focusColorId = p.getString("focus_color", focusColorId)!!
        uiScale = p.getFloat("ui_scale", uiScale)
        textScale = p.getFloat("text_scale", textScale)
        inlineLyrics = p.getBoolean("inline_lyrics", inlineLyrics)
        vinylPlayer = p.getBoolean("vinyl_player", vinylPlayer)
        intro = p.getBoolean("intro", intro)
        // Rediseño Spotin Neo: se aplica una vez a quien venía del estilo anterior;
        // luego se puede volver a cualquier opción en Ajustes → Apariencia.
        if (!p.getBoolean("neo_v1", false)) {
            accentId = "verde"; backgroundId = "neo"; fontId = "neo"; cornersId = "suaves"
            p.edit().putString("accent", accentId).putString("background", backgroundId)
                .putString("font", fontId).putString("corners", cornersId)
                .putBoolean("neo_v1", true).apply()
        }
    }

    fun setAccent(id: String) { accentId = id; save("accent", id) }
    fun setBackground(id: String) { backgroundId = id; save("background", id) }
    fun setFont(id: String) { fontId = id; save("font", id) }
    fun setCorners(id: String) { cornersId = id; save("corners", id) }
    fun setNavigation(id: String) { navigationId = id; save("navigation", id) }
    fun setPlayerBackground(id: String) { playerBackgroundId = id; save("player_background", id) }
    fun setFocusColor(id: String) { focusColorId = id; save("focus_color", id) }
    fun setInlineLyrics(on: Boolean) { inlineLyrics = on; prefs?.edit()?.putBoolean("inline_lyrics", on)?.apply() }
    fun setVinylPlayer(on: Boolean) { vinylPlayer = on; prefs?.edit()?.putBoolean("vinyl_player", on)?.apply() }
    fun setIntro(on: Boolean) { intro = on; prefs?.edit()?.putBoolean("intro", on)?.apply() }

    fun setUiScale(scale: Float) {
        uiScale = scale.coerceIn(SCALE_MIN, SCALE_MAX)
        prefs?.edit()?.putFloat("ui_scale", uiScale)?.apply()
    }

    fun setTextScale(scale: Float) {
        textScale = scale.coerceIn(SCALE_MIN, SCALE_MAX)
        prefs?.edit()?.putFloat("text_scale", textScale)?.apply()
    }

    /** Puts everything back as the app came. */
    fun reset() {
        setAccent("original"); setBackground("original"); setFont("spotify"); setCorners("normales")
        setNavigation("auto"); setPlayerBackground("auto"); setFocusColor("acento")
        setUiScale(1f); setTextScale(1f); setInlineLyrics(true); setVinylPlayer(false); setIntro(true)
    }

    private fun save(key: String, id: String) {
        prefs?.edit()?.putString(key, id)?.apply()
    }

    private fun <T> valueOf(list: List<Choice<T>>, id: String): T =
        (list.firstOrNull { it.id == id } ?: list.first()).value
}
