package ch.familyalbum

import android.content.Context
import android.graphics.Bitmap
import android.graphics.BitmapFactory
import android.net.Uri
import androidx.activity.compose.rememberLauncherForActivityResult
import androidx.activity.result.PickVisualMediaRequest
import androidx.activity.result.contract.ActivityResultContracts.PickVisualMedia
import androidx.compose.foundation.Image
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.material3.Icon
import androidx.compose.material3.MaterialShapes
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.material3.toShape
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateMapOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.setValue
import androidx.compose.runtime.staticCompositionLocalOf
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.asImageBitmap
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.layout.ContentScale
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.semantics.Role as Kind
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import java.io.ByteArrayOutputStream
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext

/** Pictures of the people in the family being shown, by person. */
val LocalFaces = staticCompositionLocalOf<Map<Long, Bitmap>> { emptyMap() }

@Composable
fun rememberFaces(family: Family, node: Node): Map<Long, Bitmap> {
    val faces = remember { mutableStateMapOf<Long, Bitmap>() }
    val known = remember { HashMap<Long, Long>() }
    val wanted = family.members.associate { it.id to it.face }
    LaunchedEffect(wanted) {
        for ((person, face) in wanted) {
            if (known[person] == face) continue
            val picture = face?.let { node.face(person) }
            if (picture != null) faces[person] = picture else faces.remove(person)
            if (face != null) known[person] = face else known.remove(person)
        }
    }
    return faces
}

/** Every person has a shape and colour of their own, always the same ones. With a picture it fills the shape. */
@Composable
fun Face(
    id: Long, name: String, size: Dp, modifier: Modifier = Modifier, colours: Pair<Color, Color>? = null, picture: Bitmap? = LocalFaces.current[id], turn: () -> Float = { 0f },
) {
    val shapes = listOf(MaterialShapes.Cookie6Sided, MaterialShapes.Clover4Leaf, MaterialShapes.Sunny, MaterialShapes.Pentagon, MaterialShapes.Flower, MaterialShapes.Cookie12Sided, MaterialShapes.Gem)
    val scheme = MaterialTheme.colorScheme
    val (fill, on) = colours ?: listOf(scheme.secondary to scheme.onSecondary, scheme.primary to scheme.onPrimary, scheme.tertiary to scheme.onTertiary)[Math.floorMod(id, 3)]
    val shape = shapes[Math.floorMod(id, shapes.size)].toShape()
    Box(modifier.size(size), Alignment.Center) {
        Box(Modifier.matchParentSize().graphicsLayer { rotationZ = turn() }.clip(shape).background(fill)) {
            // The shape turns, the person stays upright.
            picture?.let { Image(remember(it) { it.asImageBitmap() }, null, Modifier.matchParentSize().graphicsLayer { rotationZ = -turn() }, contentScale = ContentScale.Crop) }
        }
        if (picture == null) Text(name.take(1), color = on, style = if (size > 120.dp) MaterialTheme.typography.displayMediumEmphasized else if (size > 60.dp) MaterialTheme.typography.headlineMediumEmphasized else MaterialTheme.typography.titleMediumEmphasized)
    }
}

/** One's own face, large. A tap chooses a picture, and nobody has to. */
@Composable
fun FacePicker(id: Long, name: String, picture: Bitmap?, onPick: (ByteArray?) -> Unit) = Column(Modifier.fillMaxWidth().padding(bottom = 12.dp), horizontalAlignment = Alignment.CenterHorizontally) {
    val context = LocalContext.current
    val scope = rememberCoroutineScope()
    var unreadable by remember { mutableStateOf(false) }
    val picker = rememberLauncherForActivityResult(PickVisualMedia()) { file ->
        if (file != null) scope.launch {
            val face = withContext(Dispatchers.IO) { context.faceOf(file) }
            unreadable = face == null
            if (face != null) onPick(face)
        }
    }
    val scheme = MaterialTheme.colorScheme
    Box(Modifier.clip(MaterialTheme.shapes.extraLarge).clickable(onClickLabel = stringResource(R.string.choose_face), role = Kind.Button) { picker.launch(PickVisualMediaRequest(PickVisualMedia.ImageOnly)) }.padding(8.dp)) {
        Face(id, name.ifBlank { "?" }, 124.dp, picture = picture)
        Box(Modifier.align(Alignment.BottomEnd).size(42.dp).background(scheme.background, CircleShape).padding(3.dp).background(scheme.primaryContainer, CircleShape), Alignment.Center) {
            Icon(if (picture == null) Icons.plus else Icons.edit, stringResource(R.string.choose_face), Modifier.size(20.dp), scheme.onPrimaryContainer)
        }
    }
    if (unreadable) Text(stringResource(R.string.face_unreadable), color = scheme.error)
    if (picture != null) TextButton({ onPick(null) }) { Text(stringResource(R.string.remove_face)) }
}

private const val FACE = 384

/** As much as the others accept, see `MAX_FACE` in the Rust half. */
private const val MOST = 100_000

/** The middle of a picture, small and without anything the camera wrote into it. */
fun Context.faceOf(file: Uri): ByteArray? = runCatching {
    val whole = contentResolver.openInputStream(file)!!.use { decode(it.readBytes()) }!!
    val side = minOf(whole.width, whole.height)
    val square = Bitmap.createBitmap(whole, (whole.width - side) / 2, (whole.height - side) / 2, side, side)
    square.copy(Bitmap.Config.ARGB_8888, false).face()
}.getOrNull()

fun Bitmap.face(): ByteArray {
    val small = Bitmap.createScaledBitmap(this, FACE, FACE, true)
    return listOf(85, 60, 30).firstNotNullOf { quality ->
        ByteArrayOutputStream().also { small.compress(Bitmap.CompressFormat.JPEG, quality, it) }.toByteArray().takeIf { it.size <= MOST || quality == 30 }
    }
}

/** Null if it is no picture or one far too large, whoever sent it. */
fun readFace(bytes: ByteArray): Bitmap? {
    val bounds = BitmapFactory.Options().apply { inJustDecodeBounds = true }
    BitmapFactory.decodeByteArray(bytes, 0, bytes.size, bounds)
    if (bounds.outWidth !in 1..1024 || bounds.outHeight !in 1..1024) return null
    return BitmapFactory.decodeByteArray(bytes, 0, bytes.size)
}
