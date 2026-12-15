package com.music.spotui.ui.screens

import android.content.Intent
import android.widget.Toast
import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.result.contract.ActivityResultContracts
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.statusBarsPadding
import androidx.compose.foundation.clickable
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.border
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.filled.*
import com.music.spotui.alarm.Despertador
import com.music.spotui.audio.Ecualizador
import com.music.spotui.data.preferences.Appearance
import com.music.spotui.data.preferences.AudioProviderOrderItem
import com.music.spotui.data.preferences.isAudioProviderEnabled
import com.music.spotui.data.preferences.setAudioProviderEnabled
import com.music.spotui.data.preferences.getHomeShortcuts
import com.music.spotui.data.preferences.setHomeShortcuts
import com.music.spotui.data.preferences.isHomeAlarmShown
import com.music.spotui.data.preferences.setHomeAlarmShown
import com.music.spotui.data.preferences.isGreetingShown
import com.music.spotui.data.preferences.setGreetingShown
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.Slider
import androidx.compose.material3.SliderDefaults
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import androidx.navigation.NavController
import com.music.spotui.data.BatteryOptimizationHelper
import com.music.spotui.data.api.Api
import com.music.spotui.data.api.SpotifySession
import com.music.spotui.data.local.LocalImport
import com.music.spotui.data.preferences.BackupPref
import com.music.spotui.data.preferences.CROSSFADE_MAX_MS
import com.music.spotui.data.preferences.StreamQuality
import com.music.spotui.data.preferences.addLocalTracks
import com.music.spotui.data.preferences.exportDownloads
import com.music.spotui.data.preferences.getCellularQuality
import com.music.spotui.data.preferences.getCrossfadeMs
import com.music.spotui.data.preferences.getDownloadQuality
import com.music.spotui.data.preferences.getLocalSongs
import com.music.spotui.data.preferences.getWifiQuality
import com.music.spotui.data.preferences.isAutoPlayEnabled
import com.music.spotui.data.preferences.isVideoBackgroundEnabled
import com.music.spotui.data.preferences.isVideoFallbackEnabled
import com.music.spotui.data.preferences.setAutoPlayEnabled
import com.music.spotui.data.preferences.setCellularQuality
import com.music.spotui.data.preferences.setCrossfadeMs
import com.music.spotui.data.preferences.setDownloadQuality
import com.music.spotui.data.preferences.setVideoBackgroundEnabled
import com.music.spotui.data.preferences.setVideoFallbackEnabled
import com.music.spotui.data.preferences.setWifiQuality
import com.music.spotui.di.SongPlayer
import com.music.spotui.ui.components.DefaultAppPrompt
import com.music.spotui.ui.kit.Cabecera
import com.music.spotui.ui.kit.EspacioFinal
import com.music.spotui.ui.kit.Fila
import com.music.spotui.ui.kit.FilaAccion
import com.music.spotui.ui.kit.FilaInterruptor
import com.music.spotui.ui.kit.Desplegable
import com.music.spotui.ui.kit.FilaSegmentos
import com.music.spotui.ui.kit.Chip
import com.music.spotui.ui.kit.Separador
import com.music.spotui.ui.kit.Tinta
import com.music.spotui.ui.navigation.Routes
import com.music.spotui.ui.theme.AppBackground
import com.music.spotui.ui.theme.AppPalette
import com.music.spotui.util.BackupHelper
import com.music.spotui.util.DefaultLinkHelper
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext

