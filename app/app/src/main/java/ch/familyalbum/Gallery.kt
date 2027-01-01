package ch.familyalbum

import android.content.ContentValues
import android.content.Context
import android.os.Build
import android.os.Environment
import android.provider.MediaStore
import android.util.Log
import android.widget.Toast
import androidx.annotation.RequiresApi
import java.io.IOException
import java.io.OutputStream
import java.time.ZoneId
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.SupervisorJob
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.update
import kotlinx.coroutines.launch
import kotlinx.coroutines.sync.Mutex
import kotlinx.coroutines.sync.withLock

/** Puts untouched originals into the storage of the phone, where every gallery finds them. */
object Gallery {
    /** Older Androids would want a permission for the whole storage. */
    val possible = Build.VERSION.SDK_INT >= 29

    val state = MutableStateFlow<Adding?>(null)
    private val scope = CoroutineScope(SupervisorJob() + Dispatchers.IO)
    private val one = Mutex()

    fun save(context: Context, photos: List<Photo>, node: Node) {
        if (Build.VERSION.SDK_INT < 29) return
        val app = context.applicationContext
        state.update { Adding(it?.done ?: 0, (it?.total ?: 0) + photos.size, it?.failed ?: 0) }
        scope.launch {
            one.withLock {
                for (photo in photos) {
                    val worked = runCatching { app.store(photo, node) }.onFailure { Log.w("FamilyAlbum", "could not save a picture", it) }.isSuccess
                    state.update { it?.copy(done = it.done + 1, failed = it.failed + if (worked) 0 else 1) }
                }
            }
            val end = state.value?.takeIf { it.done >= it.total } ?: return@launch
            state.value = null
            val words = if (end.failed == 0) app.getString(R.string.in_gallery) else app.resources.getQuantityString(R.plurals.not_in_gallery, end.failed, end.failed)
            launch(Dispatchers.Main) { Toast.makeText(app, words, Toast.LENGTH_LONG).show() }
        }
    }

    @RequiresApi(29)
    private fun Context.store(photo: Photo, node: Node) {
        val all = if (photo.videoSeconds == null) MediaStore.Images.Media.getContentUri(MediaStore.VOLUME_EXTERNAL_PRIMARY) else MediaStore.Video.Media.getContentUri(MediaStore.VOLUME_EXTERNAL_PRIMARY)
        val about = ContentValues().apply {
            put(MediaStore.MediaColumns.DISPLAY_NAME, photo.fileName())
            put(MediaStore.MediaColumns.MIME_TYPE, photo.type)
            put(MediaStore.MediaColumns.RELATIVE_PATH, "${Environment.DIRECTORY_PICTURES}/${getString(R.string.app_name)}")
            put(MediaStore.MediaColumns.DATE_TAKEN, photo.taken.atZone(ZoneId.systemDefault()).toInstant().toEpochMilli())
            // Nobody sees it half written.
            put(MediaStore.MediaColumns.IS_PENDING, 1)
        }
        val file = contentResolver.insert(all, about) ?: throw IOException("no file")
        try {
            (contentResolver.openOutputStream(file) ?: throw IOException("cannot be written")).use { node.copy(photo, it) }
            contentResolver.update(file, ContentValues().apply { put(MediaStore.MediaColumns.IS_PENDING, 0) }, null, null)
        } catch (e: Exception) {
            contentResolver.delete(file, null, null)
            throw e
        }
    }
}

/** Writes the original, byte for byte. Fails if it is not completely here. */
fun Node.copy(photo: Photo, out: OutputStream) {
    var at = 0L
    while (at < photo.bytes) {
        val part = read(photo.id, at, minOf(4L * 1024 * 1024, photo.bytes - at).toInt())
        if (part.isEmpty()) throw IOException("original ends too early")
        out.write(part)
        at += part.size
    }
}
