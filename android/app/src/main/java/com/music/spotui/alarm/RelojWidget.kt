package com.music.spotui.alarm

import android.app.PendingIntent
import android.appwidget.AppWidgetManager
import android.appwidget.AppWidgetProvider
import android.content.ComponentName
import android.content.Context
import android.content.Intent
import android.widget.RemoteViews
import com.music.spotui.MainActivity
import com.music.spotui.R

/** Home-screen clock: the time (Android keeps it ticking) and the next alarm. */
class RelojWidget : AppWidgetProvider() {
    override fun onUpdate(context: Context, manager: AppWidgetManager, ids: IntArray) = pintar(context, manager, ids)

    companion object {
        /** Redraws every clock widget, e.g. after an alarm changes. */
        fun actualizar(c: Context) {
            val m = AppWidgetManager.getInstance(c) ?: return
            val ids = runCatching { m.getAppWidgetIds(ComponentName(c, RelojWidget::class.java)) }.getOrNull() ?: return
            if (ids.isNotEmpty()) pintar(c, m, ids)
        }

        private fun pintar(c: Context, m: AppWidgetManager, ids: IntArray) {
            val proxima = Despertador.nextText(c)
            val abrir = PendingIntent.getActivity(
                c, 7501, Intent(c, MainActivity::class.java).addFlags(Intent.FLAG_ACTIVITY_NEW_TASK),
                PendingIntent.FLAG_UPDATE_CURRENT or PendingIntent.FLAG_IMMUTABLE,
            )
            val v = RemoteViews(c.packageName, R.layout.widget_reloj).apply {
                setTextViewText(R.id.alarma, proxima?.let { "Alarma $it · ${Despertador.faltaText(c).orEmpty()}" } ?: "Sin alarma")
                setOnClickPendingIntent(R.id.raiz, abrir)
            }
            ids.forEach { m.updateAppWidget(it, v) }
        }
    }
}
