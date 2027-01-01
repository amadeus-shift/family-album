package ch.familyalbum

import android.app.Activity
import android.os.Build
import android.os.SystemClock
import android.view.WindowManager
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.safeDrawingPadding
import androidx.compose.foundation.layout.size
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialTheme
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.saveable.rememberSaveableStateHolder
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.dp
import androidx.lifecycle.compose.LifecycleResumeEffect

/** Keeps the app closed until the person holding the phone has shown that it is theirs. Off unless switched on. */
object Guard {
    /** For choosing a picture, which happens in another app. */
    private const val ERRAND = 5 * 60_000L
    private var open by mutableStateOf(false)
    private var sent = -ERRAND

    fun closed(prefs: Prefs) = prefs.guarded && !open

    fun open() {
        open = true
    }

    /** The app itself opens something that it waits for. */
    fun errand() {
        sent = SystemClock.elapsedRealtime()
    }

    /** Whoever opens the app again has to unlock it, unless they only come back from an errand. */
    fun comeBack() {
        if (SystemClock.elapsedRealtime() - sent > ERRAND) open = false
    }

    fun back() {
        sent = -ERRAND
    }

    /** Not even the overview of the open apps shows a picture then. */
    fun cover(activity: Activity, on: Boolean) {
        if (Build.VERSION.SDK_INT >= 33) activity.setRecentsScreenshotEnabled(!on)
        else if (on) activity.window.addFlags(WindowManager.LayoutParams.FLAG_SECURE)
        else activity.window.clearFlags(WindowManager.LayoutParams.FLAG_SECURE)
    }
}

@Composable
fun Guarded(prefs: Prefs, content: @Composable () -> Unit) {
    val holder = rememberSaveableStateHolder()
    if (Guard.closed(prefs)) Closed() else holder.SaveableStateProvider("open", content)
}

@Composable
private fun Closed() {
    val unlock = rememberUnlock()
    val title = stringResource(R.string.unlock)
    var asked by rememberSaveable { mutableStateOf(false) }
    // Without a screen lock there is nothing left to ask for; taking it off needs the old one.
    val ask = { unlock(title, false) { Guard.open() } }
    LifecycleResumeEffect(Unit) {
        if (!asked) {
            asked = true
            ask()
        }
        onPauseOrDispose {}
    }
    Column(
        Modifier.fillMaxSize().background(MaterialTheme.colorScheme.background).safeDrawingPadding().padding(24.dp),
        Arrangement.Center, Alignment.CenterHorizontally,
    ) {
        Icon(Icons.lock, null, Modifier.size(96.dp), MaterialTheme.colorScheme.primary)
        BigButton(title, Modifier.padding(top = 48.dp), onClick = ask)
    }
}
