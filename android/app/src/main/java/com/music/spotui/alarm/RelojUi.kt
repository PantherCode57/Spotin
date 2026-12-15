package com.music.spotui.alarm

import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.filled.Alarm
import androidx.compose.material.icons.filled.MusicNote
import androidx.compose.material.icons.filled.Pause
import androidx.compose.material.icons.filled.PlayArrow
import androidx.compose.material.icons.filled.PowerSettingsNew
import androidx.compose.material.icons.filled.SkipNext
import androidx.compose.material.icons.filled.SkipPrevious
import androidx.compose.material.icons.filled.Snooze
import androidx.compose.material.icons.automirrored.filled.VolumeUp
import androidx.compose.material3.Button
import androidx.compose.material3.ButtonDefaults
import androidx.compose.material3.Icon
import androidx.compose.material3.OutlinedButton
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.layout.ContentScale
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.bumptech.glide.integration.compose.ExperimentalGlideComposeApi
import com.bumptech.glide.integration.compose.GlideImage
import com.music.spotui.ui.theme.InterVariable
import com.music.spotui.ui.theme.SpaceGrotesk
import kotlinx.coroutines.delay
import java.text.SimpleDateFormat
import java.util.Date
import java.util.Locale

/** Paleta Spotin Neo (la misma del rediseño). */
object Neo {
    val Fondo = Color(0xFF08090C)
    val Superficie = Color(0xFF111318)
    val Superficie2 = Color(0xFF181B22)
    val Linea = Color(0x12FFFFFF)
    val Texto = Color(0xFFF2F4F7)
    val Suave = Color(0xFF8C94A3)
    val Tenue = Color(0xFF5A6170)
    val Verde = Color(0xFF1ED760)
    val TintaVerde = Color(0xFF04140A)
}

/** Hora actual que se actualiza cada segundo. */
@Composable
fun rememberAhora(): Long {
    var ahora by remember { mutableStateOf(System.currentTimeMillis()) }
    LaunchedEffect(Unit) {
        while (true) {
            ahora = System.currentTimeMillis()
            delay(1000L - (ahora % 1000L))
        }
    }
    return ahora
}

private val esES = Locale("es", "ES")
private fun hora(ms: Long) = SimpleDateFormat("HH:mm", esES).format(Date(ms))
private fun fecha(ms: Long) =
    SimpleDateFormat("EEEE, d 'de' MMMM", esES).format(Date(ms)).replaceFirstChar { it.uppercase() }

/** Modo mesa: negro, hora enorme y apagada. Sirve tumbado y de pie. */
@Composable
fun PantallaNoche(proximaAlarma: String?, cancionesCarpeta: Int, onSalir: () -> Unit) {
    val ahora = rememberAhora()
    BoxWithConstraints(Modifier.fillMaxSize().background(Color.Black)) {
        val tumbado = maxWidth > maxHeight
        val tamHora = if (tumbado) (maxHeight.value * 0.48f).coerceIn(90f, 260f) else (maxWidth.value * 0.27f).coerceIn(72f, 160f)
        Row(
            Modifier.fillMaxWidth().align(Alignment.TopCenter).padding(horizontal = 32.dp, vertical = 22.dp),
            verticalAlignment = Alignment.CenterVertically,
        ) {
            Icon(Icons.Filled.Alarm, null, tint = Neo.Verde, modifier = Modifier.size(18.dp))
            Spacer(Modifier.width(8.dp))
            Text(
                if (proximaAlarma != null) "Alarma $proximaAlarma" else "Sin alarma",
                color = Neo.Suave, fontSize = 15.sp, fontFamily = InterVariable,
            )
        }
        Column(Modifier.align(Alignment.Center), horizontalAlignment = Alignment.CenterHorizontally) {
            Text(fecha(ahora), color = Color(0xFF7A8190), fontSize = 20.sp, fontFamily = InterVariable)
            Text(
                hora(ahora),
                color = Color(0xFFC9CED8),
                fontSize = tamHora.sp,
                fontWeight = FontWeight.Light,
                fontFamily = SpaceGrotesk,
                letterSpacing = (-0.04 * tamHora).sp,
                lineHeight = tamHora.sp,
            )
        }
        Row(
            Modifier.fillMaxWidth().align(Alignment.BottomCenter).padding(horizontal = 32.dp, vertical = 20.dp),
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.SpaceBetween,
        ) {
            Row(verticalAlignment = Alignment.CenterVertically) {
                Icon(Icons.Filled.MusicNote, null, tint = Neo.Tenue, modifier = Modifier.size(16.dp))
                Spacer(Modifier.width(6.dp))
                Text(
                    if (cancionesCarpeta > 0) "Mi carpeta · $cancionesCarpeta canciones" else "Sin carpeta de música",
                    color = Neo.Tenue, fontSize = 14.sp, fontFamily = InterVariable,
                )
            }
            Text(
                "Salir", color = Neo.Tenue, fontSize = 14.sp, fontFamily = InterVariable,
                modifier = Modifier.clip(RoundedCornerShape(8.dp)).clickable(onClick = onSalir).padding(10.dp),
            )
        }
    }
}

