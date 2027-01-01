package ch.familyalbum

import android.content.Context

/**
 * Shows an invented family unless told otherwise. `adb shell setprop debug.familyalbum http://127.0.0.1:5000`
 * uses Holochain with a server on the PC for finding each other, `volla` with the servers of Volla.
 */
fun createNode(context: Context): Node {
    val choice = property("debug.familyalbum")
    return when {
        choice.startsWith("http") -> HolochainNode(context, Servers(choice, choice))
        choice == "volla" -> HolochainNode(context, volla)
        else -> SampleNode()
    }
}

/** Only for trying out: an address on the PC that answers like GitHub. */
fun releases(): String? = property("debug.familyalbum.releases").ifEmpty { null }

/** Only for trying out: where the PC keeps the Holochain part. */
fun parts() = property("debug.familyalbum.parts")

private fun property(name: String) = Runtime.getRuntime().exec(arrayOf("getprop", name)).inputStream.bufferedReader().readText().trim()
