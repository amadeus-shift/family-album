package ch.familyalbum

import android.app.PendingIntent
import android.content.BroadcastReceiver
import android.content.Context
import android.content.Intent
import android.content.pm.PackageInfo
import android.content.pm.PackageInstaller
import android.content.pm.PackageManager
import android.net.ConnectivityManager
import android.net.NetworkCapabilities
import android.os.Build
import android.provider.Settings
import android.util.Log
import androidx.core.content.IntentCompat
import androidx.core.content.edit
import androidx.core.content.pm.PackageInfoCompat
import androidx.core.net.toUri
import java.io.File
import java.io.IOException
import java.net.HttpURLConnection
import java.net.URL
import java.security.MessageDigest
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.Job
import kotlinx.coroutines.SupervisorJob
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.launch
import org.json.JSONObject

/**
 * Brings new versions from the GitHub releases, unless a store installed the app; then the store does it. The first time
 * Android asks the person, afterwards the app may replace itself while nobody is looking at it.
 */
object Update {
    sealed interface State {
        data object None : State
        data class Offered(val version: String) : State
        data class Loading(val progress: Float) : State
        data object Installing : State

        /** Android's own question. */
        data class Confirm(val question: Intent) : State
        data object Failed : State
    }

    class Release(val version: String, val url: String, val size: Long, val sha256: String, val others: List<Pair<String, String>> = emptyList())

    val state = MutableStateFlow<State>(State.None)
    private val scope = CoroutineScope(SupervisorJob() + Dispatchers.IO)
    private var work: Job? = null
    private var found: Release? = null

    private const val TAG = "FamilyAlbum"
    private const val DAY = 24 * 60 * 60 * 1000L
    private const val WISH = 10 * 60 * 1000L

    private fun store(context: Context) = context.getSharedPreferences("update", Context.MODE_PRIVATE)

    fun automatic(context: Context) = store(context).getBoolean("automatic", true)

    fun automatic(context: Context, on: Boolean) = store(context).edit { putBoolean("automatic", on) }

    /** False if a store takes care of it. */
    fun own(context: Context) = releases() != null && installer(context) !in STORES

    private fun installer(context: Context) = runCatching {
        if (Build.VERSION.SDK_INT >= 30) context.packageManager.getInstallSourceInfo(context.packageName).installingPackageName
        else @Suppress("DEPRECATION") context.packageManager.getInstallerPackageName(context.packageName)
    }.getOrNull()

    private val STORES = setOf("com.android.vending", "org.fdroid.fdroid", "org.fdroid.basic", "dev.zapstore.app", "com.aurora.store", "foundation.e.apps")

    /** Looks once a day whether there is something new. [alone] tells whether nobody has the app open; only then it replaces itself. */
    fun look(context: Context, alone: () -> Boolean) {
        val app = context.applicationContext
        if (work?.isActive == true || !automatic(app) || !own(app)) return
        if (found == null && System.currentTimeMillis() - store(app).getLong("looked", 0) in 0..DAY) return
        work = scope.launch {
            try {
                val release = found ?: release(text(releases()!!))
                store(app).edit { putLong("looked", System.currentTimeMillis()) }
                if (!newer(release.version, app.packageManager.getPackageInfo(app.packageName, 0).versionName.orEmpty())) return@launch
                found = release
                state.value = State.Offered(release.version)
                // From Android 12 on an app may replace itself without a question.
                if (Build.VERSION.SDK_INT >= 31 && allowed(app) && cheap(app) && alone()) bring(app, release, alone)
            } catch (e: Exception) {
                // No net or no release yet: the next look will tell.
                found?.let { offer() }
                Log.i(TAG, "no update: $e")
            }
        }
    }

    private fun cheap(context: Context): Boolean {
        val manager = context.getSystemService(ConnectivityManager::class.java)
        return Prefs(context).mobileData || manager.getNetworkCapabilities(manager.activeNetwork)?.hasCapability(NetworkCapabilities.NET_CAPABILITY_NOT_METERED) == true
    }

