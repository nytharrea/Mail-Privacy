package dev.nythe.app.ui.theme

import android.os.Build
import androidx.compose.foundation.isSystemInDarkTheme
import androidx.compose.material3.ColorScheme
import androidx.compose.material3.ExperimentalMaterial3ExpressiveApi
import androidx.compose.material3.MaterialExpressiveTheme
import androidx.compose.material3.MotionScheme
import androidx.compose.material3.darkColorScheme
import androidx.compose.material3.dynamicDarkColorScheme
import androidx.compose.material3.dynamicLightColorScheme
import androidx.compose.material3.lightColorScheme
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.runtime.Immutable
import androidx.compose.runtime.compositionLocalOf
import androidx.compose.runtime.staticCompositionLocalOf
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.LocalContext

val LocalReducedMotion = compositionLocalOf { false }
val LocalAliasNoteColor = compositionLocalOf { NytheAliasNoteColor.SKY.dark }
val LocalNytheAppIcon = compositionLocalOf { NytheAppIcon.OFFICIAL_CRIMSON }
val LocalNytheDarkTheme = compositionLocalOf { true }

@Immutable
data class NytheSemanticColors(
    val forwarded: Color,
    val onForwarded: Color,
    val forwardedContainer: Color,
    val onForwardedContainer: Color,
    val paused: Color,
    val onPaused: Color,
    val pausedContainer: Color,
    val onPausedContainer: Color,
    val relay: Color,
    val onRelay: Color,
    val relayContainer: Color,
    val onRelayContainer: Color,
    val lab: Color,
    val onLab: Color,
    val labContainer: Color,
    val onLabContainer: Color
)

internal fun carbonSlateDarkSemanticColors(): NytheSemanticColors = NytheSemanticColors(
    forwarded = NythePalette.ForwardedDark,
    onForwarded = NythePalette.OnForwardedDark,
    forwardedContainer = NythePalette.ForwardedContainerDark,
    onForwardedContainer = NythePalette.OnForwardedContainerDark,
    paused = NythePalette.PausedDark,
    onPaused = NythePalette.OnPausedDark,
    pausedContainer = NythePalette.PausedContainerDark,
    onPausedContainer = NythePalette.OnPausedContainerDark,
    relay = NythePalette.RelayDark,
    onRelay = NythePalette.OnRelayDark,
    relayContainer = NythePalette.RelayContainerDark,
    onRelayContainer = NythePalette.OnRelayContainerDark,
    lab = NythePalette.TertiaryDark,
    onLab = NythePalette.OnTertiaryDark,
    labContainer = NythePalette.TertiaryContainerDark,
    onLabContainer = NythePalette.OnTertiaryContainerDark
)

internal fun carbonSlateLightSemanticColors(): NytheSemanticColors = NytheSemanticColors(
    forwarded = NythePalette.ForwardedLight,
    onForwarded = NythePalette.OnForwardedLight,
    forwardedContainer = NythePalette.ForwardedContainerLight,
    onForwardedContainer = NythePalette.OnForwardedContainerLight,
    paused = NythePalette.PausedLight,
    onPaused = NythePalette.OnPausedLight,
    pausedContainer = NythePalette.PausedContainerLight,
    onPausedContainer = NythePalette.OnPausedContainerLight,
    relay = NythePalette.RelayLight,
    onRelay = NythePalette.OnRelayLight,
    relayContainer = NythePalette.RelayContainerLight,
    onRelayContainer = NythePalette.OnRelayContainerLight,
    lab = NythePalette.TertiaryLight,
    onLab = NythePalette.OnTertiaryLight,
    labContainer = NythePalette.TertiaryContainerLight,
    onLabContainer = NythePalette.OnTertiaryContainerLight
)

val LocalNytheSemanticColors = staticCompositionLocalOf { carbonSlateDarkSemanticColors() }

