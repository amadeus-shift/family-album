package ch.familyalbum

import android.Manifest.permission.CAMERA
import android.content.Intent
import android.content.pm.PackageManager.PERMISSION_GRANTED
import android.net.Uri
import android.provider.Settings
import androidx.activity.compose.LocalActivity
import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.result.contract.ActivityResultContracts.RequestPermission
import androidx.camera.compose.CameraXViewfinder
import androidx.camera.core.CameraSelector
import androidx.camera.core.ImageAnalysis
import androidx.camera.core.ImageProxy
import androidx.camera.core.Preview
import androidx.camera.core.SurfaceRequest
import androidx.camera.core.resolutionselector.ResolutionSelector
import androidx.camera.core.resolutionselector.ResolutionStrategy
import androidx.camera.lifecycle.ProcessCameraProvider
import androidx.camera.lifecycle.awaitInstance
import androidx.compose.animation.core.RepeatMode
import androidx.compose.animation.core.animateFloat
import androidx.compose.animation.core.infiniteRepeatable
import androidx.compose.animation.core.rememberInfiniteTransition
import androidx.compose.animation.core.tween
import androidx.compose.foundation.Canvas
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.safeDrawingPadding
import androidx.compose.foundation.layout.widthIn
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberUpdatedState
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.CornerRadius
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.BlendMode
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.CompositingStrategy
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.hapticfeedback.HapticFeedbackType
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.platform.LocalHapticFeedback
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.text.style.TextAlign
import androidx.compose.ui.unit.dp
import androidx.lifecycle.Lifecycle
import androidx.lifecycle.compose.LifecycleEventEffect
import androidx.lifecycle.compose.LocalLifecycleOwner
import com.google.zxing.BarcodeFormat
import com.google.zxing.BinaryBitmap
import com.google.zxing.DecodeHintType
import com.google.zxing.MultiFormatReader
import com.google.zxing.PlanarYUVLuminanceSource
import com.google.zxing.ReaderException
import com.google.zxing.common.HybridBinarizer
import java.util.concurrent.Executors
import kotlinx.coroutines.awaitCancellation

/** [onCode] says whether the code was an invitation; everything else only gets a hint. */
@Composable
fun Scan(onCode: (String) -> Boolean, back: () -> Unit) {
    val activity = LocalActivity.current!!
    fun granted() = activity.checkSelfPermission(CAMERA) == PERMISSION_GRANTED
    var allowed by remember { mutableStateOf(granted()) }
    var refused by remember { mutableStateOf(false) }
    val ask = rememberLauncherForActivityResult(RequestPermission()) {
        allowed = it
        refused = !it
    }
    LaunchedEffect(Unit) { if (!allowed) ask.launch(CAMERA) }
    LifecycleEventEffect(Lifecycle.Event.ON_RESUME) { allowed = granted() }
    LightStatusIcons()
    Box(Modifier.fillMaxSize().background(Color.Black)) {
        if (allowed) Camera(onCode)
        else if (refused) Column(Modifier.align(Alignment.Center).widthIn(max = 420.dp).padding(32.dp), horizontalAlignment = Alignment.CenterHorizontally) {
            Text(stringResource(R.string.camera_why), Modifier.padding(bottom = 20.dp), Color.White, textAlign = TextAlign.Center, style = MaterialTheme.typography.titleLargeEmphasized)
            BigButton(stringResource(R.string.camera_allow)) {
                // After a second refusal Android no longer asks, then only its settings help.
                if (activity.shouldShowRequestPermissionRationale(CAMERA)) ask.launch(CAMERA)
                else activity.startActivity(Intent(Settings.ACTION_APPLICATION_DETAILS_SETTINGS, Uri.fromParts("package", activity.packageName, null)))
            }
        }
        BackButton(back, Modifier.safeDrawingPadding().padding(12.dp, 4.dp))
    }
}

