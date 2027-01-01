package ch.familyalbum

import android.app.Activity
import android.app.KeyguardManager
import android.content.Intent
import android.hardware.biometrics.BiometricManager.Authenticators
import android.hardware.biometrics.BiometricPrompt
import android.os.Build
import android.os.CancellationSignal
import android.provider.Settings
import androidx.activity.compose.LocalActivity
import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.result.contract.ActivityResultContracts.StartActivityForResult
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.res.stringResource

fun interface Unlock {
    /** With `needed` nothing happens on a phone without a screen lock. */
    operator fun invoke(title: String, needed: Boolean, action: () -> Unit)
    operator fun invoke(title: String, action: () -> Unit) = invoke(title, true, action)
}

/** Asks for fingerprint, face or the screen lock of the phone. The action runs only after success. */
@Composable
fun rememberUnlock(): Unlock {
    val activity = LocalActivity.current!!
    var waiting by remember { mutableStateOf<(() -> Unit)?>(null) }
    var noLock by remember { mutableStateOf(false) }
    val launcher = rememberLauncherForActivityResult(StartActivityForResult()) {
        if (it.resultCode == Activity.RESULT_OK) waiting?.invoke()
        waiting = null
    }
    if (noLock) Ask(stringResource(R.string.no_lock), stringResource(R.string.no_lock_why), stringResource(R.string.set_lock), danger = false, onNo = { noLock = false }) {
        noLock = false
        activity.startActivity(Intent(Settings.ACTION_SECURITY_SETTINGS))
    }
    return Unlock { title, needed, action ->
        val keyguard = activity.getSystemService(KeyguardManager::class.java)
        if (!keyguard.isDeviceSecure) if (needed) noLock = true else action()
        else if (Build.VERSION.SDK_INT >= 30) BiometricPrompt.Builder(activity).setTitle(title)
            .setAllowedAuthenticators(Authenticators.BIOMETRIC_STRONG or Authenticators.DEVICE_CREDENTIAL).build()
            .authenticate(CancellationSignal(), activity.mainExecutor, object : BiometricPrompt.AuthenticationCallback() {
                override fun onAuthenticationSucceeded(result: BiometricPrompt.AuthenticationResult) = action()
            })
        else {
            waiting = action
            @Suppress("DEPRECATION") launcher.launch(keyguard.createConfirmDeviceCredentialIntent(title, null))
        }
    }
}
