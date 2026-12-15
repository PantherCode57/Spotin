package com.music.spotui.ui.screens

import com.music.spotui.ui.tv.tvFocusRing
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.horizontalScroll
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
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.selection.toggleable
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.automirrored.filled.ArrowBack
import androidx.compose.material.icons.filled.Check
import androidx.compose.material.icons.filled.PlayArrow
import androidx.compose.material3.CenterAlignedTopAppBar
import androidx.compose.material3.FilterChip
import androidx.compose.material3.FilterChipDefaults
import androidx.compose.material3.Icon
import androidx.compose.material3.Scaffold
import androidx.compose.material3.Switch
import androidx.compose.material3.SwitchDefaults
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.material3.TopAppBarDefaults
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import androidx.navigation.NavController
import com.music.spotui.data.preferences.Appearance
import com.music.spotui.ui.components.SpotinVinyl
import com.music.spotui.ui.theme.AppBackground
import com.music.spotui.ui.theme.AppPalette
import kotlin.math.roundToInt

private val RowColor = Color(0xFF111318)

/** Ajustes → Apariencia: colours, sizes, font, shapes, the player and the remote, all live. */
@Composable
fun AppearanceScreen(navController: NavController) {
    val a = Appearance
    Scaffold(
        containerColor = AppBackground,
        topBar = {
            CenterAlignedTopAppBar(
                title = { Text("Apariencia", color = Color.White, fontWeight = FontWeight.Bold) },
                navigationIcon = {
                    Icon(
                        imageVector = Icons.AutoMirrored.Filled.ArrowBack,
                        contentDescription = "Atrás",
                        tint = Color.White,
                        modifier = Modifier
                            .padding(start = 8.dp)
                            .size(26.dp)
                            .clip(CircleShape)
                            .clickable { navController.popBackStack() }
                    )
                },
                actions = {
                    TextButton(modifier = Modifier.tvFocusRing(), onClick = { a.reset() }) {
                        Text("Restablecer", color = AppPalette, fontWeight = FontWeight.SemiBold)
                    }
                },
                colors = TopAppBarDefaults.centerAlignedTopAppBarColors(containerColor = AppBackground)
            )
        }
    ) { padding ->
        Column(
            modifier = Modifier
                .fillMaxSize()
                .padding(top = padding.calculateTopPadding())
                .verticalScroll(rememberScrollState())
                .padding(horizontal = 16.dp)
                // Clear the bottom nav + mini player so the last section isn't hidden
                .padding(bottom = 200.dp)
        ) {
            Preview()

            Section("Colores")
            Label("Color de acento")
            SwatchRow(a.accents, a.accentId, a::setAccent)
            Label("Fondo")
            SwatchRow(a.backgrounds, a.backgroundId, a::setBackground, ringed = true)

            Section("Tamaño")
            ScaleRow("Tamaño de la interfaz", "Todo: botones, carátulas y espacios", a.uiScale, a::setUiScale)
            Spacer(Modifier.height(8.dp))
            ScaleRow("Tamaño del texto", "Solo las letras", a.textScale, a::setTextScale)

            Section("Letra")
            ChipRow(a.fonts, a.fontId, a::setFont)

            Section("Formas y diseño")
            Label("Esquinas")
            ChipRow(a.corners, a.cornersId, a::setCorners)
            Label("Navegación")
            ChipRow(a.navigations, a.navigationId, a::setNavigation)
            Hint("Automática pone la barra al lado cuando la pantalla está tumbada, como en la tele.")

            Section("Reproductor")
            Label("Fondo")
            ChipRow(a.playerBackgrounds, a.playerBackgroundId, a::setPlayerBackground)
            Hint("«Vídeo o color» usa el vídeo Canvas de la canción si tiene, y si no el color de la carátula.")
            Spacer(Modifier.height(8.dp))
            SwitchRow("Modo vinilo", "La carátula gira como un disco mientras suena", a.vinylPlayer, a::setVinylPlayer)
            Spacer(Modifier.height(8.dp))
            SwitchRow("Letra debajo", "Muestra la letra al bajar en el reproductor", a.inlineLyrics, a::setInlineLyrics)

            Section("Mando y arranque")
            Label("Borde del botón elegido")
            ChipRow(a.focusColors, a.focusColorId, a::setFocusColor)
            Spacer(Modifier.height(8.dp))
            SwitchRow("Intro al abrir", "Martín Saavedra González × Claude Code presenta… Spotin", a.intro, a::setIntro)
        }
    }
}

