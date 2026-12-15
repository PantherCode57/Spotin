package com.music.spotui.alarm

import android.app.KeyguardManager
import android.media.AudioAttributes
import android.media.AudioManager
import android.media.MediaPlayer
import android.media.RingtoneManager
import android.os.Build
import android.os.Bundle
import android.os.Handler
import android.os.Looper
import android.util.Log
import android.view.WindowManager
import android.widget.Toast
import androidx.activity.ComponentActivity
import androidx.activity.OnBackPressedCallback
import androidx.activity.compose.setContent
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Button
import androidx.compose.material3.ButtonDefaults
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.Text
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.music.spotui.data.api.Api
import com.music.spotui.data.api.Response
import com.music.spotui.data.entity.SongsModel
import com.music.spotui.data.preferences.getDownloadedSongs
import com.music.spotui.data.preferences.getLocalSongs
import com.music.spotui.di.SongPlayer
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.SupervisorJob
import kotlinx.coroutines.cancel
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext
import kotlinx.coroutines.withTimeoutOrNull

/** Pantalla que sale cuando suena la alarma: música subiendo poco a poco, Apagar o Posponer. */
class AlarmActivity : ComponentActivity() {
    private val handler = Handler(Looper.getMainLooper())
    private val scope = CoroutineScope(SupervisorJob() + Dispatchers.Main)
    private var tono: MediaPlayer? = null
    private var volumenOriginal = -1
    private var parado = false
    private var canciones: List<SongsModel> = emptyList()
    private var indice = 0
    private var cancion by mutableStateOf(CancionAlarma())
    private var alarmaId = 0
    private var opciones = Despertador.Opciones()

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        if (Build.VERSION.SDK_INT >= 27) {
            setShowWhenLocked(true)
            setTurnScreenOn(true)
        } else {
            @Suppress("DEPRECATION")
            window.addFlags(
                WindowManager.LayoutParams.FLAG_SHOW_WHEN_LOCKED or WindowManager.LayoutParams.FLAG_TURN_SCREEN_ON
            )
        }
        window.addFlags(WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON)
        getSystemService(KeyguardManager::class.java)?.requestDismissKeyguard(this, null)

        alarmaId = intent.getIntExtra(Despertador.EXTRA_ID, 0)
        opciones = Despertador.opciones(this)
        Despertador.clearSnooze(this)
        Despertador.haSonado(this, alarmaId)   // leaves the next one scheduled (or turns off a one-time alarm)
        empezar()

        onBackPressedDispatcher.addCallback(this, object : OnBackPressedCallback(true) {
            override fun handleOnBackPressed() { /* que no se apague sin querer */ }
        })

