package ch.familyalbum

import android.os.Build
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.semantics.heading
import android.os.StatFs
import android.text.format.Formatter
import androidx.activity.compose.PredictiveBackHandler
import androidx.compose.animation.AnimatedContent
import androidx.compose.animation.core.Animatable
import androidx.compose.animation.core.SeekableTransitionState
import androidx.compose.animation.core.animateFloatAsState
import androidx.compose.animation.core.rememberTransition
import androidx.compose.animation.core.tween
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.animation.scaleIn
import androidx.compose.animation.togetherWith
import androidx.compose.foundation.Image
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.ColumnScope
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.aspectRatio
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.imePadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.safeDrawingPadding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.KeyboardActions
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.Button
import androidx.compose.material3.ButtonDefaults
import androidx.compose.material3.FilledTonalButton
import androidx.compose.material3.LinearWavyProgressIndicator
import androidx.compose.material3.LoadingIndicator
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.MutableState
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.shadow
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.asImageBitmap
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.layout.ContentScale
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.input.ImeAction
import androidx.compose.ui.text.input.KeyboardCapitalization
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.dp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import kotlin.coroutines.cancellation.CancellationException
import kotlinx.coroutines.launch

/** Before the family there is only the way into it. */
@Composable
fun Root(node: Node, incoming: Incoming) {
    val setup by node.setup.collectAsStateWithLifecycle()
    val effects = MaterialTheme.motionScheme.slowEffectsSpec<Float>()
    val spatial = MaterialTheme.motionScheme.slowSpatialSpec<Float>()
    val family by node.family.collectAsStateWithLifecycle()
    // Whoever goes to another family stays on the same page.
    val page = rememberSaveable { mutableStateOf(Page.Photos) }
    LaunchedEffect(setup) { if (setup is Setup.Ready) page.value = Page.Photos }
    AnimatedContent(
        // Another family is another place: nothing of the last one stays on the screen.
        family.id.takeIf { setup is Setup.Inside || setup is Setup.Removed }, Modifier.background(MaterialTheme.colorScheme.background),
        { (fadeIn(effects) + scaleIn(spatial, .9f)) togetherWith fadeOut(effects) },
    ) { id ->
        val families = node.families.collectAsStateWithLifecycle().value
        // With only one there is nothing to tell apart.
        if (id != null) FamilyTheme(families.find { it.id == id }?.shade?.takeIf { families.size > 1 } ?: 0) { App(node, id, incoming, page) } else {
            // On its way out it stays as it was, or its buttons would flash up.
            val last = remember { arrayOf(setup) }
            if (setup !is Setup.Inside && setup !is Setup.Removed) last[0] = setup
            Start(last[0], node)
        }
    }
}

/** A further family or group; where one is now stays as it is. */
@Composable
fun FoundFurther(self: Person, node: Node, back: () -> Unit) {
    var busy by remember { mutableStateOf(false) }
    if (busy) Box(Modifier.fillMaxSize(), Alignment.Center) { LoadingIndicator(Modifier.size(96.dp)) }
    else Found({ me, family, face -> busy = true; node.found(me, family, face) }, self, R.string.found_further, back)
}

@Composable
fun JoinFurther(self: Person, node: Node, back: () -> Unit) {
    var code by rememberSaveable { mutableStateOf<String?>(null) }
    val ticket = remember(code) { code?.let(node::read) }
    if (ticket == null) Scan({ text -> (node.read(text) != null).also { if (it) code = text } }, back)
    else Join(ticket, { name, face -> node.join(ticket, name, face); back() }, self, back)
}

private enum class Step { Welcome, Found, Scan, Join, Wait }