    fun allowed(context: Context) = context.packageManager.canRequestPackageInstalls()

    /** The page in Android's settings. Android may end the app when the person agrees there, so the wish is written down. */
    fun permissionPage(context: Context): Intent {
        store(context).edit { putLong("wished", System.currentTimeMillis()) }
        return Intent(Settings.ACTION_MANAGE_UNKNOWN_APP_SOURCES, "package:${context.packageName}".toUri())
    }

    /** Back from that page it goes on by itself. */
    fun resume(context: Context) {
        if (System.currentTimeMillis() - store(context).getLong("wished", 0) in 0..WISH && allowed(context)) start(context)
    }

    fun start(context: Context) {
        val app = context.applicationContext
        store(app).edit { remove("wished") }
        if (state.value is State.Loading || state.value == State.Installing) return
        // A look that is just under way must not swallow the wish.
        val before = work
        state.value = State.Loading(0f)
        work = scope.launch {
            try {
                before?.join()
                bring(app, found ?: release(text(releases()!!)).also { found = it })
            } catch (e: Exception) {
                state.value = State.Failed
                Log.w(TAG, "update failed", e)
            }
        }
    }

    private fun bring(context: Context, release: Release, still: () -> Boolean = { true }) {
        val apk = File(context.cacheDir, "update.apk")
        try {
            download(release, apk)
            HolochainPart.bring(context, release.others)
            state.value = State.Installing
            check(context, apk)
            // Somebody has opened the app meanwhile; it must not vanish under their fingers.
            if (still()) install(context, apk) else offer()
        } finally {
            apk.delete()
        }
    }

    /** The APK in GitHub's answer. Without a checksum there is no update. */
    fun release(answer: String): Release {
        val all = JSONObject(answer)
        val assets = all.getJSONArray("assets")
        val files = (0 until assets.length()).map(assets::getJSONObject)
        val apk = files.firstOrNull { it.getString("name").endsWith(".apk") } ?: throw IOException("no APK in the release")
        val digest = apk.optString("digest")
        if (!digest.startsWith("sha256:")) throw IOException("no checksum in the release")
        return Release(all.getString("tag_name").removePrefix("v"), apk.getString("browser_download_url"), apk.getLong("size"), digest.removePrefix("sha256:").lowercase(), files.map { it.getString("name") to it.getString("browser_download_url") })
    }

    /** Compares number by number, so that 0.10 comes after 0.9. */
    fun newer(offered: String, installed: String): Boolean {
        fun parts(version: String) = version.substringBefore('-').split('.').map { it.toIntOrNull() ?: 0 }
        val (a, b) = parts(offered) to parts(installed)
        for (i in 0 until maxOf(a.size, b.size)) {
            val difference = a.getOrElse(i) { 0 } - b.getOrElse(i) { 0 }
            if (difference != 0) return difference > 0
        }
        return false
    }

    private fun <T> get(url: String, read: (HttpURLConnection) -> T): T {
        val connection = URL(url).openConnection() as HttpURLConnection
        try {
            connection.connectTimeout = 15_000
            connection.readTimeout = 30_000
            connection.setRequestProperty("User-Agent", "Leporello")
            if (connection.responseCode != HttpURLConnection.HTTP_OK) throw IOException("HTTP ${connection.responseCode}")
            return read(connection)
        } finally {
            connection.disconnect()
        }
    }

    private fun text(url: String) = get(url) { it.inputStream.bufferedReader().readText() }

