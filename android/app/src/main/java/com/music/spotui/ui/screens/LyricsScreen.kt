package com.music.spotui.ui.screens

import androidx.activity.compose.BackHandler
import androidx.compose.animation.animateColorAsState
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.statusBarsPadding
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.itemsIndexed
import androidx.compose.foundation.lazy.rememberLazyListState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.filled.KeyboardArrowDown
import androidx.compose.material3.CircularProgressIndicator
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.State
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableLongStateOf
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.TextUnit
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import androidx.hilt.navigation.compose.hiltViewModel
import com.music.spotui.data.entity.Lyrics
import com.music.spotui.di.SongPlayer
import com.music.spotui.ui.theme.AppTitleFont
import com.music.spotui.ui.theme.corner
import com.music.spotui.ui.viewmodel.LyricsViewModel
import kotlinx.coroutines.delay

private const val PREVIEW_LINES = 4

/** The player's position, read 4 times a second so the bright line follows the song. */
@Composable
private fun rememberPositionMs(): State<Long> {
    val pos = remember { mutableLongStateOf(0L) }
    LaunchedEffect(Unit) {
        while (true) {
            pos.longValue = SongPlayer.getCurrentPosition().coerceAtLeast(0L)
            delay(250L)
        }
    }
    return pos
}

private fun activeIndex(lyrics: Lyrics, posMs: Long): Int =
    if (lyrics.synced) lyrics.lines.indexOfLast { it.timeMs <= posMs + 250 }.coerceAtLeast(0) else -1

private fun jumpTo(timeMs: Long) {
    SongPlayer.seekTo(timeMs)
    if (!SongPlayer.isPlaying()) SongPlayer.play()
}

/** Loads the lyrics for this song and hands back the state; shared by both views below. */
@Composable
private fun rememberLyrics(title: String, artist: String, album: String): LyricsViewModel.State {
    val vm: LyricsViewModel = hiltViewModel()
    LaunchedEffect(title, artist) { vm.load(title, artist, album, (SongPlayer.getDuration() / 1000).toInt()) }
    return vm.state.collectAsState().value
}

/** Full-screen synced lyrics: the current line bright and centred, tap a line to jump there. */
@Composable
fun LyricsScreen(title: String, artist: String, album: String, accentColor: Color, onClose: () -> Unit) {
    BackHandler(onBack = onClose)
    val state = rememberLyrics(title, artist, album)
    val pos by rememberPositionMs()

    Column(
        Modifier.fillMaxSize()
            .background(Brush.verticalGradient(listOf(accentColor, accentColor.copy(alpha = 0.5f), Color(0xFF08090C))))
            .statusBarsPadding().navigationBarsPadding(),
    ) {
        Row(Modifier.fillMaxWidth().padding(8.dp), verticalAlignment = Alignment.CenterVertically) {
            IconButton(onClick = onClose) { Icon(Icons.Filled.KeyboardArrowDown, "Cerrar", tint = Color.White) }
            Column(Modifier.weight(1f)) {
                Text(title, color = Color.White, fontSize = 15.sp, fontWeight = FontWeight.SemiBold, maxLines = 1, overflow = TextOverflow.Ellipsis)
                Text(artist, color = Color.White.copy(alpha = 0.7f), fontSize = 12.sp, maxLines = 1)
            }
        }
        when (state) {
            is LyricsViewModel.State.Loading -> Box(Modifier.fillMaxSize(), Alignment.Center) { CircularProgressIndicator(color = Color.White) }
            is LyricsViewModel.State.NotFound -> Box(Modifier.fillMaxSize(), Alignment.Center) {
                Text("No hay letra para esta canción", color = Color.White.copy(alpha = 0.7f))
            }
            is LyricsViewModel.State.Loaded -> {
                val lyrics = state.lyrics
                val activo = activeIndex(lyrics, pos)
                val lista = rememberLazyListState()
                LaunchedEffect(activo) { if (activo >= 0) lista.animateScrollToItem(activo, scrollOffset = -260) }
                LazyColumn(
                    state = lista, modifier = Modifier.fillMaxSize(),
                    contentPadding = PaddingValues(24.dp, 16.dp, 24.dp, 160.dp),
                    verticalArrangement = Arrangement.spacedBy(18.dp),
                ) {
                    itemsIndexed(lyrics.lines) { i, line ->
                        Linea(line.text, i == activo, lyrics.synced, 26.sp) { jumpTo(line.timeMs) }
                    }
                }
            }
        }
    }
}

/** A short lyrics preview under the player; tapping opens [LyricsScreen]. */
@Composable
fun InlineLyrics(title: String, artist: String, album: String, accentColor: Color, onExpand: () -> Unit) {
    val state = rememberLyrics(title, artist, album)
    val pos by rememberPositionMs()
    Column(
        Modifier.fillMaxWidth().padding(16.dp, 8.dp, 16.dp, 40.dp)
            .clip(RoundedCornerShape(corner(16))).background(accentColor.copy(alpha = 0.35f)).background(Color.Black.copy(alpha = 0.4f))
            .border(1.dp, Color.White.copy(alpha = 0.15f), RoundedCornerShape(corner(16)))
            .clickable(onClick = onExpand).padding(20.dp),
        verticalArrangement = Arrangement.spacedBy(12.dp),
    ) {
        Text("Letra", color = Color.White, fontFamily = AppTitleFont, fontSize = 18.sp, fontWeight = FontWeight.SemiBold)
        when (state) {
            is LyricsViewModel.State.Loading -> Text("Cargando…", color = Color.White.copy(alpha = 0.7f))
            is LyricsViewModel.State.NotFound -> Text("No hay letra para esta canción", color = Color.White.copy(alpha = 0.7f))
            is LyricsViewModel.State.Loaded -> {
                val lyrics = state.lyrics
                val activo = activeIndex(lyrics, pos)
                val desde = if (lyrics.synced) activo.coerceIn(0, (lyrics.lines.size - PREVIEW_LINES).coerceAtLeast(0)) else 0
                lyrics.lines.drop(desde).take(PREVIEW_LINES).forEachIndexed { i, line ->
                    Linea(line.text, desde + i == activo, lyrics.synced, 20.sp) { jumpTo(line.timeMs) }
                }
            }
        }
    }
}

@Composable
private fun Linea(text: String, activa: Boolean, synced: Boolean, size: TextUnit, onTap: () -> Unit) {
    if (text.isBlank()) { Spacer(Modifier.size(1.dp)); return }
    val color by animateColorAsState(
        when { !synced -> Color.White; activa -> Color.White; else -> Color.White.copy(alpha = 0.45f) }, label = "linea",
    )
    Text(
        text, color = color, fontSize = size, fontWeight = FontWeight.Bold, fontFamily = AppTitleFont,
        modifier = if (synced) Modifier.clickable(onClick = onTap) else Modifier,
    )
}
