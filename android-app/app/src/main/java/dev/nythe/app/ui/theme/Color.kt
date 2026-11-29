package dev.nythe.app.ui.theme

import androidx.compose.ui.graphics.Color

enum class NytheAccentPalette(val key: String, val label: String) {
    MONOCHROME("monochrome", "Monochrome"),
    COBALT("cobalt", "Swiss Cobalt"),
    COPPER("copper", "Warm Copper");

    companion object {
        fun fromKey(raw: String?): NytheAccentPalette =
            entries.firstOrNull { it.key.equals(raw?.trim(), ignoreCase = true) } ?: MONOCHROME
    }
}

enum class NytheAliasNoteColor(val key: String, val label: String, val dark: Color, val light: Color) {
    SKY("sky", "Sky", Color(0xFF7DC3F5), Color(0xFF0D5CA8)),
    AMBER("amber", "Amber", Color(0xFFF0C66B), Color(0xFF8A5A00)),
    VIOLET("violet", "Violet", Color(0xFFBCA6FA), Color(0xFF5B40B0)),
    EMERALD("emerald", "Emerald", Color(0xFF63CFA2), Color(0xFF126E4B)),
    ROSE("rose", "Rose", Color(0xFFF490A4), Color(0xFFB61F3B)),
    COPPER("copper", "Copper", Color(0xFFEB9E71), Color(0xFFA64818));

    companion object {
        fun fromKey(raw: String?): NytheAliasNoteColor =
            entries.firstOrNull { it.key.equals(raw?.trim(), ignoreCase = true) } ?: SKY
    }
}

enum class NytheAppIcon(
    val key: String, val label: String, val shortLabel: String, val aliasClassName: String,
    val darkBg: Color, val darkEnvelope: Color, val darkLeftAccent: Color, val darkSlash: Color,
    val lightBg: Color, val lightEnvelope: Color, val lightLeftAccent: Color, val lightSlash: Color
) {
    OFFICIAL_CRIMSON("official_crimson", "Official Blue & Red", "Official", "ui.LauncherOfficial",
        Color(0xFF0B1018), Color(0xFFEBF2FF), Color(0xFF398FE6), Color(0xFFEB2534),
        Color(0xFFFFFFFF), Color(0xFF152236), Color(0xFF1E6FD9), Color(0xFFCC1624)),
    TURKISH_TURQUOISE("turkish_turquoise", "Turkish Turquoise", "Turquoise", "ui.LauncherTurkishTurquoise",
        Color(0xFF0B0F13), Color(0xFF1CD4D4), Color(0xFFE31826), Color(0xFFE31826),
        Color(0xFFFFFFFF), Color(0xFF007A82), Color(0xFFC8101E), Color(0xFFC8101E)),
    ICE_TURQUOISE_RED("ice_turquoise_red", "Ice Turquoise", "Ice", "ui.LauncherIceTurquoise",
        Color(0xFF0C1014), Color(0xFF8CEEEB), Color(0xFFE61926), Color(0xFFE61926),
        Color(0xFFFFFFFF), Color(0xFF0E5D66), Color(0xFFC8101E), Color(0xFFC8101E)),
    IZNIK_NIGHT("iznik_night", "Iznik Night", "Iznik", "ui.LauncherIznikNight",
        Color(0xFF06292E), Color(0xFFE9FBF9), Color(0xFF26D9D9), Color(0xFFF02835),
        Color(0xFF06292E), Color(0xFFE9FBF9), Color(0xFF26D9D9), Color(0xFFF02835)),
    CLASSIC_CARBON("classic_carbon", "Classic Carbon", "Carbon", "ui.LauncherClassicCarbon",
        Color(0xFF0F0F0F), Color(0xFFF5F9FC), Color(0xFFFB412C), Color(0xFFFB412C),
        Color(0xFFFFFFFF), Color(0xFF16181F), Color(0xFFDF3120), Color(0xFFDF3120));

    companion object {
        fun fromKey(raw: String?): NytheAppIcon =
            entries.firstOrNull { it.key.equals(raw?.trim(), ignoreCase = true) } ?: OFFICIAL_CRIMSON
    }
}

