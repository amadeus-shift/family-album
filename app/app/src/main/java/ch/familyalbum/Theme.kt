package ch.familyalbum

import android.icu.util.ULocale
import android.os.Build
import androidx.compose.animation.animateColorAsState
import androidx.compose.foundation.isSystemInDarkTheme
import androidx.compose.material3.ColorScheme
import androidx.compose.material3.LocalContentColor
import androidx.compose.material3.MaterialExpressiveTheme
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.MotionScheme
import androidx.compose.material3.Typography
import androidx.compose.material3.darkColorScheme
import androidx.compose.material3.dynamicDarkColorScheme
import androidx.compose.material3.dynamicLightColorScheme
import androidx.compose.material3.lightColorScheme
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.getValue
import androidx.compose.runtime.remember
import androidx.compose.runtime.staticCompositionLocalOf
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.colorspace.ColorSpaces
import androidx.compose.ui.graphics.lerp
import androidx.compose.ui.platform.LocalConfiguration
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.em
import kotlin.math.cos
import kotlin.math.hypot
import kotlin.math.sin

private val light = lightColorScheme(
    primary = Color(0xFF8A4B32), onPrimary = Color(0xFFFBF7F0),
    primaryContainer = Color(0xFFF6DCCD), onPrimaryContainer = Color(0xFF4A2414), secondary = Color(0xFF3F6F6A), tertiary = Color(0xFF45608A), primaryFixed = Color(0xFFF6DCCD), onPrimaryFixedVariant = Color(0xFF6B3A26), onTertiaryFixedVariant = Color(0xFF2C466E), surfaceContainerLow = Color(0xFFF7F1E7),
    secondaryContainer = Color(0xFFF6DCCD), onSecondaryContainer = Color(0xFF1D1B17),
    background = Color(0xFFFBF7F0), surface = Color(0xFFFBF7F0), onSurface = Color(0xFF1D1B17), onSurfaceVariant = Color(0xFF6B655C),
    surfaceContainer = Color(0xFFF2EADD), surfaceContainerHigh = Color(0xFFF0E8DA), surfaceContainerHighest = Color(0xFFE6DCCB),
)
private val dark = darkColorScheme(
    primary = Color(0xFFF3B59B), onPrimary = Color(0xFF14130F),
    primaryContainer = Color(0xFF6B3A26), onPrimaryContainer = Color(0xFFF6DCCD), secondary = Color(0xFF9FD4CF), tertiary = Color(0xFFA9C3EA), primaryFixed = Color(0xFFF6DCCD), onPrimaryFixedVariant = Color(0xFF6B3A26), onTertiaryFixedVariant = Color(0xFF2C466E), surfaceContainerLow = Color(0xFF1B1914),
    secondaryContainer = Color(0xFF4A3227), onSecondaryContainer = Color(0xFFECE6DC),
    background = Color(0xFF14130F), surface = Color(0xFF14130F), onSurface = Color(0xFFECE6DC), onSurfaceVariant = Color(0xFFA9A296),
    surfaceContainer = Color(0xFF201E19), surfaceContainerHigh = Color(0xFF24221C), surfaceContainerHighest = Color(0xFF322F27),
)

private val latin = type(tight = true)
private val joined = type(tight = false)

/** Headings are heavy and tight, everything else stays quiet. Arabic and Indian letters hang together, so they keep their width. */
private fun type(tight: Boolean) = Typography().run {
    fun TextStyle.heavy() = copy(fontWeight = FontWeight.ExtraBold, letterSpacing = if (tight) (-.02).em else 0.em)
    copy(
        displaySmall = displaySmall.heavy(), titleLarge = titleLarge.heavy(),
        displayMediumEmphasized = displayMediumEmphasized.heavy(), headlineLargeEmphasized = headlineLargeEmphasized.heavy(),
        headlineMediumEmphasized = headlineMediumEmphasized.heavy(), titleLargeEmphasized = titleLargeEmphasized.heavy(),
        titleSmallEmphasized = titleSmallEmphasized.copy(fontWeight = FontWeight.Bold), labelLargeEmphasized = labelLargeEmphasized.copy(fontWeight = FontWeight.Bold),
    )
}

/** Colours of the phone; the warm ones of the design where Android has none. */
@Composable
fun AppTheme(content: @Composable () -> Unit) {
    val isDark = isSystemInDarkTheme()
    val scheme = when {
        Build.VERSION.SDK_INT < 31 -> if (isDark) dark else light
        isDark -> dynamicDarkColorScheme(LocalContext.current)
        else -> dynamicLightColorScheme(LocalContext.current)
    }
    val locale = LocalConfiguration.current.locales[0]
    val script = remember(locale) { ULocale.addLikelySubtags(ULocale.forLocale(locale)).script }
    MaterialExpressiveTheme(scheme, MotionScheme.expressive(), typography = if (script in setOf("Latn", "Cyrl", "Grek")) latin else joined) {
        CompositionLocalProvider(LocalContentColor provides scheme.onBackground, LocalPhone provides scheme, content = content)
    }
}

