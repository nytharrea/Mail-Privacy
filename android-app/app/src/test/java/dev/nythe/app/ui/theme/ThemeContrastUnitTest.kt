package dev.nythe.app.ui.theme

import androidx.compose.material3.ColorScheme
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.toArgb
import dev.nythe.app.core.uniffi.uniffiWcagContrastRatio
import org.junit.Assert.assertTrue
import org.junit.Test

class ThemeContrastUnitTest {

    private fun contrastRatio(foreground: Color, background: Color): Double =
        uniffiWcagContrastRatio(foreground.toArgb().toUInt(), background.toArgb().toUInt())

    private fun verifyAllPairs(mode: String, scheme: ColorScheme, semantic: NytheSemanticColors) {
        val checks = listOf(
            Triple("onSurface/surface", scheme.onSurface to scheme.surface, 4.5),
            Triple("onSurfaceVariant/surface", scheme.onSurfaceVariant to scheme.surface, 4.5),
            Triple("onSurfaceVariant/containerHigh", scheme.onSurfaceVariant to scheme.surfaceContainerHigh, 4.5),
            Triple("primary/surface", scheme.primary to scheme.surface, 4.5),
            Triple("onPrimary/primary", scheme.onPrimary to scheme.primary, 4.5),
            Triple("onPrimaryContainer/primaryContainer", scheme.onPrimaryContainer to scheme.primaryContainer, 4.5),
            Triple("onSecondaryContainer/secondaryContainer", scheme.onSecondaryContainer to scheme.secondaryContainer, 4.5),
            Triple("onTertiaryContainer/tertiaryContainer", scheme.onTertiaryContainer to scheme.tertiaryContainer, 4.5),
            Triple("error/surface", scheme.error to scheme.surface, 4.5),
            Triple("onError/error", scheme.onError to scheme.error, 4.5),
            Triple("onErrorContainer/errorContainer", scheme.onErrorContainer to scheme.errorContainer, 4.5),
            Triple("forwarded/surface", semantic.forwarded to scheme.surface, 4.5),
            Triple("onForwarded/forwarded", semantic.onForwarded to semantic.forwarded, 4.5),
            Triple("onForwardedContainer/forwardedContainer", semantic.onForwardedContainer to semantic.forwardedContainer, 4.5),
            Triple("paused/surface", semantic.paused to scheme.surface, 4.5),
            Triple("onPausedContainer/pausedContainer", semantic.onPausedContainer to semantic.pausedContainer, 4.5),
            Triple("relay/surface", semantic.relay to scheme.surface, 4.5),
            Triple("onRelayContainer/relayContainer", semantic.onRelayContainer to semantic.relayContainer, 4.5),
            Triple("lab/surface", semantic.lab to scheme.surface, 4.5),
            Triple("onLabContainer/labContainer", semantic.onLabContainer to semantic.labContainer, 4.5),
            Triple("outline/surface", scheme.outline to scheme.surface, 3.0),
            Triple("outline/containerHigh", scheme.outline to scheme.surfaceContainerHigh, 3.0)
        )
        for ((label, pair, target) in checks) {
            val ratio = contrastRatio(pair.first, pair.second)
            assertTrue("$mode $label contrast %.2f is below %.1f".format(ratio, target), ratio >= target)
        }
    }

    @Test
    fun allDarkAccentSchemesMeetEveryWcagContrastTarget() {
        for (accent in NytheAccentPalette.entries) {
            verifyAllPairs("Dark/${accent.key}", carbonSlateDarkColorScheme(accent), carbonSlateDarkSemanticColors())
        }
    }

    @Test
    fun allLightAccentSchemesMeetEveryWcagContrastTarget() {
        for (accent in NytheAccentPalette.entries) {
            verifyAllPairs("Light/${accent.key}", carbonSlateLightColorScheme(accent), carbonSlateLightSemanticColors())
        }
    }

    @Test
    fun allAmoledAccentSchemesMeetEveryWcagContrastTarget() {
        for (accent in NytheAccentPalette.entries) {
            verifyAllPairs("AMOLED/${accent.key}", carbonSlateAmoledColorScheme(carbonSlateDarkColorScheme(accent), accent), carbonSlateDarkSemanticColors())
        }
    }

    @Test
    fun typographyMeetsMinimumTwelveSpFloor() {
        val styles = listOf(
            NytheTypography.bodyLarge, NytheTypography.bodyMedium, NytheTypography.bodySmall,
            NytheTypography.labelLarge, NytheTypography.labelMedium, NytheTypography.labelSmall,
            NytheAddressStyle, NytheMonoCounterStyle
        )
        for (style in styles) assertTrue("Font size ${style.fontSize} below 12sp", style.fontSize.value >= 12f)
    }

    @Test
    fun allAppIconPalettesMeetGraphicalContrastTarget() {
        assertTrue("Expected 5 selectable app icons", NytheAppIcon.entries.size == 5)
        assertTrue("Default app icon must be Nythe Blue & Red", NytheAppIcon.fromKey(null) == NytheAppIcon.NYTHE_CRIMSON)
        for (icon in NytheAppIcon.entries) {
            for ((label, fg, bg) in listOf(
                Triple("dark envelope", icon.darkEnvelope, icon.darkBg),
                Triple("dark leftAccent", icon.darkLeftAccent, icon.darkBg),
                Triple("dark slash", icon.darkSlash, icon.darkBg),
                Triple("light envelope", icon.lightEnvelope, icon.lightBg),
                Triple("light leftAccent", icon.lightLeftAccent, icon.lightBg),
                Triple("light slash", icon.lightSlash, icon.lightBg)
            )) {
                val ratio = contrastRatio(fg, bg)
                assertTrue("AppIcon/${icon.key} $label contrast %.2f is below 3.0".format(ratio), ratio >= 3.0)
            }
        }
    }

    @Test
    fun appIconsSyncToExpectedSignaturePalettes() {
        assertTrue(NytheAccentPalette.entries.size == 5)
        assertTrue(NytheAccentPalette.forAppIcon(NytheAppIcon.NYTHE_CRIMSON) == NytheAccentPalette.NYTHE_BLUE)
        assertTrue(NytheAccentPalette.forAppIcon(NytheAppIcon.TURKISH_TURQUOISE) == NytheAccentPalette.TURKISH_TURQUOISE)
        assertTrue(NytheAccentPalette.forAppIcon(NytheAppIcon.ICE_TURQUOISE_RED) == NytheAccentPalette.ICE_TURQUOISE)
        assertTrue(NytheAccentPalette.forAppIcon(NytheAppIcon.IZNIK_NIGHT) == NytheAccentPalette.IZNIK_NIGHT)
        assertTrue(NytheAccentPalette.forAppIcon(NytheAppIcon.CLASSIC_CARBON) == NytheAccentPalette.CLASSIC_CARBON)
    }

    @Test
    fun privacyRuleTemplatesExposeThreeValidPresets() {
        val templates = dev.nythe.app.core.uniffi.uniffiPrivacyRuleTemplates()
        assertTrue("Expected 3 rule templates, got ${templates.size}", templates.size == 3)
        for (tpl in templates) {
            assertTrue("Template ${tpl.key} missing title", tpl.title.isNotBlank())
            assertTrue("Template ${tpl.key} missing ruleName", tpl.ruleName.isNotBlank())
            assertTrue("Template ${tpl.key} missing conditions", tpl.conditions.isNotEmpty())
            assertTrue("Template ${tpl.key} missing actions", tpl.actions.isNotEmpty())
        }
    }
}
