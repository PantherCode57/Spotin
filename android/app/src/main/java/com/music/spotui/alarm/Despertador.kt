package com.music.spotui.alarm

import android.app.AlarmManager
import android.app.PendingIntent
import android.content.BroadcastReceiver
import android.content.Context
import android.content.Intent
import org.json.JSONArray
import org.json.JSONObject
import java.util.Calendar
import java.util.Locale

/**
 * Spotin's alarms: several alarms (time, days, what plays) plus a few shared options.
 * Each enabled alarm is scheduled with AlarmManager.setAlarmClock, which opens
 * [AlarmActivity] on time even when the phone sleeps.
 */
object Despertador {
    private const val PREFS = "spotin_despertador"
    private const val REQ_BASE = 7400
    private const val REQ_POSPUESTA = 7302
    private const val REQ_RELOJ = 7303
    const val EXTRA_ID = "alarma_id"

    /** What wakes you up: your folder at random, one song or artist, or a playlist. */
    object Modo { const val CARPETA = "carpeta"; const val CANCION = "cancion"; const val LISTA = "lista" }

    /** One alarm. [days] uses Calendar.DAY_OF_WEEK values (Sunday = 1 … Saturday = 7); empty = once. */
    data class Alarma(
        val id: Int,
        val enabled: Boolean = true,
        val hour: Int = 7,
        val minute: Int = 30,
        val days: Set<Int> = setOf(2, 3, 4, 5, 6),
        val modo: String = Modo.CARPETA,
        val song: String = "",
        val listaId: String = "",
        val listaNombre: String = "",
        val nombre: String = "",
    ) {
        val hora: String get() = String.format(Locale.ROOT, "%02d:%02d", hour, minute)
    }

    /** Options shared by every alarm (Ajustes › Despertador). */
    data class Opciones(
        val posponerMin: Int = 5,
        val subidaSeg: Int = 60,
        val volumenMax: Int = 70,
        val apagarSola: Boolean = true,
    )

    private fun prefs(c: Context) = c.getSharedPreferences(PREFS, Context.MODE_PRIVATE)

    // ── Alarms ────────────────────────────────────────────────────────────

    fun alarmas(c: Context): List<Alarma> {
        val p = prefs(c)
        val json = p.getString("alarmas", null) ?: return migrarAntigua(c)
        return runCatching {
            val arr = JSONArray(json)
            (0 until arr.length()).map { arr.getJSONObject(it).aAlarma() }
        }.getOrDefault(emptyList()).sortedBy { it.hour * 60 + it.minute }
    }

    fun alarma(c: Context, id: Int): Alarma? = alarmas(c).firstOrNull { it.id == id }

    /** A new alarm (not saved yet) with an id no other alarm uses. */
    fun nueva(c: Context): Alarma = Alarma(id = (alarmas(c).maxOfOrNull { it.id } ?: 0) + 1)

    fun guardar(c: Context, a: Alarma) = escribir(c, alarmas(c).filter { it.id != a.id } + a)

    fun borrar(c: Context, id: Int) = escribir(c, alarmas(c).filter { it.id != id })

    private fun escribir(c: Context, lista: List<Alarma>) {
        prefs(c).edit().putString("alarmas", JSONArray(lista.map { it.aJson() }).toString()).apply()
        schedule(c)
    }

    /** The app used to keep a single alarm: turn it into the first one of the list. */
    private fun migrarAntigua(c: Context): List<Alarma> {
        val p = prefs(c)
        if (!p.contains("hour")) return emptyList()
        val days = (p.getString("days", "") ?: "").split(',').mapNotNull { it.trim().toIntOrNull() }.toSet()
        val song = p.getString("song", "") ?: ""
        val a = Alarma(
            id = 1, enabled = p.getBoolean("enabled", false), hour = p.getInt("hour", 7), minute = p.getInt("minute", 30),
            days = days, modo = if (song.isBlank()) Modo.CARPETA else Modo.CANCION, song = song,
        )
        p.edit().putString("alarmas", JSONArray(listOf(a.aJson())).toString()).apply()
        return listOf(a)
    }

    private fun Alarma.aJson() = JSONObject()
        .put("id", id).put("enabled", enabled).put("hour", hour).put("minute", minute)
        .put("days", days.sorted().joinToString(",")).put("modo", modo).put("song", song)
        .put("listaId", listaId).put("listaNombre", listaNombre).put("nombre", nombre)

    private fun JSONObject.aAlarma() = Alarma(
        id = getInt("id"), enabled = optBoolean("enabled", true), hour = optInt("hour", 7), minute = optInt("minute", 30),
        days = optString("days").split(',').mapNotNull { it.trim().toIntOrNull() }.toSet(),
        modo = optString("modo", Modo.CARPETA), song = optString("song"), listaId = optString("listaId"),
        listaNombre = optString("listaNombre"), nombre = optString("nombre"),
    )

    // ── Shared options ────────────────────────────────────────────────────

    fun opciones(c: Context): Opciones = prefs(c).let {
        Opciones(it.getInt("posponer", 5), it.getInt("subida", 60), it.getInt("volumenMax", 70), it.getBoolean("apagarSola", true))
    }