/** The colours of the phone itself, for whatever belongs to no family. */
val LocalPhone = staticCompositionLocalOf<ColorScheme> { error("outside of AppTheme") }

/** The same colour as bright as before, turned around the colour wheel. Never grey, or families would look alike, unless it is [quiet]. */
private fun Color.turned(degrees: Double, quiet: Boolean = false): Color {
    if (degrees == 0.0) return this
    val lab = convert(ColorSpaces.Oklab)
    val strength = hypot(lab.green, lab.blue)
    val more = if (quiet || strength < .001f) 1.0 else maxOf(strength, .07f).toDouble() / strength
    val (a, b) = if (strength < .001f && !quiet) .07 to .0 else lab.green * more to lab.blue * more
    val angle = Math.toRadians(degrees)
    return Color(lab.red, (a * cos(angle) - b * sin(angle)).toFloat(), (a * sin(angle) + b * cos(angle)).toFloat(), 1f, ColorSpaces.Oklab).convert(ColorSpaces.Srgb)
}

private val turns = listOf(0.0, 120.0, 240.0, 60.0, 180.0, 300.0)

/** The colours of the phone as they look in one of several families: for the bar and the button that leads to the others. */
@Composable
fun shade(number: Int): ColorScheme {
    val scheme = LocalPhone.current
    val spec = MaterialTheme.motionScheme.slowEffectsSpec<Color>()
    val turn = turns[number % turns.size]
    val strong by animateColorAsState(if (turn == 0.0) scheme.primary else scheme.primary.turned(turn), spec, "strong")
    val soft by animateColorAsState(scheme.primaryContainer.let { if (turn == 0.0) it else it.turned(turn) }, spec, "soft")
    val around = remember(scheme, turn) { scheme.around(turn) }
    return around.copy(primary = strong, secondary = strong, secondaryContainer = strong, onSecondaryContainer = around.onPrimary, surfaceContainer = lerp(scheme.surfaceContainer, soft, .55f))
}

/** Everything inside a family wears its colour, so that buttons, signs and cards go with the bar. */
@Composable
fun FamilyTheme(number: Int, content: @Composable () -> Unit) {
    val phone = LocalPhone.current
    val scheme = remember(phone, number) { phone.around(turns[number % turns.size]) }
    MaterialTheme(scheme) { CompositionLocalProvider(LocalContentColor provides scheme.onBackground, content = content) }
}

private fun ColorScheme.around(turn: Double): ColorScheme {
    fun Color.loud() = turned(turn)
    fun Color.soft() = turned(turn, quiet = true)
    return copy(
        primary = primary.loud(), onPrimary = onPrimary.soft(), primaryContainer = primaryContainer.loud(), onPrimaryContainer = onPrimaryContainer.soft(), inversePrimary = inversePrimary.loud(),
        secondary = secondary.soft(), onSecondary = onSecondary.soft(), secondaryContainer = secondaryContainer.soft(), onSecondaryContainer = onSecondaryContainer.soft(),
        tertiary = tertiary.soft(), onTertiary = onTertiary.soft(), tertiaryContainer = tertiaryContainer.soft(), onTertiaryContainer = onTertiaryContainer.soft(),
        primaryFixed = primaryFixed.loud(), primaryFixedDim = primaryFixedDim.loud(), onPrimaryFixed = onPrimaryFixed.soft(), onPrimaryFixedVariant = onPrimaryFixedVariant.soft(),
        tertiaryFixed = tertiaryFixed.soft(), tertiaryFixedDim = tertiaryFixedDim.soft(), onTertiaryFixed = onTertiaryFixed.soft(), onTertiaryFixedVariant = onTertiaryFixedVariant.soft(),
        background = background.soft(), onBackground = onBackground.soft(), surface = surface.soft(), onSurface = onSurface.soft(),
        surfaceVariant = surfaceVariant.soft(), onSurfaceVariant = onSurfaceVariant.soft(), surfaceTint = surfaceTint.loud(), outline = outline.soft(), outlineVariant = outlineVariant.soft(),
        surfaceBright = surfaceBright.soft(), surfaceDim = surfaceDim.soft(), surfaceContainerLowest = surfaceContainerLowest.soft(), surfaceContainerLow = surfaceContainerLow.soft(),
        surfaceContainer = surfaceContainer.soft(), surfaceContainerHigh = surfaceContainerHigh.soft(), surfaceContainerHighest = surfaceContainerHighest.soft(),
    )
}
