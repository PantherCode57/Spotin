package com.music.spotui.ui.theme

import android.app.Activity
import android.graphics.Color.toArgb
import android.os.Build
import androidx.compose.foundation.isSystemInDarkTheme
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.darkColorScheme
import androidx.compose.material3.dynamicDarkColorScheme
import androidx.compose.material3.dynamicLightColorScheme
import androidx.compose.material3.lightColorScheme
import androidx.compose.runtime.Composable
import androidx.compose.runtime.SideEffect
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.toArgb
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.platform.LocalView
import androidx.compose.ui.unit.sp
import androidx.core.view.WindowCompat

private val DarkColorScheme = darkColorScheme(
    primary = Purple80,
    secondary = PurpleGrey80,
    tertiary = Pink80,
    background = AppBackground,
)

private val LightColorScheme = lightColorScheme(
    primary = Purple40,
    secondary = PurpleGrey40,
    tertiary = Pink40 ,
    background = AppBackground,
    /* Other default colors to override

    surface = Color(0xFFFFFBFE),
    onPrimary = Color.White,
    onSecondary = Color.White,
    onTertiary = Color.White,
    onBackground = Color(0xFF1C1B1F),
    onSurface = Color(0xFF1C1B1F),
    */
)

@Composable
fun SpotuiTheme(
    darkTheme: Boolean = isSystemInDarkTheme(),
    // Dynamic color is available on Android 12+
    dynamicColor: Boolean = true,
    content: @Composable () -> Unit
) {
    val colorScheme = when {
        dynamicColor && Build.VERSION.SDK_INT >= Build.VERSION_CODES.S -> {
            val context = LocalContext.current
            if (darkTheme) dynamicDarkColorScheme(context) else dynamicLightColorScheme(context)
        }

        darkTheme -> DarkColorScheme
        else -> LightColorScheme
    }
    val view = LocalView.current
    if (!view.isInEditMode) {
        SideEffect {
            val window = (view.context as Activity).window
            window.statusBarColor = Color.Transparent.toArgb()
            WindowCompat.getInsetsController(window, view).isAppearanceLightStatusBars = false // white icons for dark‑mode‑only app
        }
    }

    // The accent and background chosen in Ajustes → Apariencia win over the dynamic palette
    val appearance = com.music.spotui.data.preferences.Appearance
    val fontId = appearance.fontId
    val typography = androidx.compose.runtime.remember(fontId) { appTypography(AppFont, AppTitleFont) }

    MaterialTheme(
        colorScheme = colorScheme.copy(primary = AppPalette, background = AppBackground),
        typography = typography,
    ) {
        AppearanceScale {
            // On a TV the remote moves focus, so every clickable outlines itself when focused.
            androidx.compose.runtime.CompositionLocalProvider(
                androidx.compose.foundation.LocalIndication provides com.music.spotui.ui.tv.TvIndication,
                androidx.compose.material3.LocalRippleConfiguration provides com.music.spotui.ui.tv.TvRippleConfiguration,
            ) {
                // Bare Text() uses LocalTextStyle, which MaterialTheme does NOT derive
                // from the typography — so provide the chosen font as the global default so
                // every screen picks it up without touching each Text call.
                androidx.compose.material3.ProvideTextStyle(
                    value = androidx.compose.material3.LocalTextStyle.current.copy(
                        fontFamily = AppFont,
                        letterSpacing = (-0.2).sp,
                    ),
                    content = content,
                )
            }
        }
    }
}

/**
 * Scales the whole interface and its text by the sizes chosen in Ajustes → Apariencia. The
 * theme applies it once; dialogs (the full player, sheets) bring their own density, so they
 * call it again inside.
 */
@Composable
fun AppearanceScale(content: @Composable () -> Unit) {
    val appearance = com.music.spotui.data.preferences.Appearance
    val system = androidx.compose.ui.platform.LocalContext.current.resources.displayMetrics
    val systemFont = androidx.compose.ui.platform.LocalConfiguration.current.fontScale
    androidx.compose.runtime.CompositionLocalProvider(
        androidx.compose.ui.platform.LocalDensity provides androidx.compose.ui.unit.Density(
            density = system.density * appearance.uiScale,
            fontScale = systemFont * appearance.textScale,
        ),
        content = content,
    )
}
