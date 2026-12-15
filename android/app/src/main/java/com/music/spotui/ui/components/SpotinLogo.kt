package com.music.spotui.ui.components

import androidx.compose.foundation.Canvas
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Path
import androidx.compose.ui.graphics.drawscope.DrawScope
import androidx.compose.ui.graphics.drawscope.Stroke

private val Disc = Color(0xFF101014)
private val Groove = Color(0xFF34343E)
private val Label = Color(0xFFBAA6F6)
private val TriangleColors = listOf(Color(0xFF8A2BE8), Color(0xFF5B3CE8), Color(0xFF1F5FE0), Color(0xFF2A8CE6))

/**
 * Spotin's record, as on the launcher icon: black grooves catching the light on two sides, and
 * a lavender label with the play triangle. Drawn rather than loaded, because the launcher icon
 * is an adaptive icon that Compose can't paint.
 */
@Composable
fun SpotinVinyl(modifier: Modifier = Modifier) {
    Canvas(modifier) { drawVinyl() }
}

private fun DrawScope.drawVinyl() {
    val r = size.minDimension / 2
    drawCircle(Disc, r, center)
    val groove = Stroke(width = (r * 0.012f).coerceAtLeast(1f))
    for (i in 0 until 10) {
        drawCircle(Groove, r * (0.95f - i * 0.05f), center, style = groove)
    }
    val box = Size(r * 2, r * 2)
    val topLeft = Offset(center.x - r, center.y - r)
    for (start in listOf(-62f, 118f)) {
        drawArc(Color.White.copy(alpha = 0.2f), start, 34f, useCenter = true, topLeft = topLeft, size = box)
    }
    drawCircle(Color.White.copy(alpha = 0.14f), r, center, style = Stroke(r * 0.02f))

    val lr = r * 0.4f
    drawCircle(Label, lr, center)
    drawCircle(Color.Black, lr, center, style = Stroke((r * 0.012f).coerceAtLeast(1f)))
    val t = lr * 0.46f
    val triangle = Path().apply {
        moveTo(center.x - t * 0.55f, center.y - t * 0.78f)
        lineTo(center.x - t * 0.55f, center.y + t * 0.78f)
        lineTo(center.x + t * 0.85f, center.y)
        close()
    }
    drawPath(
        triangle,
        Brush.linearGradient(
            TriangleColors,
            start = Offset(center.x - lr, center.y - lr),
            end = Offset(center.x + lr, center.y + lr),
        ),
    )
}