/** Ajustes: four simple groups instead of a long list. */
@Composable
fun SettingsScreen(navController: NavController) {
    val context = LocalContext.current
    val scope = rememberCoroutineScope()
    fun aviso(texto: String) = Toast.makeText(context, texto, Toast.LENGTH_LONG).show()

    var conectado by remember { mutableStateOf(SpotifySession.spDc(context).isNotBlank()) }
    var wifiQ by remember { mutableStateOf(getWifiQuality(context)) }
    var datosQ by remember { mutableStateOf(getCellularQuality(context)) }
    var descargaQ by remember { mutableStateOf(getDownloadQuality(context)) }
    var fundido by remember { mutableStateOf(getCrossfadeMs(context).toFloat()) }
    var alAbrir by remember { mutableStateOf(isAutoPlayEnabled(context)) }
    var videosSiFalta by remember { mutableStateOf(isVideoFallbackEnabled(context)) }
    var videoFondo by remember { mutableStateOf(isVideoBackgroundEnabled(context)) }
    var bateriaLibre by remember { mutableStateOf(BatteryOptimizationHelper.isIgnoringBatteryOptimization(context)) }
    var guiaEnlaces by remember { mutableStateOf(false) }
    var abierto by remember { mutableStateOf("sonido") }
    fun tocar(id: String) { abierto = if (abierto == id) "" else id }
    var eq by remember { mutableStateOf(Ecualizador.cargar(context)) }
    var tidal by remember { mutableStateOf(isAudioProviderEnabled(context, AudioProviderOrderItem.TIDAL.id)) }
    var qobuz by remember { mutableStateOf(isAudioProviderEnabled(context, AudioProviderOrderItem.QOBUZ.id)) }
    var flac by remember { mutableStateOf(isAudioProviderEnabled(context, AudioProviderOrderItem.SPOTIFLAC.id)) }
    var atajos by remember { mutableStateOf(getHomeShortcuts(context)) }
    var verAlarma by remember { mutableStateOf(isHomeAlarmShown(context)) }
    var verSaludo by remember { mutableStateOf(isGreetingShown(context)) }
    var alarmaOp by remember { mutableStateOf(Despertador.opciones(context)) }
    fun opAlarma(o: Despertador.Opciones) { alarmaOp = o; Despertador.guardarOpciones(context, o) }

    val carpetaPrefs = remember { context.getSharedPreferences("spotin_carpeta", android.content.Context.MODE_PRIVATE) }
    var carpeta by remember { mutableStateOf(carpetaPrefs.getString("nombre", null)) }
    var ocupado by remember { mutableStateOf<String?>(null) }

    val elegirCarpeta = rememberLauncherForActivityResult(ActivityResultContracts.OpenDocumentTree()) { uri ->
        if (uri == null) return@rememberLauncherForActivityResult
        ocupado = "Leyendo tu carpeta…"
        scope.launch {
            val pistas = withContext(Dispatchers.IO) { LocalImport.importFolder(context, uri).also { addLocalTracks(context, it) } }
            val nombre = androidx.documentfile.provider.DocumentFile.fromTreeUri(context, uri)?.name ?: "Carpeta"
            carpetaPrefs.edit().putString("uri", uri.toString()).putString("nombre", nombre).apply()
            carpeta = nombre
            ocupado = null
            aviso("${pistas.size} canciones de «$nombre» listas")
        }
    }
    val carpetaCopias = rememberLauncherForActivityResult(ActivityResultContracts.OpenDocumentTree()) { uri ->
        if (uri == null) return@rememberLauncherForActivityResult
        runCatching {
            context.contentResolver.takePersistableUriPermission(
                uri, Intent.FLAG_GRANT_READ_URI_PERMISSION or Intent.FLAG_GRANT_WRITE_URI_PERMISSION,
            )
        }
        BackupPref.setDirectoryUri(context, uri.toString())
        scope.launch { aviso(BackupHelper.performManualBackup(context).second) }
    }
    val restaurar = rememberLauncherForActivityResult(ActivityResultContracts.OpenDocument()) { uri ->
        if (uri != null) scope.launch { aviso(BackupHelper.restoreFromFileUri(context, uri).second) }
    }
    val bateria = rememberLauncherForActivityResult(ActivityResultContracts.StartActivityForResult()) {
        bateriaLibre = BatteryOptimizationHelper.isIgnoringBatteryOptimization(context)
    }

    val calidades = listOf(
        StreamQuality.LOW to "Baja", StreamQuality.NORMAL to "Normal",
        StreamQuality.HIGH to "Alta", StreamQuality.LOSSLESS to "FLAC",
    )

    val calidadTxt = mapOf(StreamQuality.LOW to "Baja", StreamQuality.NORMAL to "Normal", StreamQuality.HIGH to "Alta", StreamQuality.LOSSLESS to "FLAC")
    val deslizador = SliderDefaults.colors(thumbColor = AppPalette, activeTrackColor = AppPalette, inactiveTrackColor = Tinta.Tarjeta2)

    Column(Modifier.fillMaxSize().background(AppBackground).verticalScroll(rememberScrollState())) {
        Cabecera("Ajustes")
        ocupado?.let { Text(it, color = AppPalette, fontSize = 13.sp, modifier = Modifier.padding(horizontal = 20.dp)) }

        Desplegable("Cuenta", if (conectado) "Spotify conectado" else "Spotify sin conectar", Icons.Filled.Person, abierto == "cuenta", { tocar("cuenta") }) {
            if (conectado) {
                FilaAccion("Spotify conectado", "Tus listas y favoritas", "Cerrar sesión") {
                    SpotifySession.setSpDc(context, "")
                    Api.HomeCache.clear()
                    conectado = false
                    navController.navigate(Routes.Login.route) { popUpTo(0) { inclusive = true } }
                }
            } else {
                FilaAccion("Spotify", "Para ver tus listas y favoritas", "Conectar") { navController.navigate(Routes.Login.route) }
            }
        }

        Desplegable(
            "Sonido", "${calidadTxt[wifiQ]} con Wi-Fi · ecualizador ${if (eq.activo) eq.preset else "apagado"}",
            Icons.Filled.GraphicEq, abierto == "sonido", { tocar("sonido") },
        ) {
            FilaSegmentos("Calidad con Wi-Fi", calidades, wifiQ) { wifiQ = it; setWifiQuality(context, it) }
            Separador()
            FilaSegmentos("Calidad con datos", calidades, datosQ) { datosQ = it; setCellularQuality(context, it) }
            Separador()
            FilaSegmentos("Calidad al descargar", calidades, descargaQ) { descargaQ = it; setDownloadQuality(context, it) }
            Separador()
            FilaInterruptor("FLAC de Tidal", activo = tidal) { tidal = it; setAudioProviderEnabled(context, AudioProviderOrderItem.TIDAL.id, it) }
            Separador()
            FilaInterruptor("FLAC de Qobuz", activo = qobuz) { qobuz = it; setAudioProviderEnabled(context, AudioProviderOrderItem.QOBUZ.id, it) }
            Separador()
            FilaInterruptor("FLAC de la comunidad", "SpotiFLAC", flac) { flac = it; setAudioProviderEnabled(context, AudioProviderOrderItem.SPOTIFLAC.id, it) }
            Separador()
            FilaAccion("Ecualizador", if (eq.activo) eq.preset else "Apagado", "Abrir") { navController.navigate(Routes.Ecualizador.route) }
            Separador()
            FilaInterruptor("Normalizar volumen", activo = eq.normalizar) { eq = eq.copy(normalizar = it); Ecualizador.guardar(context, eq) }
            Separador()
            Fila("Fundido entre canciones", if (fundido <= 0f) "No" else "${(fundido / 1000).toInt()} s")
            Slider(
                value = fundido, onValueChange = { fundido = it },
                onValueChangeFinished = { setCrossfadeMs(context, fundido.toInt()) },
                valueRange = 0f..CROSSFADE_MAX_MS.toFloat(), steps = CROSSFADE_MAX_MS / 1000 - 1, colors = deslizador,
            )
        }

        Desplegable(
            "Reproducción", listOfNotNull(if (alAbrir) "Seguir al abrir" else null, if (videosSiFalta) "vídeos si falta" else null).joinToString(" · ").ifBlank { "Lo básico" },
            Icons.Filled.PlayArrow, abierto == "repro", { tocar("repro") },
        ) {
            FilaInterruptor("Seguir sonando al abrir", activo = alAbrir) { alAbrir = it; setAutoPlayEnabled(context, it) }
            Separador()
            FilaInterruptor("Usar vídeos si no está la canción", activo = videosSiFalta) { videosSiFalta = it; setVideoFallbackEnabled(context, it) }
            Separador()
            Fila("Temporizador para dormir", "En el reproductor, botón de la luna")
        }

        Desplegable(
            "Aspecto", "${Appearance.accents.firstOrNull { it.id == Appearance.accentId }?.label ?: "Color"} · fondo ${Appearance.backgrounds.firstOrNull { it.id == Appearance.backgroundId }?.label ?: ""}",
            Icons.Filled.Palette, abierto == "aspecto", { tocar("aspecto") },
        ) {
            Text("Color", color = Tinta.Suave, fontSize = 13.sp, modifier = Modifier.padding(top = 10.dp, bottom = 8.dp))
            Row(Modifier.padding(bottom = 10.dp), horizontalArrangement = Arrangement.spacedBy(10.dp)) {
                Appearance.accents.filter { it.id != "original" }.take(8).forEach { c ->
                    val si = c.id == Appearance.accentId
                    androidx.compose.foundation.layout.Box(
                        Modifier.size(28.dp).clip(CircleShape).background(c.value)
                            .then(if (si) Modifier.border(2.dp, Color.White, CircleShape) else Modifier)
                            .clickable { Appearance.setAccent(c.id) },
                    )
                }
            }
            Separador()
            FilaSegmentos("Fondo", listOf("neo" to "Neo", "negro" to "Negro puro", "grafito" to "Grafito"), Appearance.backgroundId) { Appearance.setBackground(it) }
            Separador()
            FilaSegmentos("Esquinas", listOf("rectas" to "Rectas", "suaves" to "Suaves", "redondas" to "Redondas"), Appearance.cornersId) { Appearance.setCorners(it) }
            Separador()
            FilaSegmentos("Tipo de letra", listOf("neo" to "Neo", "sistema" to "Sistema"), Appearance.fontId) { Appearance.setFont(it) }
            Separador()
            Fila("Tamaño del texto", "${(Appearance.textScale * 100).toInt()} %")
            Slider(
                value = Appearance.textScale, onValueChange = { Appearance.setTextScale(it) },
                valueRange = 0.85f..1.3f, colors = deslizador,
            )
            Separador()
            FilaInterruptor("Vídeo de fondo si la canción tiene", activo = videoFondo) { videoFondo = it; setVideoBackgroundEnabled(context, it) }
            Separador()
            FilaAccion("Más opciones", "Barra, reproductor, vinilo…", "Abrir") { navController.navigate(Routes.Appearance.route) }
        }

        Desplegable(
            "Inicio", "${atajos.size} accesos rápidos${if (verAlarma) " · próxima alarma" else ""}",
            Icons.Filled.Home, abierto == "inicio", { tocar("inicio") },
        ) {
            Text("Accesos rápidos", color = Tinta.Suave, fontSize = 13.sp, modifier = Modifier.padding(top = 10.dp, bottom = 8.dp))
            Row(Modifier.padding(bottom = 10.dp), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                listOf("favoritas" to "Favoritas", "carpeta" to "Carpeta", "descargas" to "Descargas", "recientes" to "Recientes").forEach { (id, txt) ->
                    Chip(txt, id in atajos) {
                        atajos = if (id in atajos) atajos - id else atajos + id
                        setHomeShortcuts(context, atajos)
                    }
                }
            }
            Separador()
            FilaInterruptor("Mostrar la próxima alarma", activo = verAlarma) { verAlarma = it; setHomeAlarmShown(context, it) }
            Separador()
            FilaInterruptor("Saludo", activo = verSaludo) { verSaludo = it; setGreetingShown(context, it) }
        }

        Desplegable(
            "Despertador", "Posponer ${alarmaOp.posponerMin} min · volumen ${alarmaOp.volumenMax} %",
            Icons.Filled.Alarm, abierto == "alarma", { tocar("alarma") },
        ) {
            FilaSegmentos("Posponer", listOf(5 to "5 min", 10 to "10 min", 15 to "15 min"), alarmaOp.posponerMin) { opAlarma(alarmaOp.copy(posponerMin = it)) }
            Separador()
            FilaSegmentos("Subir el volumen en", listOf(0 to "Ya", 30 to "30 s", 60 to "1 min", 120 to "2 min"), alarmaOp.subidaSeg) { opAlarma(alarmaOp.copy(subidaSeg = it)) }
            Separador()
            Fila("Volumen máximo", "${alarmaOp.volumenMax} %")
            Slider(
                value = alarmaOp.volumenMax.toFloat(), valueRange = 20f..100f, colors = deslizador,
                onValueChange = { opAlarma(alarmaOp.copy(volumenMax = it.toInt())) },
            )
            Separador()
            FilaInterruptor("Apagarse sola a los 20 min", activo = alarmaOp.apagarSola) { opAlarma(alarmaOp.copy(apagarSola = it)) }
        }

        Desplegable(
            "Almacenamiento", carpeta?.let { "Mi carpeta: $it" } ?: "Elige tu carpeta de música",
            Icons.Filled.Folder, abierto == "almacen", { tocar("almacen") },
        ) {
            FilaAccion(
                "Mi carpeta", carpeta?.let { "$it · ${getLocalSongs(context).size} canciones" } ?: "La alarma suena desde aquí",
                if (carpeta == null) "Elegir" else "Cambiar",
            ) { elegirCarpeta.launch(null) }
            Separador()
            FilaAccion("Exportar descargas", "Copia tus canciones a Música/spotui", "Exportar") {
                ocupado = "Copiando canciones…"
                scope.launch {
                    val (n, destino) = withContext(Dispatchers.IO) { exportDownloads(context) }
                    ocupado = null
                    aviso(if (n > 0) "$n canciones exportadas a $destino" else destino)
                }
            }
            Separador()
            FilaAccion("Copia de seguridad", "Listas y ajustes", "Hacer") {
                if (BackupPref.getDirectoryUri(context).isNullOrBlank()) carpetaCopias.launch(null)
                else scope.launch { aviso(BackupHelper.performManualBackup(context).second) }
            }
            Separador()
            FilaAccion("Restaurar copia", null, "Abrir") { restaurar.launch(arrayOf("application/json", "*/*")) }
            Separador()
            FilaAccion("Vaciar caché de audio", "Si algo no suena bien", "Vaciar") {
                scope.launch(Dispatchers.IO) { SongPlayer.clearCaches(context) }
                aviso("Caché vaciada")
            }
        }

        Desplegable(
            "Sistema", if (bateriaLibre) "Todo listo" else "Batería: arréglalo para la alarma",
            Icons.Filled.PhoneAndroid, abierto == "sistema", { tocar("sistema") },
        ) {
            FilaAccion(
                "Que Android no la cierre", if (bateriaLibre) "Listo" else "Necesario para la alarma",
                if (bateriaLibre) "Ver" else "Arreglar",
            ) { bateria.launch(BatteryOptimizationHelper.buildAppSettingsIntent(context)) }
            Separador()
            FilaAccion("Abrir enlaces de Spotify", null, "Ver") {
                if (DefaultLinkHelper.isAppDefaultLinkHandler(context)) DefaultLinkHelper.openSpotuiDefaultSettings(context)
                else guiaEnlaces = true
            }
        }
        Text(
            "Spotin ${com.music.spotui.BuildConfig.VERSION_NAME}", color = Tinta.Suave, fontSize = 12.sp,
            modifier = Modifier.padding(20.dp),
        )
        EspacioFinal()
    }

    if (guiaEnlaces) DefaultAppPrompt(forceShow = true, onDismiss = { guiaEnlaces = false })
}
