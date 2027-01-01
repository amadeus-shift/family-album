package ch.familyalbum

import android.graphics.Bitmap
import android.util.LruCache
import androidx.compose.animation.core.animateDpAsState
import androidx.compose.animation.core.animateFloatAsState
import androidx.compose.foundation.Image
import androidx.compose.foundation.background
import androidx.compose.foundation.combinedClickable
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.interaction.collectIsPressedAsState
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.aspectRatio
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialShapes
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.material3.toShape
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.produceState
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.Saver
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Shape
import androidx.compose.ui.graphics.asImageBitmap
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.hapticfeedback.HapticFeedbackType
import androidx.compose.ui.layout.ContentScale
import androidx.compose.ui.platform.LocalConfiguration
import androidx.compose.ui.platform.LocalHapticFeedback
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.selected
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import java.time.LocalDate
import java.time.format.DateTimeFormatter
import java.time.temporal.TemporalAccessor
import java.util.Locale
import kotlinx.coroutines.delay

const val GAP = 4

/** The last few hundred previews stay in memory, so scrolling back shows them at once. */
class Previews(private val node: Node) {
    private val cache = object : LruCache<Long, Bitmap>(128 * 1024) {
        override fun sizeOf(key: Long, value: Bitmap) = value.byteCount / 1024
    }

    fun ready(photo: Long): Bitmap? = cache[photo]

    suspend fun load(photo: Long): Bitmap? = cache[photo] ?: node.preview(photo)?.also { cache.put(photo, it) }
}

@Composable
fun Preview(photo: Long, previews: Previews, description: String?, shape: Shape, modifier: Modifier = Modifier) {
    val bitmap by produceState(previews.ready(photo), photo) {
        // A picture is often known before its preview has arrived.
        var wait = 500L
        while (true) {
            value = previews.load(photo)
            if (value != null) break
            delay(wait)
            wait = minOf(wait * 2, 4_000)
        }
    }
    val place = modifier.fillMaxSize().clip(shape).background(MaterialTheme.colorScheme.surfaceContainerHighest)
    bitmap?.let { Image(remember(it) { it.asImageBitmap() }, description, place, contentScale = ContentScale.Crop) } ?: Box(place)
}

/** Pictures picked with a long press. */
class Selection(start: Set<Long> = emptySet()) {
    var ids by mutableStateOf(start)
        private set
    val active get() = ids.isNotEmpty()

    fun toggle(photo: Long) {
        ids = if (photo in ids) ids - photo else ids + photo
    }

    fun clear() {
        ids = emptySet()
    }

    companion object {
        val saver = Saver<Selection, LongArray>({ it.ids.toLongArray() }, { Selection(it.toSet()) })
    }
}

/** Under the finger a picture shrinks a little and its corners get rounder, then it springs back. */
class Press(val source: MutableInteractionSource, val corner: Dp, val scale: () -> Float)

@Composable
fun rememberPress(corner: Dp, pressedCorner: Dp): Press {
    val source = remember { MutableInteractionSource() }
    val pressed by source.collectIsPressedAsState()
    val rounding by animateDpAsState(if (pressed) pressedCorner else corner, MaterialTheme.motionScheme.fastSpatialSpec())
    val scale = animateFloatAsState(if (pressed) .95f else 1f, MaterialTheme.motionScheme.fastSpatialSpec())
    return Press(source, rounding.coerceAtLeast(0.dp), scale::value)
}

fun Modifier.pressed(press: Press) = graphicsLayer {
    scaleX = press.scale()
    scaleY = press.scale()
}

@Composable
fun PhotoRow(photos: List<Photo>, columns: Int, album: Long, previews: Previews, selection: Selection?, onPhoto: (Photo) -> Unit, modifier: Modifier) {
    val haptic = LocalHapticFeedback.current
    Row(modifier.fillMaxWidth().padding(bottom = GAP.dp), Arrangement.spacedBy(GAP.dp)) {
        photos.forEach { photo ->
            val chosen = selection != null && photo.id in selection.ids
            val press = rememberPress(if (chosen) 28.dp else 12.dp, 30.dp)
            val shape = RoundedCornerShape(press.corner)
            val shrink by animateDpAsState(if (chosen) 8.dp else 0.dp, MaterialTheme.motionScheme.fastSpatialSpec())
            fun toggle() {
                selection!!.toggle(photo.id)
                haptic.performHapticFeedback(if (photo.id in selection.ids) HapticFeedbackType.ToggleOn else HapticFeedbackType.ToggleOff)
            }
            val name = stringResource(if (photo.videoSeconds == null) R.string.photo_on else R.string.video_on, date(photo.day, "d. MMMM y"))
            Box(Modifier.weight(1f).aspectRatio(1f).pressed(press).semantics { if (selection?.active == true) selected = chosen }.combinedClickable(
                press.source, null, onLongClickLabel = stringResource(R.string.select).takeIf { selection != null },
                onLongClick = if (selection != null) ::toggle else null,
            ) { if (selection?.active == true) toggle() else onPhoto(photo) }.padding(shrink.coerceAtLeast(0.dp))) {
                Preview(photo.id, previews, name, shape, Modifier.shared(album to photo.id, shape))
                photo.videoSeconds?.takeIf { columns < 5 }?.let { Length(it, Modifier.align(Alignment.BottomEnd)) }
                if (chosen) Box(Modifier.padding(6.dp).size(28.dp).background(MaterialTheme.colorScheme.primary, MaterialShapes.Cookie9Sided.toShape()), Alignment.Center) {
                    Icon(Icons.check, null, Modifier.size(18.dp), MaterialTheme.colorScheme.onPrimary)
                }
            }
        }
        repeat(columns - photos.size) { Spacer(Modifier.weight(1f)) }
    }
}

@Composable
private fun Length(seconds: Int, modifier: Modifier) = Text(
    "▶ ${length(seconds)}",
    modifier.padding(6.dp).background(Color.Black.copy(alpha = .6f), RoundedCornerShape(50)).padding(8.dp, 2.dp),
    color = Color.White, style = MaterialTheme.typography.labelSmallEmphasized,
)

fun length(seconds: Int) = "%d:%02d".format(seconds / 60, seconds % 60)

@Composable
fun date(day: TemporalAccessor, pattern: String): String {
    val locale: Locale = LocalConfiguration.current.locales[0]
    return remember(day, pattern, locale) { DateTimeFormatter.ofPattern(pattern, locale).format(day) }
}

@Composable
fun range(from: LocalDate, to: LocalDate): String {
    val last = date(to, "d. MMMM")
    return when {
        from == to -> last
        from.year == to.year && from.month == to.month -> stringResource(R.string.range, date(from, "d."), last)
        else -> stringResource(R.string.range, date(from, "d. MMMM"), last)
    }
}