@Composable
private fun Start(setup: Setup, node: Node) {
    var step by rememberSaveable { mutableStateOf(Step.Welcome) }
    var code by rememberSaveable { mutableStateOf<String?>(null) }
    var busy by remember { mutableStateOf(false) }
    val ticket = remember(code) { code?.let(node::read) }
    val shown = if (setup is Setup.Waiting) Step.Wait else if (step == Step.Join && ticket == null) Step.Scan else step
    val state = remember { SeekableTransitionState(shown) }
    val scope = rememberCoroutineScope()
    LaunchedEffect(shown) { state.animateTo(shown) }
    PredictiveBackHandler(shown != Step.Welcome && shown != Step.Wait) { progress ->
        try {
            progress.collect { state.seekTo(it.progress, Step.Welcome) }
            step = Step.Welcome
        } catch (e: CancellationException) {
            scope.launch { state.animateTo(shown) }
            throw e
        }
    }
    // Founding and joining take a moment while the network of the family is set up.
    if (busy && setup !is Setup.Waiting) return Box(Modifier.fillMaxSize(), Alignment.Center) { LoadingIndicator(Modifier.size(96.dp)) }
    val effects = MaterialTheme.motionScheme.defaultEffectsSpec<Float>()
    val spatial = MaterialTheme.motionScheme.defaultSpatialSpec<Float>()
    rememberTransition(state).AnimatedContent(transitionSpec = { (fadeIn(effects) + scaleIn(spatial, .94f)) togetherWith fadeOut(effects) }) { at ->
        when (at) {
            Step.Welcome -> Welcome(setup, node, { step = Step.Found }) { step = Step.Scan }
            Step.Found -> Found({ name, family, face -> busy = true; node.found(name, family, face) }) { step = Step.Welcome }
            Step.Scan -> Scan({ text -> (node.read(text) != null).also { if (it) { code = text; step = Step.Join } } }) { step = Step.Welcome }
            Step.Join -> ticket?.let { Join(it, { name, face -> busy = true; node.join(it, name, face) }) { step = Step.Welcome } }
            Step.Wait -> (setup as? Setup.Waiting)?.let { Wait(it) { next -> busy = false; code = null; step = next; node.forget(node.family.value.id) } }
        }
    }
}

/** The picture stays, only what is below changes. */
@Composable
private fun Welcome(setup: Setup, node: Node, onFound: () -> Unit, onJoin: () -> Unit) = Halves({ Stack() }) {
    val effects = MaterialTheme.motionScheme.defaultEffectsSpec<Float>()
    AnimatedContent(setup, Modifier.fillMaxWidth(), { fadeIn(effects) togetherWith fadeOut(effects) }, Alignment.BottomCenter, contentKey = { it::class }) { now ->
        Column(Modifier.fillMaxWidth(), horizontalAlignment = Alignment.CenterHorizontally) {
            val asks = now is Setup.AskVolla
            Heading(stringResource(if (asks) R.string.volla_ask else R.string.app_name), stringResource(if (asks) R.string.volla_why else R.string.app_line))
            when (now) {
                Setup.AskVolla -> {
                    BigButton(stringResource(R.string.volla_yes)) { node.useVolla(true) }
                    BigButton(stringResource(R.string.volla_no), quiet = true) { node.useVolla(false) }
                }
                is Setup.Preparing -> if (now.total == 0) LoadingIndicator(Modifier.padding(vertical = 44.dp).size(64.dp)) else {
                    val progress by animateFloatAsState(now.done / now.total.toFloat(), MaterialTheme.motionScheme.slowEffectsSpec())
                    LinearWavyProgressIndicator({ progress }, Modifier.fillMaxWidth().padding(8.dp, 24.dp, 8.dp, 16.dp))
                    Text(stringResource(R.string.preparing, now.done, now.total), Modifier.padding(bottom = 40.dp), MaterialTheme.colorScheme.onSurfaceVariant)
                }
                Setup.NoInternet -> Column(
                    Modifier.fillMaxWidth().clip(RoundedCornerShape(28.dp)).background(MaterialTheme.colorScheme.surfaceContainerHigh).padding(24.dp),
                    horizontalAlignment = Alignment.CenterHorizontally,
                ) {
                    Text(stringResource(R.string.no_internet), style = MaterialTheme.typography.titleLargeEmphasized)
                    Text(stringResource(R.string.no_internet_why), color = MaterialTheme.colorScheme.onSurfaceVariant, textAlign = TextAlign.Center)
                }
                else -> {
                    BigButton(stringResource(R.string.found), onClick = onFound)
                    BigButton(stringResource(R.string.join), quiet = true, onClick = onJoin)
                }
            }
        }
    }
}

