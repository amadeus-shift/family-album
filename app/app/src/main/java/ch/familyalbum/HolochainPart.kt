package ch.familyalbum

import android.content.Context
import android.os.Build
import android.util.Log
import androidx.core.content.edit
import java.io.File
import java.io.FilterInputStream
import java.io.IOException
import java.io.InputStream
import java.net.HttpURLConnection
import java.net.URL
import java.security.MessageDigest
import kotlinx.coroutines.delay
import org.tukaani.xz.XZInputStream

/**
 * Holochain is four times as large as the rest of the app, and who has the Volla Cloud will not need it. So it lies next to
 * the release and is fetched at the first start. The app knows the checksum of the one that belongs to it and takes no other.
 */
object HolochainPart {
    private const val TAG = "FamilyAlbum"
    private const val SHORT = 12

    /** One entry per processor, `arm64-v8a=checksum`. Empty if the part is inside the app. */
    private val sums = BuildConfig.PART.split(';').filter { it.isNotEmpty() }.associate { it.substringBefore('=') to it.substringAfter('=') }
    val abi: String? = Build.SUPPORTED_ABIS.firstOrNull { it in sums }

    private fun folder(context: Context) = File(context.noBackupFilesDir, "part").apply { mkdirs() }

    fun name(abi: String, sum: String) = "holochain-$abi-${sum.take(SHORT)}.xz"

    /** Returns once it is loaded, however long the phone is without a net. */
    suspend fun load(context: Context, tell: (Setup) -> Unit) {
        if (sums.isEmpty()) return System.loadLibrary("family_album_node")
        val sum = sums[abi] ?: throw UnsatisfiedLinkError("not made for ${Build.SUPPORTED_ABIS.toList()}")
        val file = File(folder(context), "${sum.take(SHORT)}.so")
        val store = context.getSharedPreferences("part", Context.MODE_PRIVATE)
        // An update has brought it along, but only this version knows the whole checksum.
        if (file.exists() && store.getString("checked", null) != sum && file.inputStream().use(::sum) != sum) file.delete()
        while (!file.exists()) {
            try {
                fetch(parts() + name(abi!!, sum), file, { it == sum }) { done, total -> tell(Setup.Preparing(done, total)) }
            } catch (e: IOException) {
                Log.i(TAG, "holochain is not here yet: $e")
                tell(Setup.NoInternet)
                delay(5_000)
            }
        }
        store.edit { putString("checked", sum) }
        folder(context).listFiles()?.forEach { if (it != file) it.delete() }
        System.setProperty("uniffi.component.family_album_node.libraryOverride", file.path)
        @Suppress("UnsafeDynamicallyLoadedCode") System.load(file.path)
    }

    /** Before an update replaces the app: what the new version needs, so that it starts without waiting. */
    fun bring(context: Context, assets: List<Pair<String, String>>) {
        val (name, url) = assets.firstOrNull { it.first.startsWith("holochain-$abi-") } ?: return
        val short = name.removeSuffix(".xz").takeLast(SHORT)
        val file = File(folder(context), "$short.so")
        if (!file.exists()) fetch(url, file, { it.startsWith(short) }) { _, _ -> }
    }

    /** Unpacks while it arrives. [tell] counts in MB. */
    private fun fetch(url: String, target: File, right: (String) -> Boolean, tell: (Int, Int) -> Unit) {
        val connection = URL(url).openConnection() as HttpURLConnection
        val half = File(target.path + ".half")
        try {
            connection.connectTimeout = 15_000
            connection.readTimeout = 30_000
            connection.setRequestProperty("User-Agent", "Leporello")
            if (connection.responseCode != HttpURLConnection.HTTP_OK) throw IOException("HTTP ${connection.responseCode}")
            val total = connection.contentLengthLong
            var have = 0L
            val counted = object : FilterInputStream(connection.inputStream) {
                override fun read() = super.read().also { if (it >= 0) count(1) }
                override fun read(into: ByteArray, at: Int, length: Int) = super.read(into, at, length).also { count(it) }
                private fun count(n: Int) {
                    val before = have / MB
                    if (n > 0) have += n
                    if (have / MB != before || before == 0L) tell((have / MB).toInt(), maxOf(1, (total / MB).toInt()))
                }
            }
            val digest = MessageDigest.getInstance("SHA-256")
            half.outputStream().use { out ->
                XZInputStream(counted).use { it.each { bytes, n -> out.write(bytes, 0, n); digest.update(bytes, 0, n) } }
            }
            if (!right(hex(digest))) throw IOException("wrong checksum")
            // Android loads only what nobody can change any more.
            if (!half.setReadOnly() || !half.renameTo(target)) throw IOException("cannot be kept")
        } finally {
            half.delete()
            connection.disconnect()
        }
    }

    private const val MB = 1_000_000L

    private fun sum(input: InputStream) = hex(MessageDigest.getInstance("SHA-256").also { digest -> input.each { bytes, n -> digest.update(bytes, 0, n) } })

    private fun hex(digest: MessageDigest) = digest.digest().joinToString("") { "%02x".format(it) }

    private inline fun InputStream.each(use: (ByteArray, Int) -> Unit) {
        val buffer = ByteArray(256 * 1024)
        while (true) {
            val n = read(buffer)
            if (n < 0) break
            use(buffer, n)
        }
    }
}
