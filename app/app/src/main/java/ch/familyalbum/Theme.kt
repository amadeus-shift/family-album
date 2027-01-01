package ch.familyalbum

import android.os.Build
import androidx.compose.foundation.isSystemInDarkTheme
import androidx.compose.material3.LocalContentColor
import androidx.compose.material3.MaterialExpressiveTheme
import androidx.compose.material3.MotionScheme
import androidx.compose.material3.Typography
import androidx.compose.material3.darkColorScheme
import androidx.compose.material3.dynamicDarkColorScheme
import androidx.compose.material3.dynamicLightColorScheme
import androidx.compose.material3.lightColorScheme
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.text.TextStyle
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.em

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

/** Headings are heavy and tight, everything else stays quiet. */
private val type = Typography().run {
    fun TextStyle.heavy() = copy(fontWeight = FontWeight.ExtraBold, letterSpacing = (-.02).em)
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
    MaterialExpressiveTheme(scheme, MotionScheme.expressive(), typography = type) {
        CompositionLocalProvider(LocalContentColor provides scheme.onBackground, content = content)
    }
}
