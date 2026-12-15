package com.music.spotui.audio

import android.content.Context
import android.media.audiofx.BassBoost
import android.media.audiofx.DynamicsProcessing
import android.media.audiofx.Equalizer
import android.media.audiofx.Virtualizer
import android.os.Build
import android.util.Log

/**
 * Spotin's equalizer: 5 bands, bass boost, surround and volume levelling, applied with
 * Android's own audio effects to every player Spotin creates. Settings live in prefs so
 * the screen, the widget and the players all read the same values.
 */
object Ecualizador {
    private const val TAG = "Ecualizador"
    private const val PREFS = "spotin_ecualizador"

    /** The five bands shown on screen (Hz labels) and the presets, in dB per band. */
    val BANDAS = listOf("60 Hz", "230 Hz", "910 Hz", "3,6 kHz", "14 kHz")
    val PRESETS: Map<String, List<Int>> = linkedMapOf(
        "Normal" to listOf(0, 0, 0, 0, 0),
        "Rock" to listOf(4, 2, -1, 2, 3),
        "Graves" to listOf(6, 4, 0, 0, 0),
        "Voz" to listOf(-2, 0, 3, 3, 1),
    )
    const val MIO = "Mío"

    data class Ajustes(
        val activo: Boolean = false,
        val preset: String = "Normal",
        val bandas: List<Int> = listOf(0, 0, 0, 0, 0),
        val graves: Int = 0,      // 0..100 %
        val envolvente: Int = 0,  // 0..100 %
        val normalizar: Boolean = false,
    )

    private class Efectos(val eq: Equalizer?, val bass: BassBoost?, val virt: Virtualizer?, val dyn: DynamicsProcessing?)

    private val sesiones = LinkedHashMap<Int, Efectos>()
    private var appCtx: Context? = null
    @Volatile private var actual = Ajustes()

    private fun prefs(c: Context) = c.getSharedPreferences(PREFS, Context.MODE_PRIVATE)

    fun cargar(c: Context): Ajustes {
        val p = prefs(c)
        val bandas = (p.getString("bandas", "0,0,0,0,0") ?: "").split(',').mapNotNull { it.toIntOrNull() }
        return Ajustes(
            activo = p.getBoolean("activo", false), preset = p.getString("preset", "Normal") ?: "Normal",
            bandas = if (bandas.size == 5) bandas else listOf(0, 0, 0, 0, 0),
            graves = p.getInt("graves", 0), envolvente = p.getInt("envolvente", 0),
            normalizar = p.getBoolean("normalizar", false),
        ).also { actual = it }
    }

    fun guardar(c: Context, a: Ajustes) {
        prefs(c).edit().putBoolean("activo", a.activo).putString("preset", a.preset)
            .putString("bandas", a.bandas.joinToString(",")).putInt("graves", a.graves)
            .putInt("envolvente", a.envolvente).putBoolean("normalizar", a.normalizar).apply()
        actual = a
        synchronized(sesiones) { sesiones.values.forEach { aplicar(it, a) } }
        EcualizadorWidget.actualizar(c)
    }

    /** Picks a preset (keeps "Mío" bands as they are). */
    fun elegirPreset(c: Context, nombre: String) {
        val a = cargar(c)
        guardar(c, a.copy(activo = true, preset = nombre, bandas = PRESETS[nombre] ?: a.bandas))
    }

    /** Called for each new player: hooks the effects to its audio session. */
    fun conectar(c: Context, sesion: Int) {
        if (sesion == 0) return
        appCtx = c.applicationContext
        val a = cargar(c)
        synchronized(sesiones) {
            if (sesiones.containsKey(sesion)) return
            val ef = Efectos(
                runCatching { Equalizer(0, sesion) }.getOrNull(),
                runCatching { BassBoost(0, sesion) }.getOrNull(),
                runCatching { Virtualizer(0, sesion) }.getOrNull(),
                if (Build.VERSION.SDK_INT >= 28) runCatching { nivelador(sesion) }.getOrNull() else null,
            )
            sesiones[sesion] = ef
            // Keep only the last few sessions: older players are gone.
            while (sesiones.size > 3) sesiones.remove(sesiones.keys.first())?.let { liberar(it) }
            aplicar(ef, a)
        }
    }

    private fun nivelador(sesion: Int): DynamicsProcessing {
        val cfg = DynamicsProcessing.Config.Builder(
            DynamicsProcessing.VARIANT_FAVOR_FREQUENCY_RESOLUTION, 2, false, 0, false, 0, false, 0, true,
        ).build()
        return DynamicsProcessing(0, sesion, cfg).apply {
            // A limiter at -12 dB plus some gain: quiet songs get louder, loud ones don't blast.
            setLimiterAllChannelsTo(DynamicsProcessing.Limiter(true, true, 0, 1f, 60f, 10f, -12f, 6f))
        }
    }

    private fun aplicar(ef: Efectos, a: Ajustes) {
        runCatching {
            ef.eq?.let { eq ->
                eq.enabled = a.activo
                val (min, max) = eq.bandLevelRange.let { it[0].toInt() to it[1].toInt() }
                val n = eq.numberOfBands.toInt()
                for (i in 0 until n) {
                    // Spread our 5 bands over however many the phone has.
                    val db = a.bandas[(i * a.bandas.size / n).coerceIn(0, a.bandas.size - 1)]
                    eq.setBandLevel(i.toShort(), (db * 100).coerceIn(min, max).toShort())
                }
            }
            ef.bass?.let { it.enabled = a.activo && a.graves > 0; if (it.strengthSupported) it.setStrength((a.graves * 10).toShort()) }
            ef.virt?.let { it.enabled = a.activo && a.envolvente > 0; if (it.strengthSupported) it.setStrength((a.envolvente * 10).toShort()) }
            ef.dyn?.enabled = a.normalizar
        }.onFailure { Log.w(TAG, "no se pudo aplicar", it) }
    }

    private fun liberar(ef: Efectos) {
        runCatching { ef.eq?.release(); ef.bass?.release(); ef.virt?.release(); ef.dyn?.release() }
    }
}
