package com.oc.archivemanager.ui.theme

import androidx.compose.foundation.isSystemInDarkTheme
import androidx.compose.material3.*
import androidx.compose.runtime.Composable
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.unit.sp

val DarkColorScheme = darkColorScheme(
    primary = Color(0xFF6750A4),
    secondary = Color(0xFFCCC2DC),
    tertiary = Color(0xFF7D5260),
    surface = Color(0xFF1C1B1F),
    background = Color(0xFF141218),
    error = Color(0xFFCF6679),
    onPrimary = Color(0xFFFFFFFF),
    onSecondary = Color(0xFF2C2330),
    onTertiary = Color(0xFFFFFFFF),
    onSurface = Color(0xFFE8E0E7),
    onBackground = Color(0xFFE6E0EA),
    onError = Color(0xFF000000),
    surfaceVariant = Color(0xFF2C2A33),
    onSurfaceVariant = Color(0xFFCAC4D0),
    inverseSurface = Color(0xFFE8E0E7),
    inverseOnSurface = Color(0xFF2C2A33),
    inversePrimary = Color(0xFFB39DDB),
    surfaceDim = Color(0xFF141218),
    surfaceBright = Color(0xFF2C2A33),
    container = Color(0xFF2C2A33),
    onContainer = Color(0xFFE8E0E7),
)

val LightColorScheme = lightColorScheme(
    primary = Color(0xFF6750A4),
    secondary = Color(0xFFCCC2DC),
    tertiary = Color(0xFF7D5260),
    surface = Color(0xFFF7F2FA),
    background = Color(0xFFFFFBFE),
    error = Color(0xFFBA1A1A),
    onPrimary = Color(0xFFFFFFFF),
    onSecondary = Color(0xFF332E41),
    onTertiary = Color(0xFFFFFFFF),
    onSurface = Color(0xFF1D1B20),
    onBackground = Color(0xFF1D1B20),
    onError = Color(0xFFFFFFFF),
    surfaceVariant = Color(0xFFE7E0EC),
    onSurfaceVariant = Color(0xFF49454F),
    inverseSurface = Color(0xFF312E38),
    inverseOnSurface = Color(0xFFF7F2FA),
    inversePrimary = Color(0xFFB39DDB),
    surfaceDim = Color(0xFFD7D1DE),
    surfaceBright = Color(0xFFF7F2FA),
    container = Color(0xFFE7E0EC),
    onContainer = Color(0xFF1D1B20),
)

val AppTypography = Typography(
    displayLarge = TextStyle(fontFamily = FontFamily.Default, fontSize = 36.sp, fontWeight = FontWeight.W400),
    displayMedium = TextStyle(fontSize = 28.sp, fontWeight = FontWeight.W400),
    titleLarge = TextStyle(fontSize = 22.sp, fontWeight = FontWeight.W500),
    titleMedium = TextStyle(fontSize = 16.sp, fontWeight = FontWeight.W500),
    bodyLarge = TextStyle(fontSize = 16.sp, fontWeight = FontWeight.W400),
    bodyMedium = TextStyle(fontSize = 14.sp, fontWeight = FontWeight.W400),
    labelLarge = TextStyle(fontSize = 14.sp, fontWeight = FontWeight.W500),
    bodySmall = TextStyle(fontSize = 12.sp, fontWeight = FontWeight.W400),
)

@Composable
fun ArchiveManagerTheme(
    darkTheme: Boolean = isSystemInDarkTheme(),
    content: @Composable () -> Unit
) {
    val colorScheme = if (darkTheme) DarkColorScheme else LightColorScheme
    MaterialTheme(
        colorScheme = colorScheme,
        typography = AppTypography,
        content = content
    )
}
