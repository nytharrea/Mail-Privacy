use crate::uniffi_api::DailyTelemetryPoint;
use crate::uniffi_records::{LabeledOptionRecord, RuleActionRecord, RuleConditionRecord};
use nythe_domain::{brand, catalog, charts, icons, theme};

// ── 1. Vector Icon Catalog ──

#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct IconVectorSpecRecord {
    pub key: String,
    pub stroke_paths: Vec<String>,
    pub fill_paths: Vec<String>,
    pub stroke_width: f32,
    pub auto_mirror: bool,
    pub is_core_51: bool,
}

impl From<icons::IconVectorSpec> for IconVectorSpecRecord {
    fn from(s: icons::IconVectorSpec) -> Self {
        Self {
            key: s.key,
            stroke_paths: s.stroke_paths,
            fill_paths: s.fill_paths,
            stroke_width: s.stroke_width,
            auto_mirror: s.auto_mirror,
            is_core_51: s.is_core_51,
        }
    }
}

#[uniffi::export]
pub fn uniffi_icon_catalog() -> Vec<IconVectorSpecRecord> {
    icons::icon_catalog().into_iter().map(Into::into).collect()
}

#[uniffi::export]
pub fn uniffi_icon_spec(key: String) -> Option<IconVectorSpecRecord> {
    icons::icon_spec(&key).map(Into::into)
}

#[uniffi::export]
pub fn uniffi_core_fifty_one_icon_keys() -> Vec<String> {
    icons::core_fifty_one_keys()
}

