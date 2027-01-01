package ch.familyalbum

import android.graphics.Bitmap
import android.net.Uri
import android.provider.DocumentsContract
import android.util.Log
import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.result.contract.ActivityResultContracts.CreateDocument
import androidx.activity.result.contract.ActivityResultContracts.OpenDocumentTree
import androidx.compose.foundation.Canvas
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.aspectRatio
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.lazy.grid.GridCells
import androidx.compose.foundation.lazy.grid.GridItemSpan
import androidx.compose.foundation.lazy.grid.LazyVerticalGrid
import androidx.compose.foundation.lazy.grid.items
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Checkbox
import androidx.compose.material3.LinearWavyProgressIndicator
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.material3.TopAppBarDefaults
import androidx.compose.material3.rememberTopAppBarState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.produceState
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.shadow
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.asImageBitmap
import androidx.compose.ui.graphics.drawscope.drawIntoCanvas
import androidx.compose.ui.graphics.nativeCanvas
import androidx.compose.ui.input.nestedscroll.nestedScroll
import androidx.compose.ui.platform.LocalConfiguration
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.pluralStringResource
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.IntOffset
import androidx.compose.ui.unit.IntSize
import androidx.compose.ui.unit.dp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import java.io.IOException
import kotlin.math.roundToInt
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.SupervisorJob
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.launch

/** An export goes on while the person looks at something else in the app. */
object Export {
    sealed interface State {
        data class Running(val album: Long, val progress: Float) : State
        data class Done(val album: Long) : State
        data class Failed(val album: Long) : State
    }

    val state = MutableStateFlow<State?>(null)
    private val scope = CoroutineScope(SupervisorJob() + Dispatchers.IO)

    fun start(album: Long, work: suspend ((Float) -> Unit) -> Unit) {
        if (state.value is State.Running) return
        state.value = State.Running(album, 0f)
        scope.launch {
            state.value = try {
                work { state.value = State.Running(album, it) }
                State.Done(album)
            } catch (e: Exception) {
                Log.w("FamilyAlbum", "export did not work", e)
                State.Failed(album)
            }
        }
    }
}

@Composable
fun ExportPage(album: Album, node: Node, onBook: () -> Unit, back: () -> Unit) {
    val context = LocalContext.current
    val state by Export.state.collectAsStateWithLifecycle()
    val folder = rememberLauncherForActivityResult(OpenDocumentTree()) { uri: Uri? ->
        if (uri != null) Export.start(album.id) { context.applicationContext.writeOriginals(album, uri, node, it) }
    }
    Page(stringResource(R.string.export), back) {
        Column(verticalArrangement = Arrangement.spacedBy(3.dp)) {
            Choice(stringResource(R.string.book), stringResource(R.string.book_what), group(0, 2), start = { Sign(Icons.book) }, onClick = onBook)
            Choice(stringResource(R.string.originals), stringResource(R.string.originals_what), group(1, 2), start = { Sign(Icons.photos) }) { if (state !is Export.State.Running) folder.launch(null) }
        }
        Text(stringResource(R.string.not_encrypted), Modifier.padding(8.dp, 16.dp), MaterialTheme.colorScheme.onSurfaceVariant)
        Progress(state, album.id)
    }
}

@Composable
private fun Progress(state: Export.State?, album: Long) = Column(Modifier.padding(8.dp)) {
    when (state) {
        is Export.State.Running -> if (state.album == album) {
            LinearWavyProgressIndicator({ state.progress }, Modifier.fillMaxWidth().height(12.dp))
            Text(stringResource(R.string.exporting), Modifier.padding(top = 8.dp), MaterialTheme.colorScheme.onSurfaceVariant)
        }
        is Export.State.Done -> if (state.album == album) Text(stringResource(R.string.exported), color = MaterialTheme.colorScheme.primary, style = MaterialTheme.typography.titleMediumEmphasized)
        is Export.State.Failed -> if (state.album == album) Text(stringResource(R.string.export_failed), color = MaterialTheme.colorScheme.error, style = MaterialTheme.typography.titleMediumEmphasized)
        null -> {}
    }
}

