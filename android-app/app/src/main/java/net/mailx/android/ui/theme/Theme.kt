package net.mailx.android.ui.theme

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
val LocalAliasNoteColor = compositionLocalOf { MailxAliasNoteColor.SKY.dark }
val LocalMailxAppIcon = compositionLocalOf { MailxAppIcon.IVPN_CRIMSON }
val LocalMailxDarkTheme = compositionLocalOf { true }

@Immutable
data class MailxSemanticColors(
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

internal fun carbonSlateDarkSemanticColors(): MailxSemanticColors = MailxSemanticColors(
    forwarded = MailxPalette.ForwardedDark,
    onForwarded = MailxPalette.OnForwardedDark,
    forwardedContainer = MailxPalette.ForwardedContainerDark,
    onForwardedContainer = MailxPalette.OnForwardedContainerDark,
    paused = MailxPalette.PausedDark,
    onPaused = MailxPalette.OnPausedDark,
    pausedContainer = MailxPalette.PausedContainerDark,
    onPausedContainer = MailxPalette.OnPausedContainerDark,
    relay = MailxPalette.RelayDark,
    onRelay = MailxPalette.OnRelayDark,
    relayContainer = MailxPalette.RelayContainerDark,
    onRelayContainer = MailxPalette.OnRelayContainerDark,
    lab = MailxPalette.TertiaryDark,
    onLab = MailxPalette.OnTertiaryDark,
    labContainer = MailxPalette.TertiaryContainerDark,
    onLabContainer = MailxPalette.OnTertiaryContainerDark
)

internal fun carbonSlateLightSemanticColors(): MailxSemanticColors = MailxSemanticColors(
    forwarded = MailxPalette.ForwardedLight,
    onForwarded = MailxPalette.OnForwardedLight,
    forwardedContainer = MailxPalette.ForwardedContainerLight,
    onForwardedContainer = MailxPalette.OnForwardedContainerLight,
    paused = MailxPalette.PausedLight,
    onPaused = MailxPalette.OnPausedLight,
    pausedContainer = MailxPalette.PausedContainerLight,
    onPausedContainer = MailxPalette.OnPausedContainerLight,
    relay = MailxPalette.RelayLight,
    onRelay = MailxPalette.OnRelayLight,
    relayContainer = MailxPalette.RelayContainerLight,
    onRelayContainer = MailxPalette.OnRelayContainerLight,
    lab = MailxPalette.TertiaryLight,
    onLab = MailxPalette.OnTertiaryLight,
    labContainer = MailxPalette.TertiaryContainerLight,
    onLabContainer = MailxPalette.OnTertiaryContainerLight
)

val LocalMailxSemanticColors = staticCompositionLocalOf { carbonSlateDarkSemanticColors() }

internal fun carbonSlateDarkColorScheme(
    accent: MailxAccentPalette = MailxAccentPalette.MONOCHROME
): ColorScheme {
    val (primary, onPrimary, primaryContainer, onPrimaryContainer, inversePrimary) = when (accent) {
        MailxAccentPalette.MONOCHROME -> AccentQuad(
            MailxPalette.MonoPrimaryDark,
            MailxPalette.MonoOnPrimaryDark,
            MailxPalette.MonoPrimaryContainerDark,
            MailxPalette.MonoOnPrimaryContainerDark,
            MailxPalette.MonoPrimaryLight
        )
        MailxAccentPalette.COBALT -> AccentQuad(
            MailxPalette.CobaltPrimaryDark,
            MailxPalette.CobaltOnPrimaryDark,
            MailxPalette.CobaltPrimaryContainerDark,
            MailxPalette.CobaltOnPrimaryContainerDark,
            MailxPalette.CobaltPrimaryLight
        )
        MailxAccentPalette.COPPER -> AccentQuad(
            MailxPalette.CopperPrimaryDark,
            MailxPalette.CopperOnPrimaryDark,
            MailxPalette.CopperPrimaryContainerDark,
            MailxPalette.CopperOnPrimaryContainerDark,
            MailxPalette.CopperPrimaryLight
        )
    }
    return darkColorScheme(
        primary = primary,
        onPrimary = onPrimary,
        primaryContainer = primaryContainer,
        onPrimaryContainer = onPrimaryContainer,
        secondary = MailxPalette.SecondaryDark,
        onSecondary = MailxPalette.OnSecondaryDark,
        secondaryContainer = MailxPalette.SecondaryContainerDark,
        onSecondaryContainer = MailxPalette.OnSecondaryContainerDark,
        tertiary = MailxPalette.TertiaryDark,
        onTertiary = MailxPalette.OnTertiaryDark,
        tertiaryContainer = MailxPalette.TertiaryContainerDark,
        onTertiaryContainer = MailxPalette.OnTertiaryContainerDark,
        background = MailxPalette.CarbonSurfaceDark,
        onBackground = MailxPalette.CarbonOnSurfaceDark,
        surface = MailxPalette.CarbonSurfaceDark,
        onSurface = MailxPalette.CarbonOnSurfaceDark,
        surfaceVariant = MailxPalette.CarbonContainerHighDark,
        onSurfaceVariant = MailxPalette.CarbonOnSurfaceVariantDark,
        surfaceContainerLowest = MailxPalette.CarbonContainerLowestDark,
        surfaceContainerLow = MailxPalette.CarbonContainerLowDark,
        surfaceContainer = MailxPalette.CarbonContainerDark,
        surfaceContainerHigh = MailxPalette.CarbonContainerHighDark,
        surfaceContainerHighest = MailxPalette.CarbonContainerHighestDark,
        inverseSurface = MailxPalette.CarbonInverseSurfaceDark,
        inverseOnSurface = MailxPalette.CarbonInverseOnSurfaceDark,
        inversePrimary = inversePrimary,
        outline = MailxPalette.CarbonOutlineDark,
        outlineVariant = MailxPalette.CarbonOutlineVariantDark,
        error = MailxPalette.ErrorDark,
        onError = MailxPalette.OnErrorDark,
        errorContainer = MailxPalette.ErrorContainerDark,
        onErrorContainer = MailxPalette.OnErrorContainerDark
    )
}

internal fun carbonSlateLightColorScheme(
    accent: MailxAccentPalette = MailxAccentPalette.MONOCHROME
): ColorScheme {
    val (primary, onPrimary, primaryContainer, onPrimaryContainer, inversePrimary) = when (accent) {
        MailxAccentPalette.MONOCHROME -> AccentQuad(
            MailxPalette.MonoPrimaryLight,
            MailxPalette.MonoOnPrimaryLight,
            MailxPalette.MonoPrimaryContainerLight,
            MailxPalette.MonoOnPrimaryContainerLight,
            MailxPalette.MonoPrimaryDark
        )
        MailxAccentPalette.COBALT -> AccentQuad(
            MailxPalette.CobaltPrimaryLight,
            MailxPalette.CobaltOnPrimaryLight,
            MailxPalette.CobaltPrimaryContainerLight,
            MailxPalette.CobaltOnPrimaryContainerLight,
            MailxPalette.CobaltPrimaryDark
        )
        MailxAccentPalette.COPPER -> AccentQuad(
            MailxPalette.CopperPrimaryLight,
            MailxPalette.CopperOnPrimaryLight,
            MailxPalette.CopperPrimaryContainerLight,
            MailxPalette.CopperOnPrimaryContainerLight,
            MailxPalette.CopperPrimaryDark
        )
    }
    return lightColorScheme(
        primary = primary,
        onPrimary = onPrimary,
        primaryContainer = primaryContainer,
        onPrimaryContainer = onPrimaryContainer,
        secondary = MailxPalette.SecondaryLight,
        onSecondary = MailxPalette.OnSecondaryLight,
        secondaryContainer = MailxPalette.SecondaryContainerLight,
        onSecondaryContainer = MailxPalette.OnSecondaryContainerLight,
        tertiary = MailxPalette.TertiaryLight,
        onTertiary = MailxPalette.OnTertiaryLight,
        tertiaryContainer = MailxPalette.TertiaryContainerLight,
        onTertiaryContainer = MailxPalette.OnTertiaryContainerLight,
        background = MailxPalette.CarbonSurfaceLight,
        onBackground = MailxPalette.CarbonOnSurfaceLight,
        surface = MailxPalette.CarbonSurfaceLight,
        onSurface = MailxPalette.CarbonOnSurfaceLight,
        surfaceVariant = MailxPalette.CarbonContainerHighLight,
        onSurfaceVariant = MailxPalette.CarbonOnSurfaceVariantLight,
        surfaceContainerLowest = MailxPalette.CarbonContainerLowestLight,
        surfaceContainerLow = MailxPalette.CarbonContainerLowLight,
        surfaceContainer = MailxPalette.CarbonContainerLight,
        surfaceContainerHigh = MailxPalette.CarbonContainerHighLight,
        surfaceContainerHighest = MailxPalette.CarbonContainerHighestLight,
        inverseSurface = MailxPalette.CarbonInverseSurfaceLight,
        inverseOnSurface = MailxPalette.CarbonInverseOnSurfaceLight,
        inversePrimary = inversePrimary,
        outline = MailxPalette.CarbonOutlineLight,
        outlineVariant = MailxPalette.CarbonOutlineVariantLight,
        error = MailxPalette.ErrorLight,
        onError = MailxPalette.OnErrorLight,
        errorContainer = MailxPalette.ErrorContainerLight,
        onErrorContainer = MailxPalette.OnErrorContainerLight
    )
}

internal fun carbonSlateAmoledColorScheme(
    base: ColorScheme = carbonSlateDarkColorScheme()
): ColorScheme = base.copy(
    background = MailxPalette.CarbonSurfaceAmoled,
    surface = MailxPalette.CarbonSurfaceAmoled,
    surfaceContainerLowest = MailxPalette.CarbonSurfaceAmoled,
    surfaceContainerLow = MailxPalette.CarbonContainerLowAmoled,
    surfaceContainer = MailxPalette.CarbonContainerAmoled,
    surfaceContainerHigh = MailxPalette.CarbonContainerHighAmoled,
    surfaceContainerHighest = MailxPalette.CarbonContainerHighestAmoled,
    surfaceVariant = MailxPalette.CarbonContainerHighAmoled,
    outlineVariant = MailxPalette.CarbonOutlineVariantAmoled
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
        error = MailxPalette.ErrorDark,
        onError = MailxPalette.OnErrorDark,
        errorContainer = MailxPalette.ErrorContainerDark,
        onErrorContainer = MailxPalette.OnErrorContainerDark
    )
} else {
    copy(
        error = MailxPalette.ErrorLight,
        onError = MailxPalette.OnErrorLight,
        errorContainer = MailxPalette.ErrorContainerLight,
        onErrorContainer = MailxPalette.OnErrorContainerLight
    )
}

@OptIn(ExperimentalMaterial3ExpressiveApi::class)
@Composable
fun MailxTheme(
    darkTheme: Boolean = isSystemInDarkTheme(),
    dynamicColor: Boolean = false,
    amoledDark: Boolean = false,
    accentPalette: MailxAccentPalette = MailxAccentPalette.MONOCHROME,
    aliasNoteColor: MailxAliasNoteColor = MailxAliasNoteColor.SKY,
    appIcon: MailxAppIcon = MailxAppIcon.IVPN_CRIMSON,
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
        LocalMailxSemanticColors provides semanticColors,
        LocalAliasNoteColor provides resolvedNoteColor,
        LocalMailxAppIcon provides appIcon,
        LocalMailxDarkTheme provides darkTheme
    ) {
        MaterialExpressiveTheme(
            colorScheme = finalScheme,
            typography = MailxTypography,
            shapes = MailxShapes,
            motionScheme = motionScheme,
            content = content
        )
    }
}
