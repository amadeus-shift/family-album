package ch.familyalbum

import android.Manifest
import android.content.Intent
import android.os.Build
import android.view.WindowManager.LayoutParams
import androidx.activity.compose.LocalActivity
import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.result.contract.ActivityResultContracts
import androidx.compose.animation.core.Animatable
import androidx.compose.animation.core.LinearOutSlowInEasing
import androidx.compose.animation.core.tween
import androidx.compose.foundation.Canvas
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.IntrinsicSize
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxHeight
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.safeDrawingPadding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.layout.width
import androidx.compose.foundation.layout.widthIn
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.ButtonDefaults
import androidx.compose.material3.FilledTonalButton
import androidx.compose.material3.Icon
import androidx.compose.material3.LoadingIndicator
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Slider
import androidx.compose.material3.SliderDefaults
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableFloatStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.geometry.CornerRadius
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Rect
import androidx.compose.ui.geometry.RoundRect
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Path
import androidx.compose.ui.graphics.PathEffect
import androidx.compose.ui.graphics.drawscope.DrawScope
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.dp
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import com.google.zxing.qrcode.decoder.ErrorCorrectionLevel
import com.google.zxing.qrcode.encoder.ByteMatrix
import com.google.zxing.qrcode.encoder.Encoder
import kotlin.math.hypot
import kotlinx.coroutines.delay

/** A ticket for one person. It closes by itself as soon as that person has scanned it. */
@Composable
fun Invite(family: Family, node: Node, own: Boolean, back: () -> Unit) {
    var code by rememberSaveable { mutableStateOf<String?>(null) }
    val setup by node.setup.collectAsStateWithLifecycle()
    LaunchedEffect(setup) { if (setup is Setup.Removed) back() }
    val before = rememberSaveable { family.requests.map { it.id }.toLongArray() }
    LaunchedEffect(Unit) {
        while (code == null) {
            code = node.invite(own)
            if (code == null) delay(2_000)
        }
    }
    // A code for a device of one's own is good for ten minutes. It opens nothing by itself: the device still has to be confirmed.
    val made = rememberSaveable { System.currentTimeMillis() }
    if (own) LaunchedEffect(Unit) {
        delay(made + 10 * 60_000 - System.currentTimeMillis())
        back()
    }
    val devices = rememberSaveable { family.devices.size }
    LaunchedEffect(family.devices.size) { if (own && family.devices.size > devices) back() }
    LaunchedEffect(family.requests) { if (family.requests.any { it.id !in before && it.invitedBy == family.self.name }) back() }
    var bright by rememberSaveable { mutableFloatStateOf(1f) }
    BrightAndAwake(bright)
    AskForNotices(family.canConfirm)

    val shape = RoundedCornerShape(36.dp)
    BoxWithConstraints(Modifier.fillMaxSize().background(MaterialTheme.colorScheme.background).safeDrawingPadding()) {
        val wide = maxWidth > maxHeight
        val side = if (wide) maxHeight - 48.dp else minOf(maxWidth - 96.dp, maxHeight * .55f, 320.dp)
        val ticket = Modifier.morphing("invite", shape).clip(shape).background(MaterialTheme.colorScheme.surfaceContainerHigh)
        val hint = if (own) stringResource(R.string.device_hint) else stringResource(R.string.scan) + "\n" + stringResource(if (family.canConfirm) R.string.then_you else R.string.then_admin)
        val on = MaterialTheme.colorScheme.onPrimary
        val head = @Composable {
            Text(stringResource(if (own) R.string.add_device else R.string.invitation), color = on, style = MaterialTheme.typography.labelLargeEmphasized)
            Text(family.name, color = on, style = MaterialTheme.typography.headlineLargeEmphasized)
        }
        val qr = @Composable {
            Box(Modifier.size(side).background(MaterialTheme.colorScheme.primaryFixed, RoundedCornerShape(28.dp)).padding(20.dp), Alignment.Center) {
                code?.let { Qr(it, family.self) } ?: LoadingIndicator(Modifier.size(64.dp))
            }
        }
        // Lying on its side the ticket has the code next to the text, so all of it stays in sight.
        if (wide) Row(Modifier.align(Alignment.Center).padding(start = 76.dp, end = 16.dp).then(ticket).height(IntrinsicSize.Min)) {
            Column(Modifier.widthIn(max = 320.dp).fillMaxHeight().background(MaterialTheme.colorScheme.primary).padding(28.dp), Arrangement.Center) {
                head()
                Text(hint, Modifier.padding(top = 16.dp), on)
                Brightness(bright, on, Modifier.padding(top = 12.dp)) { bright = it }
                AsText(code, Modifier.padding(top = 8.dp))
            }
            Box(Modifier.padding(12.dp)) { qr() }
        } else Column(
            Modifier.fillMaxSize().verticalScroll(rememberScrollState()).padding(24.dp, 64.dp, 24.dp, 24.dp), horizontalAlignment = Alignment.CenterHorizontally,
        ) {
            Column(Modifier.widthIn(max = 420.dp).then(ticket), horizontalAlignment = Alignment.CenterHorizontally) {
                Column(Modifier.fillMaxWidth().background(MaterialTheme.colorScheme.primary).padding(24.dp, 22.dp)) { head() }
                Tear()
                Box(Modifier.padding(top = 20.dp)) { qr() }
                Brightness(bright, MaterialTheme.colorScheme.primary, Modifier.width(side).padding(top = 12.dp)) { bright = it }
                Text(hint, Modifier.padding(24.dp, 8.dp), MaterialTheme.colorScheme.onSurfaceVariant, textAlign = TextAlign.Center)
                AsText(code, Modifier.padding(bottom = 20.dp))
            }
        }
        BackButton(back, Modifier.padding(12.dp, 4.dp))
    }
}

