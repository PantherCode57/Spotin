package com.music.spotui.ui.screens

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
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.statusBarsPadding
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.LazyRow
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.filled.Alarm
import androidx.compose.material.icons.filled.Download
import androidx.compose.material.icons.filled.Favorite
import androidx.compose.material.icons.filled.Folder
import androidx.compose.material.icons.filled.History
import androidx.compose.material.icons.filled.Search
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.vector.ImageVector
import androidx.compose.ui.layout.ContentScale
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import androidx.hilt.navigation.compose.hiltViewModel
import androidx.compose.runtime.collectAsState
import androidx.navigation.NavController
import com.bumptech.glide.integration.compose.GlideImage
import com.bumptech.glide.integration.compose.placeholder
import com.music.spotui.R
import com.music.spotui.alarm.Despertador
import com.music.spotui.data.api.Response
import com.music.spotui.data.entity.HomeItem
import com.music.spotui.data.entity.HomeSection
import com.music.spotui.ui.kit.Boton
import com.music.spotui.ui.kit.EspacioFinal
import com.music.spotui.ui.kit.Tinta
import com.music.spotui.ui.navigation.Routes
import com.music.spotui.ui.navigation.albumRoute
import com.music.spotui.ui.navigation.artistRoute
import com.music.spotui.ui.navigation.playlistRoute
import com.music.spotui.ui.theme.AppBackground
import com.music.spotui.ui.theme.AppPalette
import com.music.spotui.ui.theme.AppTitleFont
import com.music.spotui.ui.theme.corner
import com.music.spotui.ui.viewmodel.HomeViewModel
import java.util.Calendar

