package dev.nythe.app.ui.theme

import androidx.compose.ui.graphics.Color
import dev.nythe.app.core.uniffi.uniffiAccentPaletteCatalog
import dev.nythe.app.core.uniffi.uniffiAccentPaletteForAppIcon
import dev.nythe.app.core.uniffi.uniffiAliasNoteColorCatalog
import dev.nythe.app.core.uniffi.uniffiAppIconPaletteCatalog

internal fun argbColor(argb: UInt): Color = Color(argb.toInt())

private val accentSpecs by lazy { uniffiAccentPaletteCatalog().associateBy { it.key } }
private val noteColorSpecs by lazy { uniffiAliasNoteColorCatalog().associateBy { it.key } }
private val appIconSpecs by lazy { uniffiAppIconPaletteCatalog().associateBy { it.key } }

enum class NytheAccentPalette(val key: String) {
    TURKISH_TURQUOISE("turkish_turquoise"),
    NYTHE_BLUE("nythe_blue"),
    ICE_TURQUOISE("ice_turquoise"),
    IZNIK_NIGHT("iznik_night"),
    CLASSIC_CARBON("classic_carbon");

    val label: String get() = accentSpecs.getValue(key).label

    companion object {
        fun fromKey(raw: String?): NytheAccentPalette {
            val clean = raw?.trim()?.lowercase()
            return when (clean) {
                "nythe_blue", "nythe_crimson", "cobalt" -> NYTHE_BLUE
                "ice_turquoise", "ice_turquoise_red" -> ICE_TURQUOISE
                "iznik_night" -> IZNIK_NIGHT
                "classic_carbon", "monochrome", "copper" -> CLASSIC_CARBON
                else -> TURKISH_TURQUOISE
            }
        }

        fun forAppIcon(icon: NytheAppIcon): NytheAccentPalette =
            fromKey(uniffiAccentPaletteForAppIcon(icon.key))
    }
}

enum class NytheAliasNoteColor(val key: String) {
    SKY("sky"),
    AMBER("amber"),
    VIOLET("violet"),
    EMERALD("emerald"),
    ROSE("rose"),
    COPPER("copper");

    private val spec get() = noteColorSpecs.getValue(key)
    val label: String get() = spec.label
    val dark: Color get() = argbColor(spec.darkArgb)
    val light: Color get() = argbColor(spec.lightArgb)

    companion object {
        fun fromKey(raw: String?): NytheAliasNoteColor =
            entries.firstOrNull { it.key.equals(raw?.trim(), ignoreCase = true) } ?: SKY
    }
}

enum class NytheAppIcon(val key: String) {
    NYTHE_CRIMSON("nythe_crimson"),
    TURKISH_TURQUOISE("turkish_turquoise"),
    ICE_TURQUOISE_RED("ice_turquoise_red"),
    IZNIK_NIGHT("iznik_night"),
    CLASSIC_CARBON("classic_carbon");

    private val spec get() = appIconSpecs.getValue(key)
    val label: String get() = spec.label
    val shortLabel: String get() = spec.shortLabel
    val aliasClassName: String get() = spec.aliasClassName
    val darkBg: Color get() = argbColor(spec.darkBg)
    val darkEnvelope: Color get() = argbColor(spec.darkEnvelope)
    val darkLeftAccent: Color get() = argbColor(spec.darkLeftAccent)
    val darkSlash: Color get() = argbColor(spec.darkSlash)
    val lightBg: Color get() = argbColor(spec.lightBg)
    val lightEnvelope: Color get() = argbColor(spec.lightEnvelope)
    val lightLeftAccent: Color get() = argbColor(spec.lightLeftAccent)
    val lightSlash: Color get() = argbColor(spec.lightSlash)

    companion object {
        fun fromKey(raw: String?): NytheAppIcon =
            entries.firstOrNull { it.key.equals(raw?.trim(), ignoreCase = true) } ?: NYTHE_CRIMSON
    }
}
