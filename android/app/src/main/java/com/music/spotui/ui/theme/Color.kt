package com.music.spotui.ui.theme

import androidx.compose.ui.graphics.Color

val Purple80 = Color(0xFFD0BCFF)
val PurpleGrey80 = Color(0xFFCCC2DC)
val Pink80 = Color(0xFFEFB8C8)

val Purple40 = Color(0xFF6650a4)
val PurpleGrey40 = Color(0xFF625b71)
val Pink40 = Color(0xFF7D5260)
// The background and the accent follow Ajustes → Apariencia
val AppBackground: Color get() = com.music.spotui.data.preferences.Appearance.backgroundColor
val GridBackground = Color(0xFF181B22)
val AppPalette: Color get() = com.music.spotui.data.preferences.Appearance.accentColor
/** Where the app used Spotify's green; it follows the accent unless that's "Original". */
val AppGreen: Color get() = com.music.spotui.data.preferences.Appearance.greenColor

/** A corner radius of [radius] dp, made squarer or rounder by Ajustes → Apariencia. */
fun corner(radius: Number): androidx.compose.ui.unit.Dp =
    androidx.compose.ui.unit.Dp(radius.toFloat() * com.music.spotui.data.preferences.Appearance.cornerScale)