@Composable
fun BookPage(album: Album, node: Node, previews: Previews, back: () -> Unit) {
    val state by Export.state.collectAsStateWithLifecycle()
    val context = LocalContext.current
    val locale = LocalConfiguration.current.locales[0]
    val all by produceState(emptyList<Pair<Photo, Comment>>(), album.id) {
        value = album.photos.filter { it.comments > 0 && it.videoSeconds == null }.flatMap { photo -> node.comments(photo.id).map { photo to it } }
    }
    // Nobody finds a comment in print that was not meant for it.
    var chosen by rememberSaveable { mutableStateOf(longArrayOf()) }
    var choosing by rememberSaveable { mutableStateOf(false) }
    val pages = remember(album, chosen, all) { book(album, all.filter { it.second.id in chosen }.groupBy({ it.first.id }, { it.second }), locale) }
    val save = rememberLauncherForActivityResult(CreateDocument("application/pdf")) { uri: Uri? ->
        if (uri != null) Export.start(album.id) { progress ->
            try {
                context.contentResolver.openOutputStream(uri)?.buffered()?.use { writeBook(pages, node, it, progress) } ?: throw IOException("cannot be written")
            } catch (e: Exception) {
                runCatching { DocumentsContract.deleteDocument(context.contentResolver, uri) }
                throw e
            }
        }
    }
    val bar = TopAppBarDefaults.exitUntilCollapsedScrollBehavior(rememberTopAppBarState())
    Column(Modifier.fillMaxSize().background(MaterialTheme.colorScheme.background).nestedScroll(bar.nestedScrollConnection)) {
        Title(stringResource(R.string.book), bar, back)
        LazyVerticalGrid(
            GridCells.Adaptive(150.dp), Modifier.weight(1f), contentPadding = PaddingValues(16.dp, 4.dp, 16.dp, 16.dp),
            verticalArrangement = Arrangement.spacedBy(14.dp), horizontalArrangement = Arrangement.spacedBy(14.dp),
        ) {
            items(pages) { PagePreview(it, previews) }
            item(span = { GridItemSpan(maxLineSpan) }) {
                Text(pluralStringResource(R.plurals.pages, pages.size, pages.size), Modifier.fillMaxWidth(), MaterialTheme.colorScheme.onSurfaceVariant, textAlign = TextAlign.Center)
            }
        }
        Column(Modifier.navigationBarsPadding().padding(16.dp, 8.dp)) {
            if (state is Export.State.Running || state is Export.State.Done || state is Export.State.Failed) Progress(state, album.id)
            if (all.isNotEmpty()) BigButton(stringResource(R.string.comments_in_book, chosen.size, all.size), quiet = true) { choosing = true }
            BigButton(stringResource(R.string.save_pdf), enabled = pages.isNotEmpty() && state !is Export.State.Running) { save.launch("${album.title}.pdf") }
        }
    }
    if (choosing) Sheet(stringResource(R.string.which_comments), { choosing = false }) {
        all.forEachIndexed { i, (photo, comment) ->
            val on = comment.id in chosen
            Choice(
                comment.text, comment.by, group(i, all.size), start = { Box(Modifier.padding(2.dp).aspectRatioBox()) { Preview(photo.id, previews, null, RoundedCornerShape(12.dp)) } },
                end = { Checkbox(on, null) },
            ) { chosen = if (on) chosen.filter { it != comment.id }.toLongArray() else chosen + comment.id }
        }
        BigButton(stringResource(R.string.done), Modifier.padding(top = 12.dp)) { choosing = false }
    }
}

private fun Modifier.aspectRatioBox() = height(48.dp).aspectRatio(1f)

/** A page as it will come out of the printer, drawn with the small pictures. */
@Composable
private fun PagePreview(page: Paper, previews: Previews) {
    val pictures by produceState(emptyMap<Long, Bitmap>(), page) {
        value = page.parts.filterIsInstance<Part.Picture>().mapNotNull { part -> previews.load(part.photo.id)?.let { part.photo.id to it } }.toMap()
    }
    val missing = MaterialTheme.colorScheme.surfaceContainerHighest
    Canvas(Modifier.fillMaxWidth().aspectRatio(PAPER_WIDTH / PAPER_HEIGHT).shadow(3.dp).background(Color.White)) {
        val scale = size.width / PAPER_WIDTH
        for (part in page.parts) when (part) {
            is Part.Words -> drawIntoCanvas { part.draw(it.nativeCanvas, scale) }
            is Part.Picture -> {
                val at = Offset(part.place.left * scale, part.place.top * scale)
                val picture = pictures[part.photo.id]
                if (picture == null) drawRect(missing, at, androidx.compose.ui.geometry.Size(part.place.width() * scale, part.place.height() * scale))
                else drawImage(
                    picture.asImageBitmap(), dstOffset = IntOffset(at.x.roundToInt(), at.y.roundToInt()),
                    dstSize = IntSize((part.place.width() * scale).roundToInt(), (part.place.height() * scale).roundToInt()),
                )
            }
        }
    }
}
