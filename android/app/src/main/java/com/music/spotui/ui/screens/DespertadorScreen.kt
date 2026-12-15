package com.music.spotui.ui.screens

import android.app.TimePickerDialog
import android.content.Intent
import androidx.activity.compose.BackHandler
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.foundation.verticalScroll
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.filled.Add
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.OutlinedTextFieldDefaults
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableIntStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.input.ImeAction
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.music.spotui.alarm.AlarmActivity
import com.music.spotui.alarm.ClockActivity
import com.music.spotui.alarm.Despertador
import com.music.spotui.data.preferences.getLocalSongs
import com.music.spotui.ui.kit.Boton
import com.music.spotui.ui.kit.Cabecera
import com.music.spotui.ui.kit.Interruptor
import com.music.spotui.ui.kit.Segmentos
import com.music.spotui.ui.kit.Tinta
import com.music.spotui.ui.theme.AppBackground
import com.music.spotui.ui.theme.AppPalette
import com.music.spotui.ui.theme.AppTitleFont
import com.music.spotui.ui.theme.corner
import java.util.Calendar

private val DIAS = listOf(
    Calendar.MONDAY to "L", Calendar.TUESDAY to "M", Calendar.WEDNESDAY to "X", Calendar.THURSDAY to "J",
    Calendar.FRIDAY to "V", Calendar.SATURDAY to "S", Calendar.SUNDAY to "D",
)

/** "Lun a vie", "Sáb y dom", "Solo una vez"… */
private fun diasTexto(dias: Set<Int>): String = when {
    dias.isEmpty() -> "Solo una vez"
    dias.size == 7 -> "Todos los días"
    dias == setOf(2, 3, 4, 5, 6) -> "Lun a vie"
    dias == setOf(1, 7) -> "Sáb y dom"
    else -> DIAS.filter { it.first in dias }.joinToString(" ") { it.second }
}

private fun queSuena(a: Despertador.Alarma): String = when (a.modo) {
    Despertador.Modo.CANCION -> a.song.ifBlank { "Una canción" }
    Despertador.Modo.LISTA -> a.listaNombre.ifBlank { "Una lista" }
    else -> "Mi carpeta al azar"
}

/** The Despertador tab: the list of alarms, a + to add one, and "Modo mesa" at the bottom. */
@Composable
fun DespertadorScreen() {
    val context = LocalContext.current
    var version by remember { mutableIntStateOf(0) }
    val alarmas = remember(version) { Despertador.alarmas(context) }
    var editando by remember { mutableStateOf<Despertador.Alarma?>(null) }

    editando?.let { a ->
        EditarAlarma(
            inicial = a,
            nueva = alarmas.none { it.id == a.id },
            onGuardar = { Despertador.guardar(context, it); editando = null; version++ },
            onBorrar = { Despertador.borrar(context, a.id); editando = null; version++ },
            onCerrar = { editando = null },
        )
        return
    }

    val proxima = remember(version) { Despertador.nextText(context) }
    val falta = remember(version) { Despertador.faltaText(context) }

    Box(Modifier.fillMaxSize().background(AppBackground)) {
        Column(Modifier.fillMaxSize().verticalScroll(rememberScrollState())) {
            Cabecera("Despertador") {
                IconButton(onClick = { editando = Despertador.nueva(context) }) {
                    Icon(Icons.Filled.Add, "Nueva alarma", tint = Tinta.Texto)
                }
            }
            Text(
                if (proxima != null) "La próxima suena a las $proxima · $falta" else "No hay ninguna alarma encendida",
                color = if (proxima != null) AppPalette else Tinta.Suave, fontSize = 14.sp,
                modifier = Modifier.padding(horizontal = 20.dp, vertical = 4.dp),
            )
            alarmas.forEach { a ->
                Row(
                    Modifier.padding(horizontal = 16.dp, vertical = 6.dp).fillMaxWidth()
                        .clip(RoundedCornerShape(corner(20))).background(Tinta.Tarjeta)
                        .border(1.dp, if (a.enabled) AppPalette.copy(alpha = 0.3f) else Tinta.Linea, RoundedCornerShape(corner(20)))
                        .clickable { editando = a }
                        .padding(horizontal = 16.dp, vertical = 14.dp),
                    verticalAlignment = Alignment.CenterVertically,
                ) {
                    Column(Modifier.weight(1f)) {
                        Text(
                            a.hora, color = if (a.enabled) Tinta.Texto else Tinta.Suave, fontFamily = AppTitleFont,
                            fontSize = 44.sp, fontWeight = FontWeight.Light,
                        )
                        Text(
                            listOf(a.nombre, diasTexto(a.days), queSuena(a)).filter { it.isNotBlank() }.joinToString(" · "),
                            color = Tinta.Suave, fontSize = 13.sp,
                        )
                    }
                    Interruptor(a.enabled) { Despertador.guardar(context, a.copy(enabled = it)); version++ }
                }
            }
            if (alarmas.isEmpty()) {
                Boton("Poner una alarma", Modifier.padding(16.dp).fillMaxWidth()) { editando = Despertador.nueva(context) }
            }
            Boton("Probar alarma", Modifier.padding(16.dp).fillMaxWidth(), relleno = false) {
                context.startActivity(Intent(context, AlarmActivity::class.java).addFlags(Intent.FLAG_ACTIVITY_NEW_TASK))
            }
            Spacer(Modifier.height(96.dp))
        }
        // "Modo mesa" stays at the bottom, always at hand, just above the tab bar.
        Boton(
            "Modo mesa",
            Modifier.align(Alignment.BottomCenter).padding(start = 20.dp, end = 20.dp, bottom = 16.dp).fillMaxWidth().height(56.dp),
        ) { context.startActivity(Intent(context, ClockActivity::class.java).addFlags(Intent.FLAG_ACTIVITY_NEW_TASK)) }
    }
}

