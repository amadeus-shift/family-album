package ch.familyalbum

import java.io.IOException
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertThrows
import org.junit.Assert.assertTrue
import org.junit.Test

class UpdateTest {
    @Test
    fun findsTheApkAndItsChecksum() {
        val release = Update.release(
            """{"tag_name":"v0.2.0","assets":[{"name":"a.apk.sha256","size":8,"digest":"sha256:00","browser_download_url":"https://example.org/sum"},
            {"name":"a.apk","size":12,"digest":"sha256:AB","browser_download_url":"https://example.org/apk"}]}""",
        )
        assertEquals(listOf("0.2.0", "https://example.org/apk", 12L, "ab"), listOf(release.version, release.url, release.size, release.sha256))
    }

    @Test
    fun nothingWithoutChecksumOrApk() {
        assertThrows(IOException::class.java) { Update.release("""{"tag_name":"v1","assets":[{"name":"a.apk","size":1,"digest":null,"browser_download_url":"https://example.org"}]}""") }
        assertThrows(IOException::class.java) { Update.release("""{"tag_name":"v1","assets":[]}""") }
    }

    @Test
    fun comparesNumbers() {
        for ((a, b) in listOf("0.10.0" to "0.9.3", "1.0" to "0.9.9", "0.1.1" to "0.1")) assertTrue(Update.newer(a, b) && !Update.newer(b, a))
        assertFalse(Update.newer("0.1.0", "0.1"))
    }
}