/** Lo que muestra la pantalla de la alarma sobre la canción. */
data class CancionAlarma(
    val titulo: String = "Buenos días",
    val artista: String = "Preparando tu música…",
    val portada: String = "",
    val sonando: Boolean = false,
    val progreso: Float = 0f,
    val origen: String = "Mi carpeta",
)

/** Alarma sonando: hora + canción al estilo Spotin + Apagar / 5 minutos más. Tumbado y de pie. */
@Composable
fun PantallaAlarma(
    cancion: CancionAlarma,
    onApagar: () -> Unit,
    onPosponer: () -> Unit,
    posponerMin: Int = 5,
    onAnterior: () -> Unit,
    onPausa: () -> Unit,
    onSiguiente: () -> Unit,
) {
    val ahora = rememberAhora()
    BoxWithConstraints(
        Modifier.fillMaxSize().background(
            Brush.radialGradient(
                listOf(Color(0xFF0F3550), Neo.Fondo),
                radius = 1400f,
            )
        )
    ) {
        val tumbado = maxWidth > maxHeight
        val altoMax = maxHeight
        val anchoMax = maxWidth
        Column(
            Modifier.fillMaxSize().padding(horizontal = if (tumbado) 28.dp else 20.dp, vertical = 20.dp),
            verticalArrangement = Arrangement.spacedBy(16.dp),
        ) {
            if (tumbado) {
                Row(Modifier.weight(1f).fillMaxWidth(), verticalAlignment = Alignment.CenterVertically,
                    horizontalArrangement = Arrangement.spacedBy(24.dp)) {
                    BloqueHora(ahora, Modifier.weight(1f), grande = (altoMax.value * 0.28f).coerceIn(72f, 140f))
                    TarjetaCancion(cancion, onAnterior, onPausa, onSiguiente, Modifier.weight(1f))
                }
            } else {
                Column(Modifier.weight(1f).fillMaxWidth(), verticalArrangement = Arrangement.SpaceEvenly) {
                    BloqueHora(ahora, Modifier.fillMaxWidth(), grande = (anchoMax.value * 0.24f).coerceIn(64f, 120f))
                    TarjetaCancion(cancion, onAnterior, onPausa, onSiguiente, Modifier.fillMaxWidth())
                }
            }
            Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.spacedBy(14.dp)) {
                Button(
                    onClick = onApagar,
                    shape = RoundedCornerShape(30.dp),
                    colors = ButtonDefaults.buttonColors(containerColor = Neo.Verde, contentColor = Neo.TintaVerde),
                    modifier = Modifier.weight(1.5f).height(60.dp),
                ) {
                    Icon(Icons.Filled.PowerSettingsNew, null, modifier = Modifier.size(22.dp))
                    Spacer(Modifier.width(8.dp))
                    Text("Apagar", fontSize = 20.sp, fontWeight = FontWeight.Bold, fontFamily = InterVariable)
                }
                OutlinedButton(
                    onClick = onPosponer,
                    shape = RoundedCornerShape(30.dp),
                    border = BorderStroke(1.5.dp, Color(0xFF5A6170)),
                    colors = ButtonDefaults.outlinedButtonColors(containerColor = Color(0x99111318), contentColor = Neo.Texto),
                    modifier = Modifier.weight(1f).height(60.dp),
                ) {
                    Icon(Icons.Filled.Snooze, null, modifier = Modifier.size(20.dp))
                    Spacer(Modifier.width(8.dp))
                    Text("$posponerMin minutos más", fontSize = 17.sp, fontWeight = FontWeight.SemiBold, fontFamily = InterVariable,
                        maxLines = 1, overflow = TextOverflow.Ellipsis)
                }
            }
        }
    }
}

