package ch.familyalbum

import android.content.Context
import android.net.Uri
import androidx.compose.animation.AnimatedVisibility
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.animation.slideInVertically
import androidx.compose.animation.slideOutVertically
import androidx.compose.foundation.Image
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.FloatingToolbarDefaults
import androidx.compose.material3.HorizontalFloatingToolbar
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButton
import androidx.compose.material3.IconButtonDefaults
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.produceState
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.asImageBitmap
import androidx.compose.ui.layout.ContentScale
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.pluralStringResource
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.IntOffset
import androidx.compose.ui.unit.dp
import androidx.core.content.edit
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import java.time.LocalDate
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext

/** Everything the app remembers besides the album itself. */
class Prefs(context: Context) {
    private val store = context.getSharedPreferences("app", Context.MODE_PRIVATE)

    var lastAlbum: Long
        get() = store.getLong("lastAlbum", NONE)
        set(value) = store.edit { putLong("lastAlbum", value) }
    var noTrip: Long
        get() = store.getLong("noTrip", NONE)
        set(value) = store.edit { putLong("noTrip", value) }
    var mobileData: Boolean
        get() = store.getBoolean("mobileData", false)
        set(value) = store.edit { putBoolean("mobileData", value) }
    var background: Boolean
        get() = store.getBoolean("background", true)
        set(value) = store.edit { putBoolean("background", value) }
    /** Whether the app opens only with the fingerprint or the screen lock. */
    var guarded: Boolean
        get() = store.getBoolean("guarded", false)
        set(value) = store.edit { putBoolean("guarded", value) }
    var askedForNotices: Boolean
        get() = store.getBoolean("askedForNotices", false)
        set(value) = store.edit { putBoolean("askedForNotices", value) }
}

fun List<Album>.shown() = filter { it.year == null && it.deleted == null }

val Album.first: LocalDate? get() = away?.first ?: photos.firstOrNull()?.day
val Album.last: LocalDate? get() = away?.last ?: photos.lastOrNull()?.day
val Album.face: Long? get() = cover?.takeIf { id -> photos.any { it.id == id } } ?: photos.getOrNull(photos.size / 3)?.id

/** What can be done with the chosen pictures, floating at the bottom. */
@Composable
fun SelectionBar(selection: Selection, photos: List<Photo>, node: Node, previews: Previews, modifier: Modifier) {
    val context = LocalContext.current
    val chosen = photos.filter { it.id in selection.ids }
    var moving by rememberSaveable { mutableStateOf(false) }
    var deleting by rememberSaveable { mutableStateOf(false) }
    val spatial = MaterialTheme.motionScheme.defaultSpatialSpec<IntOffset>()
    val effects = MaterialTheme.motionScheme.defaultEffectsSpec<Float>()
    AnimatedVisibility(selection.active, modifier.leaving(selection::clear, selection.active), slideInVertically(spatial) { it } + fadeIn(effects), slideOutVertically(spatial) { it } + fadeOut(effects)) {
        HorizontalFloatingToolbar(true, Modifier.height(64.dp), colors = FloatingToolbarDefaults.vibrantFloatingToolbarColors()) {
            Action(Icons.close, R.string.cancel, onClick = selection::clear)
            Text(chosen.size.toString(), Modifier.align(Alignment.CenterVertically).padding(horizontal = 8.dp), style = MaterialTheme.typography.titleLargeEmphasized)
            Action(Icons.albums, R.string.into_album) { moving = true }
            Action(Icons.share, R.string.share) { context.share(chosen) }
            if (Gallery.possible) Action(Icons.download, R.string.to_gallery) { Gallery.save(context, chosen, node); selection.clear() }
            if (chosen.all { it.mayDelete }) Action(Icons.delete, R.string.delete_all) { deleting = true }
        }
    }
    if (moving && chosen.isNotEmpty()) ChooseAlbum(
        pluralStringResource(R.plurals.move, chosen.size, chosen.size), chosen.map { it.day }, node, previews,
        pictures = { chosen.take(4).forEach { Box(Modifier.size(72.dp)) { Preview(it.id, previews, null, RoundedCornerShape(16.dp)) } } }, close = { moving = false },
    ) {
        node.move(chosen.map(Photo::id), it)
        selection.clear()
    }
    if (deleting && chosen.isNotEmpty()) AskDelete(chosen, node, { deleting = false }) {
        node.delete(chosen.map(Photo::id))
        deleting = false
        selection.clear()
    }
}

@Composable
fun Action(icon: androidx.compose.ui.graphics.vector.ImageVector, name: Int, onClick: () -> Unit) =
    IconButton(onClick, IconButtonDefaults.shapes()) { Icon(icon, stringResource(name)) }

/** It takes the pictures from everybody. So for more than one of one's own the phone has to be unlocked. */
@Composable
fun AskDelete(photos: List<Photo>, node: Node, no: () -> Unit, yes: () -> Unit) {
    val family by node.family.collectAsStateWithLifecycle()
    val unlock = rememberUnlock()
    val title = pluralStringResource(R.plurals.delete_ask, photos.size, photos.size)
    val why = stringResource(R.string.delete_why) + "\n" + stringResource(R.string.bin) + ": " + pluralStringResource(R.plurals.gone_in, 30, 30)
    Ask(title, why, stringResource(R.string.delete_all), onNo = no) {
        if (photos.size > 1 || photos.any { it.by != family.self.name }) unlock(title, false, yes) else yes()
    }
}

