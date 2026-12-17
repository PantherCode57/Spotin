package com.music.spotui.data

import android.app.PendingIntent
import android.appwidget.AppWidgetManager
import android.appwidget.AppWidgetProvider
import android.content.ComponentName
import android.content.Context
import android.content.Intent
import android.graphics.Bitmap
import android.graphics.BitmapShader
import android.graphics.Canvas
import android.graphics.Paint
import android.graphics.RectF
import android.graphics.Shader
import android.os.Bundle
import android.widget.RemoteViews
import com.bumptech.glide.Glide
import com.music.spotui.R
import com.music.spotui.ui.notification.PlaybackService
import java.util.concurrent.TimeUnit

/**
 * "Tus listas": the most recent playlists and albums on the home screen. Tapping one starts it in
 * the background, without opening Spotin. The grid adapts to the size: 2 to 5 per row, 1 or 2 rows.
 */
class ListasWidget : AppWidgetProvider() {

    override fun onUpdate(context: Context, manager: AppWidgetManager, ids: IntArray) = pintarEnSegundoPlano(context, ids)

    override fun onAppWidgetOptionsChanged(context: Context, manager: AppWidgetManager, id: Int, options: Bundle) =
        pintarEnSegundoPlano(context, intArrayOf(id))

    private fun pintarEnSegundoPlano(c: Context, ids: IntArray) {
        val pendiente = goAsync()
        Thread {
            try { pintar(c.applicationContext, ids) } finally { pendiente.finish() }
        }.start()
    }

