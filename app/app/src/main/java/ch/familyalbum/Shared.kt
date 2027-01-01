package ch.familyalbum

import android.content.ContentProvider
import android.content.ContentValues
import android.content.Context
import android.content.Intent
import android.database.Cursor
import android.database.MatrixCursor
import android.net.Uri
import android.os.Handler
import android.os.HandlerThread
import android.os.ParcelFileDescriptor
import android.os.ProxyFileDescriptorCallback
import android.os.storage.StorageManager
import android.provider.OpenableColumns
import android.system.ErrnoException
import android.system.OsConstants
import android.webkit.MimeTypeMap
import java.io.FileNotFoundException
import java.time.format.DateTimeFormatter

private val naming = DateTimeFormatter.ofPattern("yyyy-MM-dd HH.mm.ss")

fun Photo.fileName() = naming.format(taken) + "." + (MimeTypeMap.getSingleton().getExtensionFromMimeType(type) ?: if (videoSeconds == null) "jpg" else "mp4")

/**
 * Hands originals to another app without ever writing them to disk in the clear: the other app
 * reads from a pipe, and every part is decrypted at that moment.
 */
class Shared : ContentProvider() {
    private val thread by lazy { HandlerThread("shared").apply { start() } }

    private fun photo(uri: Uri): Photo {
        val id = uri.pathSegments.firstOrNull()?.toLongOrNull()
        return (context!!.applicationContext as AlbumApp).node.timeline.value.photos().find { it.id == id } ?: throw FileNotFoundException()
    }

    override fun openFile(uri: Uri, mode: String): ParcelFileDescriptor {
        if (mode != "r") throw FileNotFoundException()
        val photo = photo(uri)
        val node = (context!!.applicationContext as AlbumApp).node
        val callback = object : ProxyFileDescriptorCallback() {
            override fun onGetSize() = photo.bytes

            override fun onRead(offset: Long, size: Int, data: ByteArray): Int = try {
                node.read(photo.id, offset, size).also { it.copyInto(data) }.size
            } catch (e: Exception) {
                throw ErrnoException("read", OsConstants.EIO, e)
            }

            override fun onRelease() = Unit
        }
        return context!!.getSystemService(StorageManager::class.java).openProxyFileDescriptor(ParcelFileDescriptor.MODE_READ_ONLY, callback, Handler(thread.looper))
    }

    override fun query(uri: Uri, projection: Array<String>?, selection: String?, args: Array<String>?, order: String?): Cursor {
        val photo = photo(uri)
        val columns = projection ?: arrayOf(OpenableColumns.DISPLAY_NAME, OpenableColumns.SIZE)
        return MatrixCursor(columns, 1).apply {
            addRow(columns.map { if (it == OpenableColumns.DISPLAY_NAME) photo.fileName() else if (it == OpenableColumns.SIZE) photo.bytes else null })
        }
    }

    override fun getType(uri: Uri) = photo(uri).type

    override fun onCreate() = true

    override fun insert(uri: Uri, values: ContentValues?) = null

    override fun update(uri: Uri, values: ContentValues?, selection: String?, args: Array<String>?) = 0

    override fun delete(uri: Uri, selection: String?, args: Array<String>?) = 0
}

fun Context.share(photos: List<Photo>) {
    val uris = photos.map { Uri.Builder().scheme("content").authority("$packageName.shared").appendPath(it.id.toString()).appendPath(it.fileName()).build() }
    val types = photos.map { it.type.substringBefore('/') }.distinct()
    val intent = Intent(if (uris.size == 1) Intent.ACTION_SEND else Intent.ACTION_SEND_MULTIPLE).apply {
        type = if (photos.size == 1) photos[0].type else types.singleOrNull()?.plus("/*") ?: "*/*"
        if (uris.size == 1) putExtra(Intent.EXTRA_STREAM, uris[0]) else putParcelableArrayListExtra(Intent.EXTRA_STREAM, ArrayList(uris))
        clipData = android.content.ClipData.newRawUri(null, uris[0]).apply { uris.drop(1).forEach { addItem(android.content.ClipData.Item(it)) } }
        addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION)
    }
    startActivity(Intent.createChooser(intent, null))
}

fun List<Block>.photos() = flatMap { if (it is Block.Single) it.photos else (it as Block.Trip).photos }
