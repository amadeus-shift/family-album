package ch.familyalbum

import androidx.compose.animation.AnimatedVisibility
import androidx.compose.animation.core.LinearEasing
import androidx.compose.animation.core.animateFloat
import androidx.compose.animation.core.animateFloatAsState
import androidx.compose.animation.core.infiniteRepeatable
import androidx.compose.animation.core.rememberInfiniteTransition
import androidx.compose.animation.core.tween
import androidx.compose.animation.expandHorizontally
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.animation.scaleIn
import androidx.compose.animation.scaleOut
import androidx.compose.animation.shrinkHorizontally
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Surface
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.drawBehind
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Path
import androidx.compose.ui.graphics.TileMode
import androidx.compose.ui.graphics.TransformOrigin
import androidx.compose.ui.graphics.lerp
import androidx.compose.ui.graphics.luminance
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import kotlin.math.PI
import kotlin.math.sin
import kotlinx.coroutines.delay

/** Who of the others is in touch. Opens when somebody comes and while pictures flow, otherwise only the faces stay. `narrow`: the name of the family is beside it, so there is no room for words. */
@Composable
fun Together(family: Family, narrow: Boolean, modifier: Modifier) {
    val here = family.members.filter { it.online && it.id != family.me }
    // Keeps its words while it leaves.
    var shown by remember { mutableStateOf(here) }
    if (here.isNotEmpty()) shown = here
    val busy = here.any { it.busy }
    var wide by remember { mutableStateOf(true) }
    LaunchedEffect(here.map { it.id }, busy) {
        wide = true
        if (!busy) {
            delay(5_000)
            wide = false
        }
    }
    val spring = MaterialTheme.motionScheme.defaultSpatialSpec<Float>()
    val stretch = MaterialTheme.motionScheme.defaultSpatialSpec<androidx.compose.ui.unit.IntSize>()
    val effects = MaterialTheme.motionScheme.defaultEffectsSpec<Float>()
    AnimatedVisibility(
        here.isNotEmpty(), modifier,
        fadeIn(effects) + scaleIn(spring, .4f, TransformOrigin(.5f, 0f)), fadeOut(effects) + scaleOut(spring, .4f, TransformOrigin(.5f, 0f)),
    ) {
        val words = stringResource(R.string.syncs_with, shown.joinToString(", ") { it.name })
        Surface({ wide = !wide }, Modifier.semantics { contentDescription = words }, shape = CircleShape, color = MaterialTheme.colorScheme.surfaceContainerHighest, contentColor = if (busy) MaterialTheme.colorScheme.onPrimaryContainer else MaterialTheme.colorScheme.onSurfaceVariant) {
            Row(Modifier.flowing(busy).height(40.dp).padding(horizontal = 6.dp), verticalAlignment = Alignment.CenterVertically) {
                val turn = if (busy) rememberInfiniteTransition().animateFloat(0f, 360f, infiniteRepeatable(tween(9_000, easing = LinearEasing))) else null
                Row(horizontalArrangement = Arrangement.spacedBy((-8).dp)) { shown.take(3).forEach { Face(it.id, it.name, 28.dp) { turn?.value ?: 0f } } }
                AnimatedVisibility(busy, enter = expandHorizontally(stretch) + fadeIn(effects), exit = shrinkHorizontally(stretch) + fadeOut(effects)) { Spacer(Modifier.width(if (narrow) 44.dp else 12.dp)) }
                AnimatedVisibility(wide && !narrow, enter = expandHorizontally(stretch) + fadeIn(effects), exit = shrinkHorizontally(stretch) + fadeOut(effects)) {
                    Text(words, Modifier.padding(start = 8.dp, end = if (busy) 20.dp else 8.dp).widthIn(max = 150.dp), maxLines = 1, overflow = TextOverflow.Ellipsis, style = MaterialTheme.typography.labelLarge)
                }
            }
        }
    }
}

/** The colours of the phone flow through the pill like ink in water, with two waves passing over them. */
@Composable
private fun Modifier.flowing(busy: Boolean): Modifier {
    val strength by animateFloatAsState(if (busy) 1f else 0f, MaterialTheme.motionScheme.slowEffectsSpec())
    if (!busy && strength == 0f) return this
    val colours = MaterialTheme.colorScheme
    // Some phones have a light tertiary container in the dark, on which the words would vanish.
    fun bright(colour: Color) = colour.luminance() > .3f
    val second = colours.tertiaryContainer.takeIf { bright(it) == bright(colours.primaryContainer) } ?: lerp(colours.primaryContainer, colours.tertiary, .35f)
    val veil = if (bright(colours.primaryContainer)) .22f else .12f
    val ink = listOf(colours.primaryContainer, second, colours.inversePrimary, second, colours.primaryContainer)
    val time = rememberInfiniteTransition()
    val flow by time.animateFloat(0f, 1f, infiniteRepeatable(tween(4_800, easing = LinearEasing)))
    val swell by time.animateFloat(0f, 1f, infiniteRepeatable(tween(2_600, easing = LinearEasing)))
    val path = remember { Path() }
    return drawBehind {
        val long = size.width * 1.4f
        drawRect(Brush.linearGradient(ink, Offset(flow * long, 0f), Offset(flow * long + long, size.height), TileMode.Repeated), alpha = strength)
        fun wave(colour: Color, level: Float, height: Float, turns: Int, at: Float) {
            path.rewind()
            path.moveTo(0f, size.height)
            for (step in 0..32) {
                val x = step / 32f
                path.lineTo(x * size.width, size.height * (level + height * sin((x * turns + at) * 2 * PI).toFloat()))
            }
            path.lineTo(size.width, size.height)
            path.close()
            drawPath(path, colour, strength)
        }
        wave(colours.tertiary.copy(alpha = veil), .62f, .16f, 1, -swell)
        wave(colours.primary.copy(alpha = veil), .74f, .13f, 2, swell)
    }
}
