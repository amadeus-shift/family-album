package ch.familyalbum

import android.content.Context
import android.graphics.Bitmap
import android.graphics.Canvas
import android.graphics.Color
import android.graphics.Matrix
import android.graphics.RectF
import android.graphics.Typeface
import android.net.Uri
import android.provider.DocumentsContract
import android.text.Layout
import android.text.StaticLayout
import android.text.TextPaint
import java.io.ByteArrayOutputStream
import java.io.IOException
import java.io.OutputStream
import java.time.format.DateTimeFormatter
import java.util.Locale
import kotlin.math.max
import kotlin.math.roundToInt
import kotlinx.coroutines.flow.first

/** A4 in points, 72 to the inch. */
const val PAPER_WIDTH = 595f
const val PAPER_HEIGHT = 842f
private const val EDGE = 34f
private const val SPACE = 8f
private const val PRINT = 300f / 72f

sealed interface Part {
    val place: RectF

    class Picture(override val place: RectF, val photo: Photo) : Part

    class Words(override val place: RectF, val text: String, val style: Style) : Part
}

enum class Style(val size: Float, val bold: Boolean, val italic: Boolean, val centred: Boolean) {
    Title(34f, true, false, true), Range(13f, false, false, true), Text(12f, false, true, false), Day(15f, true, false, false), Comment(10f, false, true, false)
}

class Paper(val parts: List<Part>)

/** Lays the album out on A4 pages, day by day. Every picture is shown whole, nothing is cut off. */
fun book(album: Album, comments: Map<Long, List<Comment>>, locale: Locale): List<Paper> {
    val photos = album.photos.filter { it.videoSeconds == null }
    if (photos.isEmpty()) return emptyList()
    val width = PAPER_WIDTH - 2 * EDGE
    val bottom = PAPER_HEIGHT - EDGE
    val pages = mutableListOf<Paper>()
    var parts = mutableListOf<Part>()
    var y = EDGE

    fun turn() {
        if (parts.isNotEmpty()) pages += Paper(parts)
        parts = mutableListOf()
        y = EDGE
    }

    fun words(text: String, style: Style) {
        val height = layout(text, style, width, 1f).height.toFloat()
        parts += Part.Words(RectF(EDGE, y, EDGE + width, y + height), text, style)
        y += height + SPACE
    }

    val day = DateTimeFormatter.ofPattern("EEEE, d. MMMM y", locale)
    val cover = photos.find { it.id == album.face } ?: photos.first()
    y = EDGE + 20
    words(album.title, Style.Title)
    words(listOf(photos.first(), photos.last()).map { DateTimeFormatter.ofPattern("d. MMMM y", locale).format(it.day) }.distinct().joinToString(" – "), Style.Range)
    album.text?.text?.takeIf(String::isNotEmpty)?.let { words(it.take(1200), Style.Text) }
    y += SPACE
    parts += Part.Picture(fit(cover, EDGE, y, width, bottom - y), cover)
    turn()

    for ((date, ofDay) in photos.groupBy { it.day }) {
        val text = album.days[date]?.text?.takeIf(String::isNotEmpty)?.take(1500)
        val head = layout(day.format(date), Style.Day, width, 1f).height + (text?.let { layout(it, Style.Text, width, 1f).height + SPACE } ?: 0f) + SPACE
        val lines = lines(ofDay).map { line ->
            val said = line.flatMap { comments[it.id].orEmpty() }.joinToString("\n") { "«${it.text}» ${it.by}" }.take(1500)
            val below = if (said.isEmpty()) 0f else layout(said, Style.Comment, width, 1f).height + SPACE
            // Side by side with the same height, together as wide as the page; two large ones fit on one page.
            val ratio = line.sumOf { (it.width.toFloat() / it.height).toDouble() }.toFloat()
            Line(line, said, below, ratio, minOf((width - SPACE * (line.size - 1)) / ratio, 340f, bottom - EDGE - below))
        }
        // A date never stands alone at the bottom.
        if (y > EDGE && y + head + SPACE + lines.first().let { it.height + it.below } > bottom) turn()
        words(day.format(date), Style.Day)
        text?.let { words(it, Style.Text) }
        for ((line, said, below, ratio, height) in lines) {
            if (y + height + below > bottom) turn()
            var x = EDGE + (width - (height * ratio + SPACE * (line.size - 1))) / 2
            for (photo in line) {
                val wide = height * photo.width / photo.height
                parts += Part.Picture(RectF(x, y, x + wide, y + height), photo)
                x += wide + SPACE
            }
            y += height + SPACE
            if (said.isNotEmpty()) words(said, Style.Comment)
        }
        y += SPACE
    }
    turn()
    return pages
}

