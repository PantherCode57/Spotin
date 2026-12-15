package com.music.spotui.ui.theme

import androidx.compose.material3.Typography
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.Font
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.sp
import com.music.spotui.R

/** The app's type scale in a given body and heading font. */
fun appTypography(body: FontFamily = InterVariable, heading: FontFamily = SpaceGrotesk): Typography {
    val base = TextStyle(fontFamily = body)
    val title = TextStyle(fontFamily = heading, fontWeight = FontWeight.Bold)
    return Typography(
        displayLarge = title, displayMedium = title, displaySmall = title,
        headlineLarge = title, headlineMedium = title, headlineSmall = title,
        titleLarge = base.copy(fontWeight = FontWeight.Bold),
        titleMedium = base.copy(fontWeight = FontWeight.Bold),
        titleSmall = base.copy(fontWeight = FontWeight.Bold),
        bodyLarge = base.copy(fontSize = 16.sp, lineHeight = 24.sp),
        bodyMedium = base, bodySmall = base,
        labelLarge = base, labelMedium = base, labelSmall = base,
    )
}

val Typography by lazy { appTypography() }

/** Spotin Neo: Inter para el texto y Space Grotesk para títulos y números (fuentes variables). */
@OptIn(androidx.compose.ui.text.ExperimentalTextApi::class)
private fun variable(res: Int, weights: List<FontWeight>) = FontFamily(
    weights.map { weight ->
        Font(
            res,
            weight = weight,
            variationSettings = androidx.compose.ui.text.font.FontVariation.Settings(
                androidx.compose.ui.text.font.FontVariation.weight(weight.weight)
            ),
        )
    }
)

val InterVariable = variable(
    R.font.inter_variable,
    listOf(FontWeight.Light, FontWeight.Normal, FontWeight.Medium, FontWeight.SemiBold, FontWeight.Bold, FontWeight.ExtraBold, FontWeight.Black),
)

val SpaceGrotesk = variable(
    R.font.space_grotesk_variable,
    listOf(FontWeight.Light, FontWeight.Normal, FontWeight.Medium, FontWeight.SemiBold, FontWeight.Bold, FontWeight.ExtraBold, FontWeight.Black),
)

/** The font chosen in Ajustes → Apariencia. */
val AppFont: FontFamily
    get() = when (com.music.spotui.data.preferences.Appearance.fontId) {
        "sistema" -> FontFamily.Default
                else -> InterVariable
    }

/** The heading font that goes with [AppFont]. */
val AppTitleFont: FontFamily
    get() = when (com.music.spotui.data.preferences.Appearance.fontId) {
        "sistema" -> FontFamily.Default
                else -> SpaceGrotesk
    }

// Alias for older references.
val Montserrat get() = InterVariable
