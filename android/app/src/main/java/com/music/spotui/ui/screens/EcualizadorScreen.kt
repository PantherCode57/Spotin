package com.music.spotui.ui.screens

import androidx.compose.foundation.background
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.layout.wrapContentSize
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.Slider
import androidx.compose.material3.SliderDefaults
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.layout.layout
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.unit.Constraints
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import androidx.navigation.NavController
import com.music.spotui.audio.Ecualizador
import com.music.spotui.ui.kit.Cabecera
import com.music.spotui.ui.kit.Chip
import com.music.spotui.ui.kit.FilaInterruptor
import com.music.spotui.ui.kit.Grupo
import com.music.spotui.ui.kit.Interruptor
import com.music.spotui.ui.kit.Tinta
import com.music.spotui.ui.theme.AppBackground
import com.music.spotui.ui.theme.AppPalette
import com.music.spotui.ui.theme.corner

/** Ecualizador: presets, five bands, bass boost, surround and volume levelling. */
@Composable
fun EcualizadorScreen(navController: NavController) {
    val context = LocalContext.current
    var a by remember { mutableStateOf(Ecualizador.cargar(context)) }
    fun cambiar(n: Ecualizador.Ajustes) { a = n; Ecualizador.guardar(context, n) }
    val slider = SliderDefaults.colors(thumbColor = AppPalette, activeTrackColor = AppPalette, inactiveTrackColor = Tinta.Tarjeta2)

    Column(Modifier.fillMaxSize().background(AppBackground).verticalScroll(rememberScrollState())) {
        Cabecera("Ecualizador", onAtras = { navController.popBackStack() }) {
            Interruptor(a.activo) { cambiar(a.copy(activo = it)) }
        }
        Row(Modifier.horizontalScroll(rememberScrollState()).padding(horizontal = 16.dp, vertical = 8.dp), horizontalArrangement = Arrangement.spacedBy(8.dp)) {
            (Ecualizador.PRESETS.keys + Ecualizador.MIO).forEach { p ->
                Chip(p, a.activo && a.preset == p) {
                    cambiar(a.copy(activo = true, preset = p, bandas = Ecualizador.PRESETS[p] ?: a.bandas))
                }
            }
        }
        // Five vertical sliders, -12 to +12 dB. Moving one switches to "Mío".
        Row(
            Modifier.padding(16.dp).fillMaxWidth().clip(RoundedCornerShape(corner(20))).background(Tinta.Tarjeta).padding(vertical = 16.dp),
            horizontalArrangement = Arrangement.SpaceEvenly,
        ) {
            Ecualizador.BANDAS.forEachIndexed { i, nombre ->
                Column(horizontalAlignment = Alignment.CenterHorizontally) {
                    val db = a.bandas[i]
                    Text(if (db > 0) "+$db" else "$db", color = Tinta.Texto, fontSize = 13.sp)
                    Box(Modifier.width(48.dp).height(220.dp), contentAlignment = Alignment.Center) {
                        Slider(
                            value = db.toFloat(), valueRange = -12f..12f, steps = 23, colors = slider,
                            onValueChange = { v ->
                                cambiar(a.copy(activo = true, preset = Ecualizador.MIO, bandas = a.bandas.toMutableList().also { it[i] = v.toInt() }))
                            },
                            modifier = Modifier.vertical().width(220.dp),
                        )
                    }
                    Text(nombre, color = Tinta.Suave, fontSize = 11.sp)
                }
            }
        }
        Grupo(null) {
            Text("Refuerzo de graves · ${a.graves} %", color = Tinta.Texto, fontSize = 15.sp, modifier = Modifier.padding(top = 12.dp))
            Slider(value = a.graves.toFloat(), valueRange = 0f..100f, colors = slider, onValueChange = { cambiar(a.copy(graves = it.toInt())) })
            Text("Sonido envolvente · ${a.envolvente} %", color = Tinta.Texto, fontSize = 15.sp)
            Slider(value = a.envolvente.toFloat(), valueRange = 0f..100f, colors = slider, onValueChange = { cambiar(a.copy(envolvente = it.toInt())) })
            FilaInterruptor("Normalizar volumen", "Que todas las canciones suenen parecido de fuerte", a.normalizar) { cambiar(a.copy(normalizar = it)) }
        }
        Text(
            "También lo tienes como widget: mantén pulsada la pantalla de inicio › Widgets › Spotin.",
            color = Tinta.Suave, fontSize = 12.sp, modifier = Modifier.padding(20.dp),
        )
    }
}

/** Turns a horizontal Slider into a vertical one (bottom = low). */
private fun Modifier.vertical() = graphicsLayer { rotationZ = 270f }.layout { measurable, constraints ->
    val placeable = measurable.measure(Constraints(minWidth = constraints.minHeight, maxWidth = constraints.maxHeight, minHeight = constraints.minWidth, maxHeight = constraints.maxWidth))
    layout(placeable.height, placeable.width) { placeable.place(-placeable.width / 2 + placeable.height / 2, -placeable.height / 2 + placeable.width / 2) }
}.wrapContentSize()
