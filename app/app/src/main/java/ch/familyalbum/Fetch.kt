package ch.familyalbum

import java.io.File
import java.io.FileOutputStream
import java.io.IOException
import java.net.HttpURLConnection
import java.net.URL

/**
 * Loads [url] into [target] and goes on where it stopped the last time, however often the net breaks. The caller checks
 * what has arrived and deletes it if it is not right.
 */
fun fetch(url: String, target: File, tell: (Long, Long) -> Unit) {
    val before = target.length()
    val connection = URL(url).openConnection() as HttpURLConnection
    try {
        connection.connectTimeout = 15_000
        connection.readTimeout = 30_000
        connection.setRequestProperty("User-Agent", "Leporello")
        // Packed on the way, the count would not fit.
        connection.setRequestProperty("Accept-Encoding", "identity")
        if (before > 0) connection.setRequestProperty("Range", "bytes=$before-")
        val code = connection.responseCode
        // "bytes 100-199/200", or "bytes */200" if nothing is left.
        val range = connection.getHeaderField("Content-Range").orEmpty()
        val whole = range.substringAfter('/', "").toLongOrNull() ?: -1
        if (code == 416 && before > 0 && whole == before) return tell(before, before)
        val goesOn = code == HttpURLConnection.HTTP_PARTIAL && range.startsWith("bytes $before-")
        if (code == 416 || code == HttpURLConnection.HTTP_PARTIAL && !goesOn) {
            target.delete()
            throw IOException("cannot go on: $range")
        }
        if (!goesOn && code != HttpURLConnection.HTTP_OK) throw IOException("HTTP $code")
        var have = if (goesOn) before else 0
        val total = if (goesOn) whole else connection.contentLengthLong
        tell(have, total)
        FileOutputStream(target, goesOn).use { out ->
            val buffer = ByteArray(64 * 1024)
            while (true) {
                val n = connection.inputStream.read(buffer)
                if (n < 0) break
                out.write(buffer, 0, n)
                have += n
                tell(have, total)
            }
        }
        if (total >= 0 && have != total) throw IOException("incomplete: $have of $total bytes")
    } finally {
        connection.disconnect()
    }
}
