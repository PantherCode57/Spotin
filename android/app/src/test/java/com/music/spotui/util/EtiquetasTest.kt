package com.music.spotui.util

import org.junit.Assert.*
import org.junit.Test
import java.io.ByteArrayOutputStream
import java.io.File
import java.nio.ByteBuffer

class EtiquetasTest {

    private val datos = Etiquetas.Datos("Madrugada", "Narco", "Koma", byteArrayOf(0xFF.toByte(), 0xD8.toByte(), 1, 2, 3))

    private fun u32(v: Int) = ByteBuffer.allocate(4).putInt(v).array()
    private fun caja(tipo: String, cuerpo: ByteArray) = u32(8 + cuerpo.size) + tipo.toByteArray() + cuerpo
    private fun tmp(ext: String, b: ByteArray) = File.createTempFile("spotin", ".$ext").apply { writeBytes(b); deleteOnExit() }
    private fun ByteArray.indexOf(s: ByteArray): Int = (0..size - s.size).firstOrNull { i -> s.indices.all { this[i + it] == s[it] } } ?: -1
    private fun etiquetar(f: File) = ByteArrayOutputStream().also { assertTrue(Etiquetas.copiar(f, it, datos)) }.toByteArray()

    @Test
    fun m4aMueveLosOffsetsYMeteLaCaratula() {
        val ftyp = caja("ftyp", "M4A ".toByteArray() + u32(0))
        val audio = "AUDIO-DE-PRUEBA".toByteArray()
        // stco points at the mdat payload; its value depends on moov's size, so build twice
        fun moov(off: Int) = caja("moov", caja("trak", caja("mdia", caja("minf", caja("stbl",
            caja("stco", u32(0) + u32(1) + u32(off)))))))
        val off = ftyp.size + moov(0).size + 8
        val archivo = ftyp + moov(off) + caja("mdat", audio)

        val out = etiquetar(tmp("m4a", archivo))
        val stco = out.indexOf("stco".toByteArray())
        val nuevo = ByteBuffer.wrap(out, stco + 12, 4).int
        assertArrayEquals(audio, out.copyOfRange(nuevo, nuevo + audio.size))
        assertTrue(out.indexOf("covr".toByteArray()) > 0)
        assertTrue(out.indexOf("Narco".toByteArray()) > 0)
    }

    @Test
    fun flacGuardaElAudioYAnadeEtiquetas() {
        val streaminfo = byteArrayOf(0x80.toByte(), 0, 0, 34) + ByteArray(34)
        val out = etiquetar(tmp("flac", "fLaC".toByteArray() + streaminfo + "FRAMES".toByteArray()))
        assertEquals("fLaC", String(out, 0, 4))
        assertEquals(0, out[4].toInt() and 0x7F) // STREAMINFO sigue primero
        assertTrue(out.indexOf("TITLE=Madrugada".toByteArray()) > 0)
        assertTrue(out.indexOf("image/jpeg".toByteArray()) > 0)
        assertEquals("FRAMES", String(out, out.size - 6, 6))
    }

    @Test
    fun mp3CambiaLaEtiquetaVieja() {
        val vieja = "ID3".toByteArray() + byteArrayOf(3, 0, 0, 0, 0, 0, 4) + "XXXX".toByteArray()
        val out = etiquetar(tmp("mp3", vieja + "MP3DATA".toByteArray()))
        assertEquals("ID3", String(out, 0, 3))
        assertTrue(out.indexOf("APIC".toByteArray()) > 0)
        assertEquals(-1, out.indexOf("XXXX".toByteArray()))
        assertEquals("MP3DATA", String(out, out.size - 7, 7))
    }
}