@Composable
private fun Camera(onCode: (String) -> Boolean) {
    val context = LocalContext.current
    val owner = LocalLifecycleOwner.current
    val haptic = LocalHapticFeedback.current
    var picture by remember { mutableStateOf<SurfaceRequest?>(null) }
    var text by remember { mutableStateOf<String?>(null) }
    var wrong by remember { mutableStateOf(false) }
    val found by rememberUpdatedState(onCode)
    LaunchedEffect(text) {
        text?.let {
            wrong = !found(it)
            haptic.performHapticFeedback(if (wrong) HapticFeedbackType.Reject else HapticFeedbackType.Confirm)
        }
    }
    LaunchedEffect(owner) {
        val provider = ProcessCameraProvider.awaitInstance(context.applicationContext)
        val worker = Executors.newSingleThreadExecutor()
        val preview = Preview.Builder().build().apply { setSurfaceProvider { picture = it } }
        // The default of 640 × 480 is too coarse for a code this full.
        val fine = ResolutionSelector.Builder().setResolutionStrategy(ResolutionStrategy(android.util.Size(1280, 960), ResolutionStrategy.FALLBACK_RULE_CLOSEST_HIGHER_THEN_LOWER)).build()
        val analysis = ImageAnalysis.Builder().setResolutionSelector(fine).build().apply { setAnalyzer(worker, QrAnalyzer { text = it }) }
        try {
            val camera = listOf(CameraSelector.DEFAULT_BACK_CAMERA, CameraSelector.DEFAULT_FRONT_CAMERA).firstOrNull(provider::hasCamera)
            if (camera != null) provider.bindToLifecycle(owner, camera, preview, analysis)
            awaitCancellation()
        } finally {
            provider.unbind(preview, analysis)
            worker.shutdown()
        }
    }
    picture?.let { CameraXViewfinder(it, Modifier.fillMaxSize()) }
    BoxWithConstraints(Modifier.fillMaxSize()) {
        val side = minOf(maxWidth * .72f, maxHeight * .6f, 360.dp)
        val breath by rememberInfiniteTransition().animateFloat(0f, 1f, infiniteRepeatable(tween(1100), RepeatMode.Reverse))
        val line = if (wrong) MaterialTheme.colorScheme.errorContainer else MaterialTheme.colorScheme.primaryFixed
        Canvas(Modifier.fillMaxSize().graphicsLayer { compositingStrategy = CompositingStrategy.Offscreen }) {
            val edge = side.toPx() + 10.dp.toPx() * breath
            val at = Offset((size.width - edge) / 2, (size.height - edge) / 2)
            val round = CornerRadius(44.dp.toPx())
            drawRect(Color.Black.copy(alpha = .55f))
            drawRoundRect(Color.Black, at, Size(edge, edge), round, blendMode = BlendMode.Clear)
            drawRoundRect(line, at, Size(edge, edge), round, Stroke(5.dp.toPx()))
        }
        Text(
            stringResource(if (wrong) R.string.scan_wrong else R.string.scan_hint),
            Modifier.align(Alignment.BottomCenter).navigationBarsPadding().padding(32.dp, 32.dp, 32.dp, if (maxWidth > maxHeight) 8.dp else 72.dp),
            Color.White, textAlign = TextAlign.Center, style = MaterialTheme.typography.titleMediumEmphasized,
        )
    }
}

private class QrAnalyzer(private val onText: (String) -> Unit) : ImageAnalysis.Analyzer {
    private val reader = MultiFormatReader().apply { setHints(mapOf(DecodeHintType.POSSIBLE_FORMATS to listOf(BarcodeFormat.QR_CODE), DecodeHintType.TRY_HARDER to true)) }

    override fun analyze(image: ImageProxy) = image.use {
        val plane = it.planes[0]
        val bytes = ByteArray(plane.buffer.remaining()).also(plane.buffer::get)
        // The last line may be shorter than the others.
        val light = bytes.copyOf(plane.rowStride * it.height)
        try {
            onText(reader.decodeWithState(BinaryBitmap(HybridBinarizer(PlanarYUVLuminanceSource(light, plane.rowStride, it.height, 0, 0, it.width, it.height, false)))).text)
        } catch (_: ReaderException) {
            // Nothing in this frame.
        }
    }
}
