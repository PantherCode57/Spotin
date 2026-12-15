package com.music.spotui.data.preferences

import android.content.Context

private const val PREF_SORT = "app_sort_preferences"

// ── Album Sort ──
enum class AlbumSortOption(val label: String) {
    DEFAULT("Orden de las canciones"),
    TITLE("Título"),
    ARTIST("Artista"),
    DURATION("Duración");

    fun getDescriptiveLabel(isDescending: Boolean): String = when (this) {
        DEFAULT -> if (isDescending) "Orden de las canciones (inverso)" else "Orden de las canciones (por defecto)"
        TITLE -> if (isDescending) "Título (de Z a A)" else "Título (de A a Z)"
        ARTIST -> if (isDescending) "Artista (de Z a A)" else "Artista (de A a Z)"
        DURATION -> if (isDescending) "Duración (de más larga a más corta)" else "Duración (de más corta a más larga)"
    }
}

fun getAlbumSortOption(context: Context, albumId: String): AlbumSortOption {
    val prefs = context.getSharedPreferences(PREF_SORT, Context.MODE_PRIVATE)
    val saved = prefs.getString("album_sort_$albumId", AlbumSortOption.DEFAULT.name)
    return runCatching { AlbumSortOption.valueOf(saved!!) }.getOrDefault(AlbumSortOption.DEFAULT)
}

fun isAlbumSortDescending(context: Context, albumId: String): Boolean {
    return context.getSharedPreferences(PREF_SORT, Context.MODE_PRIVATE)
        .getBoolean("album_desc_$albumId", false)
}

fun setAlbumSortOption(context: Context, albumId: String, option: AlbumSortOption, desc: Boolean) {
    context.getSharedPreferences(PREF_SORT, Context.MODE_PRIVATE).edit()
        .putString("album_sort_$albumId", option.name)
        .putBoolean("album_desc_$albumId", desc)
        .apply()
}

// ── Show / Podcast Sort ──
enum class ShowSortOption(val label: String) {
    DATE("Fecha de publicación"),
    TITLE("Título"),
    DURATION("Duración");

    fun getDescriptiveLabel(isDescending: Boolean): String = when (this) {
        DATE -> if (isDescending) "Fecha (de más reciente a más antigua)" else "Fecha (de más antigua a más reciente)"
        TITLE -> if (isDescending) "Título (de Z a A)" else "Título (de A a Z)"
        DURATION -> if (isDescending) "Duración (de más larga a más corta)" else "Duración (de más corta a más larga)"
    }
}

fun getShowSortOption(context: Context, showId: String): ShowSortOption {
    val prefs = context.getSharedPreferences(PREF_SORT, Context.MODE_PRIVATE)
    val saved = prefs.getString("show_sort_$showId", ShowSortOption.DATE.name)
    return runCatching { ShowSortOption.valueOf(saved!!) }.getOrDefault(ShowSortOption.DATE)
}

fun isShowSortDescending(context: Context, showId: String): Boolean {
    return context.getSharedPreferences(PREF_SORT, Context.MODE_PRIVATE)
        .getBoolean("show_desc_$showId", true)
}

fun setShowSortOption(context: Context, showId: String, option: ShowSortOption, desc: Boolean) {
    context.getSharedPreferences(PREF_SORT, Context.MODE_PRIVATE).edit()
        .putString("show_sort_$showId", option.name)
        .putBoolean("show_desc_$showId", desc)
        .apply()
}

// ── Liked Songs Sort ──
enum class LikedSongsSortOption(val label: String) {
    DATE("Fecha de adición"),
    TITLE("Título"),
    ARTIST("Artista"),
    ALBUM("Álbum");

    fun getDescriptiveLabel(isDescending: Boolean): String = when (this) {
        DATE -> if (isDescending) "Fecha de adición (de más reciente a más antigua)" else "Fecha de adición (de más antigua a más reciente)"
        TITLE -> if (isDescending) "Título (de Z a A)" else "Título (de A a Z)"
        ARTIST -> if (isDescending) "Artista (de Z a A)" else "Artista (de A a Z)"
        ALBUM -> if (isDescending) "Álbum (de Z a A)" else "Álbum (de A a Z)"
    }
}

fun getLikedSongsSortOption(context: Context): LikedSongsSortOption {
    val prefs = context.getSharedPreferences(PREF_SORT, Context.MODE_PRIVATE)
    val saved = prefs.getString("liked_songs_sort", LikedSongsSortOption.DATE.name)
    return runCatching { LikedSongsSortOption.valueOf(saved!!) }.getOrDefault(LikedSongsSortOption.DATE)
}

fun isLikedSongsSortDescending(context: Context): Boolean {
    return context.getSharedPreferences(PREF_SORT, Context.MODE_PRIVATE)
        .getBoolean("liked_songs_desc", true)
}

fun setLikedSongsSortOption(context: Context, option: LikedSongsSortOption, desc: Boolean) {
    context.getSharedPreferences(PREF_SORT, Context.MODE_PRIVATE).edit()
        .putString("liked_songs_sort", option.name)
        .putBoolean("liked_songs_desc", desc)
        .apply()
}

