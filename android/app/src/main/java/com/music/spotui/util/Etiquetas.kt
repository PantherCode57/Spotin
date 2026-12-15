package com.music.spotui.util

import android.graphics.Bitmap
import android.graphics.BitmapFactory
import java.io.ByteArrayOutputStream
import java.io.File
import java.io.OutputStream
import java.io.RandomAccessFile
import java.nio.ByteBuffer

/**
 * Writes the title, artist, album and cover inside an exported song, so PCs, other music
 * apps and cars show them. Handles .m4a (YouTube), .flac and .mp3 with no extra library.
 * If anything looks odd the caller falls back to a plain copy.
 */
object Etiquetas {

    class Datos(val titulo: String, val artista: String, val album: String, val portada: ByteArray?)

    /** The cover as JPEG bytes (re-encoded if it was saved as PNG/WebP). */
    fun portadaJpeg(f: File): ByteArray? {
        if (!f.exists() || f.length() == 0L) return null
        return runCatching {
            val b = f.readBytes()
            if (b.size > 2 && b[0] == 0xFF.toByte() && b[1] == 0xD8.toByte()) b
            else BitmapFactory.decodeByteArray(b, 0, b.size)?.let { bmp ->
                ByteArrayOutputStream().also { bmp.compress(Bitmap.CompressFormat.JPEG, 90, it) }.toByteArray()
            }
        }.getOrNull()
    }

    /** Copies [src] into [out] with the tags written in. Returns false if the format isn't understood. */
    fun copiar(src: File, out: OutputStream, d: Datos): Boolean = when (src.extension.lowercase()) {
        "m4a", "mp4" -> m4a(src, out, d)
        "flac" -> flac(src, out, d)
        "mp3" -> mp3(src, out, d)
        else -> false
    }

    // ── helpers ──
    private fun u32(v: Long) = byteArrayOf((v ushr 24).toByte(), (v ushr 16).toByte(), (v ushr 8).toByte(), v.toByte())
    private fun le32(v: Int) = byteArrayOf(v.toByte(), (v ushr 8).toByte(), (v ushr 16).toByte(), (v ushr 24).toByte())
    private fun caja(tipo: String, vararg partes: ByteArray): ByteArray {
        val cuerpo = partes.fold(ByteArray(0)) { a, b -> a + b }
        return u32((8 + cuerpo.size).toLong()) + tipo.toByteArray(Charsets.ISO_8859_1) + cuerpo
    }

    private fun RandomAccessFile.copiarA(out: OutputStream, desde: Long, n: Long) {
        seek(desde)
        val buf = ByteArray(64 * 1024)
        var falta = n
        while (falta > 0) {
            val r = read(buf, 0, minOf(buf.size.toLong(), falta).toInt())
            if (r <= 0) break
            out.write(buf, 0, r); falta -= r
        }
    }

    // ── M4A / MP4 ──
    private class Caja(val inicio: Long, val tam: Long, val tipo: String)

    private fun cajas(raf: RandomAccessFile): List<Caja>? {
        val lista = mutableListOf<Caja>()
        var pos = 0L
        val len = raf.length()
        val h = ByteArray(16)
        while (pos + 8 <= len) {
            raf.seek(pos); raf.readFully(h, 0, 8)
            var tam = ByteBuffer.wrap(h, 0, 4).int.toLong() and 0xFFFFFFFFL
            val tipo = String(h, 4, 4, Charsets.ISO_8859_1)
            if (tam == 1L) { raf.readFully(h, 8, 8); tam = ByteBuffer.wrap(h, 8, 8).long }
            else if (tam == 0L) tam = len - pos
            if (tam < 8 || pos + tam > len) return null
            lista += Caja(pos, tam, tipo); pos += tam
        }
        return lista
    }

    private val CONTENEDORES = setOf("moov", "trak", "mdia", "minf", "stbl", "moof", "traf", "edts", "mvex")

