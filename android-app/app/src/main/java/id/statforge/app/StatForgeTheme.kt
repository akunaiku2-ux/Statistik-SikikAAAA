package id.statforge.app

import android.os.Build
import androidx.compose.foundation.isSystemInDarkTheme
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.darkColorScheme
import androidx.compose.material3.dynamicDarkColorScheme
import androidx.compose.material3.dynamicLightColorScheme
import androidx.compose.material3.lightColorScheme
import androidx.compose.runtime.Composable
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.LocalContext

private val LightColors = lightColorScheme(
    primary = Color(0xFF164B65), onPrimary = Color.White,
    surface = Color(0xFFF8F9FA), onSurface = Color(0xFF17212B),
    background = Color(0xFFF8F9FA), onBackground = Color(0xFF17212B),
)
private val DarkColors = darkColorScheme(
    primary = Color(0xFFA6D1E8), onPrimary = Color(0xFF00354A),
    surface = Color(0xFF101820), onSurface = Color(0xFFE3E8EA),
    background = Color(0xFF101820), onBackground = Color(0xFFE3E8EA),
)

@Composable
fun StatForgeTheme(content: @Composable () -> Unit) {
    val dark = isSystemInDarkTheme()
    val context = LocalContext.current
    val colors = if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.S) {
        if (dark) dynamicDarkColorScheme(context) else dynamicLightColorScheme(context)
    } else if (dark) DarkColors else LightColors
    MaterialTheme(colorScheme = colors, content = content)
}