internal fun carbonSlateDarkColorScheme(
    accent: NytheAccentPalette = NytheAccentPalette.MONOCHROME
): ColorScheme {
    val (primary, onPrimary, primaryContainer, onPrimaryContainer, inversePrimary) = when (accent) {
        NytheAccentPalette.MONOCHROME -> AccentQuad(
            NythePalette.MonoPrimaryDark,
            NythePalette.MonoOnPrimaryDark,
            NythePalette.MonoPrimaryContainerDark,
            NythePalette.MonoOnPrimaryContainerDark,
            NythePalette.MonoPrimaryLight
        )
        NytheAccentPalette.COBALT -> AccentQuad(
            NythePalette.CobaltPrimaryDark,
            NythePalette.CobaltOnPrimaryDark,
            NythePalette.CobaltPrimaryContainerDark,
            NythePalette.CobaltOnPrimaryContainerDark,
            NythePalette.CobaltPrimaryLight
        )
        NytheAccentPalette.COPPER -> AccentQuad(
            NythePalette.CopperPrimaryDark,
            NythePalette.CopperOnPrimaryDark,
            NythePalette.CopperPrimaryContainerDark,
            NythePalette.CopperOnPrimaryContainerDark,
            NythePalette.CopperPrimaryLight
        )
    }
    return darkColorScheme(
        primary = primary,
        onPrimary = onPrimary,
        primaryContainer = primaryContainer,
        onPrimaryContainer = onPrimaryContainer,
        secondary = NythePalette.SecondaryDark,
        onSecondary = NythePalette.OnSecondaryDark,
        secondaryContainer = NythePalette.SecondaryContainerDark,
        onSecondaryContainer = NythePalette.OnSecondaryContainerDark,
        tertiary = NythePalette.TertiaryDark,
        onTertiary = NythePalette.OnTertiaryDark,
        tertiaryContainer = NythePalette.TertiaryContainerDark,
        onTertiaryContainer = NythePalette.OnTertiaryContainerDark,
        background = NythePalette.CarbonSurfaceDark,
        onBackground = NythePalette.CarbonOnSurfaceDark,
        surface = NythePalette.CarbonSurfaceDark,
        onSurface = NythePalette.CarbonOnSurfaceDark,
        surfaceVariant = NythePalette.CarbonContainerHighDark,
        onSurfaceVariant = NythePalette.CarbonOnSurfaceVariantDark,
        surfaceContainerLowest = NythePalette.CarbonContainerLowestDark,
        surfaceContainerLow = NythePalette.CarbonContainerLowDark,
        surfaceContainer = NythePalette.CarbonContainerDark,
        surfaceContainerHigh = NythePalette.CarbonContainerHighDark,
        surfaceContainerHighest = NythePalette.CarbonContainerHighestDark,
        inverseSurface = NythePalette.CarbonInverseSurfaceDark,
        inverseOnSurface = NythePalette.CarbonInverseOnSurfaceDark,
        inversePrimary = inversePrimary,
        outline = NythePalette.CarbonOutlineDark,
        outlineVariant = NythePalette.CarbonOutlineVariantDark,
        error = NythePalette.ErrorDark,
        onError = NythePalette.OnErrorDark,
        errorContainer = NythePalette.ErrorContainerDark,
        onErrorContainer = NythePalette.OnErrorContainerDark
    )
}

internal fun carbonSlateLightColorScheme(
    accent: NytheAccentPalette = NytheAccentPalette.MONOCHROME
): ColorScheme {
    val (primary, onPrimary, primaryContainer, onPrimaryContainer, inversePrimary) = when (accent) {
        NytheAccentPalette.MONOCHROME -> AccentQuad(
            NythePalette.MonoPrimaryLight,
            NythePalette.MonoOnPrimaryLight,
            NythePalette.MonoPrimaryContainerLight,
            NythePalette.MonoOnPrimaryContainerLight,
            NythePalette.MonoPrimaryDark
        )
        NytheAccentPalette.COBALT -> AccentQuad(
            NythePalette.CobaltPrimaryLight,
            NythePalette.CobaltOnPrimaryLight,
            NythePalette.CobaltPrimaryContainerLight,
            NythePalette.CobaltOnPrimaryContainerLight,
            NythePalette.CobaltPrimaryDark
        )
        NytheAccentPalette.COPPER -> AccentQuad(
            NythePalette.CopperPrimaryLight,
            NythePalette.CopperOnPrimaryLight,
            NythePalette.CopperPrimaryContainerLight,
            NythePalette.CopperOnPrimaryContainerLight,
            NythePalette.CopperPrimaryDark
        )
    }
    return lightColorScheme(
        primary = primary,
        onPrimary = onPrimary,
        primaryContainer = primaryContainer,
        onPrimaryContainer = onPrimaryContainer,
        secondary = NythePalette.SecondaryLight,
        onSecondary = NythePalette.OnSecondaryLight,
        secondaryContainer = NythePalette.SecondaryContainerLight,
        onSecondaryContainer = NythePalette.OnSecondaryContainerLight,
        tertiary = NythePalette.TertiaryLight,
        onTertiary = NythePalette.OnTertiaryLight,
        tertiaryContainer = NythePalette.TertiaryContainerLight,
        onTertiaryContainer = NythePalette.OnTertiaryContainerLight,
        background = NythePalette.CarbonSurfaceLight,
        onBackground = NythePalette.CarbonOnSurfaceLight,
        surface = NythePalette.CarbonSurfaceLight,
        onSurface = NythePalette.CarbonOnSurfaceLight,
        surfaceVariant = NythePalette.CarbonContainerHighLight,
        onSurfaceVariant = NythePalette.CarbonOnSurfaceVariantLight,
        surfaceContainerLowest = NythePalette.CarbonContainerLowestLight,
        surfaceContainerLow = NythePalette.CarbonContainerLowLight,
        surfaceContainer = NythePalette.CarbonContainerLight,
        surfaceContainerHigh = NythePalette.CarbonContainerHighLight,
        surfaceContainerHighest = NythePalette.CarbonContainerHighestLight,
        inverseSurface = NythePalette.CarbonInverseSurfaceLight,
        inverseOnSurface = NythePalette.CarbonInverseOnSurfaceLight,
        inversePrimary = inversePrimary,
        outline = NythePalette.CarbonOutlineLight,
        outlineVariant = NythePalette.CarbonOutlineVariantLight,
        error = NythePalette.ErrorLight,
        onError = NythePalette.OnErrorLight,
        errorContainer = NythePalette.ErrorContainerLight,
        onErrorContainer = NythePalette.OnErrorContainerLight
    )
}

