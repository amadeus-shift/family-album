package ch.familyalbum

import android.media.MediaDataSource
import android.media.MediaPlayer
import androidx.compose.foundation.AndroidEmbeddedExternalSurface
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.widthIn
import androidx.compose.material3.FilledIconButton
import androidx.compose.material3.Icon
import androidx.compose.material3.IconButtonDefaults
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Slider
import androidx.compose.material3.SliderDefaults
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableFloatStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.dp
import kotlinx.coroutines.delay

/** Plays a video straight from its encrypted pieces; decrypted parts only exist in memory. */
class Video(photo: Photo, node: Node) {
    private val player = MediaPlayer()
    private var usable = false
    private var closed = false
    var playing by mutableStateOf(false)
        private set
    var broken by mutableStateOf(false)
        private set
    var ready by mutableStateOf(false)
        private set
    val length get() = if (usable) player.duration.coerceAtLeast(1) else 1
    val position get() = if (usable) player.currentPosition else 0

    init {
        player.setDataSource(object : MediaDataSource() {
            override fun readAt(position: Long, buffer: ByteArray, offset: Int, size: Int): Int {
                if (position >= photo.bytes) return -1
                return node.read(photo.id, position, size.coerceAtMost(256 * 1024)).also { it.copyInto(buffer, offset) }.size
            }

            override fun getSize() = photo.bytes

            override fun close() = Unit
        })
        player.setOnPreparedListener {
            usable = true
            ready = true
            if (playing) player.start() else player.seekTo(1)
        }
        player.setOnCompletionListener { playing = false }
        player.setOnErrorListener { _, _, _ ->
            broken = true
            usable = false
            true
        }
        player.prepareAsync()
    }

    fun show(surface: android.view.Surface?) {
        if (!closed) player.setSurface(surface)
    }

    fun toggle() {
        playing = !playing
        if (usable) if (playing) player.start() else player.pause()
    }

    fun stop() {
        if (playing) toggle()
    }

    fun seek(to: Int) {
        if (usable) player.seekTo(to.toLong(), MediaPlayer.SEEK_CLOSEST)
    }

    fun close() {
        closed = true
        usable = false
        player.release()
    }
}

@Composable
fun VideoPicture(video: Video, modifier: Modifier) = AndroidEmbeddedExternalSurface(modifier.fillMaxSize()) {
    onSurface { surface, _, _ ->
        video.show(surface)
        surface.onDestroyed { video.show(null) }
    }
}

@Composable
fun VideoControls(video: Video, modifier: Modifier) = Row(modifier.widthIn(max = 480.dp).fillMaxWidth(), Arrangement.spacedBy(12.dp), Alignment.CenterVertically) {
    var at by androidx.compose.runtime.remember { mutableFloatStateOf(0f) }
    var held by androidx.compose.runtime.remember { mutableStateOf(false) }
    LaunchedEffect(video, video.playing, video.ready) {
        do {
            if (!held) at = video.position.toFloat()
            delay(100)
        } while (video.playing)
        if (!held) at = video.position.toFloat()
    }
    FilledIconButton(video::toggle, IconButtonDefaults.shapes()) {
        Icon(if (video.playing) Icons.pause else Icons.play, stringResource(if (video.playing) R.string.pause else R.string.play))
    }
    Column(Modifier.weight(1f)) {
        Slider(
            at, {
                held = true
                at = it
                video.seek(it.toInt())
            },
            onValueChangeFinished = { held = false }, valueRange = 0f..video.length.toFloat().coerceAtLeast(1f),
            colors = SliderDefaults.colors(MaterialTheme.colorScheme.primaryFixed, MaterialTheme.colorScheme.primaryFixed, inactiveTrackColor = Color.White.copy(alpha = .3f)),
        )
        Row(Modifier.fillMaxWidth().padding(horizontal = 4.dp), Arrangement.SpaceBetween) {
            for (ms in listOf(at.toInt(), video.length)) Text(length(ms / 1000), color = Color.White, style = MaterialTheme.typography.labelMedium)
        }
    }
}
