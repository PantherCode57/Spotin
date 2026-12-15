package com.music.spotui.util

import android.content.BroadcastReceiver
import android.content.Context
import android.content.Intent
import android.util.Log
import com.music.spotui.di.SongPlayer

/**
 * Órdenes de Pepe (el despertador) sin abrir la app:
 *
 *   am broadcast -a com.music.spotin.PEPE \
 *     -n com.music.spotin/com.music.spotui.util.PepeCommandReceiver --es cmd pause
 *
 * cmd: play | pause | toggle | next | previous | stop | export
 */
class PepeCommandReceiver : BroadcastReceiver() {
    override fun onReceive(context: Context, intent: Intent) {
        val cmd = intent.getStringExtra("cmd")?.trim()?.lowercase() ?: return
        Log.d("PepeCommandReceiver", "cmd=$cmd")
        val app = context.applicationContext
        when (cmd) {
            "play", "resume" -> SongPlayer.play()
            "pause" -> SongPlayer.pause()
            "toggle" -> SongPlayer.togglePlay()
            "next", "siguiente" -> SongPlayer.next(app)
            "previous", "prev", "anterior" -> SongPlayer.previous(app)
            "stop" -> SongPlayer.stop()
            "export" -> Thread {
                val (n, destino) = com.music.spotui.data.preferences.exportDownloads(app)
                Log.d("PepeCommandReceiver", "exported $n to $destino")
            }.start()
            else -> Log.w("PepeCommandReceiver", "unknown cmd $cmd")
        }
    }
}
