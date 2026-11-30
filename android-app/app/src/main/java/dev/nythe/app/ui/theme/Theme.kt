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
import androidx.compose.runtime.remember
import androidx.compose.runtime.staticCompositionLocalOf
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.LocalContext
import dev.nythe.app.core.uniffi.SemanticColorTokensRecord
import dev.nythe.app.core.uniffi.ThemeColorTokensRecord
import dev.nythe.app.core.uniffi.uniffiResolveSemanticColors
import dev.nythe.app.core.uniffi.uniffiResolveThemeTokens

val LocalReducedMotion = compositionLocalOf { false }
val LocalAliasNoteColor = compositionLocalOf { NytheAliasNoteColor.SKY.dark }
val LocalNytheAppIcon = compositionLocalOf { NytheAppIcon.NYTHE_CRIMSON }
val LocalNytheDarkTheme = compositionLocalOf { true }

@Immutable
data class NytheSemanticColors(
    val forwarded: Color, val onForwarded: Color, val forwardedContainer: Color, val onForwardedContainer: Color,
    val paused: Color, val onPaused: Color, val pausedContainer: Color, val onPausedContainer: Color,
    val relay: Color, val onRelay: Color, val relayContainer: Color, val onRelayContainer: Color,
    val lab: Color, val onLab: Color, val labContainer: Color, val onLabContainer: Color,
    val statusActive: Color, val statusDisabled: Color
)

private fun SemanticColorTokensRecord.toCompose() = NytheSemanticColors(
    argbColor(forwarded), argbColor(onForwarded), argbColor(forwardedContainer), argbColor(onForwardedContainer),
    argbColor(paused), argbColor(onPaused), argbColor(pausedContainer), argbColor(onPausedContainer),
    argbColor(relay), argbColor(onRelay), argbColor(relayContainer), argbColor(onRelayContainer),
    argbColor(lab), argbColor(onLab), argbColor(labContainer), argbColor(onLabContainer),
    argbColor(statusActive), argbColor(statusDisabled)
)

private fun ThemeColorTokensRecord.toColorScheme(darkTheme: Boolean): ColorScheme {
    val base = if (darkTheme) darkColorScheme() else lightColorScheme()
    return base.copy(
        primary = argbColor(primary), onPrimary = argbColor(onPrimary),
        primaryContainer = argbColor(primaryContainer), onPrimaryContainer = argbColor(onPrimaryContainer),
        secondary = argbColor(secondary), onSecondary = argbColor(onSecondary),
        secondaryContainer = argbColor(secondaryContainer), onSecondaryContainer = argbColor(onSecondaryContainer),
        tertiary = argbColor(tertiary), onTertiary = argbColor(onTertiary),
        tertiaryContainer = argbColor(tertiaryContainer), onTertiaryContainer = argbColor(onTertiaryContainer),
        background = argbColor(background), onBackground = argbColor(onBackground),
        surface = argbColor(surface), onSurface = argbColor(onSurface),
        surfaceVariant = argbColor(surfaceVariant), onSurfaceVariant = argbColor(onSurfaceVariant),
        surfaceContainerLowest = argbColor(surfaceContainerLowest), surfaceContainerLow = argbColor(surfaceContainerLow),
        surfaceContainer = argbColor(surfaceContainer), surfaceContainerHigh = argbColor(surfaceContainerHigh),
        surfaceContainerHighest = argbColor(surfaceContainerHighest), inverseSurface = argbColor(inverseSurface),
        inverseOnSurface = argbColor(inverseOnSurface), inversePrimary = argbColor(inversePrimary),
        outline = argbColor(outline), outlineVariant = argbColor(outlineVariant),
        error = argbColor(error), onError = argbColor(onError),
        errorContainer = argbColor(errorContainer), onErrorContainer = argbColor(onErrorContainer)
    )
}