    /** Walks [b] between [ini] and [fin] and adds [delta] to every absolute file offset past [desde]. */
    private fun ajustar(b: ByteArray, ini: Int, fin: Int, desde: Long, delta: Long) {
        val bb = ByteBuffer.wrap(b)
        var p = ini
        while (p + 8 <= fin) {
            var tam = (bb.getInt(p).toLong() and 0xFFFFFFFFL)
            var cab = 8
            if (tam == 1L) { tam = bb.getLong(p + 8); cab = 16 }
            if (tam < cab || p + tam > fin) return
            val tipo = String(b, p + 4, 4, Charsets.ISO_8859_1)
            val c = p + cab
            when (tipo) {
                in CONTENEDORES -> ajustar(b, c, (p + tam).toInt(), desde, delta)
                "stco" -> { val n = bb.getInt(c + 4); for (i in 0 until n) { val q = c + 8 + i * 4; val v = bb.getInt(q).toLong() and 0xFFFFFFFFL; if (v > desde) bb.putInt(q, (v + delta).toInt()) } }
                "co64" -> { val n = bb.getInt(c + 4); for (i in 0 until n) { val q = c + 8 + i * 8; val v = bb.getLong(q); if (v > desde) bb.putLong(q, v + delta) } }
                "tfhd" -> if (bb.getInt(c) and 1 != 0) { val q = c + 8; val v = bb.getLong(q); if (v > desde) bb.putLong(q, v + delta) }
            }
            p += tam.toInt()
        }
    }

    private fun texto(tipo: String, s: String) =
        caja(tipo, caja("data", u32(1), u32(0), s.toByteArray(Charsets.UTF_8)))

    private fun udta(d: Datos): ByteArray {
        val items = mutableListOf<ByteArray>()
        if (d.titulo.isNotBlank()) items += texto("©nam", d.titulo)
        if (d.artista.isNotBlank()) items += texto("©ART", d.artista)
        if (d.album.isNotBlank()) items += texto("©alb", d.album)
        d.portada?.let { items += caja("covr", caja("data", u32(13), u32(0), it)) }
        val hdlr = caja("hdlr", u32(0), u32(0), "mdir".toByteArray(), "appl".toByteArray(), ByteArray(9))
        return caja("udta", caja("meta", u32(0), hdlr, caja("ilst", *items.toTypedArray())))
    }

    private fun m4a(src: File, out: OutputStream, d: Datos): Boolean {
        return RandomAccessFile(src, "r").use { raf ->
        val top = cajas(raf) ?: return false
        val moov = top.firstOrNull { it.tipo == "moov" } ?: return false
        if (moov.tam > 64L * 1024 * 1024) return false
        val viejo = ByteArray(moov.tam.toInt()).also { raf.seek(moov.inicio); raf.readFully(it) }
        if ((ByteBuffer.wrap(viejo).int.toLong() and 0xFFFFFFFFL) == 1L) return false
        // moov without its old udta, plus ours
        val hijos = ByteArrayOutputStream()
        var p = 8
        val bb = ByteBuffer.wrap(viejo)
        while (p + 8 <= viejo.size) {
            val t = bb.getInt(p).toLong() and 0xFFFFFFFFL
            if (t < 8 || p + t > viejo.size) return false
            if (String(viejo, p + 4, 4, Charsets.ISO_8859_1) != "udta") hijos.write(viejo, p, t.toInt())
            p += t.toInt()
        }
        hijos.write(udta(d))
        val nuevo = u32((8 + hijos.size()).toLong()) + "moov".toByteArray() + hijos.toByteArray()
        val delta = (nuevo.size - viejo.size).toLong()
        ajustar(nuevo, 8, nuevo.size, moov.inicio, delta)
        for (c in top) {
            when {
                c === moov -> out.write(nuevo)
                c.tipo == "moof" && c.inicio > moov.inicio && c.tam < 16L * 1024 * 1024 -> {
                    val b = ByteArray(c.tam.toInt()).also { raf.seek(c.inicio); raf.readFully(it) }
                    ajustar(b, 8, b.size, moov.inicio, delta); out.write(b)
                }
                else -> raf.copiarA(out, c.inicio, c.tam)
            }
        }
        true
        }
    }