internal fun carbonSlateAmoledColorScheme(
    base: ColorScheme = carbonSlateDarkColorScheme()
): ColorScheme = base.copy(
    background = NythePalette.CarbonSurfaceAmoled,
    surface = NythePalette.CarbonSurfaceAmoled,
    surfaceContainerLowest = NythePalette.CarbonSurfaceAmoled,
    surfaceContainerLow = NythePalette.CarbonContainerLowAmoled,
    surfaceContainer = NythePalette.CarbonContainerAmoled,
    surfaceContainerHigh = NythePalette.CarbonContainerHighAmoled,
    surfaceContainerHighest = NythePalette.CarbonContainerHighestAmoled,
    surfaceVariant = NythePalette.CarbonContainerHighAmoled,
    outlineVariant = NythePalette.CarbonOutlineVariantAmoled
)

private data class AccentQuad(
    val primary: Color,
    val onPrimary: Color,
    val primaryContainer: Color,
    val onPrimaryContainer: Color,
    val inversePrimary: Color
)

private fun ColorScheme.withFixedSemanticError(darkTheme: Boolean): ColorScheme = if (darkTheme) {
    copy(
        error = NythePalette.ErrorDark,
        onError = NythePalette.OnErrorDark,
        errorContainer = NythePalette.ErrorContainerDark,
        onErrorContainer = NythePalette.OnErrorContainerDark
    )
} else {
    copy(
        error = NythePalette.ErrorLight,
        onError = NythePalette.OnErrorLight,
        errorContainer = NythePalette.ErrorContainerLight,
        onErrorContainer = NythePalette.OnErrorContainerLight
    )
}

@OptIn(ExperimentalMaterial3ExpressiveApi::class)
@Composable
fun NytheTheme(
    darkTheme: Boolean = isSystemInDarkTheme(),
    dynamicColor: Boolean = false,
    amoledDark: Boolean = false,
    accentPalette: NytheAccentPalette = NytheAccentPalette.MONOCHROME,
    aliasNoteColor: NytheAliasNoteColor = NytheAliasNoteColor.SKY,
    appIcon: NytheAppIcon = NytheAppIcon.OFFICIAL_CRIMSON,
    expressiveMotion: Boolean = false,
    reducedMotion: Boolean = false,
    content: @Composable () -> Unit
) {
    val context = LocalContext.current
    val baseScheme = if (dynamicColor && Build.VERSION.SDK_INT >= Build.VERSION_CODES.S) {
        val dynamic = if (darkTheme) {
            dynamicDarkColorScheme(context)
        } else {
            dynamicLightColorScheme(context)
        }
        dynamic.withFixedSemanticError(darkTheme)
    } else {
        if (darkTheme) {
            carbonSlateDarkColorScheme(accentPalette)
        } else {
            carbonSlateLightColorScheme(accentPalette)
        }
    }

    val finalScheme = if (darkTheme && amoledDark) {
        carbonSlateAmoledColorScheme(baseScheme)
    } else {
        baseScheme
    }

    val semanticColors = if (darkTheme) {
        carbonSlateDarkSemanticColors()
    } else {
        carbonSlateLightSemanticColors()
    }

    val motionScheme = if (reducedMotion || !expressiveMotion) {
        MotionScheme.standard()
    } else {
        MotionScheme.expressive()
    }

    val resolvedNoteColor = if (darkTheme) aliasNoteColor.dark else aliasNoteColor.light

    CompositionLocalProvider(
        LocalReducedMotion provides reducedMotion,
        LocalNytheSemanticColors provides semanticColors,
        LocalAliasNoteColor provides resolvedNoteColor,
        LocalNytheAppIcon provides appIcon,
        LocalNytheDarkTheme provides darkTheme
    ) {
        MaterialExpressiveTheme(
            colorScheme = finalScheme,
            typography = NytheTypography,
            shapes = NytheShapes,
            motionScheme = motionScheme,
            content = content
        )
    }
}