/** Inicio: quick tiles, next alarm and the feed. Draws at once; the feed fills in when it arrives. */
@Composable
fun HomeScreen(navController: NavController) {
    val vm: HomeViewModel = hiltViewModel()
    val home by vm.home.collectAsState()
    val feed = (home as? Response.Success)?.data
    val context = LocalContext.current
    val alarma = remember { Despertador.nextText(context) }
    val verAlarma = remember { com.music.spotui.data.preferences.isHomeAlarmShown(context) }
    val verSaludo = remember { com.music.spotui.data.preferences.isGreetingShown(context) }
    val elegidos = remember { com.music.spotui.data.preferences.getHomeShortcuts(context) }
    val saludo = remember {
        when (Calendar.getInstance().get(Calendar.HOUR_OF_DAY)) {
            in 6..13 -> "Buenos días"
            in 14..20 -> "Buenas tardes"
            else -> "Buenas noches"
        }
    }
    val atajos = listOf(
        "favoritas" to Atajo("Favoritas", Icons.Filled.Favorite, Routes.Liked.route),
        "carpeta" to Atajo("Mi carpeta", Icons.Filled.Folder, Routes.LocalFiles.route),
        "descargas" to Atajo("Descargas", Icons.Filled.Download, Routes.Downloads.route),
        "recientes" to Atajo("Recientes", Icons.Filled.History, Routes.History.route),
    ).filter { it.first in elegidos }.map { it.second }
    // Spotin's own suggestions, worked out on the phone from what you play and skip.
    val player: com.music.spotui.ui.viewmodel.PlayerViewModel = hiltViewModel()
    val listas = remember { com.music.spotui.data.Gustos.ultimasListas(context) }
    val filasPropias = remember { com.music.spotui.data.Gustos.filas(context) }
    val artistas = remember { com.music.spotui.data.Gustos.artistas(context) }
    fun tocar(lista: List<com.music.spotui.data.entity.SongsModel>, i: Int) {
        val s = lista[i]
        player.updateQueue(lista)
        player.updateSongState(s.coverUri, s.title, s.singer, true, s.id, i, s.album)
        com.music.spotui.di.SongPlayer.playSong(s.url, context, "song/${s.id}")
    }
    val secciones = feed?.sections.orEmpty()
    val rejilla = secciones.firstOrNull()?.takeIf { it.title.isBlank() }?.items.orEmpty().take(4)
    val carruseles = secciones.filter { it.title.isNotBlank() }

    LazyColumn(
        Modifier.fillMaxSize().background(
            Brush.radialGradient(listOf(AppPalette.copy(alpha = 0.10f), AppBackground), radius = 1400f),
        ).statusBarsPadding(),
    ) {
        item {
            Row(Modifier.fillMaxWidth().padding(start = 20.dp, end = 12.dp, top = 16.dp), verticalAlignment = Alignment.CenterVertically) {
                Text(if (verSaludo) saludo else "Inicio", color = Tinta.Texto, fontFamily = AppTitleFont, fontSize = 26.sp, fontWeight = FontWeight.SemiBold, modifier = Modifier.weight(1f))
                IconButton(onClick = { navController.navigate(Routes.Search.route) }) {
                    Icon(Icons.Filled.Search, "Buscar", tint = Tinta.Texto)
                }
            }
        }
        item {
            Column(Modifier.padding(horizontal = 16.dp, vertical = 12.dp), verticalArrangement = Arrangement.spacedBy(8.dp)) {
                (atajos + rejilla).chunked(2).forEach { fila ->
                    Row(horizontalArrangement = Arrangement.spacedBy(8.dp)) {
                        fila.forEach { t ->
                            when (t) {
                                is Atajo -> TileIcono(t, Modifier.weight(1f)) { navController.navigate(t.ruta) }
                                is HomeItem -> TileImagen(t, Modifier.weight(1f)) { abrirInicio(navController, t) }
                            }
                        }
                        if (fila.size == 1) Spacer(Modifier.weight(1f))
                    }
                }
            }
        }
        if (verAlarma) item {
            Row(
                Modifier.padding(horizontal = 16.dp, vertical = 4.dp).fillMaxWidth()
                    .clip(RoundedCornerShape(corner(18))).background(AppPalette.copy(alpha = 0.07f))
                    .border(1.dp, AppPalette.copy(alpha = 0.25f), RoundedCornerShape(corner(18)))
                    .clickable { navController.navigate(Routes.Despertador.route) }
                    .padding(horizontal = 16.dp, vertical = 14.dp),
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.spacedBy(14.dp),
            ) {
                Icon(Icons.Filled.Alarm, null, tint = AppPalette)
                Column(Modifier.weight(1f)) {
                    Text(alarma?.let { "Alarma $it" } ?: "Sin alarma", color = Tinta.Texto, fontFamily = AppTitleFont, fontSize = 17.sp, fontWeight = FontWeight.SemiBold)
                    Text(if (alarma != null) "Suena tu música al despertar" else "Toca para ponerla", color = Tinta.Suave, fontSize = 12.sp)
                }
                Text("Editar", color = AppPalette, fontSize = 13.sp, fontWeight = FontWeight.SemiBold)
            }
        }
        if (listas.isNotEmpty()) item {
            Fila("Tus últimas listas") {
                items(listas) { l ->
                    Tarjeta(l.nombre, if (l.esAlbum) "Álbum" else "Lista", l.portada) {
                        if (l.esAlbum) navController.navigate(albumRoute(l.nombre, l.artista)) else navController.navigate(playlistRoute(l.id, l.nombre))
                    }
                }
            }
        }
        items(filasPropias) { f ->
            Fila(f.titulo) {
                items(f.canciones.size) { i ->
                    val c = f.canciones[i]
                    Tarjeta(c.title, c.singer, c.coverUri) { tocar(f.canciones, i) }
                }
            }
        }
        if (artistas.size >= 3) item {
            Fila("Tus artistas") {
                items(artistas) { (nombre, foto) ->
                    Tarjeta(nombre, "Artista", foto, redonda = true) { navController.navigate(artistRoute(nombre)) }
                }
            }
        }
        items(carruseles) { Carrusel(it) { item -> abrirInicio(navController, item) } }
        if (feed == null && home !is Response.Loading) {
            item {
                Column(Modifier.padding(20.dp), verticalArrangement = Arrangement.spacedBy(12.dp)) {
                    Text("Conecta Spotify para ver tus mezclas y novedades. Tu carpeta y tus descargas funcionan igual.", color = Tinta.Suave, fontSize = 14.sp)
                    Boton("Conectar Spotify", Modifier.fillMaxWidth()) { navController.navigate(Routes.Login.route) }
                }
            }
        }
        item { EspacioFinal() }
    }
}

private class Atajo(val nombre: String, val icono: ImageVector, val ruta: String)

fun abrirInicio(navController: NavController, item: HomeItem) {
    when (item) {
        is HomeItem.Album -> navController.navigate(albumRoute(item.name, item.artists.ifBlank { item.subtitle }))
        is HomeItem.Artist -> navController.navigate(artistRoute(item.name, item.id))
        is HomeItem.Playlist ->
            if (item.id.isNotBlank()) navController.navigate(playlistRoute(item.id, item.name))
            else navController.navigate(albumRoute(item.name))
    }
}