    // ── FLAC ──
    private fun flac(src: File, out: OutputStream, d: Datos): Boolean {
        return RandomAccessFile(src, "r").use { raf ->
        val magia = ByteArray(4); raf.readFully(magia)
        if (String(magia, Charsets.ISO_8859_1) != "fLaC") return false
        val bloques = mutableListOf<Pair<Int, ByteArray>>()
        var ultimo = false
        while (!ultimo) {
            val h = raf.readInt()
            ultimo = h ushr 31 == 1
            val tipo = (h ushr 24) and 0x7F
            val b = ByteArray(h and 0xFFFFFF); raf.readFully(b)
            if (tipo != 6 && tipo != 1 && !(tipo == 4)) bloques += tipo to b
            if (bloques.size > 64) return false
        }
        val audio = raf.filePointer
        val comentarios = listOfNotNull(
            d.titulo.takeIf { it.isNotBlank() }?.let { "TITLE=$it" },
            d.artista.takeIf { it.isNotBlank() }?.let { "ARTIST=$it" },
            d.album.takeIf { it.isNotBlank() }?.let { "ALBUM=$it" },
        ).map { it.toByteArray(Charsets.UTF_8) }
        val vendor = "Spotin".toByteArray()
        bloques += 4 to (le32(vendor.size) + vendor + le32(comentarios.size) + comentarios.fold(ByteArray(0)) { a, c -> a + le32(c.size) + c })
        d.portada?.let { img ->
            val mime = "image/jpeg".toByteArray()
            bloques += 6 to (u32(3) + u32(mime.size.toLong()) + mime + u32(0) + u32(0) + u32(0) + u32(24) + u32(0) + u32(img.size.toLong()) + img)
        }
        out.write(magia)
        bloques.forEachIndexed { i, (tipo, b) ->
            val fin = if (i == bloques.lastIndex) 0x80 else 0
            out.write(byteArrayOf((fin or tipo).toByte(), (b.size ushr 16).toByte(), (b.size ushr 8).toByte(), b.size.toByte()))
            out.write(b)
        }
        raf.copiarA(out, audio, raf.length() - audio)
        true
        }
    }

    // ── MP3 (ID3v2.3) ──
    private fun frame(id: String, cuerpo: ByteArray) = id.toByteArray() + u32(cuerpo.size.toLong()) + byteArrayOf(0, 0) + cuerpo
    private fun textoId3(id: String, s: String) =
        frame(id, byteArrayOf(1, 0xFF.toByte(), 0xFE.toByte()) + s.toByteArray(Charsets.UTF_16LE) + byteArrayOf(0, 0))

    private fun mp3(src: File, out: OutputStream, d: Datos): Boolean {
        return RandomAccessFile(src, "r").use { raf ->
        var inicio = 0L
        val h = ByteArray(10)
        if (raf.length() > 10) {
            raf.readFully(h)
            if (String(h, 0, 3, Charsets.ISO_8859_1) == "ID3") {
                val t = ((h[6].toInt() and 0x7F) shl 21) or ((h[7].toInt() and 0x7F) shl 14) or ((h[8].toInt() and 0x7F) shl 7) or (h[9].toInt() and 0x7F)
                inicio = 10L + t + if (h[5].toInt() and 0x10 != 0) 10 else 0
            }
        }
        var frames = ByteArray(0)
        if (d.titulo.isNotBlank()) frames += textoId3("TIT2", d.titulo)
        if (d.artista.isNotBlank()) frames += textoId3("TPE1", d.artista)
        if (d.album.isNotBlank()) frames += textoId3("TALB", d.album)
        d.portada?.let { frames += frame("APIC", byteArrayOf(0) + "image/jpeg".toByteArray() + byteArrayOf(0, 3, 0) + it) }
        val n = frames.size
        out.write("ID3".toByteArray() + byteArrayOf(3, 0, 0, ((n ushr 21) and 0x7F).toByte(), ((n ushr 14) and 0x7F).toByte(), ((n ushr 7) and 0x7F).toByte(), (n and 0x7F).toByte()))
        out.write(frames)
        raf.copiarA(out, inicio, raf.length() - inicio)
        true
        }
    }
}