/** For a computer without a camera. */
@Composable
private fun AsText(code: String?, modifier: Modifier) {
    val context = LocalContext.current
    FilledTonalButton({
        val send = Intent(Intent.ACTION_SEND).setType("text/plain").putExtra(Intent.EXTRA_TEXT, code)
        context.startActivity(Intent.createChooser(send, null))
    }, ButtonDefaults.shapes(), modifier, enabled = code != null) {
        Icon(Icons.share, null, Modifier.padding(end = 8.dp).size(18.dp))
        Text(stringResource(R.string.as_text))
    }
}

/** The perforation of the ticket. */
@Composable
fun Tear() {
    val paper = MaterialTheme.colorScheme.background
    Canvas(Modifier.fillMaxWidth().height(3.dp).background(MaterialTheme.colorScheme.primary)) {
        drawLine(paper, Offset(0f, size.height / 2), Offset(size.width, size.height / 2), size.height, pathEffect = PathEffect.dashPathEffect(floatArrayOf(10.dp.toPx(), 7.dp.toPx())))
    }
}

/**
 * Round dots in the colours of the phone with the inviting person in the middle. The "fixed" colours are
 * dark on light in both themes, which cameras need. A quarter of the code may be covered, the middle takes far less.
 */
@Composable
private fun Qr(text: String, from: Person) {
    val matrix = remember(text) { Encoder.encode(text, ErrorCorrectionLevel.Q).matrix }
    val description = stringResource(R.string.qr)
    val scheme = MaterialTheme.colorScheme
    val grown = remember { Animatable(0f) }
    LaunchedEffect(text) { grown.animateTo(1f, tween(900, easing = LinearOutSlowInEasing)) }
    BoxWithConstraints(Modifier.fillMaxSize().semantics { contentDescription = description }, Alignment.Center) {
        Canvas(Modifier.fillMaxSize()) { drawQr(matrix, scheme.onPrimaryFixedVariant, scheme.onTertiaryFixedVariant, scheme.primaryFixed, grown.value) }
        Face(from.id, from.name, maxWidth * (HOLE - 2) / matrix.width, colours = scheme.onTertiaryFixedVariant to scheme.primaryFixed)
    }
}