@Composable
private fun BloqueHora(ahora: Long, modifier: Modifier, grande: Float) {
    Column(modifier.padding(start = 6.dp), verticalArrangement = Arrangement.spacedBy(4.dp)) {
        Text(fecha(ahora), color = Neo.Suave, fontSize = 18.sp, fontFamily = InterVariable)
        Text(
            hora(ahora), color = Neo.Texto, fontSize = grande.sp, lineHeight = grande.sp,
            fontWeight = FontWeight.Light, fontFamily = SpaceGrotesk, letterSpacing = (-0.04 * grande).sp,
        )
        Text("¡Buenos días!", color = Neo.Texto, fontSize = 22.sp, fontWeight = FontWeight.SemiBold, fontFamily = SpaceGrotesk)
        Row(verticalAlignment = Alignment.CenterVertically) {
            Icon(Icons.AutoMirrored.Filled.VolumeUp, null, tint = Neo.Verde, modifier = Modifier.size(16.dp))
            Spacer(Modifier.width(6.dp))
            Text("Volumen subiendo poco a poco", color = Neo.Verde, fontSize = 14.sp, fontFamily = InterVariable)
        }
    }
}

@OptIn(ExperimentalGlideComposeApi::class)
@Composable
private fun TarjetaCancion(
    c: CancionAlarma,
    onAnterior: () -> Unit,
    onPausa: () -> Unit,
    onSiguiente: () -> Unit,
    modifier: Modifier,
) {
    Column(
        modifier
            .clip(RoundedCornerShape(20.dp))
            .background(Color(0xD9111318))
            .border(1.dp, Neo.Linea, RoundedCornerShape(20.dp))
            .padding(18.dp),
        verticalArrangement = Arrangement.spacedBy(14.dp),
    ) {
        Row(verticalAlignment = Alignment.CenterVertically, horizontalArrangement = Arrangement.spacedBy(14.dp)) {
            Box(
                Modifier.size(96.dp).clip(RoundedCornerShape(14.dp))
                    .background(Brush.linearGradient(listOf(Color(0xFF2BD9FE), Color(0xFF1B3A8A)))),
                contentAlignment = Alignment.Center,
            ) {
                if (c.portada.isNotBlank()) {
                    GlideImage(model = c.portada, contentDescription = null, contentScale = ContentScale.Crop,
                        modifier = Modifier.fillMaxSize())
                } else {
                    Icon(Icons.Filled.MusicNote, null, tint = Color.White.copy(alpha = 0.85f), modifier = Modifier.size(40.dp))
                }
            }
            Column(verticalArrangement = Arrangement.spacedBy(2.dp)) {
                Text("Sonando · ${c.origen}", color = Neo.Verde, fontSize = 13.sp, fontWeight = FontWeight.SemiBold, fontFamily = InterVariable)
                Text(c.titulo, color = Neo.Texto, fontSize = 22.sp, fontWeight = FontWeight.SemiBold, fontFamily = SpaceGrotesk,
                    maxLines = 2, overflow = TextOverflow.Ellipsis, lineHeight = 26.sp)
                Text(c.artista, color = Neo.Suave, fontSize = 15.sp, fontFamily = InterVariable, maxLines = 1, overflow = TextOverflow.Ellipsis)
            }
        }
        Box(Modifier.fillMaxWidth().height(4.dp).clip(CircleShape).background(Color(0x2EFFFFFF))) {
            Box(Modifier.fillMaxWidth(c.progreso.coerceIn(0f, 1f)).height(4.dp).clip(CircleShape).background(Neo.Texto))
        }
        Row(Modifier.fillMaxWidth(), horizontalArrangement = Arrangement.SpaceEvenly, verticalAlignment = Alignment.CenterVertically) {
            BotonIcono(Icons.Filled.SkipPrevious, "Anterior", onAnterior)
            Box(
                Modifier.size(56.dp).clip(CircleShape).background(Neo.Texto).clickable(onClick = onPausa),
                contentAlignment = Alignment.Center,
            ) {
                Icon(if (c.sonando) Icons.Filled.Pause else Icons.Filled.PlayArrow,
                    if (c.sonando) "Pausa" else "Reproducir", tint = Neo.Fondo, modifier = Modifier.size(30.dp))
            }
            BotonIcono(Icons.Filled.SkipNext, "Siguiente", onSiguiente)
        }
    }
}

@Composable
private fun BotonIcono(icono: ImageVector, descripcion: String, onClick: () -> Unit) {
    Box(Modifier.size(48.dp).clip(CircleShape).clickable(onClick = onClick), contentAlignment = Alignment.Center) {
        Icon(icono, descripcion, tint = Neo.Texto, modifier = Modifier.size(30.dp))
    }
}