/** Editing one alarm: time, days, what plays, a name. */
@Composable
private fun EditarAlarma(
    inicial: Despertador.Alarma,
    nueva: Boolean,
    onGuardar: (Despertador.Alarma) -> Unit,
    onBorrar: () -> Unit,
    onCerrar: () -> Unit,
) {
    BackHandler(onBack = onCerrar)
    val context = LocalContext.current
    var a by remember { mutableStateOf(inicial.copy(enabled = true)) }
    val enCarpeta = remember { getLocalSongs(context).size }
    val campo = OutlinedTextFieldDefaults.colors(
        focusedTextColor = Tinta.Texto, unfocusedTextColor = Tinta.Texto,
        focusedBorderColor = AppPalette, unfocusedBorderColor = Tinta.Tarjeta2, cursorColor = AppPalette,
    )

    Column(Modifier.fillMaxSize().background(AppBackground).verticalScroll(rememberScrollState())) {
        Cabecera(if (nueva) "Nueva alarma" else "Alarma", onAtras = onCerrar) {
            if (!nueva) TextButton(onClick = onBorrar) { Text("Borrar", color = Color(0xFFFF7A7A), fontWeight = FontWeight.SemiBold) }
        }
        Text(
            a.hora, color = Tinta.Texto, fontFamily = AppTitleFont, fontSize = 88.sp, fontWeight = FontWeight.Light,
            modifier = Modifier.align(Alignment.CenterHorizontally)
                .clip(RoundedCornerShape(corner(18))).background(Tinta.Tarjeta)
                .clickable { TimePickerDialog(context, { _, h, m -> a = a.copy(hour = h, minute = m) }, a.hour, a.minute, true).show() }
                .padding(horizontal = 20.dp, vertical = 4.dp),
        )
        Text("Toca la hora para cambiarla", color = Tinta.Suave, fontSize = 12.sp, modifier = Modifier.align(Alignment.CenterHorizontally).padding(top = 6.dp))
        Row(Modifier.fillMaxWidth().padding(16.dp), horizontalArrangement = Arrangement.SpaceBetween) {
            DIAS.forEach { (dia, letra) ->
                val si = dia in a.days
                Box(
                    Modifier.size(40.dp).clip(RoundedCornerShape(20.dp)).background(if (si) AppPalette else Tinta.Tarjeta2)
                        .clickable { a = a.copy(days = if (si) a.days - dia else a.days + dia) },
                    contentAlignment = Alignment.Center,
                ) { Text(letra, color = if (si) Color(0xFF04140A) else Tinta.Texto, fontWeight = FontWeight.SemiBold, fontSize = 13.sp) }
            }
        }
        Text(diasTexto(a.days), color = Tinta.Suave, fontSize = 13.sp, modifier = Modifier.padding(horizontal = 20.dp))

        Column(
            Modifier.padding(16.dp).fillMaxWidth().clip(RoundedCornerShape(corner(18))).background(Tinta.Tarjeta).padding(14.dp),
            verticalArrangement = Arrangement.spacedBy(10.dp),
        ) {
            Text("Qué suena", color = Tinta.Texto, fontFamily = AppTitleFont, fontSize = 16.sp, fontWeight = FontWeight.SemiBold)
            Segmentos(
                listOf(Despertador.Modo.CARPETA to "Mi carpeta", Despertador.Modo.LISTA to "Una lista", Despertador.Modo.CANCION to "Una canción"),
                a.modo, { a = a.copy(modo = it) },
            )
            when (a.modo) {
                Despertador.Modo.CANCION -> OutlinedTextField(
                    value = a.song, onValueChange = { a = a.copy(song = it) },
                    placeholder = { Text("Canción o artista", color = Tinta.Suave) }, singleLine = true,
                    keyboardOptions = KeyboardOptions(imeAction = ImeAction.Done), colors = campo, modifier = Modifier.fillMaxWidth(),
                )
                Despertador.Modo.LISTA -> Text(
                    if (a.listaNombre.isNotBlank()) "Lista: ${a.listaNombre}"
                    else "Abre una lista y pulsa el botón del despertador para elegirla",
                    color = Tinta.Suave, fontSize = 13.sp,
                )
                else -> Text(
                    if (enCarpeta > 0) "Al azar entre tus $enCarpeta canciones · suena sin internet"
                    else "Elige tu carpeta en Ajustes › Almacenamiento",
                    color = Tinta.Suave, fontSize = 13.sp,
                )
            }
        }
        OutlinedTextField(
            value = a.nombre, onValueChange = { a = a.copy(nombre = it) },
            label = { Text("Nombre (por ejemplo, Insti)", color = Tinta.Suave) }, singleLine = true, colors = campo,
            modifier = Modifier.padding(horizontal = 16.dp).fillMaxWidth(),
        )
        Boton("Guardar", Modifier.padding(16.dp).fillMaxWidth()) { onGuardar(a) }
        Spacer(Modifier.height(24.dp))
    }
}
