package ch.familyalbum

import android.content.Intent
import android.net.Uri
import android.os.Bundle
import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
import androidx.activity.enableEdgeToEdge
import androidx.core.content.IntentCompat

class MainActivity : ComponentActivity() {
    private val incoming = Incoming()

    override fun onCreate(savedInstanceState: Bundle?) {
        enableEdgeToEdge()
        super.onCreate(savedInstanceState)
        if (savedInstanceState == null) take(intent)
        val prefs = Prefs(this)
        Guard.cover(this, prefs.guarded)
        setContent { AppTheme { Guarded(prefs) { Root((application as AlbumApp).node, incoming) } } }
    }

    override fun onStart() {
        super.onStart()
        if (!turning) Guard.comeBack()
        turning = false
    }

    override fun onResume() {
        super.onResume()
        Guard.back()
    }

    override fun onStop() {
        super.onStop()
        turning = isChangingConfigurations
    }

    @Deprecated("Everything that is opened for a result comes through here")
    override fun startActivityForResult(intent: Intent, requestCode: Int, options: Bundle?) {
        if (requestCode >= 0) Guard.errand()
        @Suppress("DEPRECATION") super.startActivityForResult(intent, requestCode, options)
    }

    private companion object {
        /** The phone was turned: the activity is a new one, but nobody was away. */
        var turning = false
    }

    override fun onNewIntent(intent: Intent) {
        super.onNewIntent(intent)
        take(intent)
    }

    private fun take(intent: Intent) {
        if (intent.hasExtra(Notices.PHOTO)) incoming.photo = intent.getLongExtra(Notices.PHOTO, 0)
        if (intent.hasExtra(Notices.FAMILY)) incoming.toFamily = intent.getLongExtra(Notices.FAMILY, 0)
        incoming.files = when (intent.action) {
            Intent.ACTION_SEND -> listOfNotNull(IntentCompat.getParcelableExtra(intent, Intent.EXTRA_STREAM, Uri::class.java))
            Intent.ACTION_SEND_MULTIPLE -> IntentCompat.getParcelableArrayListExtra(intent, Intent.EXTRA_STREAM, Uri::class.java).orEmpty()
            else -> return
        }.filter { it.scheme == "content" && it.authority != "$packageName.shared" }
    }
}
