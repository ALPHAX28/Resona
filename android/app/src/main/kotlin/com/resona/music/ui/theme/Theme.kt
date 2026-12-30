package com.resona.music.ui.theme

import androidx.compose.foundation.isSystemInDarkTheme
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.darkColorScheme
import androidx.compose.material3.lightColorScheme
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.remember
import androidx.compose.ui.graphics.Color
import com.resona.music.model.AppThemeMode
import com.resona.music.model.BackdropStyle

@Composable
fun ResonaTheme(
    themeMode: AppThemeMode = AppThemeMode.DARK,
    backdrop: BackdropStyle = BackdropStyle.FROSTED_GLASS,
    accent: Color = ResonaWaveMint,
    content: @Composable () -> Unit,
) {
    val systemDark = isSystemInDarkTheme()
    val isDark = when (themeMode) {
        AppThemeMode.DARK -> true
        AppThemeMode.LIGHT -> false
        AppThemeMode.SYSTEM -> systemDark
    }

    val glass = remember(isDark, accent, backdrop) {
        buildGlassPalette(isDark = isDark, accent = accent, backdrop = backdrop)
    }

    val m3Scheme = if (isDark) {
        darkColorScheme(
            primary = glass.ctaBg,
            onPrimary = glass.ctaFg,
            secondary = glass.accent,
            onSecondary = glass.ctaFg,
            background = glass.canvasObsidian,
            onBackground = glass.textPrimary,
            surface = glass.windowBg,
            onSurface = glass.textPrimary,
            surfaceVariant = glass.cardBg,
            onSurfaceVariant = glass.textMuted,
            outline = glass.specularBorder,
            error = glass.danger,
        )
    } else {
        lightColorScheme(
            primary = glass.ctaBg,
            onPrimary = glass.ctaFg,
            secondary = glass.accent,
            onSecondary = glass.ctaFg,
            background = glass.canvasObsidian,
            onBackground = glass.textPrimary,
            surface = glass.windowBg,
            onSurface = glass.textPrimary,
            surfaceVariant = glass.cardBg,
            onSurfaceVariant = glass.textMuted,
            outline = glass.specularBorder,
            error = glass.danger,
        )
    }

    CompositionLocalProvider(LocalGlassPalette provides glass) {
        MaterialTheme(
            colorScheme = m3Scheme,
            typography = Typography,
            content = content,
        )
    }
}