internal fun carbonSlateDarkSemanticColors(): NytheSemanticColors = uniffiResolveSemanticColors(true).toCompose()
internal fun carbonSlateLightSemanticColors(): NytheSemanticColors = uniffiResolveSemanticColors(false).toCompose()

val LocalNytheSemanticColors = staticCompositionLocalOf { carbonSlateDarkSemanticColors() }

internal fun carbonSlateDarkColorScheme(accent: NytheAccentPalette = NytheAccentPalette.TURKISH_TURQUOISE): ColorScheme =
    uniffiResolveThemeTokens(true, false, accent.key).colors.toColorScheme(true)

internal fun carbonSlateLightColorScheme(accent: NytheAccentPalette = NytheAccentPalette.TURKISH_TURQUOISE): ColorScheme =
    uniffiResolveThemeTokens(false, false, accent.key).colors.toColorScheme(false)

internal fun carbonSlateAmoledColorScheme(
    base: ColorScheme = carbonSlateDarkColorScheme(),
    accent: NytheAccentPalette = NytheAccentPalette.TURKISH_TURQUOISE
): ColorScheme {
    val a = uniffiResolveThemeTokens(true, true, accent.key).colors
    return base.copy(
        background = argbColor(a.background), surface = argbColor(a.surface),
        surfaceContainerLowest = argbColor(a.surfaceContainerLowest), surfaceContainerLow = argbColor(a.surfaceContainerLow),
        surfaceContainer = argbColor(a.surfaceContainer), surfaceContainerHigh = argbColor(a.surfaceContainerHigh),
        surfaceContainerHighest = argbColor(a.surfaceContainerHighest), surfaceVariant = argbColor(a.surfaceVariant),
        outlineVariant = argbColor(a.outlineVariant)
    )
}

@OptIn(ExperimentalMaterial3ExpressiveApi::class)
@Composable
fun NytheTheme(
    darkTheme: Boolean = isSystemInDarkTheme(),
    dynamicColor: Boolean = false,
    amoledDark: Boolean = true,
    accentPalette: NytheAccentPalette = NytheAccentPalette.TURKISH_TURQUOISE,
    aliasNoteColor: NytheAliasNoteColor = NytheAliasNoteColor.SKY,
    appIcon: NytheAppIcon = NytheAppIcon.NYTHE_CRIMSON,
    expressiveMotion: Boolean = false,
    reducedMotion: Boolean = false,
    content: @Composable () -> Unit
) {
    val context = LocalContext.current
    val resolved = remember(darkTheme, amoledDark, accentPalette) {
        uniffiResolveThemeTokens(darkTheme, amoledDark, accentPalette.key)
    }
    val scheme = if (dynamicColor && Build.VERSION.SDK_INT >= Build.VERSION_CODES.S) {
        val dyn = (if (darkTheme) dynamicDarkColorScheme(context) else dynamicLightColorScheme(context)).copy(
            error = argbColor(resolved.colors.error), onError = argbColor(resolved.colors.onError),
            errorContainer = argbColor(resolved.colors.errorContainer), onErrorContainer = argbColor(resolved.colors.onErrorContainer)
        )
        if (darkTheme && amoledDark) carbonSlateAmoledColorScheme(dyn) else dyn
    } else {
        resolved.colors.toColorScheme(darkTheme)
    }

    CompositionLocalProvider(
        LocalReducedMotion provides reducedMotion,
        LocalNytheSemanticColors provides resolved.semantic.toCompose(),
        LocalAliasNoteColor provides if (darkTheme) aliasNoteColor.dark else aliasNoteColor.light,
        LocalNytheAppIcon provides appIcon,
        LocalNytheDarkTheme provides darkTheme
    ) {
        MaterialExpressiveTheme(
            colorScheme = scheme,
            typography = NytheTypography,
            shapes = NytheShapes,
            motionScheme = if (reducedMotion || !expressiveMotion) MotionScheme.standard() else MotionScheme.expressive(),
            content = content
        )
    }
}