@Composable
private fun Heading(title: String, line: String) {
    Text(title, Modifier.semantics { heading() }, textAlign = TextAlign.Center, style = MaterialTheme.typography.headlineLargeEmphasized)
    Text(line, Modifier.padding(16.dp, 6.dp, 16.dp, 24.dp), MaterialTheme.colorScheme.onSurfaceVariant, textAlign = TextAlign.Center, style = MaterialTheme.typography.bodyLarge)
}

/** Picture above, words below; side by side when the phone lies on its side. */
@Composable
private fun Halves(picture: @Composable () -> Unit, content: @Composable ColumnScope.() -> Unit) =
    BoxWithConstraints(Modifier.fillMaxSize().background(MaterialTheme.colorScheme.background).safeDrawingPadding()) {
        if (maxWidth > maxHeight) Row(verticalAlignment = Alignment.CenterVertically) {
            Box(Modifier.weight(1f).fillMaxHeight(), Alignment.Center) { picture() }
            Column(Modifier.weight(1f).verticalScroll(rememberScrollState()).padding(24.dp), horizontalAlignment = Alignment.CenterHorizontally, content = content)
        } else Column(horizontalAlignment = Alignment.CenterHorizontally) {
            Box(Modifier.weight(1f).fillMaxWidth(), Alignment.Center) { picture() }
            Column(Modifier.widthIn(max = 480.dp).padding(24.dp, 0.dp, 24.dp, 24.dp), horizontalAlignment = Alignment.CenterHorizontally, content = content)
        }
    }

/** Three prints that fan out like cards put on a table. */
@Composable
private fun Stack() {
    val pictures = remember { listOf(26L, 14L, 3L).map { draw(it, 480, 420).asImageBitmap() } }
    val spread = remember { Animatable(0f) }
    val spring = MaterialTheme.motionScheme.slowSpatialSpec<Float>()
    LaunchedEffect(Unit) { spread.animateTo(1f, spring) }
    Box(contentAlignment = Alignment.Center) {
        pictures.forEachIndexed { i, picture ->
            Column(
                Modifier.graphicsLayer {
                    rotationZ = listOf(-11f, 8f, -2f)[i] * spread.value
                    translationX = listOf(-22f, 24f, 0f)[i].dp.toPx() * spread.value
                    scaleX = .8f + .2f * spread.value
                    scaleY = scaleX
                }.shadow(10.dp, RoundedCornerShape(10.dp)).background(Color.White).padding(10.dp, 10.dp, 10.dp, 28.dp).widthIn(max = 230.dp),
            ) { Image(picture, null, Modifier.clip(RoundedCornerShape(4.dp)).aspectRatio(480 / 420f), contentScale = ContentScale.Crop) }
        }
    }
}

/** In a further family one starts with the picture the first one knows. */
@Composable
private fun rememberOwnFace(known: Person?): MutableState<ByteArray?> {
    val first = known?.let { LocalFaces.current[it.id] }
    return rememberSaveable { mutableStateOf(first?.face()) }
}

@Composable
private fun OwnFace(known: Person?, name: String, face: ByteArray?, onPick: (ByteArray?) -> Unit) = FacePicker(known?.id ?: 0, name, remember(face) { face?.let(::readFace) }, onPick)

