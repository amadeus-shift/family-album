package ch.familyalbum

import android.content.BroadcastReceiver
import android.content.Context
import android.content.Intent
import android.net.Uri
import android.util.Log
import kotlinx.coroutines.runBlocking

/**
 * Two emulators cannot scan each other. Only in debug builds, and only for adb:
 * `am broadcast -n ch.familyalbum.debug/ch.familyalbum.Test` logs an invitation, with `--es code … --es name …` it joins,
 * with `--ez add true` it puts all pictures from the folder `many` of its external files into the timeline,
 * with `--ez confirm true` it lets everybody in who waits, because nobody can unlock the emulator.
 */
class Test : BroadcastReceiver() {
    override fun onReceive(context: Context, intent: Intent) {
        val node = (context.applicationContext as AlbumApp).node
        val pending = goAsync()
        Thread {
            val code = intent.getStringExtra("code")
            val ticket = code?.let(node::read)
            when {
                intent.hasExtra("add") -> node.add(context.getExternalFilesDir("many")!!.listFiles()!!.sorted().map(Uri::fromFile), null)
                intent.hasExtra("confirm") -> node.family.value.requests.forEach(node::confirm)
                code == null -> Log.w("FamilyAlbum", "ticket ${runBlocking { node.invite(intent.getBooleanExtra("own", false)) }}")
                ticket == null -> Log.w("FamilyAlbum", "not a ticket")
                else -> node.join(ticket, intent.getStringExtra("name") ?: ticket.invitedBy)
            }
            pending.finish()
        }.start()
    }
}