object NythePalette {
    val StatusActiveDark = Color(0xFF2ED573)
    val StatusActiveLight = Color(0xFF15803D)
    val StatusDisabledDark = Color(0xFFEF5350)
    val StatusDisabledLight = Color(0xFFC62828)

    // ── Carbon Slate v3: Dark Surfaces (90% neutral matte carbon) ──
    val CarbonSurfaceDark = Color(0xFF0D0E11)
    val CarbonContainerLowestDark = Color(0xFF08090B)
    val CarbonContainerLowDark = Color(0xFF14161B)
    val CarbonContainerDark = Color(0xFF1A1D24)
    val CarbonContainerHighDark = Color(0xFF22262F)
    val CarbonContainerHighestDark = Color(0xFF2B303B)
    val CarbonOnSurfaceDark = Color(0xFFECEEF2)
    val CarbonOnSurfaceVariantDark = Color(0xFFA5ACB8)
    val CarbonOutlineDark = Color(0xFF858D9B)
    val CarbonOutlineVariantDark = Color(0xFF2E333E)
    val CarbonInverseSurfaceDark = Color(0xFFECEEF2)
    val CarbonInverseOnSurfaceDark = Color(0xFF13161C)

    // ── Carbon Slate v3: AMOLED Surfaces ──
    val CarbonSurfaceAmoled = Color(0xFF000000)
    val CarbonContainerLowAmoled = Color(0xFF0C0D10)
    val CarbonContainerAmoled = Color(0xFF13151A)
    val CarbonContainerHighAmoled = Color(0xFF1B1E26)
    val CarbonContainerHighestAmoled = Color(0xFF242832)
    val CarbonOutlineVariantAmoled = Color(0xFF272B35)

    // ── Carbon Slate v3: Light Surfaces ──
    val CarbonSurfaceLight = Color(0xFFF6F7F9)
    val CarbonContainerLowestLight = Color(0xFFFFFFFF)
    val CarbonContainerLowLight = Color(0xFFEFF1F5)
    val CarbonContainerLight = Color(0xFFE6E9F0)
    val CarbonContainerHighLight = Color(0xFFDDE1EA)
    val CarbonContainerHighestLight = Color(0xFFD3D8E3)
    val CarbonOnSurfaceLight = Color(0xFF13161C)
    val CarbonOnSurfaceVariantLight = Color(0xFF4A515E)
    val CarbonOutlineLight = Color(0xFF626A78)
    val CarbonOutlineVariantLight = Color(0xFFC6CCD8)
    val CarbonInverseSurfaceLight = Color(0xFF1A1D24)
    val CarbonInverseOnSurfaceLight = Color(0xFFF2F4F8)

    // ── Secondary Neutrals ──
    val SecondaryDark = Color(0xFFB6BDC9)
    val OnSecondaryDark = Color(0xFF191D26)
    val SecondaryContainerDark = Color(0xFF232730)
    val OnSecondaryContainerDark = Color(0xFFDDE1EA)

    val SecondaryLight = Color(0xFF474E5C)
    val OnSecondaryLight = Color(0xFFFFFFFF)
    val SecondaryContainerLight = Color(0xFFE4E8F0)
    val OnSecondaryContainerLight = Color(0xFF171B24)

    // ── Accent 1: Monochrome Ivory (Default) ──
    val MonoPrimaryDark = Color(0xFFE6E9F0)
    val MonoOnPrimaryDark = Color(0xFF111318)
    val MonoPrimaryContainerDark = Color(0xFF262A34)
    val MonoOnPrimaryContainerDark = Color(0xFFF2F4F8)

    val MonoPrimaryLight = Color(0xFF181B22)
    val MonoOnPrimaryLight = Color(0xFFFFFFFF)
    val MonoPrimaryContainerLight = Color(0xFFE2E6EE)
    val MonoOnPrimaryContainerLight = Color(0xFF111318)