@Composable
private fun Found(onFound: (String, String, ByteArray?) -> Unit, known: Person? = null, title: Int = R.string.found, back: () -> Unit) = Page(stringResource(title), back) {
    var name by rememberSaveable { mutableStateOf(known?.name.orEmpty()) }
    var face by rememberOwnFace(known)
    var family by rememberSaveable { mutableStateOf("") }
    val ready = name.isNotBlank() && family.isNotBlank()
    val go = { if (ready) onFound(name.trim(), family.trim(), face) }
    OwnFace(known, name, face) { face = it }
    NameField(name, stringResource(R.string.your_name), action = ImeAction.Next) { name = it }
    Text(stringResource(R.string.name_hint), Modifier.padding(16.dp, 6.dp, 16.dp, 16.dp), MaterialTheme.colorScheme.onSurfaceVariant)
    NameField(family, stringResource(R.string.your_family), focused = known != null, onDone = go) { family = it }
    BigButton(stringResource(if (known == null) R.string.found else R.string.found_new), Modifier.padding(top = 20.dp), enabled = ready, onClick = go)
}

@Composable
private fun Join(ticket: Ticket, onJoin: (String, ByteArray?) -> Unit, known: Person? = null, back: () -> Unit) = Page(stringResource(R.string.join), back) {
    val context = LocalContext.current
    val free = remember { StatFs(context.filesDir.path).availableBytes }
    fun size(bytes: Long) = Formatter.formatShortFileSize(context, bytes)
    var name by rememberSaveable { mutableStateOf(known?.name.orEmpty()) }
    var face by rememberOwnFace(known)
    val go = { if (name.isNotBlank()) onJoin(name.trim(), face) }
    Column(Modifier.fillMaxWidth().clip(RoundedCornerShape(36.dp)).background(MaterialTheme.colorScheme.surfaceContainerHigh)) {
        val on = MaterialTheme.colorScheme.onPrimary
        Column(Modifier.fillMaxWidth().background(MaterialTheme.colorScheme.primary).padding(24.dp, 22.dp)) {
            Text(stringResource(R.string.invitation_from, ticket.invitedBy), color = on, style = MaterialTheme.typography.labelLargeEmphasized)
            Text(ticket.family, color = on, style = MaterialTheme.typography.headlineLargeEmphasized)
        }
        Tear()
        Column(Modifier.padding(24.dp, 16.dp), Arrangement.spacedBy(12.dp)) {
            for ((label, value) in listOf(R.string.pictures_label to "%,d".format(ticket.pictures), R.string.needs to size(ticket.bytes), R.string.free to size(free))) {
                Row(Modifier.fillMaxWidth(), Arrangement.SpaceBetween) {
                    Text(stringResource(label), color = MaterialTheme.colorScheme.onSurfaceVariant)
                    Text(value, style = MaterialTheme.typography.bodyLargeEmphasized)
                }
            }
        }
    }
    val enough = free > ticket.bytes
    Text(
        if (enough) stringResource(R.string.coming) else stringResource(R.string.too_little, size(ticket.bytes - free)), Modifier.padding(8.dp, 16.dp),
        if (enough) MaterialTheme.colorScheme.onSurfaceVariant else MaterialTheme.colorScheme.error,
    )
    if (!ticket.own) {
        OwnFace(known, name, face) { face = it }
        NameField(name, stringResource(R.string.your_name), onDone = go) { name = it }
    }
    BigButton(stringResource(R.string.be_there), Modifier.padding(top = 16.dp), enabled = ticket.own || name.isNotBlank()) { if (ticket.own) onJoin(Build.MODEL, null) else go() }
}

@Composable
private fun Wait(waiting: Setup.Waiting, leave: (Step) -> Unit) = Halves({
    val turn = remember { Animatable(0f) }
    LaunchedEffect(waiting.spent) { while (!waiting.spent) turn.animateTo(turn.value + 45f, tween(1600)) }
    Face(waiting.name.hashCode().toLong(), waiting.name, 148.dp, turn = turn::value)
}) {
    Heading(stringResource(if (waiting.spent) R.string.spent else R.string.almost), stringResource(if (waiting.spent) R.string.spent_why else if (waiting.own) R.string.almost_own else R.string.almost_why, waiting.family))
    if (waiting.spent) BigButton(stringResource(R.string.scan_new)) { leave(Step.Scan) }
    BigButton(stringResource(R.string.cancel), quiet = true) { leave(Step.Welcome) }
}