    companion object {
        /** Action the player service listens for (must match PlaybackService). */
        const val ACCION_LISTA = "com.music.spotin.LISTA"
        private const val PREFS = "widget_listas"
        private const val TAM = 192 // px of each cover bitmap
        private val portadas = HashMap<String, Bitmap>() // kept while the process lives

        /** Redraws every "Tus listas" widget (call after a list is opened or playback changes). */
        fun actualizar(c: Context) {
            val app = c.applicationContext
            val m = AppWidgetManager.getInstance(app) ?: return
            val ids = runCatching { m.getAppWidgetIds(ComponentName(app, ListasWidget::class.java)) }.getOrNull() ?: return
            if (ids.isNotEmpty()) Thread { runCatching { pintar(app, ids) } }.start()
        }

        /** Remembers which list the widget started, so it can show it as playing. */
        fun marcarSonando(c: Context, listaId: String, primeraCancion: Int) {
            c.getSharedPreferences(PREFS, Context.MODE_PRIVATE).edit()
                .putString("lista", listaId).putInt("primera", primeraCancion).apply()
        }

        /** Called by the player when it starts or stops, to light up the list that is playing. */
        fun tocando(c: Context, si: Boolean) {
            val p = c.getSharedPreferences(PREFS, Context.MODE_PRIVATE)
            if (p.getBoolean("tocando", false) == si) return
            p.edit().putBoolean("tocando", si).apply()
            if (p.getString("lista", null) != null) actualizar(c)
        }

        /** The id of the list that is playing right now, if it was started from here. */
        private fun sonando(c: Context): String? {
            val p = c.getSharedPreferences(PREFS, Context.MODE_PRIVATE)
            if (!p.getBoolean("tocando", false)) return null
            val primera = p.getInt("primera", 0)
            val cola = com.music.spotui.di.SongPlayer.colaActual()
            return p.getString("lista", null)?.takeIf { cola.any { it.id == primera } }
        }

        /** Columns and rows that fit the widget's current size. */
        private fun rejilla(m: AppWidgetManager, id: Int): Pair<Int, Int> {
            val o = m.getAppWidgetOptions(id)
            val ancho = o.getInt(AppWidgetManager.OPTION_APPWIDGET_MIN_WIDTH, 250)
            val alto = o.getInt(AppWidgetManager.OPTION_APPWIDGET_MAX_HEIGHT, 110)
            val cols = ((ancho - 20) / 66).coerceIn(2, 5)
            val filas = if (alto >= 230) 2 else 1
            return cols to filas
        }

        private fun pintar(c: Context, ids: IntArray) {
            val m = AppWidgetManager.getInstance(c)
            val listas = Gustos.ultimasListas(c)
            val actual = sonando(c)
            ids.forEach { id ->
                val (cols, filas) = rejilla(m, id)
                val v = RemoteViews(c.packageName, R.layout.widget_listas)
                v.removeAllViews(R.id.filas)
                if (listas.isEmpty()) {
                    v.setViewVisibility(R.id.vacio, android.view.View.VISIBLE)
                    v.setViewVisibility(R.id.filas, android.view.View.GONE)
                } else {
                    for (f in 0 until filas) {
                        val fila = RemoteViews(c.packageName, R.layout.widget_listas_fila)
                        for (k in 0 until cols) {
                            val i = f * cols + k
                            val celda = RemoteViews(c.packageName, R.layout.widget_listas_celda)
                            val l = listas.getOrNull(i)
                            if (l != null) {
                                val on = l.id == actual
                                celda.setImageViewBitmap(R.id.portada, caratula(c, l.portada, on))
                                celda.setTextViewText(R.id.nombre, l.nombre)
                                celda.setTextColor(R.id.nombre, if (on) 0xFF1ED760.toInt() else 0xFFFFFFFF.toInt())
                                celda.setOnClickPendingIntent(R.id.celda, tocar(c, i, l))
                            }
                            fila.addView(R.id.fila, celda)
                        }
                        v.addView(R.id.filas, fila)
                    }
                }
                m.updateAppWidget(id, v)
            }
        }

        private fun tocar(c: Context, i: Int, l: Gustos.Lista): PendingIntent =
            PendingIntent.getForegroundService(
                c, 7700 + i,
                Intent(c, PlaybackService::class.java).setAction(ACCION_LISTA)
                    .putExtra("id", l.id).putExtra("nombre", l.nombre).putExtra("portada", l.portada)
                    .putExtra("album", l.esAlbum).putExtra("artista", l.artista),
                PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE,
            )

        /** The cover as a rounded square; the playing one gets a green ring and a small badge. */
        private fun caratula(c: Context, url: String, on: Boolean): Bitmap {
            val foto = portadas[url] ?: runCatching {
                Glide.with(c).asBitmap().load(url).centerCrop().submit(TAM, TAM).get(8, TimeUnit.SECONDS)
            }.getOrNull()?.also { synchronized(portadas) { portadas[url] = it } }

            val out = Bitmap.createBitmap(TAM, TAM, Bitmap.Config.ARGB_8888)
            val cv = Canvas(out)
            val r = TAM * 0.1f
            val caja = RectF(0f, 0f, TAM.toFloat(), TAM.toFloat())
            val pincel = Paint(Paint.ANTI_ALIAS_FLAG)
            if (foto != null) {
                pincel.shader = BitmapShader(Bitmap.createScaledBitmap(foto, TAM, TAM, true), Shader.TileMode.CLAMP, Shader.TileMode.CLAMP)
            } else pincel.color = 0xFF232733.toInt()
            if (on) caja.inset(7f, 7f)
            cv.drawRoundRect(caja, r, r, pincel)
            if (on) {
                val aro = Paint(Paint.ANTI_ALIAS_FLAG).apply { style = Paint.Style.STROKE; strokeWidth = 6f; color = 0xFF1ED760.toInt() }
                cv.drawRoundRect(RectF(3f, 3f, TAM - 3f, TAM - 3f), r + 4, r + 4, aro)
                // Badge with three bars, bottom right.
                val verde = Paint(Paint.ANTI_ALIAS_FLAG).apply { color = 0xFF1ED760.toInt() }
                val oscuro = Paint(Paint.ANTI_ALIAS_FLAG).apply { color = 0xFF04140A.toInt() }
                val b = RectF(TAM - 66f, TAM - 60f, TAM - 16f, TAM - 16f)
                cv.drawRoundRect(b, 16f, 16f, verde)
                listOf(14f, 26f, 18f).forEachIndexed { k, h ->
                    val x = b.left + 11f + k * 11f
                    cv.drawRoundRect(RectF(x, b.bottom - 9f - h, x + 6f, b.bottom - 9f), 3f, 3f, oscuro)
                }
            }
            return out
        }
    }
}
