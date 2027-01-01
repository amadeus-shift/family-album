package ch.familyalbum

import androidx.compose.animation.AnimatedVisibility
import androidx.compose.animation.core.LinearEasing
import androidx.compose.animation.core.animateFloat
import androidx.compose.animation.core.infiniteRepeatable
import androidx.compose.animation.core.rememberInfiniteTransition
import androidx.compose.animation.core.tween
import androidx.compose.animation.expandHorizontally
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.animation.scaleIn
import androidx.compose.animation.scaleOut
import androidx.compose.animation.shrinkHorizontally
import androidx.compose.foundation.Canvas
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.Spacer
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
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
import androidx.compose.ui.geometry.CornerRadius
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.TransformOrigin
import androidx.compose.ui.graphics.drawscope.rotate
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
        Surface({ wide = !wide }, Modifier.semantics { contentDescription = words }, shape = CircleShape, color = MaterialTheme.colorScheme.surfaceContainerHighest, contentColor = MaterialTheme.colorScheme.onSurfaceVariant) {
            Row(Modifier.height(40.dp).padding(horizontal = 6.dp), verticalAlignment = Alignment.CenterVertically) {
                val turn = if (busy) rememberInfiniteTransition().animateFloat(0f, 360f, infiniteRepeatable(tween(9_000, easing = LinearEasing))) else null
                Row(horizontalArrangement = Arrangement.spacedBy((-8).dp)) { shown.take(3).forEach { Face(it.id, it.name, 28.dp) { turn?.value ?: 0f } } }
                AnimatedVisibility(busy, enter = expandHorizontally(stretch) + fadeIn(effects), exit = shrinkHorizontally(stretch) + fadeOut(effects)) { Flying() }
                AnimatedVisibility(wide && !narrow, enter = expandHorizontally(stretch) + fadeIn(effects), exit = shrinkHorizontally(stretch) + fadeOut(effects)) {
                    Text(words, Modifier.padding(start = 8.dp, end = 8.dp).widthIn(max = 150.dp), maxLines = 1, overflow = TextOverflow.Ellipsis, style = MaterialTheme.typography.labelLarge)
                }
            }
        }
    }
}

/** Little pictures sail past, one behind the other. */
@Composable
private fun Flying() {
    val time by rememberInfiniteTransition().animateFloat(0f, 1f, infiniteRepeatable(tween(1_800, easing = LinearEasing)))
    val paper = MaterialTheme.colorScheme.surface
    val picture = MaterialTheme.colorScheme.primary
    Row {
        Spacer(Modifier.size(4.dp))
        Canvas(Modifier.size(40.dp, 28.dp)) {
            for (i in 0..2) {
                val at = (time + i / 3f) % 1f
                val side = 10.dp.toPx() * (.5f + .5f * sin(at * PI).toFloat())
                val middle = Offset(at * size.width, size.height / 2 - sin(at * PI).toFloat() * 4.dp.toPx())
                val alpha = sin(at * PI).toFloat()
                rotate(24f * (at - .5f) * 2, middle) {
                    val corner = middle - Offset(side / 2, side * .6f)
                    drawRoundRect(paper, corner, Size(side, side * 1.2f), CornerRadius(side * .15f), alpha = alpha)
                    drawRect(picture, corner + Offset(side * .12f, side * .12f), Size(side * .76f, side * .72f), alpha = alpha)
                }
            }
        }
    }
}
