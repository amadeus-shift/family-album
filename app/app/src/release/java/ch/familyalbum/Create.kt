package ch.familyalbum

import android.content.Context

/** Where new versions are. */
fun releases(): String? = "https://api.github.com/repos/amadeus-shift/leporello/releases/latest"

/** What belongs to this version. */
fun parts() = "https://github.com/amadeus-shift/leporello/releases/download/v${BuildConfig.VERSION_NAME}/"

fun createNode(context: Context): Node = HolochainNode(context, volla)