private data class Line(val photos: List<Photo>, val said: String, val below: Float, val ratio: Float, val height: Float)

/** One large picture, then two next to each other, and so on; upright ones never stand alone. */
private fun lines(photos: List<Photo>): List<List<Photo>> = buildList {
    var i = 0
    var single = true
    while (i < photos.size) {
        val upright = photos[i].height > photos[i].width
        val count = if ((single && !upright) || i == photos.lastIndex) 1 else 2
        add(photos.subList(i, i + count))
        i += count
        single = count != 1
    }
}

private fun fit(photo: Photo, x: Float, y: Float, width: Float, height: Float): RectF {
    val scale = minOf(width / photo.width, height / photo.height)
    val left = x + (width - photo.width * scale) / 2
    return RectF(left, y, left + photo.width * scale, y + photo.height * scale)
}

private fun layout(text: String, style: Style, width: Float, scale: Float): StaticLayout {
    val paint = TextPaint(TextPaint.ANTI_ALIAS_FLAG).apply {
        textSize = style.size * scale
        color = Color.rgb(40, 36, 32)
        typeface = Typeface.create(
            Typeface.SANS_SERIF,
            if (style.bold && style.italic) Typeface.BOLD_ITALIC else if (style.bold) Typeface.BOLD else if (style.italic) Typeface.ITALIC else Typeface.NORMAL,
        )
    }
    return StaticLayout.Builder.obtain(text, 0, text.length, paint, (width * scale).roundToInt())
        .setAlignment(if (style.centred) Layout.Alignment.ALIGN_CENTER else Layout.Alignment.ALIGN_NORMAL).setIncludePad(false).build()
}

/** The words of a page as it will be printed. */
fun Part.Words.draw(canvas: Canvas, scale: Float) {
    canvas.save()
    canvas.translate(place.left * scale, place.top * scale)
    layout(text, style, place.width(), scale).draw(canvas)
    canvas.restore()
}

/**
 * Writes the PDF directly to its place, one picture after the other, so even a long album needs little
 * memory. Pictures are JPEG with 300 dots per inch, words too: so they look the same in every print shop.
 */