    // ── Accent 2: Swiss Cobalt ──
    val CobaltPrimaryDark = Color(0xFF82A4FF)
    val CobaltOnPrimaryDark = Color(0xFF081B4B)
    val CobaltPrimaryContainerDark = Color(0xFF1C3068)
    val CobaltOnPrimaryContainerDark = Color(0xFFDCE6FF)

    val CobaltPrimaryLight = Color(0xFF2B50D8)
    val CobaltOnPrimaryLight = Color(0xFFFFFFFF)
    val CobaltPrimaryContainerLight = Color(0xFFDCE6FF)
    val CobaltOnPrimaryContainerLight = Color(0xFF081B4B)

    // ── Accent 3: Warm Copper ──
    val CopperPrimaryDark = Color(0xFFEB9E71)
    val CopperOnPrimaryDark = Color(0xFF3D1804)
    val CopperPrimaryContainerDark = Color(0xFF54260C)
    val CopperOnPrimaryContainerDark = Color(0xFFFFE0CC)

    val CopperPrimaryLight = Color(0xFFA64818)
    val CopperOnPrimaryLight = Color(0xFFFFFFFF)
    val CopperPrimaryContainerLight = Color(0xFFFFE0CC)
    val CopperOnPrimaryContainerLight = Color(0xFF361302)

    // ── Desaturated Semantic Palette (8% / 2% Signal Budget — WCAG AA/AAA Verified) ──
    val ForwardedDark = Color(0xFF63CFA2)
    val OnForwardedDark = Color(0xFF003824)
    val ForwardedContainerDark = Color(0xFF0F4C36)
    val OnForwardedContainerDark = Color(0xFFC2F5DF)

    val ForwardedLight = Color(0xFF126E4B)
    val OnForwardedLight = Color(0xFFFFFFFF)
    val ForwardedContainerLight = Color(0xFFC2F5DF)
    val OnForwardedContainerLight = Color(0xFF002114)

    val ErrorDark = Color(0xFFF28B97)
    val OnErrorDark = Color(0xFF5B0A19)
    val ErrorContainerDark = Color(0xFF7A1628)
    val OnErrorContainerDark = Color(0xFFFFDCE1)

    val ErrorLight = Color(0xFFB61F3B)
    val OnErrorLight = Color(0xFFFFFFFF)
    val ErrorContainerLight = Color(0xFFFFDCE1)
    val OnErrorContainerLight = Color(0xFF420310)

    val PausedDark = Color(0xFFE5BC63)
    val OnPausedDark = Color(0xFF3B2900)
    val PausedContainerDark = Color(0xFF523B06)
    val OnPausedContainerDark = Color(0xFFFFE5AE)

    val PausedLight = Color(0xFF7E5400)
    val OnPausedLight = Color(0xFFFFFFFF)
    val PausedContainerLight = Color(0xFFFFE5AE)
    val OnPausedContainerLight = Color(0xFF291900)

    val RelayDark = Color(0xFF7DC3F5)
    val OnRelayDark = Color(0xFF003252)
    val RelayContainerDark = Color(0xFF0F456B)
    val OnRelayContainerDark = Color(0xFFD4ECFF)

    val RelayLight = Color(0xFF0D5CA8)
    val OnRelayLight = Color(0xFFFFFFFF)
    val RelayContainerLight = Color(0xFFD4ECFF)
    val OnRelayContainerLight = Color(0xFF001E38)

    val TertiaryDark = Color(0xFFBCA6FA)
    val OnTertiaryDark = Color(0xFF2A185E)
    val TertiaryContainerDark = Color(0xFF3C2A73)
    val OnTertiaryContainerDark = Color(0xFFEAE2FF)

    val TertiaryLight = Color(0xFF5B40B0)
    val OnTertiaryLight = Color(0xFFFFFFFF)
    val TertiaryContainerLight = Color(0xFFEAE2FF)
    val OnTertiaryContainerLight = Color(0xFF1E0B54)
}