// ── 2. Carbon Slate v3 Theme & Typography Engine ──

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct AccentPaletteRecord {
    pub key: String,
    pub label: String,
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct AppIconPaletteRecord {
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

impl From<theme::AppIconPaletteSpec> for AppIconPaletteRecord {
    fn from(s: theme::AppIconPaletteSpec) -> Self {
        Self {
            key: s.key,
            label: s.label,
            short_label: s.short_label,
            subtitle: s.subtitle,
            alias_class_name: s.alias_class_name,
            dark_bg: s.dark_bg,
            dark_envelope: s.dark_envelope,
            dark_left_accent: s.dark_left_accent,
            dark_slash: s.dark_slash,
            light_bg: s.light_bg,
            light_envelope: s.light_envelope,
            light_left_accent: s.light_left_accent,
            light_slash: s.light_slash,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct ThemeColorTokensRecord {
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

impl From<theme::ThemeColorTokens> for ThemeColorTokensRecord {
    fn from(c: theme::ThemeColorTokens) -> Self {
        Self {
            primary: c.primary,
            on_primary: c.on_primary,
            primary_container: c.primary_container,
            on_primary_container: c.on_primary_container,
            secondary: c.secondary,
            on_secondary: c.on_secondary,
            secondary_container: c.secondary_container,
            on_secondary_container: c.on_secondary_container,
            tertiary: c.tertiary,
            on_tertiary: c.on_tertiary,
            tertiary_container: c.tertiary_container,
            on_tertiary_container: c.on_tertiary_container,
            background: c.background,
            on_background: c.on_background,
            surface: c.surface,
            on_surface: c.on_surface,
            surface_variant: c.surface_variant,
            on_surface_variant: c.on_surface_variant,
            surface_container_lowest: c.surface_container_lowest,
            surface_container_low: c.surface_container_low,
            surface_container: c.surface_container,
            surface_container_high: c.surface_container_high,
            surface_container_highest: c.surface_container_highest,
            inverse_surface: c.inverse_surface,
            inverse_on_surface: c.inverse_on_surface,
            inverse_primary: c.inverse_primary,
            outline: c.outline,
            outline_variant: c.outline_variant,
            error: c.error,
            on_error: c.on_error,
            error_container: c.error_container,
            on_error_container: c.on_error_container,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct SemanticColorTokensRecord {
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

impl From<theme::SemanticColorTokens> for SemanticColorTokensRecord {
    fn from(s: theme::SemanticColorTokens) -> Self {
        Self {
            forwarded: s.forwarded,
            on_forwarded: s.on_forwarded,
            forwarded_container: s.forwarded_container,
            on_forwarded_container: s.on_forwarded_container,
            paused: s.paused,
            on_paused: s.on_paused,
            paused_container: s.paused_container,
            on_paused_container: s.on_paused_container,
            relay: s.relay,
            on_relay: s.on_relay,
            relay_container: s.relay_container,
            on_relay_container: s.on_relay_container,
            lab: s.lab,
            on_lab: s.on_lab,
            lab_container: s.lab_container,
            on_lab_container: s.on_lab_container,
            status_active: s.status_active,
            status_disabled: s.status_disabled,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct ResolvedThemeTokensRecord {
    pub dark_theme: bool,
    pub amoled_dark: bool,
    pub accent_key: String,
    pub colors: ThemeColorTokensRecord,
    pub semantic: SemanticColorTokensRecord,
}

#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct TypographyRoleRecord {
    pub role: String,
    pub font_size_sp: f32,
    pub line_height_sp: f32,
    pub letter_spacing_sp: f32,
    pub weight: u16,
    pub monospace: bool,
    pub tabular_nums: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct ShapeRadiusTokensRecord {
    pub extra_small_dp: u16,
    pub small_dp: u16,
    pub medium_dp: u16,
    pub large_dp: u16,
    pub extra_large_dp: u16,
}

#[uniffi::export]
pub fn uniffi_resolve_theme_tokens(
    dark_theme: bool,
    amoled_dark: bool,
    accent_key: String,
) -> ResolvedThemeTokensRecord {
    let r = theme::resolve_theme_tokens(dark_theme, amoled_dark, &accent_key);
    ResolvedThemeTokensRecord {
        dark_theme: r.dark_theme,
        amoled_dark: r.amoled_dark,
        accent_key: r.accent_key,
        colors: r.colors.into(),
        semantic: r.semantic.into(),
    }
}

#[uniffi::export]
pub fn uniffi_resolve_semantic_colors(dark_theme: bool) -> SemanticColorTokensRecord {
    theme::resolve_semantic_colors(dark_theme).into()
}

#[uniffi::export]
pub fn uniffi_accent_palette_catalog() -> Vec<AccentPaletteRecord> {
    theme::accent_palette_catalog()
        .into_iter()
        .map(|a| AccentPaletteRecord {
            key: a.key,
            label: a.label,
        })
        .collect()
}

#[uniffi::export]
pub fn uniffi_app_icon_palette_catalog() -> Vec<AppIconPaletteRecord> {
    theme::app_icon_palette_catalog()
        .into_iter()
        .map(Into::into)
        .collect()
}

#[uniffi::export]
pub fn uniffi_typography_scale() -> Vec<TypographyRoleRecord> {
    theme::typography_scale_tokens()
        .into_iter()
        .map(|t| TypographyRoleRecord {
            role: t.role,
            font_size_sp: t.font_size_sp,
            line_height_sp: t.line_height_sp,
            letter_spacing_sp: t.letter_spacing_sp,
            weight: t.weight,
            monospace: t.monospace,
            tabular_nums: t.tabular_nums,
        })
        .collect()
}

#[uniffi::export]
pub fn uniffi_shape_radius_tokens() -> ShapeRadiusTokensRecord {
    let s = theme::shape_radius_tokens();
    ShapeRadiusTokensRecord {
        extra_small_dp: s.extra_small_dp,
        small_dp: s.small_dp,
        medium_dp: s.medium_dp,
        large_dp: s.large_dp,
        extra_large_dp: s.extra_large_dp,
    }
}

#[uniffi::export]
pub fn uniffi_wcag_contrast_ratio(fg_argb: u32, bg_argb: u32) -> f64 {
    theme::wcag_contrast_ratio(fg_argb, bg_argb)
}

// ── 3. Brand Emblem Geometry & Splash Choreography ──

#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct Point2DRecord {
    pub x: f32,
    pub y: f32,
}

impl From<brand::Point2D> for Point2DRecord {
    fn from(p: brand::Point2D) -> Self {
        Self { x: p.x, y: p.y }
    }
}

#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct LineSegmentRecord {
    pub start: Point2DRecord,
    pub end: Point2DRecord,
}

impl From<brand::LineSegment> for LineSegmentRecord {
    fn from(s: brand::LineSegment) -> Self {
        Self {
            start: s.start.into(),
            end: s.end.into(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct BrandEmblemGeometryRecord {
    pub viewport_size: f32,
    pub squircle_corner_radius: f32,
    pub tiled_art_scale: f32,
    pub border_dark_argb: u32,
    pub border_light_argb: u32,
    pub envelope_x: f32,
    pub envelope_y: f32,
    pub envelope_w: f32,
    pub envelope_h: f32,
    pub envelope_corner_radius: f32,
    pub envelope_stroke_width: f32,
    pub accent_stroke_width: f32,
    pub left_fold: LineSegmentRecord,
    pub right_fold: LineSegmentRecord,
    pub upper_flap: Vec<Point2DRecord>,
    pub ul_corner_start: Point2DRecord,
    pub ul_corner_pre_arc: Point2DRecord,
    pub ul_corner_arc_left: f32,
    pub ul_corner_arc_top: f32,
    pub ul_corner_arc_right: f32,
    pub ul_corner_arc_bottom: f32,
    pub ul_corner_end: Point2DRecord,
    pub left_flap_accent: LineSegmentRecord,
    pub left_wall_knockout: Vec<Point2DRecord>,
    pub inward_chevron: Vec<Point2DRecord>,
    pub slash_knockout: Vec<Point2DRecord>,
    pub slash_bar: Vec<Point2DRecord>,
}

#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct SplashChoreographyRecord {
    pub reduced_hold_ms: u32,
    pub replay_entry_ms: u32,
    pub replay_gap_ms: u32,
    pub cold_start_hold_ms: u32,
    pub accent_delay_ms: u32,
    pub accent_duration_ms: u32,
    pub pulse_delay_ms: u32,
    pub pulse_peak_scale: f32,
    pub pulse_up_ms: u32,
    pub pulse_down_ms: u32,
    pub slash_duration_ms: u32,
    pub wordmark_duration_ms: u32,
    pub exit_hold_ms: u32,
    pub wordmark_offset_dp: f32,
    pub emblem_size_dp: f32,
}

#[uniffi::export]
pub fn uniffi_brand_emblem_geometry() -> BrandEmblemGeometryRecord {
    let g = brand::nythe_brand_emblem_geometry();
    BrandEmblemGeometryRecord {
        viewport_size: g.viewport_size,
        squircle_corner_radius: g.squircle_corner_radius,
        tiled_art_scale: g.tiled_art_scale,
        border_dark_argb: g.border_dark_argb,
        border_light_argb: g.border_light_argb,
        envelope_x: g.envelope_x,
        envelope_y: g.envelope_y,
        envelope_w: g.envelope_w,
        envelope_h: g.envelope_h,
        envelope_corner_radius: g.envelope_corner_radius,
        envelope_stroke_width: g.envelope_stroke_width,
        accent_stroke_width: g.accent_stroke_width,
        left_fold: g.left_fold.into(),
        right_fold: g.right_fold.into(),
        upper_flap: g.upper_flap.into_iter().map(Into::into).collect(),
        ul_corner_start: g.ul_corner_start.into(),
        ul_corner_pre_arc: g.ul_corner_pre_arc.into(),
        ul_corner_arc_left: g.ul_corner_arc_left,
        ul_corner_arc_top: g.ul_corner_arc_top,
        ul_corner_arc_right: g.ul_corner_arc_right,
        ul_corner_arc_bottom: g.ul_corner_arc_bottom,
        ul_corner_end: g.ul_corner_end.into(),
        left_flap_accent: g.left_flap_accent.into(),
        left_wall_knockout: g.left_wall_knockout.into_iter().map(Into::into).collect(),
        inward_chevron: g.inward_chevron.into_iter().map(Into::into).collect(),
        slash_knockout: g.slash_knockout.into_iter().map(Into::into).collect(),
        slash_bar: g.slash_bar.into_iter().map(Into::into).collect(),
    }
}

#[uniffi::export]
pub fn uniffi_splash_choreography() -> SplashChoreographyRecord {
    let s = brand::nythe_splash_choreography();
    SplashChoreographyRecord {
        reduced_hold_ms: s.reduced_hold_ms,
        replay_entry_ms: s.replay_entry_ms,
        replay_gap_ms: s.replay_gap_ms,
        cold_start_hold_ms: s.cold_start_hold_ms,
        accent_delay_ms: s.accent_delay_ms,
        accent_duration_ms: s.accent_duration_ms,
        pulse_delay_ms: s.pulse_delay_ms,
        pulse_peak_scale: s.pulse_peak_scale,
        pulse_up_ms: s.pulse_up_ms,
        pulse_down_ms: s.pulse_down_ms,
        slash_duration_ms: s.slash_duration_ms,
        wordmark_duration_ms: s.wordmark_duration_ms,
        exit_hold_ms: s.exit_hold_ms,
        wordmark_offset_dp: s.wordmark_offset_dp,
        emblem_size_dp: s.emblem_size_dp,
    }
}

// ── 4. Relay Chart Layout & Activity Ring ──

#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct ChartNormPointRecord {
    pub x: f32,
    pub y: f32,
}

#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct ChartBezierSegmentRecord {
    pub c1x: f32,
    pub c1y: f32,
    pub c2x: f32,
    pub c2y: f32,
    pub x: f32,
    pub y: f32,
}

#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct ChartBarSlotRecord {
    pub day_index: u32,
    pub slot_left_norm: f32,
    pub slot_width_norm: f32,
    pub center_x_norm: f32,
    pub fwd_height_norm: f32,
    pub blk_height_norm: f32,
    pub fwd_positive: bool,
    pub blk_positive: bool,
}

#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct RelayChartLayoutRecord {
    pub max_value: i64,
    pub point_count: u32,
    pub fwd_points: Vec<ChartNormPointRecord>,
    pub fwd_segments: Vec<ChartBezierSegmentRecord>,
    pub blk_points: Vec<ChartNormPointRecord>,
    pub blk_segments: Vec<ChartBezierSegmentRecord>,
    pub bar_slots: Vec<ChartBarSlotRecord>,
}

#[uniffi::export]
pub fn uniffi_relay_chart_layout(points: Vec<DailyTelemetryPoint>) -> RelayChartLayoutRecord {
    let samples: Vec<charts::ChartSeriesSample> = points
        .into_iter()
        .map(|p| charts::ChartSeriesSample {
            forwards: p.forwards,
            blocks: p.blocks,
        })
        .collect();
    let l = charts::compute_relay_chart_layout(&samples);
    RelayChartLayoutRecord {
        max_value: l.max_value,
        point_count: l.point_count,
        fwd_points: l
            .fwd_points
            .into_iter()
            .map(|p| ChartNormPointRecord { x: p.x, y: p.y })
            .collect(),
        fwd_segments: l
            .fwd_segments
            .into_iter()
            .map(|s| ChartBezierSegmentRecord {
                c1x: s.c1x,
                c1y: s.c1y,
                c2x: s.c2x,
                c2y: s.c2y,
                x: s.x,
                y: s.y,
            })
            .collect(),
        blk_points: l
            .blk_points
            .into_iter()
            .map(|p| ChartNormPointRecord { x: p.x, y: p.y })
            .collect(),
        blk_segments: l
            .blk_segments
            .into_iter()
            .map(|s| ChartBezierSegmentRecord {
                c1x: s.c1x,
                c1y: s.c1y,
                c2x: s.c2x,
                c2y: s.c2y,
                x: s.x,
                y: s.y,
            })
            .collect(),
        bar_slots: l
            .bar_slots
            .into_iter()
            .map(|b| ChartBarSlotRecord {
                day_index: b.day_index,
                slot_left_norm: b.slot_left_norm,
                slot_width_norm: b.slot_width_norm,
                center_x_norm: b.center_x_norm,
                fwd_height_norm: b.fwd_height_norm,
                blk_height_norm: b.blk_height_norm,
                fwd_positive: b.fwd_positive,
                blk_positive: b.blk_positive,
            })
            .collect(),
    }
}

#[uniffi::export]
pub fn uniffi_chart_hit_index(touch_x: f32, width: f32, point_count: u32) -> Option<u32> {
    charts::resolve_chart_hit_index(touch_x, width, point_count)
}

#[uniffi::export]
pub fn uniffi_format_activity_ring_total(total: i32) -> String {
    charts::format_activity_ring_total(total)
}

// ── 5. Canonical UI Option Catalogs ──

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct IntLabeledOptionRecord {
    pub code: i32,
    pub label: String,
}

#[uniffi::export]
pub fn uniffi_access_key_expiry_options() -> Vec<IntLabeledOptionRecord> {
    catalog::access_key_expiry_options()
        .into_iter()
        .map(|(code, label)| IntLabeledOptionRecord { code, label })
        .collect()
}

#[uniffi::export]
pub fn uniffi_alias_sort_options() -> Vec<LabeledOptionRecord> {
    catalog::alias_sort_options()
        .into_iter()
        .map(|e| LabeledOptionRecord {
            key: e.key,
            label: e.label,
        })
        .collect()
}

#[uniffi::export]
pub fn uniffi_alias_filter_dialog_options() -> Vec<LabeledOptionRecord> {
    catalog::alias_filter_dialog_options()
        .into_iter()
        .map(|e| LabeledOptionRecord {
            key: e.key,
            label: e.label,
        })
        .collect()
}

#[uniffi::export]
pub fn uniffi_pause_duration_units() -> Vec<LabeledOptionRecord> {
    catalog::pause_duration_units()
        .into_iter()
        .map(|e| LabeledOptionRecord {
            key: e.key,
            label: e.label,
        })
        .collect()
}

#[uniffi::export]
pub fn uniffi_dark_mode_options() -> Vec<IntLabeledOptionRecord> {
    catalog::dark_mode_options()
        .into_iter()
        .map(|(code, label)| IntLabeledOptionRecord { code, label })
        .collect()
}

#[uniffi::export]
pub fn uniffi_default_alias_format_options() -> Vec<LabeledOptionRecord> {
    catalog::default_alias_format_options()
        .into_iter()
        .map(|e| LabeledOptionRecord {
            key: e.key,
            label: e.label,
        })
        .collect()
}

#[uniffi::export]
pub fn uniffi_normalize_accent_palette(raw: String) -> String {
    theme::normalize_accent_palette(&raw).to_string()
}

#[uniffi::export]
pub fn uniffi_accent_palette_for_app_icon(icon_key: String) -> String {
    theme::accent_palette_for_app_icon(&icon_key).to_string()
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct RuleTemplateRecord {
    pub key: String,
    pub title: String,
    pub subtitle: String,
    pub rule_name: String,
    pub operator: String,
    pub conditions: Vec<RuleConditionRecord>,
    pub actions: Vec<RuleActionRecord>,
}

#[uniffi::export]
pub fn uniffi_privacy_rule_templates() -> Vec<RuleTemplateRecord> {
    catalog::privacy_rule_templates()
        .into_iter()
        .map(|t| RuleTemplateRecord {
            key: t.key,
            title: t.title,
            subtitle: t.subtitle,
            rule_name: t.rule_name,
            operator: t.operator,
            conditions: t
                .conditions
                .into_iter()
                .map(|c| RuleConditionRecord {
                    condition_type: c.condition_type,
                    match_type: c.match_type,
                    values: c.values,
                })
                .collect(),
            actions: t
                .actions
                .into_iter()
                .map(|a| RuleActionRecord {
                    action_type: a.action_type,
                    value: a.value,
                })
                .collect(),
        })
        .collect()
}
