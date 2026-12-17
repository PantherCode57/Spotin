package com.music.spotui.data

import android.content.Context
import com.music.spotui.data.entity.SongsModel
import com.music.spotui.data.preferences.HistoryEntry
import com.music.spotui.data.preferences.getListeningHistory
import org.json.JSONArray
import org.json.JSONObject
import java.util.Calendar
import kotlin.math.abs
import kotlin.math.exp

/**
 * Spotin's own taste engine. Everything is worked out on the phone from what you do:
 * what you play, what you skip in the first 30 seconds, which playlists you open, and
 * at what time of day you listen. No account or server is needed.
 */
object Gustos {
    private const val PREFS = "spotin_gustos"
    private const val DIA = 86_400_000L
    private const val SALTO_MS = 30_000L

    /** A playlist or album you opened, newest first. */
    data class Lista(val id: String, val nombre: String, val portada: String, val esAlbum: Boolean, val artista: String = "")

    /** One row of songs for Inicio. */
    data class Fila(val titulo: String, val canciones: List<SongsModel>)

    private fun prefs(c: Context) = c.getSharedPreferences(PREFS, Context.MODE_PRIVATE)

    // ── Learning ──────────────────────────────────────────────────────────

    private var actualId = -1
    private var actualArtista = ""
    private var actualDesde = 0L

    /**
     * Called when a song starts. If the previous one lasted under 30 s it counts as a skip,
     * so that song (and a little its artist) shows up less from now on.
     */
    fun empieza(c: Context, songId: Int, artista: String) {
        val ahora = System.currentTimeMillis()
        if (actualId != -1 && actualId != songId && ahora - actualDesde < SALTO_MS) {
            val p = prefs(c)
            p.edit()
                .putInt("salto_$actualId", p.getInt("salto_$actualId", 0) + 1)
                .putInt("saltoA_${actualArtista.lowercase()}", p.getInt("saltoA_${actualArtista.lowercase()}", 0) + 1)
                .apply()
        }
        actualId = songId; actualArtista = artista.substringBefore(',').trim(); actualDesde = ahora
    }

    /** Remembers a playlist or album you opened, for "Tus últimas listas". */
    fun listaAbierta(c: Context, l: Lista) {
        if (l.id.isBlank() || l.nombre.isBlank()) return
        val nuevas = (listOf(l) + ultimasListas(c).filter { it.id != l.id }).take(12)
        prefs(c).edit().putString("listas", JSONArray(nuevas.map {
            JSONObject().put("id", it.id).put("nombre", it.nombre).put("portada", it.portada)
                .put("album", it.esAlbum).put("artista", it.artista)
        }).toString()).apply()
        ListasWidget.actualizar(c)
    }

    fun ultimasListas(c: Context): List<Lista> = runCatching {
        val arr = JSONArray(prefs(c).getString("listas", "[]"))
        (0 until arr.length()).map {
            val o = arr.getJSONObject(it)
            Lista(o.getString("id"), o.getString("nombre"), o.optString("portada"), o.optBoolean("album"), o.optString("artista"))
        }
    }.getOrDefault(emptyList())

    // ── Suggesting ────────────────────────────────────────────────────────

    private fun HistoryEntry.aCancion() = SongsModel(id = songId, title = title, album = album, singer = singer, coverUri = image, url = url)

    private fun artistaDe(e: HistoryEntry) = e.singer.substringBefore(',').trim()

    /**
     * How much you like each song now: every play counts, recent ones more (a play from
     * two weeks ago is worth about a third), and each early skip takes some away.
     */
    private fun puntos(c: Context, h: List<HistoryEntry>, ahora: Long): Map<Int, Double> {
        val p = prefs(c)
        val base = HashMap<Int, Double>()
        h.forEach { e -> base[e.songId] = (base[e.songId] ?: 0.0) + exp(-(ahora - e.ts).toDouble() / (14 * DIA)) }
        return base.mapValues { (id, v) -> v - 0.7 * p.getInt("salto_$id", 0) }
    }

    /** Builds Inicio's personal rows from your history. Rows with too little in them are left out. */
    fun filas(c: Context): List<Fila> {
        val h = getListeningHistory(c).filter { it.url.isNotBlank() && it.songId != -1 }
        if (h.size < 5) return emptyList()
        val ahora = System.currentTimeMillis()
        val pts = puntos(c, h, ahora)
        val porId = h.distinctBy { it.songId }.associateBy { it.songId }
        val p = prefs(c)
        val filas = mutableListOf<Fila>()

        // The time of day you usually listen to each song: morning songs in the morning.
        val horaAhora = Calendar.getInstance().get(Calendar.HOUR_OF_DAY)
        val cerca = h.filter {
            val hr = Calendar.getInstance().apply { timeInMillis = it.ts }.get(Calendar.HOUR_OF_DAY)
            minOf(abs(hr - horaAhora), 24 - abs(hr - horaAhora)) <= 2
        }.groupingBy { it.songId }.eachCount()
        val titulo = when (horaAhora) { in 5..10 -> "Para despertar"; in 11..19 -> "Para esta tarde"; else -> "Para esta noche" }
        filas += Fila(titulo, cerca.entries.sortedByDescending { (pts[it.key] ?: 0.0) + it.value }
            .mapNotNull { porId[it.key] }.filter { (pts[it.songId] ?: 0.0) > 0 }.take(15).map { it.aCancion() })

        // Most played this week.
        val semana = h.filter { ahora - it.ts < 7 * DIA }.groupingBy { it.songId }.eachCount()
        filas += Fila("Lo que más escuchas", semana.entries.sortedByDescending { it.value - 0.7 * p.getInt("salto_${it.key}", 0) }
            .mapNotNull { porId[it.key] }.take(15).map { it.aCancion() })

        // Songs you played a lot but not in the last two weeks.
        val total = h.groupingBy { it.songId }.eachCount()
        val ultima = h.groupBy { it.songId }.mapValues { (_, v) -> v.maxOf { it.ts } }
        filas += Fila("Vuelve a escuchar", total.filter { it.value >= 3 && ahora - (ultima[it.key] ?: ahora) > 14 * DIA }
            .entries.sortedByDescending { it.value }.mapNotNull { porId[it.key] }.take(15).map { it.aCancion() })

        // A mix of your favourite artists, artists you skip a lot pushed down.
        val artistas = h.groupBy { artistaDe(it) }.mapValues { (a, v) ->
            v.sumOf { exp(-(ahora - it.ts).toDouble() / (30 * DIA)) } - 0.5 * p.getInt("saltoA_${a.lowercase()}", 0)
        }.entries.sortedByDescending { it.value }.take(6).map { it.key }.toSet()
        filas += Fila("Tu mezcla", porId.values.filter { artistaDe(it) in artistas && (pts[it.songId] ?: 0.0) > -0.5 }
            .shuffled().take(20).map { it.aCancion() })

        return filas.filter { it.canciones.size >= 3 }
    }

    /** Your most-listened artists lately (for Inicio's artist circles). */
    fun artistas(c: Context): List<Pair<String, String>> {
        val ahora = System.currentTimeMillis()
        return getListeningHistory(c).filter { it.singer.isNotBlank() }.groupBy { artistaDe(it) }
            .mapValues { (_, v) -> v.sumOf { exp(-(ahora - it.ts).toDouble() / (30 * DIA)) } to v.first().image }
            .entries.sortedByDescending { it.value.first }.take(8).map { it.key to it.value.second }
    }
}
