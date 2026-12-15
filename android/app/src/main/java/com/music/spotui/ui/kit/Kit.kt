package com.music.spotui.ui.kit

import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.RowScope
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.statusBarsPadding
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.automirrored.filled.ArrowBack
import androidx.compose.material.icons.filled.KeyboardArrowUp
import androidx.compose.material.icons.filled.KeyboardArrowDown
import androidx.compose.material3.HorizontalDivider
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.Switch
import androidx.compose.material3.SwitchDefaults
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.music.spotui.ui.theme.AppPalette
import com.music.spotui.ui.theme.AppTitleFont
import com.music.spotui.ui.theme.corner

/** Spotin's few shared colours, so every screen draws the same surfaces and text. */
object Tinta {
    // Solid colours only: nothing behind shows through, and text stays easy to read.
    val Texto = Color(0xFFFFFFFF)
    val Suave = Color(0xFFB6BCC8)
    val Tarjeta = Color(0xFF14171D)
    val Tarjeta2 = Color(0xFF232733)
    val Linea = Color(0xFF232733)
}

/** A screen title, with an optional back arrow and actions on the right. */
@Composable
fun Cabecera(
    titulo: String,
    onAtras: (() -> Unit)? = null,
    acciones: @Composable RowScope.() -> Unit = {},
) {
    Row(
        Modifier.fillMaxWidth().statusBarsPadding().padding(start = if (onAtras == null) 20.dp else 4.dp, end = 8.dp, top = 12.dp, bottom = 8.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        if (onAtras != null) {
            IconButton(onClick = onAtras) {
                Icon(Icons.AutoMirrored.Filled.ArrowBack, "Atrás", tint = Tinta.Texto)
            }
        }
        Text(
            titulo, color = Tinta.Texto, fontFamily = AppTitleFont, fontSize = 26.sp,
            fontWeight = FontWeight.SemiBold, maxLines = 1, overflow = TextOverflow.Ellipsis,
            modifier = Modifier.weight(1f),
        )
        acciones()
    }
}

/** A labelled card that groups rows (Cuenta, Sonido, …). */
@Composable
fun Grupo(etiqueta: String?, contenido: @Composable ColumnScope.() -> Unit) {
    Column(Modifier.fillMaxWidth().padding(horizontal = 16.dp, vertical = 8.dp)) {
        if (etiqueta != null) {
            Text(
                etiqueta.uppercase(), color = Tinta.Suave, fontSize = 12.sp, fontWeight = FontWeight.SemiBold,
                letterSpacing = 1.sp, modifier = Modifier.padding(start = 4.dp, bottom = 6.dp),
            )
        }
        Column(
            Modifier.fillMaxWidth().clip(RoundedCornerShape(corner(16))).background(Tinta.Tarjeta).padding(horizontal = 14.dp),
            content = contenido,
        )
    }
}

/** Thin line between rows inside a [Grupo]. */
@Composable
fun Separador() = HorizontalDivider(color = Tinta.Linea, thickness = 1.dp)

/** One tappable row: title, optional subtitle, and whatever goes on the right. */
@Composable
fun Fila(
    titulo: String,
    subtitulo: String? = null,
    onClick: (() -> Unit)? = null,
    derecha: @Composable RowScope.() -> Unit = {},
) {
    Row(
        Modifier.fillMaxWidth().heightIn(min = 52.dp)
            .then(if (onClick != null) Modifier.clickable(onClick = onClick) else Modifier)
            .padding(vertical = 8.dp),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.spacedBy(10.dp),
    ) {
        Column(Modifier.weight(1f)) {
            Text(titulo, color = Tinta.Texto, fontSize = 15.sp)
            if (subtitulo != null) Text(subtitulo, color = Tinta.Suave, fontSize = 12.sp)
        }
        derecha()
    }
}

/** A row with a coloured action word on the right ("Cambiar", "Exportar"…). */
@Composable
fun FilaAccion(titulo: String, subtitulo: String? = null, accion: String, onClick: () -> Unit) =
    Fila(titulo, subtitulo, onClick) {
        Text(accion, color = AppPalette, fontSize = 14.sp, fontWeight = FontWeight.SemiBold)
    }

/** An on/off switch in Spotin's colours. */
@Composable
fun Interruptor(activo: Boolean, onCambio: (Boolean) -> Unit) =
    Switch(
        checked = activo, onCheckedChange = onCambio,
        colors = SwitchDefaults.colors(
            checkedThumbColor = Color(0xFF04140A), checkedTrackColor = AppPalette,
            uncheckedThumbColor = Tinta.Suave, uncheckedTrackColor = Tinta.Tarjeta2,
            uncheckedBorderColor = Color.Transparent,
        ),
    )

/** A row with an on/off switch. */
@Composable
fun FilaInterruptor(titulo: String, subtitulo: String? = null, activo: Boolean, onCambio: (Boolean) -> Unit) =
    Fila(titulo, subtitulo, { onCambio(!activo) }) { Interruptor(activo, onCambio) }

/**
 * A fold-out group for Ajustes: icon, title and a one-line summary; tap to open it.
 * Only its content is drawn while open, so closed groups cost nothing.
 */
@Composable
fun Desplegable(
    titulo: String,
    resumen: String,
    icono: androidx.compose.ui.graphics.vector.ImageVector,
    abierto: Boolean,
    onTocar: () -> Unit,
    contenido: @Composable ColumnScope.() -> Unit,
) {
    Column(
        Modifier.fillMaxWidth().padding(horizontal = 16.dp, vertical = 5.dp)
            .clip(RoundedCornerShape(corner(18))).background(Tinta.Tarjeta)
            .border(1.dp, Tinta.Linea, RoundedCornerShape(corner(18))),
    ) {
        Row(
            Modifier.fillMaxWidth().heightIn(min = 64.dp).clickable(onClick = onTocar).padding(horizontal = 14.dp, vertical = 10.dp),
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.spacedBy(12.dp),
        ) {
            Box(Modifier.size(36.dp).clip(RoundedCornerShape(12.dp)).background(Color(0xFF1F2430)), contentAlignment = Alignment.Center) {
                Icon(icono, null, tint = AppPalette, modifier = Modifier.size(20.dp))
            }
            Column(Modifier.weight(1f)) {
                Text(titulo, color = Tinta.Texto, fontSize = 16.sp, fontWeight = FontWeight.SemiBold)
                Text(resumen, color = Tinta.Suave, fontSize = 12.sp, maxLines = 1, overflow = TextOverflow.Ellipsis)
            }
            Icon(
                if (abierto) Icons.Filled.KeyboardArrowUp else Icons.Filled.KeyboardArrowDown, null, tint = Tinta.Suave,
            )
        }
        if (abierto) {
            Separador()
            Column(Modifier.fillMaxWidth().padding(horizontal = 14.dp, vertical = 4.dp), content = contenido)
        }
    }
}

/** A labelled segmented control inside a group ("Calidad con Wi-Fi" + options). */
@Composable
fun <T> FilaSegmentos(titulo: String, opciones: List<Pair<T, String>>, elegido: T, onElegir: (T) -> Unit) {
    Column(Modifier.fillMaxWidth().padding(vertical = 10.dp)) {
        Text(titulo, color = Tinta.Suave, fontSize = 13.sp, modifier = Modifier.padding(bottom = 6.dp))
        Segmentos(opciones, elegido, onElegir)
    }
}

/** A segmented control: one of several options, the chosen one filled. */
@Composable
fun <T> Segmentos(opciones: List<Pair<T, String>>, elegido: T, onElegir: (T) -> Unit, modifier: Modifier = Modifier) {
    Row(
        modifier.fillMaxWidth().clip(RoundedCornerShape(corner(12))).background(Color(0xFF08090C)).padding(4.dp),
        horizontalArrangement = Arrangement.spacedBy(4.dp),
    ) {
        opciones.forEach { (valor, texto) ->
            val si = valor == elegido
            Box(
                Modifier.weight(1f).height(36.dp).clip(RoundedCornerShape(corner(9)))
                    .background(if (si) AppPalette else Color.Transparent)
                    .clickable { onElegir(valor) },
                contentAlignment = Alignment.Center,
            ) {
                Text(
                    texto, color = if (si) Color(0xFF04140A) else Color(0xFFD5D9E0), fontSize = 13.sp,
                    fontWeight = if (si) FontWeight.SemiBold else FontWeight.Normal, maxLines = 1,
                )
            }
        }
    }
}

/** A pill-shaped filter chip. */
@Composable
fun Chip(texto: String, activo: Boolean, onClick: () -> Unit) {
    Box(
        Modifier.height(32.dp).clip(RoundedCornerShape(16.dp))
            .background(if (activo) AppPalette else Tinta.Tarjeta2)
            .clickable(onClick = onClick).padding(horizontal = 14.dp),
        contentAlignment = Alignment.Center,
    ) {
        Text(
            texto, color = if (activo) Color(0xFF04140A) else Tinta.Texto, fontSize = 13.sp,
            fontWeight = if (activo) FontWeight.SemiBold else FontWeight.Normal,
        )
    }
}

/** A big rounded button: filled (main action) or outlined. */
@Composable
fun Boton(texto: String, modifier: Modifier = Modifier, relleno: Boolean = true, onClick: () -> Unit) {
    Box(
        modifier.height(50.dp).clip(RoundedCornerShape(25.dp))
            .background(if (relleno) AppPalette else Tinta.Tarjeta2)
            .clickable(onClick = onClick),
        contentAlignment = Alignment.Center,
    ) {
        Text(
            texto, color = if (relleno) Color(0xFF04140A) else Tinta.Texto,
            fontSize = 15.sp, fontWeight = FontWeight.Bold,
        )
    }
}

/** A little air after the last item of a scrolling screen. */
@Composable
fun EspacioFinal() = Box(Modifier.size(1.dp, 24.dp))