@Composable
private fun TileBase(nombre: String, modifier: Modifier, onClick: () -> Unit, imagen: @Composable () -> Unit) {
    Row(
        modifier.height(56.dp).clip(RoundedCornerShape(corner(12))).background(Color(0xFF14171D)).clickable(onClick = onClick),
        verticalAlignment = Alignment.CenterVertically,
    ) {
        Box(Modifier.size(56.dp), contentAlignment = Alignment.Center) { imagen() }
        Text(nombre, color = Tinta.Texto, fontSize = 13.sp, fontWeight = FontWeight.SemiBold, maxLines = 2, overflow = TextOverflow.Ellipsis, modifier = Modifier.padding(horizontal = 10.dp))
    }
}

@Composable
private fun TileIcono(a: Atajo, modifier: Modifier, onClick: () -> Unit) =
    TileBase(a.nombre, modifier, onClick) {
        Box(Modifier.size(56.dp).background(AppPalette), contentAlignment = Alignment.Center) {
            Icon(a.icono, null, tint = Color(0xFF04140A))
        }
    }

@Composable
private fun TileImagen(item: HomeItem, modifier: Modifier, onClick: () -> Unit) =
    TileBase(item.name, modifier, onClick) { Portada(item.imageUrl, 56) }

/** A cover image, small and cached by Glide; the same everywhere. */
@Composable
fun Portada(url: String?, tam: Int, redonda: Boolean = false) {
    GlideImage(
        model = url, contentDescription = null, contentScale = ContentScale.Crop,
        loading = placeholder(R.drawable.placeholder), failure = placeholder(R.drawable.placeholder),
        modifier = Modifier.size(tam.dp).clip(if (redonda) CircleShape else RoundedCornerShape(corner(if (tam > 80) 14 else 6))),
    )
}

@Composable
private fun Carrusel(seccion: HomeSection, onItem: (HomeItem) -> Unit) {
    Text(
        seccion.title, color = Tinta.Texto, fontFamily = AppTitleFont, fontSize = 20.sp, fontWeight = FontWeight.SemiBold,
        modifier = Modifier.padding(start = 20.dp, end = 20.dp, top = 24.dp, bottom = 10.dp),
    )
    LazyRow(contentPadding = PaddingValues(horizontal = 16.dp), horizontalArrangement = Arrangement.spacedBy(12.dp)) {
        items(seccion.items) { item ->
            val artista = item is HomeItem.Artist
            Column(Modifier.width(140.dp).clickable { onItem(item) }) {
                Portada(item.imageUrl, 140, redonda = artista)
                Text(item.name, color = Tinta.Texto, fontSize = 13.sp, fontWeight = FontWeight.SemiBold, maxLines = 1, overflow = TextOverflow.Ellipsis, modifier = Modifier.padding(top = 8.dp))
                val sub = when (item) {
                    is HomeItem.Album -> item.subtitle
                    is HomeItem.Playlist -> item.subtitle
                    is HomeItem.Artist -> "Artista"
                }
                Text(sub, color = Tinta.Suave, fontSize = 12.sp, maxLines = 1, overflow = TextOverflow.Ellipsis)
            }
        }
    }
}


@Composable
private fun Fila(titulo: String, contenido: androidx.compose.foundation.lazy.LazyListScope.() -> Unit) {
    Text(
        titulo, color = Tinta.Texto, fontFamily = AppTitleFont, fontSize = 20.sp, fontWeight = FontWeight.SemiBold,
        modifier = Modifier.padding(start = 20.dp, end = 20.dp, top = 24.dp, bottom = 10.dp),
    )
    LazyRow(contentPadding = PaddingValues(horizontal = 16.dp), horizontalArrangement = Arrangement.spacedBy(12.dp), content = contenido)
}

@Composable
private fun Tarjeta(nombre: String, sub: String, portada: String?, redonda: Boolean = false, onClick: () -> Unit) {
    Column(Modifier.width(140.dp).clickable(onClick = onClick)) {
        Portada(portada, 140, redonda = redonda)
        Text(nombre, color = Tinta.Texto, fontSize = 13.sp, fontWeight = FontWeight.SemiBold, maxLines = 1, overflow = TextOverflow.Ellipsis, modifier = Modifier.padding(top = 8.dp))
        Text(sub, color = Tinta.Suave, fontSize = 12.sp, maxLines = 1, overflow = TextOverflow.Ellipsis)
    }
}