/** A small now-playing card that shows the choices as they're made. */
@Composable
private fun Preview() {
    val corner = (10 * Appearance.cornerScale).dp
    Column(
        modifier = Modifier
            .fillMaxWidth()
            .padding(top = 8.dp)
            .clip(RoundedCornerShape(corner * 1.4f))
            .background(RowColor)
            .padding(14.dp)
    ) {
        Row(verticalAlignment = Alignment.CenterVertically) {
            Box(
                modifier = Modifier
                    .size(64.dp)
                    .clip(RoundedCornerShape(corner))
                    .background(Appearance.backgroundColor),
                contentAlignment = Alignment.Center,
            ) {
                SpotinVinyl(Modifier.size(52.dp))
            }
            Spacer(Modifier.width(14.dp))
            Column(Modifier.weight(1f)) {
                Text("Sonando ahora", color = AppPalette, fontSize = 12.sp, fontWeight = FontWeight.Bold)
                Text("Así se verá Spotin", color = Color.White, fontSize = 17.sp, fontWeight = FontWeight.Bold)
                Text("Cambia cualquier opción y míralo aquí", color = Color.Gray, fontSize = 13.sp)
            }
            Box(
                modifier = Modifier
                    .size(46.dp)
                    .clip(CircleShape)
                    .background(AppPalette),
                contentAlignment = Alignment.Center,
            ) {
                Icon(Icons.Filled.PlayArrow, contentDescription = null, tint = Color.Black, modifier = Modifier.size(28.dp))
            }
        }
        Spacer(Modifier.height(14.dp))
        Box(
            Modifier
                .fillMaxWidth()
                .height(4.dp)
                .clip(CircleShape)
                .background(Color(0xFF4A505C))
        ) {
            Box(
                Modifier
                    .fillMaxWidth(0.4f)
                    .height(4.dp)
                    .clip(CircleShape)
                    .background(AppPalette)
            )
        }
    }
}

@Composable
private fun Section(text: String) {
    Text(
        text = text,
        color = AppPalette,
        fontSize = 13.sp,
        fontWeight = FontWeight.Bold,
        modifier = Modifier.padding(top = 24.dp, bottom = 4.dp)
    )
}

@Composable
private fun Label(text: String) {
    Text(
        text = text,
        color = Color.White,
        fontSize = 15.sp,
        fontWeight = FontWeight.SemiBold,
        modifier = Modifier.padding(top = 10.dp, bottom = 8.dp)
    )
}

@Composable
private fun Hint(text: String) {
    Text(text, color = Color.Gray, fontSize = 12.sp, modifier = Modifier.padding(top = 6.dp))
}

/** Round colour samples; the chosen one gets a ring and a tick. */
@Composable
private fun SwatchRow(
    choices: List<Appearance.Choice<Color>>,
    selected: String,
    onSelect: (String) -> Unit,
    ringed: Boolean = false,
) {
    Row(
        modifier = Modifier.horizontalScroll(rememberScrollState()),
        horizontalArrangement = Arrangement.spacedBy(12.dp),
    ) {
        choices.forEach { choice ->
            val isSelected = choice.id == selected
            Column(
                horizontalAlignment = Alignment.CenterHorizontally,
                modifier = Modifier
                    .width(76.dp)
                    .clip(RoundedCornerShape(com.music.spotui.ui.theme.corner(12)))
                    .clickable(role = Role.RadioButton) { onSelect(choice.id) }
                    .padding(vertical = 6.dp)
            ) {
                Box(
                    modifier = Modifier
                        .size(44.dp)
                        .clip(CircleShape)
                        .background(choice.value)
                        .border(
                            width = if (isSelected) 3.dp else if (ringed) 1.dp else 0.dp,
                            color = if (isSelected) Color.White else Color(0xFF3A3A44),
                            shape = CircleShape,
                        ),
                    contentAlignment = Alignment.Center,
                ) {
                    if (isSelected) {
                        Icon(
                            Icons.Filled.Check,
                            contentDescription = null,
                            tint = if (ringed) Color.White else Color.Black,
                            modifier = Modifier.size(22.dp)
                        )
                    }
                }
                Spacer(Modifier.height(6.dp))
                Text(
                    choice.label,
                    color = if (isSelected) Color.White else Color.Gray,
                    fontSize = 11.sp,
                    textAlign = TextAlign.Center,
                    maxLines = 2,
                )
            }
        }
    }
}