/** Files from the picker or from another app; the one question is where they go. */
@Composable
fun Add(files: List<Uri>, node: Node, previews: Previews, close: () -> Unit) {
    val families by node.families.collectAsStateWithLifecycle()
    val family by node.family.collectAsStateWithLifecycle()
    val into = family.name.takeIf { families.size > 1 }
    val context = LocalContext.current
    val days by produceState(emptyList<LocalDate>(), files) { value = withContext(Dispatchers.IO) { files.mapNotNull { runCatching { context.taken(it).toLocalDate() }.getOrNull() } } }
    ChooseAlbum(
        pluralStringResource(R.plurals.add, files.size, files.size), days, node, previews,
        pictures = { files.take(4).forEach { Small(it) } }, close = close, into = into,
    ) { node.add(files, it) }
}

@Composable
private fun Small(file: Uri) {
    val context = LocalContext.current
    val picture by produceState<android.graphics.Bitmap?>(null, file) { value = withContext(Dispatchers.IO) { runCatching { context.thumbnail(file) }.getOrNull() } }
    val place = Modifier.size(72.dp).clip(RoundedCornerShape(16.dp))
    picture?.let { Image(it.asImageBitmap(), null, place, contentScale = ContentScale.Crop) } ?: Box(place)
}

/** One tap decides. On top the album that fits the date, then the one used last. */
@Composable
fun ChooseAlbum(
    title: String, days: List<LocalDate>, node: Node, previews: Previews, pictures: @Composable () -> Unit, close: () -> Unit, into: String? = null, onChosen: (Long?) -> Unit,
) {
    val prefs = Prefs(LocalContext.current)
    val scope = rememberCoroutineScope()
    val albums by node.albums.collectAsStateWithLifecycle()
    var naming by rememberSaveable { mutableStateOf(false) }
    var name by rememberSaveable { mutableStateOf("") }
    fun choose(album: Long?) {
        if (album != null) prefs.lastAlbum = album
        onChosen(album)
        close()
    }
    Sheet(if (naming) stringResource(R.string.new_album) else title, close) {
        if (naming) {
            val create = { if (name.isNotBlank()) scope.launch { node.newAlbum(name.trim())?.let(::choose) } }
            NameField(name, stringResource(R.string.album_name), focused = true, onDone = { create() }) { name = it }
            if (days.isNotEmpty()) Text(range(days.min(), days.max()), Modifier.padding(16.dp, 4.dp), MaterialTheme.colorScheme.onSurfaceVariant)
            BigButton(stringResource(R.string.create_album), Modifier.padding(top = 12.dp), enabled = name.isNotBlank()) { create() }
            return@Sheet
        }
        // With several families nobody should have to guess who will see the pictures.
        into?.let { Text(stringResource(R.string.seen_by, it), Modifier.padding(8.dp, 0.dp, 8.dp, 12.dp), MaterialTheme.colorScheme.onSurfaceVariant) }
        Row(Modifier.padding(8.dp, 0.dp, 8.dp, 16.dp), Arrangement.spacedBy(6.dp)) { pictures() }
        // An album that is not on this phone cannot take anything in.
        val open = remember(albums) { albums.shown().filter { it.away == null && !it.leaving }.sortedByDescending { it.last ?: LocalDate.MAX } }
        fun fits(album: Album) = days.isNotEmpty() && album.first != null && days.count { it >= album.first!!.minusDays(1) && it <= album.last!!.plusDays(1) } * 2 > days.size
        val sorted = open.sortedByDescending { if (fits(it)) 2 else if (it.id == prefs.lastAlbum) 1 else 0 }
        val count = sorted.size + 2
        Choice(stringResource(R.string.new_album), stringResource(R.string.new_album_what), group(0, count), start = { Sign(Icons.plus) }) { naming = true }
        sorted.forEachIndexed { i, album ->
            val why = when {
                fits(album) -> stringResource(R.string.fits_date)
                album.id == prefs.lastAlbum -> stringResource(R.string.last_used)
                else -> pluralStringResource(R.plurals.pictures, album.count, album.count)
            }
            Choice(album.title, why, group(i + 1, count), start = { AlbumFace(album, previews) }) { choose(album.id) }
        }
        Choice(stringResource(R.string.only_timeline), stringResource(R.string.only_timeline_what), group(count - 1, count), start = { Sign(Icons.grid) }) { choose(null) }
    }
}

@Composable
fun AlbumFace(album: Album, previews: Previews) = Box(Modifier.size(52.dp)) {
    val shape = RoundedCornerShape(14.dp)
    album.face?.let { Preview(it, previews, null, shape) }
        ?: album.away?.cover?.let { Image(it.asImageBitmap(), null, Modifier.size(52.dp).clip(shape), contentScale = ContentScale.Crop, colorFilter = grey) }
        ?: Sign(Icons.albums)
}