    fun guardarOpciones(c: Context, o: Opciones) {
        prefs(c).edit().putInt("posponer", o.posponerMin).putInt("subida", o.subidaSeg)
            .putInt("volumenMax", o.volumenMax).putBoolean("apagarSola", o.apagarSola).apply()
    }

    // ── Scheduling ────────────────────────────────────────────────────────

    fun nextTrigger(a: Alarma, now: Calendar = Calendar.getInstance()): Calendar? {
        if (!a.enabled) return null
        for (i in 0..7) {
            val cal = (now.clone() as Calendar).apply {
                add(Calendar.DAY_OF_YEAR, i)
                set(Calendar.HOUR_OF_DAY, a.hour); set(Calendar.MINUTE, a.minute)
                set(Calendar.SECOND, 0); set(Calendar.MILLISECOND, 0)
            }
            if (cal.after(now) && (a.days.isEmpty() || cal.get(Calendar.DAY_OF_WEEK) in a.days)) return cal
        }
        return null
    }

    private fun alarmIntent(c: Context, code: Int, id: Int): PendingIntent {
        val i = Intent(c, AlarmActivity::class.java)
            .putExtra(EXTRA_ID, id)
            .addFlags(Intent.FLAG_ACTIVITY_NEW_TASK or Intent.FLAG_ACTIVITY_CLEAR_TOP)
        return PendingIntent.getActivity(c, code, i, PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE)
    }

    private fun setExact(c: Context, at: Long, op: PendingIntent) {
        val am = c.getSystemService(AlarmManager::class.java) ?: return
        val show = PendingIntent.getActivity(
            c, REQ_RELOJ, Intent(c, ClockActivity::class.java).addFlags(Intent.FLAG_ACTIVITY_NEW_TASK),
            PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE,
        )
        try {
            am.setAlarmClock(AlarmManager.AlarmClockInfo(at, show), op)
        } catch (e: SecurityException) {
            am.setAndAllowWhileIdle(AlarmManager.RTC_WAKEUP, at, op)
        }
    }

    /** (Re)schedules every enabled alarm and cancels the ones that were removed or turned off. */
    fun schedule(c: Context) {
        val am = c.getSystemService(AlarmManager::class.java) ?: return
        val lista = alarmas(c)
        val antes = (prefs(c).getString("programadas", "") ?: "").split(',').mapNotNull { it.toIntOrNull() }
        (antes + lista.map { it.id }).distinct().forEach { am.cancel(alarmIntent(c, REQ_BASE + it, it)) }
        val ahora = mutableListOf<Int>()
        lista.forEach { a ->
            val next = nextTrigger(a) ?: return@forEach
            setExact(c, next.timeInMillis, alarmIntent(c, REQ_BASE + a.id, a.id))
            ahora += a.id
        }
        prefs(c).edit().putString("programadas", ahora.joinToString(",")).apply()
        RelojWidget.actualizar(c)
    }

    /** After a one-time alarm rings it turns itself off. */
    fun haSonado(c: Context, id: Int) {
        val a = alarma(c, id) ?: return schedule(c)
        if (a.days.isEmpty()) guardar(c, a.copy(enabled = false)) else schedule(c)
    }

    fun snooze(c: Context, id: Int): Long {
        val at = System.currentTimeMillis() + opciones(c).posponerMin * 60_000L
        setExact(c, at, alarmIntent(c, REQ_POSPUESTA, id))
        prefs(c).edit().putLong("snooze", at).apply()
        RelojWidget.actualizar(c)
        return at
    }

    fun clearSnooze(c: Context) {
        c.getSystemService(AlarmManager::class.java)?.cancel(alarmIntent(c, REQ_POSPUESTA, 0))
        prefs(c).edit().remove("snooze").apply()
    }

    /** When the next alarm rings (counting a snoozed one), in millis, or null. */
    fun nextMillis(c: Context): Long? {
        val snooze = prefs(c).getLong("snooze", 0L).takeIf { it > System.currentTimeMillis() }
        val next = alarmas(c).mapNotNull { nextTrigger(it)?.timeInMillis }.minOrNull()
        return listOfNotNull(snooze, next).minOrNull()
    }

    /** Time of the next alarm ("07:30"), or null if none is on. */
    fun nextText(c: Context): String? {
        val at = nextMillis(c) ?: return null
        val cal = Calendar.getInstance().apply { timeInMillis = at }
        return String.format(Locale.ROOT, "%02d:%02d", cal.get(Calendar.HOUR_OF_DAY), cal.get(Calendar.MINUTE))
    }

    /** "en 13 h 40 min" until the next alarm, or null. */
    fun faltaText(c: Context): String? {
        val min = ((nextMillis(c) ?: return null) - System.currentTimeMillis()) / 60_000L
        return if (min >= 60) "en ${min / 60} h ${min % 60} min" else "en $min min"
    }
}

/** Reschedules the alarms when the phone starts or the app is updated. */
class BootReceiver : BroadcastReceiver() {
    override fun onReceive(context: Context, intent: Intent) {
        Despertador.schedule(context)
    }
}
