package com.resona.music.ui.theme

import androidx.compose.runtime.Composable
import androidx.compose.runtime.Immutable
import androidx.compose.runtime.staticCompositionLocalOf
import androidx.compose.ui.graphics.Color
import com.resona.music.model.BackdropStyle

/** Signature Resona brand mint-wave color — used tastefully for brand mark & live indicators, never flooded. */
val ResonaWaveMint = Color(0xFF16E69D)

@Immutable
data class GlassPalette(
    val isDark: Boolean,
    val accent: Color,
    val canvasObsidian: Color,
    val windowBg: Color,
    val cardBg: Color,
    val cardHoverBg: Color,
    val pillBg: Color,
    val pillActiveBg: Color,
    val ctaBg: Color,
    val ctaFg: Color,
    val dockBg: Color,
    val sheetBg: Color,
    val specularBorder: Color,
    val subtleBorder: Color,
    val activeRing: Color,
    val textPrimary: Color,
    val textMuted: Color,
    val danger: Color,
    val warning: Color,
    val ambientOpacity: Float,
)

fun buildGlassPalette(
    isDark: Boolean,
    accent: Color,
    backdrop: BackdropStyle,
): GlassPalette {
    val translucent = backdrop != BackdropStyle.OBSIDIAN_OLED
    return if (isDark) {
        GlassPalette(
            isDark = true,
            accent = accent,
            canvasObsidian = Color(0xFF06080E),
            windowBg = if (translucent) Color(0xFF0A0F1A) else Color(0xFF05070C),
            cardBg = if (translucent) Color(0xCC111726) else Color(0xFF101520),
            cardHoverBg = Color(0x18FFFFFF),
            pillBg = Color(0x1AFFFFFF),
            pillActiveBg = Color(0x2EFFFFFF),
            ctaBg = Color(0xFFFAFAFA),
            ctaFg = Color(0xFF0A0E17),
            dockBg = if (translucent) Color(0xF50D121E) else Color(0xFC0A0D16),
            sheetBg = Color(0xFA0E1320),
            specularBorder = Color(0x24FFFFFF),
            subtleBorder = Color(0x12FFFFFF),
            activeRing = Color(0xC8FFFFFF),
            textPrimary = Color(0xFFFAFAFA),
            textMuted = Color(0xFF9EA8BC),
            danger = Color(0xFFE05246),
            warning = Color(0xFFF0A63A),
            ambientOpacity = when (backdrop) {
                BackdropStyle.AMBIENT_GLOW -> 0.44f
                BackdropStyle.FROSTED_GLASS -> 0.30f
                BackdropStyle.OBSIDIAN_OLED -> 0.16f
            },
        )
    } else {
        GlassPalette(
            isDark = false,
            accent = accent,
            canvasObsidian = Color(0xFFF4F6FB),
            windowBg = Color(0xFFF8FAFE),
            cardBg = Color(0xFAFFFFFF),
            cardHoverBg = Color(0xFFE6ECF5),
            pillBg = Color(0x14242F42),
            pillActiveBg = Color(0xFFFFFFFF),
            ctaBg = Color(0xFF121826),
            ctaFg = Color(0xFFFFFFFF),
            dockBg = Color(0xFAFFFFFF),
            sheetBg = Color(0xFCFFFFFF),
            specularBorder = Color(0x20263042),
            subtleBorder = Color(0x12263042),
            activeRing = accent.copy(alpha = 0.8f),
            textPrimary = Color(0xFF121722),
            textMuted = Color(0xFF5D687D),
            danger = Color(0xFFD63B30),
            warning = Color(0xFFD47B15),
            ambientOpacity = 0.14f,
        )
    }
}

val LocalGlassPalette = staticCompositionLocalOf {
    buildGlassPalette(isDark = true, accent = ResonaWaveMint, backdrop = BackdropStyle.FROSTED_GLASS)
}

@Composable
fun currentGlassPalette(): GlassPalette = LocalGlassPalette.current