        setContent {
            PantallaAlarma(
                cancion = cancion,
                onApagar = { apagar() },
                onPosponer = { posponer() },
                posponerMin = opciones.posponerMin,
                onAnterior = { cambiar(-1) },
                onPausa = { runCatching { SongPlayer.togglePlay() } },
                onSiguiente = { cambiar(+1) },
            )
        }
    }

    /** Anterior / siguiente dentro de las canciones elegidas para la alarma. */
    private fun cambiar(delta: Int) {
        if (canciones.isEmpty()) return
        indice = (indice + delta + canciones.size) % canciones.size
        sonar()
    }

    private fun empezar() {
        // Volume starts low and climbs to the chosen maximum over the chosen time.
        val am = getSystemService(AudioManager::class.java)
        if (am != null) {
            volumenOriginal = am.getStreamVolume(AudioManager.STREAM_MUSIC)
            val max = am.getStreamMaxVolume(AudioManager.STREAM_MUSIC)
            val objetivo = maxOf(1, max * opciones.volumenMax / 100)
            var actual = if (opciones.subidaSeg <= 0) objetivo else maxOf(1, minOf(objetivo, max / 6))
            am.setStreamVolume(AudioManager.STREAM_MUSIC, actual, 0)
            val paso = (opciones.subidaSeg * 1000L / maxOf(1, objetivo - actual)).coerceAtLeast(500L)
            handler.postDelayed(object : Runnable {
                override fun run() {
                    if (parado || actual >= objetivo) return
                    actual++
                    am.setStreamVolume(AudioManager.STREAM_MUSIC, actual, 0)
                    handler.postDelayed(this, paso)
                }
            }, paso)
        }
        if (opciones.apagarSola) handler.postDelayed({ if (!parado) apagar() }, 20 * 60_000L)

        scope.launch {
            canciones = try { elegirCanciones() } catch (e: Exception) { Log.w(TAG, "sin canciones", e); emptyList() }
            if (parado) return@launch
            if (canciones.isEmpty()) tonoDeEmergencia() else { indice = 0; sonar(); vigilar() }
        }
    }

    /** Descargas que coincidan → búsqueda → favoritas → descargas al azar. */
    private suspend fun elegirCanciones(): List<SongsModel> = withContext(Dispatchers.IO) {
        val a = Despertador.alarma(this@AlarmActivity, alarmaId)
        val carpeta = runCatching { getLocalSongs(applicationContext) }.getOrDefault(emptyList())
        val descargas = runCatching { getDownloadedSongs(applicationContext) }.getOrDefault(emptyList())
        val api = Api(applicationContext)
        if (a != null && a.modo == Despertador.Modo.LISTA && a.listaId.isNotBlank()) {
            val lista = withTimeoutOrNull(15_000) { primero(api.getPlaylistSongs(a.listaId)) }.orEmpty()
            if (lista.isNotEmpty()) return@withContext lista.shuffled()
        }
        val q = if (a != null && a.modo == Despertador.Modo.CANCION) a.song.trim().lowercase() else ""
        if (q.isNotEmpty()) {
            val locales = (carpeta + descargas).filter { "${it.title} ${it.singer}".lowercase().contains(q) }
            if (locales.isNotEmpty()) return@withContext locales.shuffled()
            val online = withTimeoutOrNull(15_000) { primero(api.searchTracks(q)) }.orEmpty()
            if (online.isNotEmpty()) return@withContext online
        }
        // Your music folder first: it plays at once and without internet.
        if (carpeta.isNotEmpty()) return@withContext carpeta.shuffled()
        if (descargas.isNotEmpty()) return@withContext descargas.shuffled()
        val favoritas = withTimeoutOrNull(15_000) { primero(api.getLikedSongs()) }.orEmpty()
        if (favoritas.isNotEmpty()) return@withContext favoritas.shuffled()
        descargas.shuffled()
    }

    private suspend fun <T> primero(flow: Flow<Response<T>>): T? {
        var r: T? = null
        flow.first {
            when (it) {
                is Response.Success -> { r = it.data; true }
                is Response.Error -> true
                else -> false
            }
        }
        return r
    }

    private fun sonar() {
        val s = canciones.getOrNull(indice) ?: return
        val origen = if (s.url.startsWith("content://") || s.url.startsWith("file://")) "Mi carpeta" else "Spotin"
        cancion = CancionAlarma(titulo = s.title, artista = s.singer, portada = s.coverUri, sonando = true, origen = origen)
        SongPlayer.playSong(s.url, this, "song/${s.id}")
    }

    /** Si la canción acaba o no arranca, pasa a la siguiente; si nada suena, tono de alarma. */
    private fun vigilar() {
        var sinSonar = 0
        handler.postDelayed(object : Runnable {
            override fun run() {
                if (parado) return
                val suena = runCatching { SongPlayer.isPlaying() }.getOrDefault(false)
                val dur = runCatching { SongPlayer.getDuration() }.getOrDefault(0L)
                val pos = runCatching { SongPlayer.getCurrentPosition() }.getOrDefault(0L)
                cancion = cancion.copy(sonando = suena, progreso = if (dur > 0) pos.toFloat() / dur else 0f)
                if (suena) sinSonar = 0 else sinSonar++
                if (sinSonar >= 25) {                // 25 s sin sonar
                    sinSonar = 0
                    indice++
                    if (indice < canciones.size && indice < 6) sonar() else { tonoDeEmergencia(); return }
                }
                handler.postDelayed(this, 1000L)
            }
        }, 3000L)
    }

    private fun tonoDeEmergencia() {
        if (parado || tono != null) return
        cancion = CancionAlarma(titulo = "Tono de alarma", artista = "No he encontrado música", sonando = true, origen = "el móvil")
        try {
            val uri = RingtoneManager.getDefaultUri(RingtoneManager.TYPE_ALARM)
                ?: RingtoneManager.getDefaultUri(RingtoneManager.TYPE_RINGTONE)
            tono = MediaPlayer().apply {
                setAudioAttributes(
                    AudioAttributes.Builder()
                        .setUsage(AudioAttributes.USAGE_MEDIA)
                        .setContentType(AudioAttributes.CONTENT_TYPE_MUSIC)
                        .build()
                )
                setDataSource(this@AlarmActivity, uri)
                isLooping = true
                prepare()
                start()
            }
        } catch (e: Exception) {
            Log.w(TAG, "tono de alarma", e)
        }
    }

    private fun parar() {
        if (parado) return
        parado = true
        handler.removeCallbacksAndMessages(null)
        runCatching { SongPlayer.pause() }
        tono?.let { runCatching { it.stop(); it.release() } }
        tono = null
        if (volumenOriginal >= 0) {
            getSystemService(AudioManager::class.java)
                ?.setStreamVolume(AudioManager.STREAM_MUSIC, volumenOriginal, 0)
        }
    }

    private fun apagar() {
        parar()
        finish()
    }

    private fun posponer() {
        parar()
        Despertador.snooze(this, alarmaId)
        Toast.makeText(this, "Vuelvo en ${opciones.posponerMin} minutos", Toast.LENGTH_LONG).show()
        finish()
    }

    override fun onDestroy() {
        if (isFinishing) parar()
        scope.cancel()
        super.onDestroy()
    }

    companion object { private const val TAG = "AlarmActivity" }
}