    private fun download(release: Release, target: File) = get(release.url) { connection ->
        val sum = MessageDigest.getInstance("SHA-256")
        var have = 0L
        target.outputStream().use { out ->
            val buffer = ByteArray(256 * 1024)
            while (true) {
                val n = connection.inputStream.read(buffer)
                if (n < 0) break
                out.write(buffer, 0, n)
                sum.update(buffer, 0, n)
                have += n
                if (have > release.size) throw IOException("larger than announced")
                state.value = State.Loading(have.toFloat() / release.size)
            }
        }
        if (have != release.size) throw IOException("incomplete: $have of ${release.size} bytes")
        if (sum.digest().joinToString("") { "%02x".format(it) } != release.sha256) throw IOException("wrong checksum")
    }

    /** Android checks all this again; here it ends before anybody is asked. */
    private fun check(context: Context, apk: File) {
        val manager = context.packageManager
        val flags = if (Build.VERSION.SDK_INT >= 28) PackageManager.GET_SIGNING_CERTIFICATES else 0
        val new = manager.getPackageArchiveInfo(apk.path, flags) ?: throw IOException("not an APK")
        val own = manager.getPackageInfo(context.packageName, flags)
        if (new.packageName != own.packageName) throw IOException("another app")
        if (PackageInfoCompat.getLongVersionCode(new) <= PackageInfoCompat.getLongVersionCode(own)) throw IOException("not newer")
        fun keys(info: PackageInfo) = if (Build.VERSION.SDK_INT >= 28) info.signingInfo?.apkContentsSigners?.toSet().orEmpty() else emptySet()
        // Not every Android can read the key from a file.
        if (keys(new).isNotEmpty() && keys(new) != keys(own)) throw IOException("signed by somebody else")
    }

    private fun install(context: Context, apk: File) {
        val installer = context.packageManager.packageInstaller
        // Left over from a question nobody answered.
        installer.mySessions.forEach { runCatching { installer.abandonSession(it.sessionId) } }
        val params = PackageInstaller.SessionParams(PackageInstaller.SessionParams.MODE_FULL_INSTALL).apply {
            setAppPackageName(context.packageName)
            setSize(apk.length())
            if (Build.VERSION.SDK_INT >= 31) setRequireUserAction(PackageInstaller.SessionParams.USER_ACTION_NOT_REQUIRED)
        }
        val id = installer.createSession(params)
        try {
            installer.openSession(id).use { session ->
                session.openWrite("base.apk", 0, apk.length()).use { out ->
                    apk.inputStream().use { it.copyTo(out) }
                    session.fsync(out)
                }
                // Android fills in its answer, so the intent must be mutable.
                val mutable = if (Build.VERSION.SDK_INT >= 31) PendingIntent.FLAG_MUTABLE else 0
                session.commit(PendingIntent.getBroadcast(context, id, Intent(context, Installed::class.java), PendingIntent.FLAG_UPDATE_CURRENT or mutable).intentSender)
            }
        } catch (e: Exception) {
            runCatching { installer.abandonSession(id) }
            throw e
        }
    }

    fun answered(answer: Intent) {
        state.value = when (val status = answer.getIntExtra(PackageInstaller.EXTRA_STATUS, PackageInstaller.STATUS_FAILURE)) {
            PackageInstaller.STATUS_PENDING_USER_ACTION -> IntentCompat.getParcelableExtra(answer, Intent.EXTRA_INTENT, Intent::class.java)?.let(State::Confirm) ?: State.Failed
            PackageInstaller.STATUS_SUCCESS -> State.None
            // The person said no: the offer stays.
            PackageInstaller.STATUS_FAILURE_ABORTED -> offer()
            else -> State.Failed.also { Log.w(TAG, "Android did not install: $status ${answer.getStringExtra(PackageInstaller.EXTRA_STATUS_MESSAGE)}") }
        }
    }

    /** Android's question is on the screen; if it is just left, the offer is there again. */
    fun offer() = (found?.let { State.Offered(it.version) } ?: State.None).also { state.value = it }
}

/** Android's answer to an installation. */
class Installed : BroadcastReceiver() {
    override fun onReceive(context: Context, intent: Intent) = Update.answered(intent)
}
