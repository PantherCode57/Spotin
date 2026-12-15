package com.music.spotui.ui.components

import androidx.compose.animation.core.Animatable
import androidx.compose.animation.core.LinearEasing
import androidx.compose.animation.core.tween
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.remember
import androidx.compose.ui.Modifier
import androidx.compose.ui.composed
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.drawWithContent
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.unit.dp

/**
 * The now-playing artwork's shape: the usual rounded square, or with "Modo vinilo" (Ajustes →
 * Apariencia) a record that turns while the song plays, with grooves and a spindle hole drawn
 * over the cover.
 */
fun Modifier.playerArtwork(vinyl: Boolean, playing: Boolean): Modifier =
    if (!vinyl) clip(RoundedCornerShape((10 * com.music.spotui.data.preferences.Appearance.cornerScale).dp))
    else vinylSpin(playing)

private fun Modifier.vinylSpin(playing: Boolean): Modifier = composed {
    val rotation = remember { Animatable(0f) }
    // One turn every 8 s while playing; it stops where it is on pause and carries on from there
    LaunchedEffect(playing) {
        while (playing) {
            rotation.animateTo(rotation.value + 360f, tween(8000, easing = LinearEasing))
        }
    }
    graphicsLayer { rotationZ = rotation.value % 360f }
        .clip(CircleShape)
        .drawWithContent {
            drawContent()
            val r = size.minDimension / 2
            for (i in 0 until 7) {
                drawCircle(Color.Black.copy(alpha = 0.16f), r * (0.97f - i * 0.1f), style = Stroke(r * 0.012f))
            }
            drawCircle(Color.Black.copy(alpha = 0.22f), r, style = Stroke(r * 0.05f))
            drawCircle(Color.Black.copy(alpha = 0.3f), r * 0.2f, style = Stroke(r * 0.02f))
            drawCircle(Color(0xFF0B0B0F), r * 0.055f)
        }
}
