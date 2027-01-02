package ch.familyalbum

import java.io.File
import java.io.IOException
import java.net.ServerSocket
import kotlin.concurrent.thread
import org.junit.After
import org.junit.Assert.assertArrayEquals
import org.junit.Assert.assertEquals
import org.junit.Assert.assertThrows
import org.junit.Test

/** A server that hangs up after a while, like a bad net. */
class FetchTest {
    private val whole = ByteArray(1_000_000) { (it * 31 / 7).toByte() }
    private val asked = mutableListOf<Int>()
    private val target = File.createTempFile("fetch", null).apply { delete() }
    private var ranges = true
    private val server = ServerSocket(0)
    private val url = "http://127.0.0.1:${server.localPort}/"

    init {
        thread(isDaemon = true) {
            while (true) {
                val socket = runCatching { server.accept() }.getOrNull() ?: break
                runCatching {
                    socket.use {
                        val lines = it.getInputStream().bufferedReader().lineSequence().takeWhile(String::isNotEmpty).toList()
                        val from = lines.find { l -> l.startsWith("Range: ") }?.substringAfter("bytes=")?.substringBefore('-')?.toInt()
                        asked += from ?: 0
                        val at = if (ranges) from ?: 0 else 0
                        val head = when {
                            at >= whole.size -> "HTTP/1.1 416 No\r\nContent-Range: bytes */${whole.size}\r\nContent-Length: 0"
                            at > 0 -> "HTTP/1.1 206 Part\r\nContent-Range: bytes $at-${whole.size - 1}/${whole.size}\r\nContent-Length: ${whole.size - at}"
                            else -> "HTTP/1.1 200 OK\r\nContent-Length: ${whole.size}"
                        }
                        val out = it.getOutputStream()
                        out.write("$head\r\nConnection: close\r\n\r\n".toByteArray())
                        out.write(whole, at.coerceAtMost(whole.size), (whole.size - at).coerceIn(0, if (ranges) 300_000 else whole.size))
                        out.flush()
                    }
                }
            }
        }
    }

    @After
    fun end() {
        server.close()
        target.delete()
    }

    @Test
    fun goesOnWhereItStopped() {
        repeat(3) { assertThrows(IOException::class.java) { fetch(url, target) { _, _ -> } } }
        var last = 0L to 0L
        fetch(url, target) { have, total -> last = have to total }
        assertArrayEquals(whole, target.readBytes())
        assertEquals(1_000_000L to 1_000_000L, last)
        assertEquals(listOf(0, 300_000, 600_000, 900_000), asked)
        // Nothing is loaded twice if the app was closed just before the last step.
        fetch(url, target) { _, _ -> }
        assertArrayEquals(whole, target.readBytes())
    }

    @Test
    fun beginsAnewWhereNobodyCanGoOn() {
        ranges = false
        target.writeBytes(ByteArray(10))
        fetch(url, target) { _, _ -> }
        assertArrayEquals(whole, target.readBytes())
    }

    @Test
    fun doesNotKeepWhatIsTooLong() {
        target.writeBytes(ByteArray(2_000_000))
        assertThrows(IOException::class.java) { fetch(url, target) { _, _ -> } }
        assertEquals(false, target.exists())
    }
}