/** Cells across the free middle. */
private const val HOLE = 19

private fun DrawScope.drawQr(matrix: ByteMatrix, dots: Color, eyes: Color, paper: Color, grown: Float) {
    val n = matrix.width
    val cell = size.width / n
    val middle = (n - 1) / 2f
    for (y in 0 until n) for (x in 0 until n) {
        val far = hypot(x - middle, y - middle)
        val eye = (x < 7 && y < 7) || (x >= n - 7 && y < 7) || (x < 7 && y >= n - 7)
        if (matrix[x, y].toInt() == 0 || eye || far < HOLE / 2f) continue
        // The dots pop up from the middle outwards.
        val shown = ((grown * 1.4f - far / n) / .4f).coerceIn(0f, 1f)
        drawCircle(dots, cell * .47f * shown, Offset((x + .5f) * cell, (y + .5f) * cell))
    }
    for ((x, y) in listOf(0 to 0, n - 7 to 0, 0 to n - 7)) {
        // A drop whose tip points to the middle.
        fun drop(inset: Int, colour: Color, round: Float) {
            val r = CornerRadius(round * cell)
            val tip = CornerRadius(.4f * cell)
            val rect = Rect(Offset((x + inset) * cell, (y + inset) * cell), Size((7 - 2 * inset) * cell, (7 - 2 * inset) * cell))
            drawPath(Path().apply { addRoundRect(RoundRect(rect, r, if (y > 0) tip else r, if (x == 0 && y == 0) tip else r, if (x > 0) tip else r)) }, colour)
        }
        drop(0, dots, 2.6f)
        drop(1, paper, 1.8f)
        drop(2, eyes, 1.2f)
    }
}

/** For requests and comments; asked once, as soon as there is anybody to hear from. */
@Composable
fun AskForNotices(now: Boolean) {
    val prefs = Prefs(LocalContext.current)
    val launcher = rememberLauncherForActivityResult(ActivityResultContracts.RequestPermission()) {}
    LaunchedEffect(now) {
        if (now && Build.VERSION.SDK_INT >= 33 && !prefs.askedForNotices) {
            prefs.askedForNotices = true
            launcher.launch(Manifest.permission.POST_NOTIFICATIONS)
        }
    }
}

/**
 * As bright as it gets for other phones, but that much dazzles a webcam. Android locks its own slider
 * while an app sets the brightness, so there is one below the code.
 */
@Composable
private fun BrightAndAwake(bright: Float) {
    val window = LocalActivity.current!!.window
    fun set(how: Float) { window.attributes = window.attributes.apply { screenBrightness = how } }
    // The eye tells dark steps apart better than bright ones.
    LaunchedEffect(bright) { set((bright * bright).coerceAtLeast(.005f)) }
    DisposableEffect(window) {
        window.addFlags(LayoutParams.FLAG_KEEP_SCREEN_ON)
        onDispose {
            set(LayoutParams.BRIGHTNESS_OVERRIDE_NONE)
            window.clearFlags(LayoutParams.FLAG_KEEP_SCREEN_ON)
        }
    }
}

@Composable
private fun Brightness(bright: Float, colour: Color, modifier: Modifier, onChange: (Float) -> Unit) {
    val description = stringResource(R.string.brightness)
    Row(modifier, Arrangement.spacedBy(12.dp), Alignment.CenterVertically) {
        Icon(Icons.sun, null, Modifier.size(24.dp), colour)
        Slider(
            bright, onChange, Modifier.weight(1f).semantics { contentDescription = description },
            colors = SliderDefaults.colors(colour, colour, inactiveTrackColor = colour.copy(alpha = .24f)),
        )
    }
}
