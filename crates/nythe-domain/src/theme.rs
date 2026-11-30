//! Carbon Slate v3 Material 3 Design System Engine owned by Rust.
//!
//! Computes complete Dark, AMOLED, and Light `ThemeTokens`, desaturated semantic
//! colors, curated alias note colors, 5 dual-mode launcher icon palettes, typography
//! scale tokens, shape radii, and WCAG 2.1 AA/AAA relative luminance & contrast audits.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AccentPaletteSpec {
    pub key: String,
    pub label: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AppIconPaletteSpec {
    pub key: String,
    pub label: String,
    pub short_label: String,
    pub subtitle: String,
    pub alias_class_name: String,
    pub dark_bg: u32,
    pub dark_envelope: u32,
    pub dark_left_accent: u32,
    pub dark_slash: u32,
    pub light_bg: u32,
    pub light_envelope: u32,
    pub light_left_accent: u32,
    pub light_slash: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ThemeColorTokens {
    pub primary: u32,
    pub on_primary: u32,
    pub primary_container: u32,
    pub on_primary_container: u32,
    pub secondary: u32,
    pub on_secondary: u32,
    pub secondary_container: u32,
    pub on_secondary_container: u32,
    pub tertiary: u32,
    pub on_tertiary: u32,
    pub tertiary_container: u32,
    pub on_tertiary_container: u32,
    pub background: u32,
    pub on_background: u32,
    pub surface: u32,
    pub on_surface: u32,
    pub surface_variant: u32,
    pub on_surface_variant: u32,
    pub surface_container_lowest: u32,
    pub surface_container_low: u32,
    pub surface_container: u32,
    pub surface_container_high: u32,
    pub surface_container_highest: u32,
    pub inverse_surface: u32,
    pub inverse_on_surface: u32,
    pub inverse_primary: u32,
    pub outline: u32,
    pub outline_variant: u32,
    pub error: u32,
    pub on_error: u32,
    pub error_container: u32,
    pub on_error_container: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SemanticColorTokens {
    pub forwarded: u32,
    pub on_forwarded: u32,
    pub forwarded_container: u32,
    pub on_forwarded_container: u32,
    pub paused: u32,
    pub on_paused: u32,
    pub paused_container: u32,
    pub on_paused_container: u32,
    pub relay: u32,
    pub on_relay: u32,
    pub relay_container: u32,
    pub on_relay_container: u32,
    pub lab: u32,
    pub on_lab: u32,
    pub lab_container: u32,
    pub on_lab_container: u32,
    pub status_active: u32,
    pub status_disabled: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ResolvedThemeTokens {
    pub dark_theme: bool,
    pub amoled_dark: bool,
    pub accent_key: String,
    pub colors: ThemeColorTokens,
    pub semantic: SemanticColorTokens,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TypographyRoleToken {
    pub role: String,
    pub font_size_sp: f32,
    pub line_height_sp: f32,
    pub letter_spacing_sp: f32,
    pub weight: u16,
    pub monospace: bool,
    pub tabular_nums: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ShapeRadiusTokens {
    pub extra_small_dp: u16,
    pub small_dp: u16,
    pub medium_dp: u16,
    pub large_dp: u16,
    pub extra_large_dp: u16,
}

// ── Carbon Slate v3 Palette Constants ──

pub const STATUS_ACTIVE_DARK: u32 = 0xFF2ED573;
pub const STATUS_ACTIVE_LIGHT: u32 = 0xFF15803D;
pub const STATUS_DISABLED_DARK: u32 = 0xFFEF5350;
pub const STATUS_DISABLED_LIGHT: u32 = 0xFFC62828;

// Dark Surfaces (90% neutral matte carbon)
const CARBON_SURFACE_DARK: u32 = 0xFF0D0E11;
const CARBON_CONTAINER_LOWEST_DARK: u32 = 0xFF08090B;
const CARBON_CONTAINER_LOW_DARK: u32 = 0xFF14161B;
const CARBON_CONTAINER_DARK: u32 = 0xFF1A1D24;
const CARBON_CONTAINER_HIGH_DARK: u32 = 0xFF22262F;
const CARBON_CONTAINER_HIGHEST_DARK: u32 = 0xFF2B303B;
const CARBON_ON_SURFACE_DARK: u32 = 0xFFECEEF2;
const CARBON_ON_SURFACE_VARIANT_DARK: u32 = 0xFFA5ACB8;
const CARBON_OUTLINE_DARK: u32 = 0xFF858D9B;
const CARBON_OUTLINE_VARIANT_DARK: u32 = 0xFF2E333E;
const CARBON_INVERSE_SURFACE_DARK: u32 = 0xFFECEEF2;
const CARBON_INVERSE_ON_SURFACE_DARK: u32 = 0xFF13161C;

// AMOLED Surfaces (True #000000 OLED with cool hairline surface steps)
pub const CARBON_SURFACE_AMOLED: u32 = 0xFF000000;
pub const CARBON_CONTAINER_LOW_AMOLED: u32 = 0xFF0A0F13;
pub const CARBON_CONTAINER_AMOLED: u32 = 0xFF121A20;
pub const CARBON_CONTAINER_HIGH_AMOLED: u32 = 0xFF1A252D;
pub const CARBON_CONTAINER_HIGHEST_AMOLED: u32 = 0xFF22303A;
pub const CARBON_OUTLINE_VARIANT_AMOLED: u32 = 0xFF1E2B33;

// Iznik Night deep teal dark/AMOLED surface overrides
const IZNIK_SURFACE_DARK: u32 = 0xFF061B1F;
const IZNIK_CONTAINER_LOW_DARK: u32 = 0xFF0B252B;
const IZNIK_CONTAINER_DARK: u32 = 0xFF113138;
const IZNIK_CONTAINER_HIGH_DARK: u32 = 0xFF173D46;
const IZNIK_CONTAINER_HIGHEST_DARK: u32 = 0xFF1E4A55;
const IZNIK_OUTLINE_VARIANT_DARK: u32 = 0xFF1E4954;
const IZNIK_CONTAINER_LOW_AMOLED: u32 = 0xFF051417;
const IZNIK_CONTAINER_AMOLED: u32 = 0xFF0B2126;
const IZNIK_CONTAINER_HIGH_AMOLED: u32 = 0xFF123037;
const IZNIK_CONTAINER_HIGHEST_AMOLED: u32 = 0xFF193E47;
const IZNIK_OUTLINE_VARIANT_AMOLED: u32 = 0xFF183C45;

// Light Surfaces
const CARBON_SURFACE_LIGHT: u32 = 0xFFF6F8FA;
const CARBON_CONTAINER_LOWEST_LIGHT: u32 = 0xFFFFFFFF;
const CARBON_CONTAINER_LOW_LIGHT: u32 = 0xFFEFF3F6;
const CARBON_CONTAINER_LIGHT: u32 = 0xFFE6ECF0;
const CARBON_CONTAINER_HIGH_LIGHT: u32 = 0xFFDCE4EA;
const CARBON_CONTAINER_HIGHEST_LIGHT: u32 = 0xFFD2DCE4;
const CARBON_ON_SURFACE_LIGHT: u32 = 0xFF0E171D;
const CARBON_ON_SURFACE_VARIANT_LIGHT: u32 = 0xFF475762;
const CARBON_OUTLINE_LIGHT: u32 = 0xFF5D6D79;
const CARBON_OUTLINE_VARIANT_LIGHT: u32 = 0xFFC5D0D8;
const CARBON_INVERSE_SURFACE_LIGHT: u32 = 0xFF162027;
const CARBON_INVERSE_ON_SURFACE_LIGHT: u32 = 0xFFF2F6F9;

// Secondary Neutrals
const SECONDARY_DARK: u32 = 0xFFB6BDC9;
const ON_SECONDARY_DARK: u32 = 0xFF191D26;
const SECONDARY_CONTAINER_DARK: u32 = 0xFF232730;
const ON_SECONDARY_CONTAINER_DARK: u32 = 0xFFDDE1EA;

const SECONDARY_LIGHT: u32 = 0xFF474E5C;
const ON_SECONDARY_LIGHT: u32 = 0xFFFFFFFF;
const SECONDARY_CONTAINER_LIGHT: u32 = 0xFFE4E8F0;
const ON_SECONDARY_CONTAINER_LIGHT: u32 = 0xFF171B24;

// 5 Icon-Synchronized Signature Accents
// Tuple: (Primary, OnPrimary, PrimaryContainer, OnPrimaryContainer, InversePrimary)
const TURQUOISE_DARK: (u32, u32, u32, u32, u32) =
    (0xFF1CD4D4, 0xFF031B1D, 0xFF0A393E, 0xFFB8F8F8, 0xFF006F73);
const TURQUOISE_LIGHT: (u32, u32, u32, u32, u32) =
    (0xFF006F73, 0xFFFFFFFF, 0xFFC5F2F3, 0xFF002022, 0xFF1CD4D4);

const NYTHE_BLUE_DARK: (u32, u32, u32, u32, u32) =
    (0xFF64B2FF, 0xFF041C36, 0xFF10355E, 0xFFD6EAFF, 0xFF1565C0);
const NYTHE_BLUE_LIGHT: (u32, u32, u32, u32, u32) =
    (0xFF1565C0, 0xFFFFFFFF, 0xFFD6EAFF, 0xFF041C36, 0xFF64B2FF);

const ICE_TURQUOISE_DARK: (u32, u32, u32, u32, u32) =
    (0xFF8CEEEB, 0xFF042020, 0xFF0F3D3E, 0xFFD8FBF9, 0xFF007276);
const ICE_TURQUOISE_LIGHT: (u32, u32, u32, u32, u32) =
    (0xFF007276, 0xFFFFFFFF, 0xFFD2F5F4, 0xFF002022, 0xFF8CEEEB);

const IZNIK_DARK: (u32, u32, u32, u32, u32) =
    (0xFF26D9D9, 0xFF031D20, 0xFF0B3F46, 0xFFC9FAF9, 0xFF006B73);
const IZNIK_LIGHT: (u32, u32, u32, u32, u32) =
    (0xFF006B73, 0xFFFFFFFF, 0xFFC7F3F5, 0xFF001F23, 0xFF26D9D9);

const CARBON_DARK: (u32, u32, u32, u32, u32) =
    (0xFFE8EDF2, 0xFF101216, 0xFF262A32, 0xFFF2F5F9, 0xFF181B22);
const CARBON_LIGHT: (u32, u32, u32, u32, u32) =
    (0xFF181B22, 0xFFFFFFFF, 0xFFE2E6EE, 0xFF111318, 0xFFE8EDF2);

// Semantic & Turkish Red Error Palettes
const FORWARDED_DARK: u32 = 0xFF63CFA2;
const ON_FORWARDED_DARK: u32 = 0xFF003824;
const FORWARDED_CONTAINER_DARK: u32 = 0xFF0F4C36;
const ON_FORWARDED_CONTAINER_DARK: u32 = 0xFFC2F5DF;

const FORWARDED_LIGHT: u32 = 0xFF126E4B;
const ON_FORWARDED_LIGHT: u32 = 0xFFFFFFFF;
const FORWARDED_CONTAINER_LIGHT: u32 = 0xFFC2F5DF;
const ON_FORWARDED_CONTAINER_LIGHT: u32 = 0xFF002114;

const ERROR_DARK: u32 = 0xFFFF6E79;
const ON_ERROR_DARK: u32 = 0xFF3E030A;
const ERROR_CONTAINER_DARK: u32 = 0xFF6B101C;
const ON_ERROR_CONTAINER_DARK: u32 = 0xFFFFDADF;

const ERROR_LIGHT: u32 = 0xFFC41624;
const ON_ERROR_LIGHT: u32 = 0xFFFFFFFF;
const ERROR_CONTAINER_LIGHT: u32 = 0xFFFFDADF;
const ON_ERROR_CONTAINER_LIGHT: u32 = 0xFF410008;

const PAUSED_DARK: u32 = 0xFFE5BC63;
const ON_PAUSED_DARK: u32 = 0xFF3B2900;
const PAUSED_CONTAINER_DARK: u32 = 0xFF523B06;
const ON_PAUSED_CONTAINER_DARK: u32 = 0xFFFFE5AE;

const PAUSED_LIGHT: u32 = 0xFF7E5400;
const ON_PAUSED_LIGHT: u32 = 0xFFFFFFFF;
const PAUSED_CONTAINER_LIGHT: u32 = 0xFFFFE5AE;
const ON_PAUSED_CONTAINER_LIGHT: u32 = 0xFF291900;

const RELAY_DARK: u32 = 0xFF7DC3F5;
const ON_RELAY_DARK: u32 = 0xFF003252;
const RELAY_CONTAINER_DARK: u32 = 0xFF0F456B;
const ON_RELAY_CONTAINER_DARK: u32 = 0xFFD4ECFF;

const RELAY_LIGHT: u32 = 0xFF0D5CA8;
const ON_RELAY_LIGHT: u32 = 0xFFFFFFFF;
const RELAY_CONTAINER_LIGHT: u32 = 0xFFD4ECFF;
const ON_RELAY_CONTAINER_LIGHT: u32 = 0xFF001E38;

const TERTIARY_DARK: u32 = 0xFFBCA6FA;
const ON_TERTIARY_DARK: u32 = 0xFF2A185E;
const TERTIARY_CONTAINER_DARK: u32 = 0xFF3C2A73;
const ON_TERTIARY_CONTAINER_DARK: u32 = 0xFFEAE2FF;

const TERTIARY_LIGHT: u32 = 0xFF5B40B0;
const ON_TERTIARY_LIGHT: u32 = 0xFFFFFFFF;
const TERTIARY_CONTAINER_LIGHT: u32 = 0xFFEAE2FF;
const ON_TERTIARY_CONTAINER_LIGHT: u32 = 0xFF1E0B54;

pub fn normalize_accent_palette(raw: &str) -> &'static str {
    match raw.trim().to_ascii_lowercase().as_str() {
        "nythe_blue" | "nythe_crimson" | "cobalt" => "nythe_blue",
        "ice_turquoise" | "ice_turquoise_red" => "ice_turquoise",
        "iznik_night" => "iznik_night",
        "classic_carbon" | "monochrome" | "copper" => "classic_carbon",
        _ => "turkish_turquoise",
    }
}

/// Maps a selectable Nythe launcher icon key to its matching 60-30-10 accent palette key.
pub fn accent_palette_for_app_icon(icon_key: &str) -> &'static str {
    match icon_key.trim().to_ascii_lowercase().as_str() {
        "nythe_crimson" => "nythe_blue",
        "ice_turquoise_red" => "ice_turquoise",
        "iznik_night" => "iznik_night",
        "classic_carbon" => "classic_carbon",
        _ => "turkish_turquoise",
    }
}

pub fn accent_palette_catalog() -> Vec<AccentPaletteSpec> {
    vec![
        AccentPaletteSpec {
            key: "turkish_turquoise".into(),
            label: "Turkish Turquoise".into(),
        },
        AccentPaletteSpec {
            key: "nythe_blue".into(),
            label: "Nythe Blue & Red".into(),
        },
        AccentPaletteSpec {
            key: "ice_turquoise".into(),
            label: "Ice Turquoise".into(),
        },
        AccentPaletteSpec {
            key: "iznik_night".into(),
            label: "Iznik Night".into(),
        },
        AccentPaletteSpec {
            key: "classic_carbon".into(),
            label: "Classic Carbon".into(),
        },
    ]
}

/// Complete dark + light launcher & splash icon palette catalog owned by Rust.
pub fn app_icon_palette_catalog() -> Vec<AppIconPaletteSpec> {
    vec![
        AppIconPaletteSpec {
            key: "nythe_crimson".into(),
            label: "Nythe Blue & Red".into(),
            short_label: "Nythe".into(),
            subtitle: "Default · Nythe Blue + Turkish Red".into(),
            alias_class_name: "ui.LauncherNythe".into(),
            dark_bg: 0xFF0B1018,
            dark_envelope: 0xFFEBF2FF,
            dark_left_accent: 0xFF398FE6,
            dark_slash: 0xFFEB2534,
            light_bg: 0xFFFFFFFF,
            light_envelope: 0xFF152236,
            light_left_accent: 0xFF1E6FD9,
            light_slash: 0xFFCC1624,
        },
        AppIconPaletteSpec {
            key: "turkish_turquoise".into(),
            label: "Turkish Turquoise".into(),
            short_label: "Turquoise".into(),
            subtitle: "Vivid Turquoise + Turkish Red".into(),
            alias_class_name: "ui.LauncherTurkishTurquoise".into(),
            dark_bg: 0xFF0B0F13,
            dark_envelope: 0xFF1CD4D4,
            dark_left_accent: 0xFFE31826,
            dark_slash: 0xFFE31826,
            light_bg: 0xFFFFFFFF,
            light_envelope: 0xFF007A82,
            light_left_accent: 0xFFC8101E,
            light_slash: 0xFFC8101E,
        },
        AppIconPaletteSpec {
            key: "ice_turquoise_red".into(),
            label: "Ice Turquoise".into(),
            short_label: "Ice".into(),
            subtitle: "Ice Turquoise + Turkish Red".into(),
            alias_class_name: "ui.LauncherIceTurquoise".into(),
            dark_bg: 0xFF0C1014,
            dark_envelope: 0xFF8CEEEB,
            dark_left_accent: 0xFFE61926,
            dark_slash: 0xFFE61926,
            light_bg: 0xFFFFFFFF,
            light_envelope: 0xFF0E5D66,
            light_left_accent: 0xFFC8101E,
            light_slash: 0xFFC8101E,
        },
        AppIconPaletteSpec {
            key: "iznik_night".into(),
            label: "Iznik Night".into(),
            short_label: "Iznik".into(),
            subtitle: "Night Turquoise + 3-Tone Cut".into(),
            alias_class_name: "ui.LauncherIznikNight".into(),
            dark_bg: 0xFF06292E,
            dark_envelope: 0xFFE9FBF9,
            dark_left_accent: 0xFF26D9D9,
            dark_slash: 0xFFF02835,
            light_bg: 0xFF06292E,
            light_envelope: 0xFFE9FBF9,
            light_left_accent: 0xFF26D9D9,
            light_slash: 0xFFF02835,
        },
        AppIconPaletteSpec {
            key: "classic_carbon".into(),
            label: "Classic Carbon".into(),
            short_label: "Carbon".into(),
            subtitle: "Carbon Black + Vermilion".into(),
            alias_class_name: "ui.LauncherClassicCarbon".into(),
            dark_bg: 0xFF0F0F0F,
            dark_envelope: 0xFFF5F9FC,
            dark_left_accent: 0xFFFB412C,
            dark_slash: 0xFFFB412C,
            light_bg: 0xFFFFFFFF,
            light_envelope: 0xFF16181F,
            light_left_accent: 0xFFDF3120,
            light_slash: 0xFFDF3120,
        },
    ]
}

pub fn resolve_semantic_colors(dark_theme: bool) -> SemanticColorTokens {
    if dark_theme {
        SemanticColorTokens {
            forwarded: FORWARDED_DARK,
            on_forwarded: ON_FORWARDED_DARK,
            forwarded_container: FORWARDED_CONTAINER_DARK,
            on_forwarded_container: ON_FORWARDED_CONTAINER_DARK,
            paused: PAUSED_DARK,
            on_paused: ON_PAUSED_DARK,
            paused_container: PAUSED_CONTAINER_DARK,
            on_paused_container: ON_PAUSED_CONTAINER_DARK,
            relay: RELAY_DARK,
            on_relay: ON_RELAY_DARK,
            relay_container: RELAY_CONTAINER_DARK,
            on_relay_container: ON_RELAY_CONTAINER_DARK,
            lab: TERTIARY_DARK,
            on_lab: ON_TERTIARY_DARK,
            lab_container: TERTIARY_CONTAINER_DARK,
            on_lab_container: ON_TERTIARY_CONTAINER_DARK,
            status_active: STATUS_ACTIVE_DARK,
            status_disabled: STATUS_DISABLED_DARK,
        }
    } else {
        SemanticColorTokens {
            forwarded: FORWARDED_LIGHT,
            on_forwarded: ON_FORWARDED_LIGHT,
            forwarded_container: FORWARDED_CONTAINER_LIGHT,
            on_forwarded_container: ON_FORWARDED_CONTAINER_LIGHT,
            paused: PAUSED_LIGHT,
            on_paused: ON_PAUSED_LIGHT,
            paused_container: PAUSED_CONTAINER_LIGHT,
            on_paused_container: ON_PAUSED_CONTAINER_LIGHT,
            relay: RELAY_LIGHT,
            on_relay: ON_RELAY_LIGHT,
            relay_container: RELAY_CONTAINER_LIGHT,
            on_relay_container: ON_RELAY_CONTAINER_LIGHT,
            lab: TERTIARY_LIGHT,
            on_lab: ON_TERTIARY_LIGHT,
            lab_container: TERTIARY_CONTAINER_LIGHT,
            on_lab_container: ON_TERTIARY_CONTAINER_LIGHT,
            status_active: STATUS_ACTIVE_LIGHT,
            status_disabled: STATUS_DISABLED_LIGHT,
        }
    }
}

pub fn resolve_theme_tokens(
    dark_theme: bool,
    amoled_dark: bool,
    accent_key: &str,
) -> ResolvedThemeTokens {
    let accent = normalize_accent_palette(accent_key);
    let colors = if dark_theme {
        let (primary, on_primary, primary_container, on_primary_container, inverse_primary) =
            match accent {
                "nythe_blue" => NYTHE_BLUE_DARK,
                "ice_turquoise" => ICE_TURQUOISE_DARK,
                "iznik_night" => IZNIK_DARK,
                "classic_carbon" => CARBON_DARK,
                _ => TURQUOISE_DARK,
            };
        let mut base = ThemeColorTokens {
            primary,
            on_primary,
            primary_container,
            on_primary_container,
            secondary: SECONDARY_DARK,
            on_secondary: ON_SECONDARY_DARK,
            secondary_container: SECONDARY_CONTAINER_DARK,
            on_secondary_container: ON_SECONDARY_CONTAINER_DARK,
            tertiary: TERTIARY_DARK,
            on_tertiary: ON_TERTIARY_DARK,
            tertiary_container: TERTIARY_CONTAINER_DARK,
            on_tertiary_container: ON_TERTIARY_CONTAINER_DARK,
            background: CARBON_SURFACE_DARK,
            on_background: CARBON_ON_SURFACE_DARK,
            surface: CARBON_SURFACE_DARK,
            on_surface: CARBON_ON_SURFACE_DARK,
            surface_variant: CARBON_CONTAINER_HIGH_DARK,
            on_surface_variant: CARBON_ON_SURFACE_VARIANT_DARK,
            surface_container_lowest: CARBON_CONTAINER_LOWEST_DARK,
            surface_container_low: CARBON_CONTAINER_LOW_DARK,
            surface_container: CARBON_CONTAINER_DARK,
            surface_container_high: CARBON_CONTAINER_HIGH_DARK,
            surface_container_highest: CARBON_CONTAINER_HIGHEST_DARK,
            inverse_surface: CARBON_INVERSE_SURFACE_DARK,
            inverse_on_surface: CARBON_INVERSE_ON_SURFACE_DARK,
            inverse_primary,
            outline: CARBON_OUTLINE_DARK,
            outline_variant: CARBON_OUTLINE_VARIANT_DARK,
            error: ERROR_DARK,
            on_error: ON_ERROR_DARK,
            error_container: ERROR_CONTAINER_DARK,
            on_error_container: ON_ERROR_CONTAINER_DARK,
        };
        if accent == "iznik_night" {
            base.background = IZNIK_SURFACE_DARK;
            base.surface = IZNIK_SURFACE_DARK;
            base.surface_container_low = IZNIK_CONTAINER_LOW_DARK;
            base.surface_container = IZNIK_CONTAINER_DARK;
            base.surface_container_high = IZNIK_CONTAINER_HIGH_DARK;
            base.surface_container_highest = IZNIK_CONTAINER_HIGHEST_DARK;
            base.surface_variant = IZNIK_CONTAINER_HIGH_DARK;
            base.outline_variant = IZNIK_OUTLINE_VARIANT_DARK;
        }
        if amoled_dark {
            base.background = CARBON_SURFACE_AMOLED;
            base.surface = CARBON_SURFACE_AMOLED;
            base.surface_container_lowest = CARBON_SURFACE_AMOLED;
            if accent == "iznik_night" {
                base.surface_container_low = IZNIK_CONTAINER_LOW_AMOLED;
                base.surface_container = IZNIK_CONTAINER_AMOLED;
                base.surface_container_high = IZNIK_CONTAINER_HIGH_AMOLED;
                base.surface_container_highest = IZNIK_CONTAINER_HIGHEST_AMOLED;
                base.surface_variant = IZNIK_CONTAINER_HIGH_AMOLED;
                base.outline_variant = IZNIK_OUTLINE_VARIANT_AMOLED;
            } else {
                base.surface_container_low = CARBON_CONTAINER_LOW_AMOLED;
                base.surface_container = CARBON_CONTAINER_AMOLED;
                base.surface_container_high = CARBON_CONTAINER_HIGH_AMOLED;
                base.surface_container_highest = CARBON_CONTAINER_HIGHEST_AMOLED;
                base.surface_variant = CARBON_CONTAINER_HIGH_AMOLED;
                base.outline_variant = CARBON_OUTLINE_VARIANT_AMOLED;
            }
        }
        base
    } else {
        let (primary, on_primary, primary_container, on_primary_container, inverse_primary) =
            match accent {
                "nythe_blue" => NYTHE_BLUE_LIGHT,
                "ice_turquoise" => ICE_TURQUOISE_LIGHT,
                "iznik_night" => IZNIK_LIGHT,
                "classic_carbon" => CARBON_LIGHT,
                _ => TURQUOISE_LIGHT,
            };
        ThemeColorTokens {
            primary,
            on_primary,
            primary_container,
            on_primary_container,
            secondary: SECONDARY_LIGHT,
            on_secondary: ON_SECONDARY_LIGHT,
            secondary_container: SECONDARY_CONTAINER_LIGHT,
            on_secondary_container: ON_SECONDARY_CONTAINER_LIGHT,
            tertiary: TERTIARY_LIGHT,
            on_tertiary: ON_TERTIARY_LIGHT,
            tertiary_container: TERTIARY_CONTAINER_LIGHT,
            on_tertiary_container: ON_TERTIARY_CONTAINER_LIGHT,
            background: CARBON_SURFACE_LIGHT,
            on_background: CARBON_ON_SURFACE_LIGHT,
            surface: CARBON_SURFACE_LIGHT,
            on_surface: CARBON_ON_SURFACE_LIGHT,
            surface_variant: CARBON_CONTAINER_HIGH_LIGHT,
            on_surface_variant: CARBON_ON_SURFACE_VARIANT_LIGHT,
            surface_container_lowest: CARBON_CONTAINER_LOWEST_LIGHT,
            surface_container_low: CARBON_CONTAINER_LOW_LIGHT,
            surface_container: CARBON_CONTAINER_LIGHT,
            surface_container_high: CARBON_CONTAINER_HIGH_LIGHT,
            surface_container_highest: CARBON_CONTAINER_HIGHEST_LIGHT,
            inverse_surface: CARBON_INVERSE_SURFACE_LIGHT,
            inverse_on_surface: CARBON_INVERSE_ON_SURFACE_LIGHT,
            inverse_primary,
            outline: CARBON_OUTLINE_LIGHT,
            outline_variant: CARBON_OUTLINE_VARIANT_LIGHT,
            error: ERROR_LIGHT,
            on_error: ON_ERROR_LIGHT,
            error_container: ERROR_CONTAINER_LIGHT,
            on_error_container: ON_ERROR_CONTAINER_LIGHT,
        }
    };

    ResolvedThemeTokens {
        dark_theme,
        amoled_dark: dark_theme && amoled_dark,
        accent_key: accent.to_string(),
        colors,
        semantic: resolve_semantic_colors(dark_theme),
    }
}

pub fn shape_radius_tokens() -> ShapeRadiusTokens {
    ShapeRadiusTokens {
        extra_small_dp: 4,
        small_dp: 8,
        medium_dp: 12,
        large_dp: 16,
        extra_large_dp: 24,
    }
}

pub fn typography_scale_tokens() -> Vec<TypographyRoleToken> {
    fn t(
        role: &str,
        font_size_sp: f32,
        line_height_sp: f32,
        letter_spacing_sp: f32,
        weight: u16,
        monospace: bool,
        tabular_nums: bool,
    ) -> TypographyRoleToken {
        TypographyRoleToken {
            role: role.to_string(),
            font_size_sp,
            line_height_sp,
            letter_spacing_sp,
            weight,
            monospace,
            tabular_nums,
        }
    }
    vec![
        t("displayLarge", 42.0, 48.0, -0.5, 700, false, true),
        t("displayMedium", 36.0, 42.0, -0.4, 700, false, true),
        t("displaySmall", 32.0, 38.0, -0.25, 700, false, true),
        t("headlineLarge", 28.0, 34.0, 0.0, 700, false, true),
        t("headlineMedium", 24.0, 30.0, 0.0, 600, false, true),
        t("headlineSmall", 20.0, 26.0, 0.0, 600, false, true),
        t("titleLarge", 19.0, 25.0, 0.0, 600, false, false),
        t("titleMedium", 16.0, 22.0, 0.1, 600, false, false),
        t("titleSmall", 14.0, 20.0, 0.1, 600, false, false),
        t("bodyLarge", 15.0, 22.0, 0.1, 400, false, false),
        t("bodyMedium", 14.0, 20.0, 0.15, 400, false, false),
        t("bodySmall", 12.0, 16.0, 0.25, 400, false, true),
        t("labelLarge", 14.0, 20.0, 0.1, 500, false, false),
        t("labelMedium", 12.0, 16.0, 0.3, 500, false, true),
        t("labelSmall", 12.0, 16.0, 0.35, 500, false, true),
        t("address", 14.5, 20.0, 0.0, 500, true, true),
        t("monoCounter", 12.0, 16.0, 0.0, 500, true, true),
    ]
}

fn linearize_srgb_channel(channel_u8: u8) -> f64 {
    let c = (channel_u8 as f64) / 255.0;
    if c <= 0.03928 {
        c / 12.92
    } else {
        ((c + 0.055) / 1.055).powf(2.4)
    }
}

/// Computes WCAG 2.1 relative luminance for an `0xAARRGGBB` color value.
pub fn relative_luminance(argb: u32) -> f64 {
    let r = ((argb >> 16) & 0xFF) as u8;
    let g = ((argb >> 8) & 0xFF) as u8;
    let b = (argb & 0xFF) as u8;
    0.2126 * linearize_srgb_channel(r)
        + 0.7152 * linearize_srgb_channel(g)
        + 0.0722 * linearize_srgb_channel(b)
}

/// Computes WCAG 2.1 contrast ratio (`1.0..=21.0`) between two `0xAARRGGBB` colors.
pub fn wcag_contrast_ratio(fg_argb: u32, bg_argb: u32) -> f64 {
    let l1 = relative_luminance(fg_argb);
    let l2 = relative_luminance(bg_argb);
    let (hi, lo) = if l1 >= l2 { (l1, l2) } else { (l2, l1) };
    (hi + 0.05) / (lo + 0.05)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::entities::alias_note_color_catalog;

    fn verify_scheme(mode: &str, resolved: &ResolvedThemeTokens) {
        let c = &resolved.colors;
        let s = &resolved.semantic;
        let checks = [
            ("onSurface/surface", c.on_surface, c.surface, 4.5),
            (
                "onSurfaceVariant/surface",
                c.on_surface_variant,
                c.surface,
                4.5,
            ),
            (
                "onSurfaceVariant/containerHigh",
                c.on_surface_variant,
                c.surface_container_high,
                4.5,
            ),
            ("primary/surface", c.primary, c.surface, 4.5),
            ("onPrimary/primary", c.on_primary, c.primary, 4.5),
            (
                "onPrimaryContainer/primaryContainer",
                c.on_primary_container,
                c.primary_container,
                4.5,
            ),
            (
                "onSecondaryContainer/secondaryContainer",
                c.on_secondary_container,
                c.secondary_container,
                4.5,
            ),
            (
                "onTertiaryContainer/tertiaryContainer",
                c.on_tertiary_container,
                c.tertiary_container,
                4.5,
            ),
            ("error/surface", c.error, c.surface, 4.5),
            ("onError/error", c.on_error, c.error, 4.5),
            (
                "onErrorContainer/errorContainer",
                c.on_error_container,
                c.error_container,
                4.5,
            ),
            ("forwarded/surface", s.forwarded, c.surface, 4.5),
            ("onForwarded/forwarded", s.on_forwarded, s.forwarded, 4.5),
            (
                "onForwardedContainer/forwardedContainer",
                s.on_forwarded_container,
                s.forwarded_container,
                4.5,
            ),
            ("paused/surface", s.paused, c.surface, 4.5),
            (
                "onPausedContainer/pausedContainer",
                s.on_paused_container,
                s.paused_container,
                4.5,
            ),
            ("relay/surface", s.relay, c.surface, 4.5),
            (
                "onRelayContainer/relayContainer",
                s.on_relay_container,
                s.relay_container,
                4.5,
            ),
            ("lab/surface", s.lab, c.surface, 4.5),
            (
                "onLabContainer/labContainer",
                s.on_lab_container,
                s.lab_container,
                4.5,
            ),
            ("outline/surface", c.outline, c.surface, 3.0),
            (
                "outline/containerHigh",
                c.outline,
                c.surface_container_high,
                3.0,
            ),
        ];

        for (label, fg, bg, target) in checks {
            let ratio = wcag_contrast_ratio(fg, bg);
            assert!(
                ratio >= target,
                "{mode} {label} contrast {ratio:.2} is below {target:.1}"
            );
        }
    }

    #[test]
    fn all_nine_carbon_slate_schemes_pass_wcag_aa() {
        for accent in accent_palette_catalog() {
            verify_scheme(
                &format!("Dark/{}", accent.key),
                &resolve_theme_tokens(true, false, &accent.key),
            );
            verify_scheme(
                &format!("Light/{}", accent.key),
                &resolve_theme_tokens(false, false, &accent.key),
            );
            verify_scheme(
                &format!("AMOLED/{}", accent.key),
                &resolve_theme_tokens(true, true, &accent.key),
            );
        }
    }

    #[test]
    fn all_app_icons_and_note_colors_meet_wcag_targets() {
        let icons = app_icon_palette_catalog();
        assert_eq!(icons.len(), 5);
        assert_eq!(icons[0].key, "nythe_crimson");
        for icon in &icons {
            for (name, fg, bg) in [
                ("dark envelope", icon.dark_envelope, icon.dark_bg),
                ("dark leftAccent", icon.dark_left_accent, icon.dark_bg),
                ("dark slash", icon.dark_slash, icon.dark_bg),
                ("light envelope", icon.light_envelope, icon.light_bg),
                ("light leftAccent", icon.light_left_accent, icon.light_bg),
                ("light slash", icon.light_slash, icon.light_bg),
            ] {
                let ratio = wcag_contrast_ratio(fg, bg);
                assert!(
                    ratio >= 3.0,
                    "AppIcon/{} {} contrast {ratio:.2} < 3.0",
                    icon.key,
                    name
                );
            }
        }

        let dark_surface = CARBON_CONTAINER_LOW_DARK;
        let light_surface = CARBON_CONTAINER_LOW_LIGHT;
        for note in alias_note_color_catalog() {
            assert!(
                wcag_contrast_ratio(note.dark_argb, dark_surface) >= 4.5,
                "dark note {} contrast too low",
                note.key
            );
            assert!(
                wcag_contrast_ratio(note.light_argb, light_surface) >= 4.5,
                "light note {} contrast too low",
                note.key
            );
        }
    }

    #[test]
    fn typography_meets_twelve_sp_minimum_floor() {
        let tokens = typography_scale_tokens();
        assert_eq!(tokens.len(), 17);
        for tok in tokens {
            assert!(
                tok.font_size_sp >= 12.0,
                "role {} size {} below 12sp",
                tok.role,
                tok.font_size_sp
            );
        }
    }
}