@Composable
private fun <T> ChipRow(choices: List<Appearance.Choice<T>>, selected: String, onSelect: (String) -> Unit) {
    Row(
        modifier = Modifier.horizontalScroll(rememberScrollState()),
        horizontalArrangement = Arrangement.spacedBy(8.dp),
    ) {
        choices.forEach { choice ->
            FilterChip(modifier = Modifier.tvFocusRing(androidx.compose.foundation.shape.RoundedCornerShape(com.music.spotui.ui.theme.corner(8))), 
                selected = choice.id == selected,
                onClick = { onSelect(choice.id) },
                label = { Text(choice.label, fontSize = 14.sp) },
                leadingIcon = if (choice.id == selected) {
                    { Icon(Icons.Filled.Check, contentDescription = null, modifier = Modifier.size(18.dp)) }
                } else null,
                shape = RoundedCornerShape((8 * Appearance.cornerScale).dp),
                colors = FilterChipDefaults.filterChipColors(
                    containerColor = RowColor,
                    labelColor = Color.LightGray,
                    selectedContainerColor = AppPalette.copy(alpha = 0.25f),
                    selectedLabelColor = Color.White,
                    selectedLeadingIconColor = AppPalette,
                ),
                border = FilterChipDefaults.filterChipBorder(
                    enabled = true,
                    selected = choice.id == selected,
                    borderColor = Color(0xFF2E2E36),
                    selectedBorderColor = AppPalette,
                ),
            )
        }
    }
}

/** A size in steps of 5 %, with − and + buttons that the remote reaches as easily as a finger. */
@Composable
private fun ScaleRow(title: String, subtitle: String, value: Float, onChange: (Float) -> Unit) {
    Row(
        modifier = Modifier
            .fillMaxWidth()
            .clip(RoundedCornerShape(com.music.spotui.ui.theme.corner(10)))
            .background(RowColor)
            .padding(horizontal = 12.dp, vertical = 10.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Column(Modifier.weight(1f)) {
            Text(title, color = Color.White, fontSize = 16.sp, fontWeight = FontWeight.SemiBold)
            Text(subtitle, color = Color.Gray, fontSize = 12.sp)
        }
        StepButton("−", enabled = value > Appearance.SCALE_MIN + 0.001f) { onChange(value - 0.05f) }
        Text(
            "${(value * 100).roundToInt()} %",
            color = Color.White,
            fontSize = 15.sp,
            fontWeight = FontWeight.Bold,
            textAlign = TextAlign.Center,
            modifier = Modifier.width(64.dp)
        )
        StepButton("+", enabled = value < Appearance.SCALE_MAX - 0.001f) { onChange(value + 0.05f) }
    }
}

@Composable
private fun StepButton(symbol: String, enabled: Boolean, onClick: () -> Unit) {
    Box(
        modifier = Modifier
            .size(40.dp)
            .clip(CircleShape)
            .background(if (enabled) Color(0xFF2A2A32) else Color(0xFF1F1F24))
            .clickable(enabled = enabled, onClick = onClick),
        contentAlignment = Alignment.Center,
    ) {
        Text(symbol, color = if (enabled) Color.White else Color.DarkGray, fontSize = 22.sp, fontWeight = FontWeight.Bold)
    }
}

@Composable
private fun SwitchRow(title: String, subtitle: String, checked: Boolean, onChange: (Boolean) -> Unit) {
    Row(
        modifier = Modifier
            .fillMaxWidth()
            .clip(RoundedCornerShape(com.music.spotui.ui.theme.corner(10)))
            .toggleable(value = checked, role = Role.Switch, onValueChange = onChange)
            .background(RowColor)
            .padding(horizontal = 12.dp, vertical = 12.dp),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Column(Modifier.weight(1f)) {
            Text(title, color = Color.White, fontSize = 16.sp, fontWeight = FontWeight.SemiBold)
            Text(subtitle, color = Color.Gray, fontSize = 12.sp)
        }
        Spacer(Modifier.width(12.dp))
        // The whole row toggles, so the switch itself doesn't take focus or clicks
        Switch(
            checked = checked,
            onCheckedChange = null,
            colors = SwitchDefaults.colors(
                checkedThumbColor = Color.White,
                checkedTrackColor = AppPalette,
                uncheckedThumbColor = Color.LightGray,
                uncheckedTrackColor = Color(0xFF2A2A32),
                uncheckedBorderColor = Color(0xFF3A3A44),
            ),
        )
    }
}
