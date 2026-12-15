package com.music.spotui.audio

import android.app.PendingIntent
import android.appwidget.AppWidgetManager
import android.appwidget.AppWidgetProvider
import android.content.ComponentName
import android.content.Context
import android.content.Intent
import android.widget.RemoteViews
import com.music.spotui.R

/** Home-screen equalizer: switch it on/off and pick a preset without opening Spotin. */
class EcualizadorWidget : AppWidgetProvider() {
    override fun onUpdate(context: Context, manager: AppWidgetManager, ids: IntArray) = pintar(context, manager, ids)

    override fun onReceive(context: Context, intent: Intent) {
        if (intent.action == ACCION) {
            val preset = intent.getStringExtra("preset")
            if (preset != null) Ecualizador.elegirPreset(context, preset)
            else Ecualizador.cargar(context).let { Ecualizador.guardar(context, it.copy(activo = !it.activo)) }
            return
        }
        super.onReceive(context, intent)
    }

    companion object {
        /** Draws the five bands as rounded bars: green when on, grey when off. */
        private fun barras(c: Context, a: Ecualizador.Ajustes): android.graphics.Bitmap {
            val d = c.resources.displayMetrics.density
            val w = (118 * d).toInt(); val h = (48 * d).toInt()
            val bmp = android.graphics.Bitmap.createBitmap(w, h, android.graphics.Bitmap.Config.ARGB_8888)
            val cv = android.graphics.Canvas(bmp)
            val ancho = 14 * d; val hueco = (w - 5 * ancho) / 4f
            val fondo = android.graphics.Paint(android.graphics.Paint.ANTI_ALIAS_FLAG).apply { color = 0xFF232733.toInt() }
            val color = android.graphics.Paint(android.graphics.Paint.ANTI_ALIAS_FLAG).apply {
                color = if (a.activo) 0xFF1ED760.toInt() else 0xFF5A6170.toInt()
            }
            a.bandas.forEachIndexed { i, db ->
                val x = i * (ancho + hueco)
                cv.drawRoundRect(x, 0f, x + ancho, h.toFloat(), ancho / 2, ancho / 2, fondo)
                // -12 dB = a short bar, +12 dB = full height.
                val alto = h * (0.2f + 0.8f * ((db + 12) / 24f))
                cv.drawRoundRect(x, h - alto, x + ancho, h.toFloat(), ancho / 2, ancho / 2, color)
            }
            return bmp
        }

        private const val ACCION = "com.music.spotin.EQ"
        private val CHIPS = listOf(R.id.p0, R.id.p1, R.id.p2, R.id.p3)

        fun actualizar(c: Context) {
            val m = AppWidgetManager.getInstance(c) ?: return
            val ids = runCatching { m.getAppWidgetIds(ComponentName(c, EcualizadorWidget::class.java)) }.getOrNull() ?: return
            if (ids.isNotEmpty()) pintar(c, m, ids)
        }

        private fun accion(c: Context, code: Int, preset: String?): PendingIntent =
            PendingIntent.getBroadcast(
                c, code,
                Intent(c, EcualizadorWidget::class.java).setAction(ACCION).apply { preset?.let { putExtra("preset", it) } },
                PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE,
            )

        private fun pintar(c: Context, m: AppWidgetManager, ids: IntArray) {
            val a = Ecualizador.cargar(c)
            val v = RemoteViews(c.packageName, R.layout.widget_ecualizador)
            v.setTextViewText(R.id.activo, if (a.activo) "Ecualizador · ${a.preset}" else "Ecualizador · apagado")
            v.setTextColor(R.id.activo, if (a.activo) 0xFF1ED760.toInt() else 0xFFB6BCC8.toInt())
            v.setImageViewBitmap(R.id.barras, barras(c, a))
            v.setOnClickPendingIntent(R.id.izquierda, accion(c, 7600, null))
            Ecualizador.PRESETS.keys.toList().forEachIndexed { i, nombre ->
                val on = a.activo && a.preset == nombre
                v.setInt(CHIPS[i], "setBackgroundResource", if (on) R.drawable.widget_chip_on else R.drawable.widget_chip)
                v.setTextColor(CHIPS[i], if (on) 0xFF04140A.toInt() else 0xFFFFFFFF.toInt())
                v.setOnClickPendingIntent(CHIPS[i], accion(c, 7601 + i, nombre))
            }
            ids.forEach { m.updateAppWidget(it, v) }
        }
    }
}