// ── History Sort ──
enum class HistorySortOption(val label: String) {
    DATE("Reproducido recientemente"),
    TITLE("Título"),
    ARTIST("Artista");

    fun getDescriptiveLabel(isDescending: Boolean): String = when (this) {
        DATE -> if (isDescending) "Reproducido recientemente (de más reciente a más antiguo)" else "Reproducido recientemente (de más antiguo a más reciente)"
        TITLE -> if (isDescending) "Título (de Z a A)" else "Título (de A a Z)"
        ARTIST -> if (isDescending) "Artista (de Z a A)" else "Artista (de A a Z)"
    }
}

fun getHistorySortOption(context: Context): HistorySortOption {
    val prefs = context.getSharedPreferences(PREF_SORT, Context.MODE_PRIVATE)
    val saved = prefs.getString("history_sort", HistorySortOption.DATE.name)
    return runCatching { HistorySortOption.valueOf(saved!!) }.getOrDefault(HistorySortOption.DATE)
}

fun isHistorySortDescending(context: Context): Boolean {
    return context.getSharedPreferences(PREF_SORT, Context.MODE_PRIVATE)
        .getBoolean("history_desc", true)
}

fun setHistorySortOption(context: Context, option: HistorySortOption, desc: Boolean) {
    context.getSharedPreferences(PREF_SORT, Context.MODE_PRIVATE).edit()
        .putString("history_sort", option.name)
        .putBoolean("history_desc", desc)
        .apply()
}

// ── Library Sort ──
enum class LibrarySortOption(val label: String) {
    RECENTS("Añadido recientemente"),
    TITLE("Título"),
    CREATOR("Artista / Creador");

    fun getDescriptiveLabel(isDescending: Boolean): String = when (this) {
        RECENTS -> if (isDescending) "Añadido recientemente (primero lo más reciente)" else "Añadido recientemente (primero lo más antiguo)"
        TITLE -> if (isDescending) "Título (de Z a A)" else "Título (de A a Z)"
        CREATOR -> if (isDescending) "Artista / Creador (de Z a A)" else "Artista / Creador (de A a Z)"
    }
}

fun getLibrarySortOption(context: Context): LibrarySortOption {
    val prefs = context.getSharedPreferences(PREF_SORT, Context.MODE_PRIVATE)
    val saved = prefs.getString("library_sort", LibrarySortOption.RECENTS.name)
    return runCatching { LibrarySortOption.valueOf(saved!!) }.getOrDefault(LibrarySortOption.RECENTS)
}

fun isLibrarySortDescending(context: Context): Boolean {
    return context.getSharedPreferences(PREF_SORT, Context.MODE_PRIVATE)
        .getBoolean("library_desc", true)
}

fun setLibrarySortOption(context: Context, option: LibrarySortOption, desc: Boolean) {
    context.getSharedPreferences(PREF_SORT, Context.MODE_PRIVATE).edit()
        .putString("library_sort", option.name)
        .putBoolean("library_desc", desc)
        .apply()
}

// ── Playlist Sort ──
private const val PREF_PLAYLIST_SORTS = "PlaylistSorts"

enum class PlaylistSortOption(val label: String) {
    DATE("Fecha de adición"),
    TITLE("Título"),
    ARTIST("Artista"),
    ALBUM("Álbum");

    fun getDescriptiveLabel(isDescending: Boolean): String = when (this) {
        DATE -> if (isDescending) "Fecha de adición (de más reciente a más antigua)" else "Fecha de adición (de más antigua a más reciente)"
        TITLE -> if (isDescending) "Título (de Z a A)" else "Título (de A a Z)"
        ARTIST -> if (isDescending) "Artista (de Z a A)" else "Artista (de A a Z)"
        ALBUM -> if (isDescending) "Álbum (de Z a A)" else "Álbum (de A a Z)"
    }
}

fun getPlaylistSortOption(context: Context, playlistId: String): PlaylistSortOption {
    val prefs = context.getSharedPreferences(PREF_PLAYLIST_SORTS, Context.MODE_PRIVATE)
    val saved = prefs.getString("sort_option_$playlistId", PlaylistSortOption.DATE.name)
    return runCatching { PlaylistSortOption.valueOf(saved!!) }.getOrDefault(PlaylistSortOption.DATE)
}

fun isPlaylistSortDescending(context: Context, playlistId: String): Boolean {
    val prefs = context.getSharedPreferences(PREF_PLAYLIST_SORTS, Context.MODE_PRIVATE)
    if (!prefs.contains("sort_descending_$playlistId")) {
        val opt = getPlaylistSortOption(context, playlistId)
        return opt == PlaylistSortOption.DATE
    }
    return prefs.getBoolean("sort_descending_$playlistId", true)
}

fun setPlaylistSort(context: Context, playlistId: String, option: PlaylistSortOption, descending: Boolean) {
    context.getSharedPreferences(PREF_PLAYLIST_SORTS, Context.MODE_PRIVATE).edit()
        .putString("sort_option_$playlistId", option.name)
        .putBoolean("sort_descending_$playlistId", descending)
        .apply()
}

