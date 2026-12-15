package com.music.spotui.alarm

import android.os.Bundle
import android.view.WindowManager
import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
import androidx.core.view.WindowCompat
import androidx.core.view.WindowInsetsCompat
import androidx.core.view.WindowInsetsControllerCompat
import com.music.spotui.data.preferences.getLocalSongs

/** Modo mesa: pantalla completa con la hora en grande para la mesilla (tumbado o de pie). */
class ClockActivity : ComponentActivity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        window.addFlags(WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON)
        // de noche, brillo al mínimo
        window.attributes = window.attributes.apply { screenBrightness = 0.05f }
        WindowCompat.setDecorFitsSystemWindows(window, false)
        WindowInsetsControllerCompat(window, window.decorView).apply {
            hide(WindowInsetsCompat.Type.systemBars())
            systemBarsBehavior = WindowInsetsControllerCompat.BEHAVIOR_SHOW_TRANSIENT_BARS_BY_SWIPE
        }
        val canciones = runCatching { getLocalSongs(applicationContext).size }.getOrDefault(0)
        setContent {
            PantallaNoche(
                proximaAlarma = Despertador.nextText(this),
                cancionesCarpeta = canciones,
                onSalir = { finish() },
            )
        }
    }
}
