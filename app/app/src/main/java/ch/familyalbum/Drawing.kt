package ch.familyalbum

import android.graphics.Bitmap
import android.graphics.Canvas
import android.graphics.Color
import android.graphics.LinearGradient
import android.graphics.Paint
import android.graphics.Path
import android.graphics.Shader
import androidx.core.graphics.createBitmap
import kotlin.random.Random

private fun colours(vararg pairs: String) = pairs.map { p -> p.split(' ').map(Color::parseColor) }
private val skies = colours("#8ec5ea #e8f4fb", "#f6b17a #fde7c8", "#6b7fb8 #f1b9a4", "#9fd4cf #eef8ef", "#3d5a80 #98c1d9")
private val lands = colours("#4f7d5a #2f5540", "#7a8f4c #4d6132", "#5d7285 #33475c", "#b9825a #7c5137", "#3f6f6a #24484a")
private val houses = colours("#c8694f #d9a05b #8a5a6d #54728c #e4c59e").single()

/** The landscapes of design/entwuerfe.py: same number, same picture. */
fun draw(seed: Long, width: Int, height: Int): Bitmap {
    val r = Random(seed)
    val bitmap = createBitmap(width, height)
    val canvas = Canvas(bitmap)
    val paint = Paint(Paint.ANTI_ALIAS_FLAG)
    val w = width.toFloat()
    val h = height.toFloat()
    fun between(a: Float, b: Float) = a + r.nextFloat() * (b - a)
    fun shape(colour: Int, vararg points: Float) {
        val path = Path()
        points.toList().chunked(2).forEachIndexed { i, (x, y) -> if (i == 0) path.moveTo(x * w, y * h) else path.lineTo(x * w, y * h) }
        paint.color = colour
        canvas.drawPath(path, paint)
    }
    fun box(colour: Int, x: Float, y: Float, wide: Float, high: Float) {
        paint.color = colour
        canvas.drawRect(x * w, y * h, (x + wide) * w, (y + high) * h, paint)
    }
    fun ridge(base: Float, height: Float, colour: Int, n: Int = 6, snow: Boolean = false) {
        val points = List(n + 1) { it.toFloat() / n to base - between(0f, height) - if (it % 2 == 1) height / 2 else 0f }
        shape(colour, 0f, 1f, *points.flatMap { listOf(it.first, it.second) }.toFloatArray(), 1f, 1f)
        if (snow) points.drop(1).dropLast(1).filterIndexed { i, _ -> i % 2 == 0 }.forEach { (x, y) ->
            val d = height * .22f
            shape(Color.WHITE, x - d, y + d, x, y, x + d, y + d, x, y + d * .7f)
        }
    }

    val sky = skies.random(r)
    val (light, dark) = lands.random(r)
    paint.shader = LinearGradient(0f, 0f, 0f, h, sky[0], sky[1], Shader.TileMode.CLAMP)
    canvas.drawPaint(paint)
    paint.shader = null
    paint.color = Color.parseColor("#fff3c4")
    canvas.drawCircle(between(.15f, .85f) * w, between(.15f, .35f) * h, .08f * h, paint)
    when (val kind = r.nextInt(7)) {
        0, 1 -> {
            ridge(.66f, .28f, Color.parseColor("#8595a8"), 5, snow = true)
            ridge(.82f, .16f, light)
            ridge(.96f, .10f, dark)
        }
        2, 3, 4 -> {
            if (kind != 4) ridge(.58f, .20f, dark, 7)
            box(Color.parseColor("#3f86a8"), 0f, .58f, 1f, .42f)
            repeat(7) { box(0x80FFFFFF.toInt(), between(0f, .7f), .63f + it * .05f, between(.08f, .3f), .008f) }
            if (kind == 4) shape(Color.parseColor("#e8cf9a"), 0f, 1f, 0f, .84f, .25f, .8f, .5f, .8f, .75f, .83f, 1f, .9f, 1f, 1f)
            else between(.3f, .6f).let { x ->
                shape(Color.WHITE, x, .6f, x, .46f, x + .1f, .6f)
                shape(Color.parseColor("#8c3b32"), x - .05f, .61f, x + .15f, .61f, x + .12f, .65f, x - .02f, .65f)
            }
        }
        5 -> {
            ridge(.72f, .14f, light)
            repeat(14) {
                val x = between(0f, 1f)
                val y = between(.62f, 1f)
                val t = between(.14f, .3f)
                shape(dark, x, y - t, x + t * .32f, y, x - t * .32f, y)
            }
        }
        else -> {
            var x = 0f
            while (x < 1f) {
                val wide = between(.1f, .2f)
                val high = between(.25f, .55f)
                box(houses.random(r), x, 1 - high, wide, high)
                shape(Color.parseColor("#7d3f36"), x, 1 - high, x + wide / 2, .94f - high, x + wide, 1 - high)
                repeat(6) { box(Color.parseColor("#fdf3d8"), x + wide * (.2f + it % 2 * .4f), 1 - high + high * (.15f + it / 2 * .25f), wide * .2f, high * .1f) }
                x += wide + .01f
            }
        }
    }
    return bitmap
}
