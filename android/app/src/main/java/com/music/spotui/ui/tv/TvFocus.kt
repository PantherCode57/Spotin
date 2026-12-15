package com.music.spotui.ui.tv

import android.content.Context
import android.content.res.Configuration
import androidx.compose.foundation.IndicationNodeFactory
import androidx.compose.foundation.interaction.FocusInteraction
import androidx.compose.foundation.interaction.InteractionSource
import androidx.compose.material3.RippleConfiguration
import androidx.compose.material3.ripple
import androidx.compose.material.ripple.RippleAlpha
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.composed
import androidx.compose.ui.draw.drawWithContent
import androidx.compose.ui.focus.onFocusChanged
import androidx.compose.ui.graphics.Shape
import androidx.compose.ui.graphics.drawOutline
import androidx.compose.ui.geometry.CornerRadius
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.drawscope.ContentDrawScope
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.node.DelegatableNode
import androidx.compose.ui.node.DelegatingNode
import androidx.compose.ui.node.DrawModifierNode
import androidx.compose.ui.node.invalidateDraw
import androidx.compose.ui.unit.dp
import androidx.compose.ui.Modifier
import com.music.spotui.data.preferences.Appearance
import kotlinx.coroutines.launch

/** True on Android TV, where the app is driven with a remote instead of touch. */
fun isTelevision(context: Context): Boolean =
    context.resources.configuration.uiMode and Configuration.UI_MODE_TYPE_MASK ==
        Configuration.UI_MODE_TYPE_TELEVISION

/**
 * Stands in for `indication = null`: still nothing on touch, but a white outline and a light
 * wash while the element has focus, so the remote shows where it is. Focus never lands on a
 * clickable in touch mode, so phones look as before.
 */
object FocusIndication : IndicationNodeFactory {
    override fun create(interactionSource: InteractionSource): DelegatableNode =
        FocusOutlineNode(interactionSource)

    override fun equals(other: Any?) = other === this
    override fun hashCode() = 0x5f0c
}

/** The app-wide indication: Material's ripple for touch, plus the focus outline for the remote. */
object TvIndication : IndicationNodeFactory {
    private val ripple = ripple()

    override fun create(interactionSource: InteractionSource): DelegatableNode =
        object : DelegatingNode() {
            init {
                delegate(ripple.create(interactionSource))
                delegate(FocusOutlineNode(interactionSource))
            }
        }

    override fun equals(other: Any?) = other === this
    override fun hashCode() = 0x7e1e
}

/**
 * The same focus outline for Material's own buttons and chips, whose ripple can't be swapped:
 * it watches the focus of the component it's put on and rings it in [shape].
 */
fun Modifier.tvFocusRing(shape: Shape = RoundedCornerShape(percent = 50)): Modifier = composed {
    var focused by remember { mutableStateOf(false) }
    onFocusChanged { focused = it.hasFocus }
        .drawWithContent {
            drawContent()
            if (focused) {
                val stroke = 3.dp.toPx()
                val color = focusOutlineColor()
                val outline = shape.createOutline(size, layoutDirection, this)
                drawOutline(outline, color.copy(alpha = 0.14f))
                drawOutline(outline, color, style = Stroke(stroke))
            }
        }
}

/** The outline's colour: Spotin's accent, or white if chosen so in Ajustes → Apariencia. */
private fun focusOutlineColor(): Color =
    if (Appearance.focusColorId == "blanco") Color.White else Appearance.accentColor

/** Ripples as Material draws them, with a much stronger focused layer to read across a room. */
val TvRippleConfiguration = RippleConfiguration(
    color = Color.White,
    rippleAlpha = RippleAlpha(
        draggedAlpha = 0.16f,
        focusedAlpha = 0.24f,
        hoveredAlpha = 0.08f,
        pressedAlpha = 0.12f,
    ),
)

private class FocusOutlineNode(private val interactionSource: InteractionSource) :
    Modifier.Node(), DrawModifierNode {

    private var focusCount = 0

    override fun onAttach() {
        coroutineScope.launch {
            interactionSource.interactions.collect { interaction ->
                val before = focusCount > 0
                when (interaction) {
                    is FocusInteraction.Focus -> focusCount++
                    is FocusInteraction.Unfocus -> focusCount = (focusCount - 1).coerceAtLeast(0)
                }
                if (before != focusCount > 0) invalidateDraw()
            }
        }
    }

    override fun onDetach() {
        focusCount = 0
    }

    override fun ContentDrawScope.draw() {
        drawContent()
        if (focusCount == 0) return
        val stroke = 3.dp.toPx()
        val radius = CornerRadius(10.dp.toPx() * Appearance.cornerScale)
        val outline = focusOutlineColor()
        drawRoundRect(color = outline.copy(alpha = 0.14f), cornerRadius = radius)
        drawRoundRect(
            color = outline,
            topLeft = Offset(stroke / 2, stroke / 2),
            size = Size(size.width - stroke, size.height - stroke),
            cornerRadius = radius,
            style = Stroke(stroke),
        )
    }
}