suspend fun writeBook(pages: List<Paper>, node: Node, out: OutputStream, progress: (Float) -> Unit) {
    var written = 0L
    val offsets = sortedMapOf<Int, Long>()
    fun write(bytes: ByteArray) {
        out.write(bytes)
        written += bytes.size
    }
    fun write(text: String) = write(text.toByteArray(Charsets.ISO_8859_1))
    fun obj(number: Int, dictionary: String, data: ByteArray? = null) {
        offsets[number] = written
        write("$number 0 obj\n<<$dictionary${if (data != null) " /Length ${data.size}" else ""}>>\n")
        if (data != null) {
            write("stream\n")
            write(data)
            write("\nendstream\n")
        }
        write("endobj\n")
    }
    write("%PDF-1.4\n%\u00e2\u00e3\u00cf\u00d3\n")
    var next = 3
    val kids = mutableListOf<Int>()
    pages.forEachIndexed { i, page ->
        val images = page.parts.map { part ->
            val bitmap = when (part) {
                is Part.Picture -> printed(part, node)
                is Part.Words -> Bitmap.createBitmap((part.place.width() * PRINT).roundToInt(), (part.place.height() * PRINT).roundToInt().coerceAtLeast(1), Bitmap.Config.ARGB_8888).also {
                    Canvas(it).apply { drawColor(Color.WHITE); translate(-part.place.left * PRINT, -part.place.top * PRINT); part.draw(this, PRINT) }
                }
            }
            val jpeg = ByteArrayOutputStream().also { bitmap.compress(Bitmap.CompressFormat.JPEG, 93, it) }.toByteArray()
            val number = next++
            obj(number, "/Type /XObject /Subtype /Image /Width ${bitmap.width} /Height ${bitmap.height} /ColorSpace /DeviceRGB /BitsPerComponent 8 /Filter /DCTDecode", jpeg)
            bitmap.recycle()
            number
        }
        val content = page.parts.zip(images).joinToString("\n") { (part, image) ->
            val p = part.place
            "q ${"%.2f 0 0 %.2f %.2f %.2f".format(Locale.ROOT, p.width(), p.height(), p.left, PAPER_HEIGHT - p.bottom)} cm /I$image Do Q"
        }
        val contents = next++
        obj(contents, "", content.toByteArray())
        val number = next++
        obj(number, "/Type /Page /Parent 2 0 R /MediaBox [0 0 ${PAPER_WIDTH.toInt()} ${PAPER_HEIGHT.toInt()}] /Contents $contents 0 R /Resources <</XObject <<${images.joinToString(" ") { "/I$it $it 0 R" }}>>>>")
        kids += number
        progress((i + 1f) / pages.size)
    }
    obj(1, "/Type /Catalog /Pages 2 0 R")
    obj(2, "/Type /Pages /Count ${kids.size} /Kids [${kids.joinToString(" ") { "$it 0 R" }}]")
    val table = written
    write("xref\n0 $next\n0000000000 65535 f \n")
    offsets.values.forEach { write("%010d 00000 n \n".format(Locale.ROOT, it)) }
    write("trailer\n<</Size $next /Root 1 0 R>>\nstartxref\n$table\n%%EOF\n")
}

private suspend fun printed(part: Part.Picture, node: Node): Bitmap {
    val original = (node.original(part.photo).first { it !is Original.Loading } as? Original.Ready)?.bitmap ?: throw IOException("original cannot be read")
    val width = (part.place.width() * PRINT).roundToInt()
    val scale = max(1f, original.width / width.toFloat())
    val plain = if (original.config == Bitmap.Config.HARDWARE) original.copy(Bitmap.Config.ARGB_8888, false) else original
    // A copy in any case: the caller recycles it, while the original may still be on screen.
    val small = Bitmap.createBitmap((original.width / scale).roundToInt().coerceAtLeast(1), (original.height / scale).roundToInt().coerceAtLeast(1), Bitmap.Config.ARGB_8888)
    Canvas(small).apply { drawColor(Color.WHITE); drawBitmap(plain, Matrix().apply { setScale(1 / scale, 1 / scale) }, android.graphics.Paint(android.graphics.Paint.FILTER_BITMAP_FLAG)) }
    return small
}

/** Every original, unchanged, into a folder the person chose. */
suspend fun Context.writeOriginals(album: Album, folder: Uri, node: Node, progress: (Float) -> Unit) {
    val parent = DocumentsContract.buildDocumentUriUsingTree(folder, DocumentsContract.getTreeDocumentId(folder))
    val into = DocumentsContract.createDocument(contentResolver, parent, DocumentsContract.Document.MIME_TYPE_DIR, album.title) ?: throw IOException("no folder")
    album.photos.forEachIndexed { i, photo ->
        // Waits until this one has arrived completely.
        node.original(photo).first { it !is Original.Loading }
        val file = DocumentsContract.createDocument(contentResolver, into, photo.type, photo.fileName()) ?: throw IOException("no file")
        contentResolver.openOutputStream(file)!!.use { node.copy(photo, it) }
        progress((i + 1f) / album.photos.size)
    }
}
