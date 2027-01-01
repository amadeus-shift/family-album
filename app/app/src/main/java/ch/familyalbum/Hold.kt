package ch.familyalbum

import android.content.Context
import android.net.ConnectivityManager
import android.net.Network
import android.net.NetworkCapabilities
import android.os.Handler
import android.os.Looper

/** With less space than this no more pictures come. */
const val LITTLE = 1_500_000_000L

/**
 * Decides when albums wait: always while the phone is almost full, and in the background on a network that costs money,
 * unless the person allowed that. Also passes on that there is a network again.
 */
class Hold(private val context: Context, private val node: Node, private val visible: () -> Boolean) {
    private val handler = Handler(Looper.getMainLooper())
    private var costs = false
    private var held = false
    private val again = object : Runnable {
        override fun run() {
            handler.removeCallbacks(this)
            handler.postDelayed(this, 60_000)
            val hold = free(context) < LITTLE || costs && !visible() && !Prefs(context).mobileData
            if (hold != held) {
                held = hold
                node.hold(hold)
            }
        }
    }

    init {
        context.getSystemService(ConnectivityManager::class.java).registerDefaultNetworkCallback(object : ConnectivityManager.NetworkCallback() {
            override fun onAvailable(network: Network) = node.online()

            override fun onCapabilitiesChanged(network: Network, capabilities: NetworkCapabilities) {
                val now = !capabilities.hasCapability(NetworkCapabilities.NET_CAPABILITY_NOT_METERED)
                if (now != costs) {
                    costs = now
                    look()
                }
            }
        }, handler)
        look()
    }

    fun look() {
        handler.post(again)
    }
}
