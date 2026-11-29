//! UniFFI bindings for Rust-owned UI design tokens, vector icons, brand emblem
//! geometry, chart layout, option catalogs, and typed screen presenters.

use crate::uniffi_api::{
    DailyTelemetryPoint, OverviewSnapshot, Route, Sheet, SubscriptionBanner, TrackersReportResult,
};
use crate::uniffi_records::{
    AccessKeyRecord, AccountDefaultsRecord, AliasDetailRecord, BlocklistRecord, CustomDomainRecord,
    DiagnosticLogRecord, LabeledOptionRecord, PasskeyRecord, PgpInspectionRecord, RecipientRecord,
    RuleActionRecord, RuleConditionRecord, RuleRecord, SecurityPostureRecord,
    ThemePreferencesRecord, UserAccountRecord,
};
use nythe_domain::{
    alias_watch, brand, catalog, charts, deep_links, entities, icons, models, theme, tracker_db,
    validators,
};
use nythe_runtime::{presenters, screen_presenters, skeleton, ui_schemas};
use nythe_security::webauthn;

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

// ── 6. Screen Presenters & Domain Helpers ──

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct OverviewBannerRecord {
    pub visible: bool,
    pub tone: String,
    pub title: String,
    pub subtitle: String,
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct PostureCheckTargetRecord {
    pub key: String,
    pub label: String,
    pub passed: bool,
    pub route_action: String,
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct TrafficMetricItemRecord {
    pub label: String,
    pub value: String,
    pub pct_label: Option<String>,
    pub tone: String,
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct OverviewTileRecord {
    pub key: String,
    pub title: String,
    pub subtitle: String,
    pub value: String,
    pub icon_key: String,
    pub tone: String,
    pub locked: bool,
}

#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct OverviewPresentationRecord {
    pub banner: OverviewBannerRecord,
    pub posture_score: u32,
    pub posture_sweep: f32,
    pub posture_tone: String,
    pub posture_headline: String,
    pub posture_subtitle: String,
    pub posture_checks: Vec<PostureCheckTargetRecord>,
    pub traffic_total_formatted: String,
    pub traffic_window_label: String,
    pub traffic_metrics: Vec<TrafficMetricItemRecord>,
    pub traffic_is_quiet_week: bool,
    pub fleet_tiles: Vec<OverviewTileRecord>,
    pub quick_create_subtitle: String,
    pub command_tiles: Vec<OverviewTileRecord>,
}

fn banner_to_domain(b: SubscriptionBanner) -> models::SubscriptionBanner {
    match b {
        SubscriptionBanner::None => models::SubscriptionBanner::None,
        SubscriptionBanner::GracePeriod { active_until } => {
            models::SubscriptionBanner::GracePeriod { active_until }
        }
        SubscriptionBanner::LimitedAccess { active_until } => {
            models::SubscriptionBanner::LimitedAccess { active_until }
        }
        SubscriptionBanner::PendingDelete { terminated_at } => {
            models::SubscriptionBanner::PendingDelete { terminated_at }
        }
        SubscriptionBanner::Outage => models::SubscriptionBanner::Outage,
    }
}

fn alias_record_to_domain(a: AliasDetailRecord) -> models::Alias {
    models::Alias {
        id: a.id,
        name: a.name,
        description: a.description,
        recipients: a.recipients,
        from_name: a.from_name,
        enabled: a.enabled,
        pinned: a.pinned,
        wildcard: a.wildcard,
        origin: a.origin,
        paused_until: (!a.paused_until.is_empty()).then_some(a.paused_until),
        created_at: (!a.created_at.is_empty()).then_some(a.created_at),
        updated_at: (!a.updated_at.is_empty()).then_some(a.updated_at),
        deleted_at: (!a.deleted_at.is_empty()).then_some(serde_json::Value::String(a.deleted_at)),
        stats: models::AliasStats {
            forwards: a.forwards.max(0) as i64,
            blocks: a.blocks.max(0) as i64,
            replies: a.replies.max(0) as i64,
            sends: a.sends.max(0) as i64,
        },
        is_custom_domain: a.is_custom_domain,
        is_domain_verified: Some(a.is_domain_verified),
        is_domain_enabled: a.is_domain_enabled,
    }
}

fn recipient_record_to_domain(r: RecipientRecord) -> entities::Recipient {
    entities::Recipient {
        id: r.id,
        created_at: r.created_at,
        email: r.email,
        is_active: r.is_active,
        pgp_key: r.pgp_key,
        pgp_enabled: r.pgp_enabled,
        pgp_inline: r.pgp_inline,
    }
}

#[allow(clippy::too_many_arguments)]
#[uniffi::export]
pub fn uniffi_present_overview_view(
    snapshot: OverviewSnapshot,
    posture: SecurityPostureRecord,
    default_domain: String,
    default_format: String,
    recipients_count: u32,
    custom_domains_count: u32,
    rules_count: u32,
    blocklist_count: u32,
    show_90d: bool,
    selected_day_idx: Option<i32>,
) -> OverviewPresentationRecord {
    let dom_snap = skeleton::OverviewSnapshot {
        is_web_session: snapshot.is_web_session,
        total_events_90d: snapshot.total_events_90d,
        forwards_90d: snapshot.forwards_90d,
        blocks_90d: snapshot.blocks_90d,
        replies_90d: snapshot.replies_90d,
        sends_90d: snapshot.sends_90d,
        delivered_rate_pct: snapshot.delivered_rate_pct,
        blocked_rate_pct: snapshot.blocked_rate_pct,
        outbound_rate_pct: snapshot.outbound_rate_pct,
        total_aliases: snapshot.total_aliases,
        active_aliases: snapshot.active_aliases,
        inactive_aliases: snapshot.inactive_aliases,
        pinned_aliases: snapshot.pinned_aliases,
        wildcard_aliases: snapshot.wildcard_aliases,
        high_spam_aliases: snapshot.high_spam_aliases,
        broken_domain_aliases: snapshot.broken_domain_aliases,
        daily_points: snapshot
            .daily_points
            .into_iter()
            .map(|p| models::DailyStatPoint {
                date_iso: p.date_iso,
                label: p.label,
                forwards: p.forwards,
                replies: p.replies,
                sends: p.sends,
                blocks: p.blocks,
                fail_bounces: p.fail_bounces,
            })
            .collect(),
        week_total_events: snapshot.week_total_events,
        week_forwards: snapshot.week_forwards,
        week_blocks: snapshot.week_blocks,
        week_replies: snapshot.week_replies,
        week_sends: snapshot.week_sends,
        trackers_blocked: snapshot.trackers_blocked,
        pgp_active: snapshot.pgp_active,
        header_stripped: snapshot.header_stripped,
        subscription_banner: banner_to_domain(snapshot.subscription_banner),
        can_create_alias: snapshot.can_create_alias,
        spotlight_rows: Vec::new(),
    };
    let dom_posture = presenters::SecurityPostureView {
        score_pct: posture.score_pct,
        passed_count: posture.passed_count,
        total_count: posture.total_count,
        headline: posture.headline,
        checks: posture
            .checks
            .into_iter()
            .map(|c| presenters::SecurityPostureCheck {
                key: c.key,
                label: c.label,
                passed: c.passed,
            })
            .collect(),
    };
    let v = screen_presenters::present_overview_view(
        &dom_snap,
        &dom_posture,
        &default_domain,
        &default_format,
        recipients_count,
        custom_domains_count,
        rules_count,
        blocklist_count,
        show_90d,
        selected_day_idx,
    );
    OverviewPresentationRecord {
        banner: OverviewBannerRecord {
            visible: v.banner.visible,
            tone: v.banner.tone,
            title: v.banner.title,
            subtitle: v.banner.subtitle,
        },
        posture_score: v.posture_score,
        posture_sweep: v.posture_sweep,
        posture_tone: v.posture_tone,
        posture_headline: v.posture_headline,
        posture_subtitle: v.posture_subtitle,
        posture_checks: v
            .posture_checks
            .into_iter()
            .map(|c| PostureCheckTargetRecord {
                key: c.key,
                label: c.label,
                passed: c.passed,
                route_action: c.route_action,
            })
            .collect(),
        traffic_total_formatted: v.traffic_total_formatted,
        traffic_window_label: v.traffic_window_label,
        traffic_metrics: v
            .traffic_metrics
            .into_iter()
            .map(|m| TrafficMetricItemRecord {
                label: m.label,
                value: m.value,
                pct_label: m.pct_label,
                tone: m.tone,
            })
            .collect(),
        traffic_is_quiet_week: v.traffic_is_quiet_week,
        fleet_tiles: v
            .fleet_tiles
            .into_iter()
            .map(|t| OverviewTileRecord {
                key: t.key,
                title: t.title,
                subtitle: t.subtitle,
                value: t.value,
                icon_key: t.icon_key,
                tone: t.tone,
                locked: t.locked,
            })
            .collect(),
        quick_create_subtitle: v.quick_create_subtitle,
        command_tiles: v
            .command_tiles
            .into_iter()
            .map(|t| OverviewTileRecord {
                key: t.key,
                title: t.title,
                subtitle: t.subtitle,
                value: t.value,
                icon_key: t.icon_key,
                tone: t.tone,
                locked: t.locked,
            })
            .collect(),
    }
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct RuleCardViewRecord {
    pub badge: String,
    pub meta_line: String,
    pub condition_lines: Vec<String>,
    pub action_lines: Vec<String>,
    pub can_move_up: bool,
    pub can_move_down: bool,
    pub default_sim_subject: String,
    pub duplicate_name: String,
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct NormalizedRuleDraftRecord {
    pub valid: bool,
    pub name: String,
    pub operator: String,
    pub conditions: Vec<RuleConditionRecord>,
    pub actions: Vec<RuleActionRecord>,
}

#[uniffi::export]
pub fn uniffi_present_rule_card(
    rule: RuleRecord,
    index: u32,
    total_rules: u32,
    recipients: Vec<RecipientRecord>,
    available_recipients: Vec<String>,
) -> RuleCardViewRecord {
    let dom_rule: entities::Rule = rule.into();
    let dom_recs: Vec<entities::Recipient> = recipients
        .into_iter()
        .map(recipient_record_to_domain)
        .collect();
    let v = screen_presenters::present_rule_card(
        &dom_rule,
        index,
        total_rules,
        &dom_recs,
        &available_recipients,
    );
    RuleCardViewRecord {
        badge: v.badge,
        meta_line: v.meta_line,
        condition_lines: v.condition_lines,
        action_lines: v.action_lines,
        can_move_up: v.can_move_up,
        can_move_down: v.can_move_down,
        default_sim_subject: v.default_sim_subject,
        duplicate_name: v.duplicate_name,
    }
}

#[allow(clippy::too_many_arguments)]
#[uniffi::export]
pub fn uniffi_validate_rule_draft(
    name: String,
    operator: String,
    forwards: bool,
    replies: bool,
    sends: bool,
    conditions: Vec<RuleConditionRecord>,
    actions: Vec<RuleActionRecord>,
    stop_processing: bool,
) -> NormalizedRuleDraftRecord {
    let dom_conds: Vec<entities::RuleCondition> = conditions.into_iter().map(Into::into).collect();
    let dom_acts: Vec<entities::RuleAction> = actions.into_iter().map(Into::into).collect();
    let v = screen_presenters::validate_and_normalize_rule_draft(
        &name,
        &operator,
        forwards,
        replies,
        sends,
        &dom_conds,
        &dom_acts,
        stop_processing,
    );
    NormalizedRuleDraftRecord {
        valid: v.valid,
        name: v.name,
        operator: v.operator,
        conditions: v.conditions.into_iter().map(Into::into).collect(),
        actions: v.actions.into_iter().map(Into::into).collect(),
    }
}

#[uniffi::export]
pub fn uniffi_present_blocklist_meta(item: BlocklistRecord) -> String {
    let dom = entities::BlocklistItem {
        id: item.id,
        created_at: item.created_at,
        item_type: item.item_type,
        value: item.value,
        blocked: item.blocked,
    };
    screen_presenters::present_blocklist_meta(&dom)
}

#[uniffi::export]
pub fn uniffi_present_verified_recipients(
    recipients: Vec<RecipientRecord>,
    available_recipients: Vec<String>,
) -> Vec<LabeledOptionRecord> {
    let dom_recs: Vec<entities::Recipient> = recipients
        .into_iter()
        .map(recipient_record_to_domain)
        .collect();
    screen_presenters::present_verified_recipients(&dom_recs, &available_recipients)
        .into_iter()
        .map(|i| LabeledOptionRecord {
            key: i.key,
            label: i.label,
        })
        .collect()
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct RecipientCardRecord {
    pub recipient: RecipientRecord,
    pub alias_count: u32,
    pub forwards_count: i32,
    pub stats_line: String,
    pub is_default: bool,
    pub can_delete: bool,
    pub icon_tone: String,
    pub pgp_badge: Option<String>,
    pub pgp_badge_tone: String,
    pub fallback_candidates: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct SharedDomainRowRecord {
    pub domain: String,
    pub title: String,
    pub description: String,
    pub is_selected: bool,
    pub alias_count: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct RecipientsScreenRecord {
    pub items: Vec<RecipientCardRecord>,
    pub shared_domains: Vec<SharedDomainRowRecord>,
    pub footer_summary: String,
}

#[allow(clippy::too_many_arguments)]
#[uniffi::export]
pub fn uniffi_present_recipients_screen(
    aliases: Vec<AliasDetailRecord>,
    recipients: Vec<RecipientRecord>,
    available_recipients: Vec<String>,
    default_recipient: String,
    available_domains: Vec<String>,
    default_domain: String,
    custom_domains_count: u32,
    show_verified_only: bool,
) -> RecipientsScreenRecord {
    let dom_aliases: Vec<models::Alias> = aliases.into_iter().map(alias_record_to_domain).collect();
    let dom_recs: Vec<entities::Recipient> = recipients
        .into_iter()
        .map(recipient_record_to_domain)
        .collect();
    let v = screen_presenters::present_recipients_screen(
        &dom_aliases,
        &dom_recs,
        &available_recipients,
        &default_recipient,
        &available_domains,
        &default_domain,
        custom_domains_count,
        show_verified_only,
    );
    RecipientsScreenRecord {
        items: v
            .items
            .into_iter()
            .map(|c| RecipientCardRecord {
                recipient: c.recipient.into(),
                alias_count: c.alias_count,
                forwards_count: c.forwards_count,
                stats_line: c.stats_line,
                is_default: c.is_default,
                can_delete: c.can_delete,
                icon_tone: c.icon_tone,
                pgp_badge: c.pgp_badge,
                pgp_badge_tone: c.pgp_badge_tone,
                fallback_candidates: c.fallback_candidates,
            })
            .collect(),
        shared_domains: v
            .shared_domains
            .into_iter()
            .map(|d| SharedDomainRowRecord {
                domain: d.domain,
                title: d.title,
                description: d.description,
                is_selected: d.is_selected,
                alias_count: d.alias_count,
            })
            .collect(),
        footer_summary: v.footer_summary,
    }
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct PgpSummaryBannerRecord {
    pub tone: String,
    pub title: String,
    pub detail: String,
    pub compact_line: String,
}

#[uniffi::export]
pub fn uniffi_present_pgp_summary(info: PgpInspectionRecord) -> PgpSummaryBannerRecord {
    let v = screen_presenters::present_pgp_summary_banner(&presenters::PgpInspectionView {
        ok: info.ok,
        valid_armor: info.valid_armor,
        crc24_verified: info.crc24_verified,
        primary_algorithm_name: info.primary_algorithm_name,
        key_type_hint: info.key_type_hint,
        creation_timestamp_unix: info.creation_timestamp_unix,
        user_ids: info.user_ids,
        subkey_count: info.subkey_count,
        signature_count: info.signature_count,
        packet_count: info.packet_count,
        error: info.error,
    });
    PgpSummaryBannerRecord {
        tone: v.tone,
        title: v.title,
        detail: v.detail,
        compact_line: v.compact_line,
    }
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct DiagnosticCardRecord {
    pub log_type_upper: String,
    pub classification: String,
    pub is_permanent_failure: bool,
    pub formatted_date: String,
    pub route_line: String,
    pub status_mta_line: String,
    pub guidance_line: String,
}

#[uniffi::export]
pub fn uniffi_present_diagnostic_card(log: DiagnosticLogRecord) -> DiagnosticCardRecord {
    let dom = entities::DiagnosticLog {
        id: log.id,
        created_at: log.created_at,
        attempted_at: log.attempted_at,
        log_type: log.log_type,
        from: log.from,
        destination: log.destination,
        message: log.message,
        status: log.status,
        remote_mta: log.remote_mta,
    };
    let v = screen_presenters::present_diagnostic_card(&dom);
    DiagnosticCardRecord {
        log_type_upper: v.log_type_upper,
        classification: v.classification,
        is_permanent_failure: v.is_permanent_failure,
        formatted_date: v.formatted_date,
        route_line: v.route_line,
        status_mta_line: v.status_mta_line,
        guidance_line: v.guidance_line,
    }
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct AliasStatusRecord {
    pub dot_argb: u32,
    pub inline_tag: Option<String>,
    pub inline_tone: String,
}

#[allow(clippy::too_many_arguments)]
#[uniffi::export]
pub fn uniffi_present_alias_status(
    enabled: bool,
    wildcard: bool,
    inbound: bool,
    deleted: bool,
    chip_kind: String,
    chip_days_left: u32,
    is_dark: bool,
) -> AliasStatusRecord {
    let v = screen_presenters::present_alias_status(
        enabled,
        wildcard,
        inbound,
        deleted,
        &chip_kind,
        chip_days_left,
        is_dark,
    );
    AliasStatusRecord {
        dot_argb: v.dot_argb,
        inline_tag: v.inline_tag,
        inline_tone: v.inline_tone,
    }
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct SettingsLabelsRecord {
    pub dark_mode_label: String,
    pub motion_mode_label: String,
    pub mode_summary: String,
    pub session_footer: String,
}

#[uniffi::export]
pub fn uniffi_present_settings_labels(
    dark_mode_mode: i32,
    expressive_motion: bool,
    reduced_motion: bool,
    is_web_session: bool,
    base_url: String,
) -> SettingsLabelsRecord {
    let v = screen_presenters::present_settings_labels(
        dark_mode_mode,
        expressive_motion,
        reduced_motion,
        is_web_session,
        &base_url,
    );
    SettingsLabelsRecord {
        dark_mode_label: v.dark_mode_label,
        motion_mode_label: v.motion_mode_label,
        mode_summary: v.mode_summary,
        session_footer: v.session_footer,
    }
}

#[uniffi::export]
pub fn uniffi_derive_user_initials(
    email: String,
    default_recipient: String,
    default_domain: String,
) -> String {
    screen_presenters::derive_user_initials(&email, &default_recipient, &default_domain)
}

#[uniffi::export]
pub fn uniffi_active_standard_alias_names(aliases: Vec<AliasDetailRecord>) -> Vec<String> {
    let dom: Vec<models::Alias> = aliases.into_iter().map(alias_record_to_domain).collect();
    screen_presenters::active_standard_alias_names(&dom)
}

#[uniffi::export]
pub fn uniffi_sanitize_wildcard_local_part(raw: String) -> String {
    screen_presenters::sanitize_wildcard_local_part(&raw)
}

#[uniffi::export]
pub fn uniffi_parse_csv_items(csv: String) -> Vec<String> {
    screen_presenters::parse_csv_items(&csv)
}

#[uniffi::export]
pub fn uniffi_toggle_csv_item(csv: String, item: String, keep_at_least_one: bool) -> String {
    screen_presenters::toggle_csv_item(&csv, &item, keep_at_least_one)
}

#[uniffi::export]
pub fn uniffi_totp_otpauth_uri(
    existing_uri: String,
    account_email: String,
    secret: String,
) -> String {
    screen_presenters::present_totp_otpauth_uri(&existing_uri, &account_email, &secret)
}

#[uniffi::export]
pub fn uniffi_dns_record_title(
    record_type: String,
    priority_label: String,
    host: String,
) -> String {
    screen_presenters::present_dns_record_title(&record_type, &priority_label, &host)
}

// ── 7. WebAuthn, Deep Links, Search Index, Watch State & Form Validators ──

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct WebAuthnExtractRecord {
    pub ok: bool,
    pub request_json: String,
    pub error: Option<String>,
}

#[uniffi::export]
pub fn uniffi_extract_webauthn_options(raw_json: String) -> WebAuthnExtractRecord {
    match webauthn::extract_and_validate_webauthn_options(&raw_json) {
        Ok(request_json) => WebAuthnExtractRecord {
            ok: true,
            request_json,
            error: None,
        },
        Err(err) => WebAuthnExtractRecord {
            ok: false,
            request_json: String::new(),
            error: Some(err),
        },
    }
}

#[uniffi::export]
pub fn uniffi_classify_passkey_error(
    error_kind: String,
    raw_message: String,
    simple_class_name: String,
) -> String {
    webauthn::classify_passkey_error(&error_kind, &raw_message, &simple_class_name)
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct IncomingIntentRouteRecord {
    pub watched_alias_id: Option<String>,
    pub trackers_report_url: Option<String>,
    pub quick_create_alias: bool,
}

#[uniffi::export]
pub fn uniffi_parse_incoming_launch_intent(
    action: String,
    data_uri: String,
    extra_text: String,
    extra_watched_alias_id: String,
    extra_quick_create: bool,
) -> IncomingIntentRouteRecord {
    let r = deep_links::parse_incoming_launch_intent(
        &action,
        &data_uri,
        &extra_text,
        &extra_watched_alias_id,
        extra_quick_create,
    );
    IncomingIntentRouteRecord {
        watched_alias_id: r.watched_alias_id,
        trackers_report_url: r.trackers_report_url,
        quick_create_alias: r.quick_create_alias,
    }
}

#[uniffi::export]
pub fn uniffi_extract_reverse_send_target_email(
    action: String,
    scheme_specific_part: String,
    process_text: String,
) -> String {
    deep_links::extract_reverse_send_target_email(&action, &scheme_specific_part, &process_text)
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct SearchIndexAliasDocRecord {
    pub id: String,
    pub email: String,
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct AliasShortcutSpecRecord {
    pub shortcut_id: String,
    pub alias_id: String,
    pub short_label: String,
    pub long_label: String,
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct AliasSearchProjectionRecord {
    pub documents: Vec<SearchIndexAliasDocRecord>,
    pub shortcuts: Vec<AliasShortcutSpecRecord>,
}

#[uniffi::export]
pub fn uniffi_project_alias_search_index(
    aliases: Vec<AliasDetailRecord>,
    max_shortcuts: u32,
) -> AliasSearchProjectionRecord {
    let dom: Vec<models::Alias> = aliases.into_iter().map(alias_record_to_domain).collect();
    let p = deep_links::project_alias_search_index(&dom, max_shortcuts);
    AliasSearchProjectionRecord {
        documents: p
            .documents
            .into_iter()
            .map(|d| SearchIndexAliasDocRecord {
                id: d.id,
                email: d.email,
            })
            .collect(),
        shortcuts: p
            .shortcuts
            .into_iter()
            .map(|s| AliasShortcutSpecRecord {
                shortcut_id: s.shortcut_id,
                alias_id: s.alias_id,
                short_label: s.short_label,
                long_label: s.long_label,
            })
            .collect(),
    }
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct WatchedAliasUpdateRecord {
    pub updated: bool,
    pub watched_ids_json: String,
    pub previous_aliases_json: Option<String>,
}

#[uniffi::export]
pub fn uniffi_parse_watched_alias_ids_json(raw_json: String) -> Vec<String> {
    alias_watch::parse_watched_alias_ids_json(&raw_json)
}

#[uniffi::export]
pub fn uniffi_update_watched_alias_state(
    current_ids_json: String,
    previous_aliases_json: String,
    alias_id: String,
    watched: bool,
) -> WatchedAliasUpdateRecord {
    let u = alias_watch::update_watched_alias_state(
        &current_ids_json,
        &previous_aliases_json,
        &alias_id,
        watched,
    );
    WatchedAliasUpdateRecord {
        updated: u.updated,
        watched_ids_json: u.watched_ids_json,
        previous_aliases_json: u.previous_aliases_json,
    }
}

#[uniffi::export]
pub fn uniffi_resolve_auth_base_url(use_custom_server: bool, raw_url: String) -> String {
    validators::resolve_auth_base_url(use_custom_server, &raw_url)
}

#[uniffi::export]
pub fn uniffi_extract_digits_clamped(raw: String, max_len: u32) -> String {
    validators::extract_digits_clamped(&raw, max_len)
}

#[uniffi::export]
pub fn uniffi_is_valid_six_digit_otp(raw: String) -> bool {
    validators::is_valid_six_digit_otp(&raw)
}

#[uniffi::export]
pub fn uniffi_is_valid_email_input(raw: String) -> bool {
    validators::is_valid_email_input(&raw)
}

#[uniffi::export]
pub fn uniffi_can_submit_password_change(old_password: String, new_password: String) -> bool {
    validators::can_submit_password_change(&old_password, &new_password)
}

#[uniffi::export]
pub fn uniffi_can_submit_password_reset(
    step: i32,
    email: String,
    token: String,
    new_password: String,
) -> bool {
    validators::can_submit_password_reset(step, &email, &token, &new_password)
}

#[uniffi::export]
pub fn uniffi_can_submit_account_deletion(
    expected_otp: String,
    has_password: bool,
    current_password: String,
    confirm_code: String,
) -> bool {
    validators::can_submit_account_deletion(
        &expected_otp,
        has_password,
        &current_password,
        &confirm_code,
    )
}

#[uniffi::export]
pub fn uniffi_can_submit_backup_password(password: String, is_restore: bool) -> bool {
    validators::can_submit_backup_password(&password, is_restore)
}

#[uniffi::export]
pub fn uniffi_can_submit_custom_domain(raw: String) -> bool {
    validators::can_submit_custom_domain(&raw)
}

// ── 8. Data-Driven Settings, Command Hub & Manage Alias Schemas ──

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct ActionRowSchemaRecord {
    pub action_key: String,
    pub title: String,
    pub description: String,
    pub start_icon_key: String,
    pub end_icon_key: Option<String>,
    pub icon_tone: String,
    pub accent_tone: Option<String>,
    pub trailing_badge: Option<String>,
    pub is_switch: bool,
    pub switch_checked: bool,
    pub enabled: bool,
}

impl From<ui_schemas::ActionRowSchema> for ActionRowSchemaRecord {
    fn from(r: ui_schemas::ActionRowSchema) -> Self {
        Self {
            action_key: r.action_key,
            title: r.title,
            description: r.description,
            start_icon_key: r.start_icon_key,
            end_icon_key: r.end_icon_key,
            icon_tone: r.icon_tone,
            accent_tone: r.accent_tone,
            trailing_badge: r.trailing_badge,
            is_switch: r.is_switch,
            switch_checked: r.switch_checked,
            enabled: r.enabled,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct SettingsSectionSchemaRecord {
    pub key: String,
    pub title: String,
    pub action_text: Option<String>,
    pub lite_banner: Option<String>,
    pub rows: Vec<ActionRowSchemaRecord>,
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct SettingsScreenSchemaRecord {
    pub appearance_switches: Vec<ActionRowSchemaRecord>,
    pub sections: Vec<SettingsSectionSchemaRecord>,
    pub sign_out_row: ActionRowSchemaRecord,
    pub footer_line: String,
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct CommandHubSchemaRecord {
    pub subtitle: String,
    pub account_title: String,
    pub account_subtitle: String,
    pub rows: Vec<ActionRowSchemaRecord>,
    pub footer_line: String,
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct ManageAliasSheetSchemaRecord {
    pub status_pill_text: Option<String>,
    pub status_pill_tone: String,
    pub control_rows: Vec<ActionRowSchemaRecord>,
    pub metadata_rows: Vec<ActionRowSchemaRecord>,
    pub danger_rows: Vec<ActionRowSchemaRecord>,
}

fn defaults_record_to_domain(d: AccountDefaultsRecord) -> entities::AccountDefaults {
    entities::AccountDefaults {
        default_domain: d.default_domain,
        default_recipient: d.default_recipient,
        default_format: d.default_format,
        default_from_name: d.default_from_name,
        available_domains: d.available_domains,
        available_recipients: d.available_recipients,
        block_trackers: d.block_trackers,
        remove_header: d.remove_header,
        log_issues: d.log_issues,
        unsubscribe_behaviour: d.unsubscribe_behaviour,
    }
}

fn theme_record_to_domain(t: ThemePreferencesRecord) -> entities::ThemePreferences {
    entities::ThemePreferences {
        dark_mode_mode: t.dark_mode_mode,
        dynamic_color_enabled: t.dynamic_color_enabled,
        amoled_dark_enabled: t.amoled_dark_enabled,
        accent_palette_key: t.accent_palette_key,
        alias_note_color_key: t.alias_note_color_key,
        start_tab_key: t.start_tab_key,
        app_icon_key: t.app_icon_key,
        expressive_motion_enabled: t.expressive_motion_enabled,
        reduced_motion_enabled: t.reduced_motion_enabled,
    }
}

fn account_record_to_domain(a: UserAccountRecord) -> entities::UserAccount {
    entities::UserAccount {
        id: a.id,
        created_at: a.created_at,
        email: a.email,
        is_active: a.is_active,
        totp_enabled: a.totp_enabled,
        has_password: a.has_password,
        sub_status: a.sub_status,
        sub_active_until: a.sub_active_until,
        sub_tier: a.sub_tier,
        totp_setup_secret: a.totp_setup_secret,
        totp_setup_uri: a.totp_setup_uri,
        totp_backup_codes: a.totp_backup_codes,
        newly_created_access_key_token: a.newly_created_access_key_token,
        delete_account_otp: a.delete_account_otp,
    }
}

#[allow(clippy::too_many_arguments)]
#[uniffi::export]
pub fn uniffi_present_settings_schema(
    defaults: AccountDefaultsRecord,
    theme: ThemePreferencesRecord,
    is_web_session: bool,
    supports_dynamic_color: bool,
    biometric_enabled: bool,
    alias_search_enabled: bool,
    base_url: String,
) -> SettingsScreenSchemaRecord {
    let s = ui_schemas::present_settings_schema(
        &defaults_record_to_domain(defaults),
        &theme_record_to_domain(theme),
        is_web_session,
        supports_dynamic_color,
        biometric_enabled,
        alias_search_enabled,
        &base_url,
    );
    SettingsScreenSchemaRecord {
        appearance_switches: s.appearance_switches.into_iter().map(Into::into).collect(),
        sections: s
            .sections
            .into_iter()
            .map(|sec| SettingsSectionSchemaRecord {
                key: sec.key,
                title: sec.title,
                action_text: sec.action_text,
                lite_banner: sec.lite_banner,
                rows: sec.rows.into_iter().map(Into::into).collect(),
            })
            .collect(),
        sign_out_row: s.sign_out_row.into(),
        footer_line: s.footer_line,
    }
}

#[uniffi::export]
pub fn uniffi_present_command_hub(
    base_url: String,
    version_name: String,
    is_web_session: bool,
    defaults: AccountDefaultsRecord,
    account: UserAccountRecord,
    alias_count: u32,
) -> CommandHubSchemaRecord {
    let h = ui_schemas::present_command_hub(
        &base_url,
        &version_name,
        is_web_session,
        &defaults_record_to_domain(defaults),
        &account_record_to_domain(account),
        alias_count,
    );
    CommandHubSchemaRecord {
        subtitle: h.subtitle,
        account_title: h.account_title,
        account_subtitle: h.account_subtitle,
        rows: h.rows.into_iter().map(Into::into).collect(),
        footer_line: h.footer_line,
    }
}

#[uniffi::export]
pub fn uniffi_present_manage_alias_sheet(
    alias: AliasDetailRecord,
    is_web_session: bool,
    watched: bool,
) -> ManageAliasSheetSchemaRecord {
    let m = ui_schemas::present_manage_alias_sheet(
        &alias_record_to_domain(alias),
        is_web_session,
        watched,
    );
    ManageAliasSheetSchemaRecord {
        status_pill_text: m.status_pill_text,
        status_pill_tone: m.status_pill_tone,
        control_rows: m.control_rows.into_iter().map(Into::into).collect(),
        metadata_rows: m.metadata_rows.into_iter().map(Into::into).collect(),
        danger_rows: m.danger_rows.into_iter().map(Into::into).collect(),
    }
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct StatusPillSchemaRecord {
    pub label: String,
    pub tone: String,
}

impl From<ui_schemas::StatusPillSchema> for StatusPillSchemaRecord {
    fn from(p: ui_schemas::StatusPillSchema) -> Self {
        Self {
            label: p.label,
            tone: p.tone,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct CredentialCardSchemaRecord {
    pub id: String,
    pub title: String,
    pub id_line: String,
    pub meta_line: String,
    pub delete_prompt: String,
}

impl From<ui_schemas::CredentialCardSchema> for CredentialCardSchemaRecord {
    fn from(c: ui_schemas::CredentialCardSchema) -> Self {
        Self {
            id: c.id,
            title: c.title,
            id_line: c.id_line,
            meta_line: c.meta_line,
            delete_prompt: c.delete_prompt,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct AccountSheetSchemaRecord {
    pub subtitle: String,
    pub sub_badge: String,
    pub sub_valid_until_line: Option<String>,
    pub primary_email_line: Option<String>,
    pub account_id_line: Option<String>,
    pub credentials_rows: Vec<ActionRowSchemaRecord>,
    pub totp_status_label: String,
    pub totp_action_label: String,
    pub totp_tone: String,
    pub passkey_cards: Vec<CredentialCardSchemaRecord>,
    pub access_key_cards: Vec<CredentialCardSchemaRecord>,
    pub csv_rows: Vec<ActionRowSchemaRecord>,
    pub danger_row: ActionRowSchemaRecord,
}

#[uniffi::export]
pub fn uniffi_present_account_sheet_schema(
    account: UserAccountRecord,
    access_keys: Vec<AccessKeyRecord>,
    passkeys: Vec<PasskeyRecord>,
    alias_count: u32,
) -> AccountSheetSchemaRecord {
    let dom_keys: Vec<entities::AccessKey> = access_keys
        .into_iter()
        .map(|k| entities::AccessKey {
            id: k.id,
            created_at: k.created_at,
            expires_at: k.expires_at,
            name: k.name,
        })
        .collect();
    let dom_pks: Vec<entities::PasskeyCredential> = passkeys
        .into_iter()
        .map(|p| entities::PasskeyCredential {
            id: p.id,
            created_at: p.created_at,
        })
        .collect();
    let s = ui_schemas::present_account_sheet_schema(
        &account_record_to_domain(account),
        &dom_keys,
        &dom_pks,
        alias_count,
    );
    AccountSheetSchemaRecord {
        subtitle: s.subtitle,
        sub_badge: s.sub_badge,
        sub_valid_until_line: s.sub_valid_until_line,
        primary_email_line: s.primary_email_line,
        account_id_line: s.account_id_line,
        credentials_rows: s.credentials_rows.into_iter().map(Into::into).collect(),
        totp_status_label: s.totp_status_label,
        totp_action_label: s.totp_action_label,
        totp_tone: s.totp_tone,
        passkey_cards: s.passkey_cards.into_iter().map(Into::into).collect(),
        access_key_cards: s.access_key_cards.into_iter().map(Into::into).collect(),
        csv_rows: s.csv_rows.into_iter().map(Into::into).collect(),
        danger_row: s.danger_row.into(),
    }
}

#[uniffi::export]
pub fn uniffi_present_diagnostics_header_rows(
    log_issues_enabled: bool,
    server_health_status: String,
) -> Vec<ActionRowSchemaRecord> {
    ui_schemas::present_diagnostics_header_rows(log_issues_enabled, &server_health_status)
        .into_iter()
        .map(Into::into)
        .collect()
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct CustomDomainCardSchemaRecord {
    pub id: String,
    pub icon_tone: String,
    pub dns_pills: Vec<StatusPillSchemaRecord>,
}

#[uniffi::export]
pub fn uniffi_present_custom_domain_cards(
    domains: Vec<CustomDomainRecord>,
) -> Vec<CustomDomainCardSchemaRecord> {
    let doms: Vec<models::CustomDomain> = domains
        .into_iter()
        .map(|d| models::CustomDomain {
            id: d.id,
            created_at: (!d.created_at.is_empty()).then_some(d.created_at),
            name: d.name,
            description: d.description,
            recipient: d.recipient,
            from_name: d.from_name,
            enabled: d.enabled,
            catch_all: d.catch_all,
            create_alias: d.create_alias,
            owner_verified_at: (!d.owner_verified_at.is_empty()).then_some(d.owner_verified_at),
            mx_verified_at: (!d.mx_verified_at.is_empty()).then_some(d.mx_verified_at),
            send_verified_at: (!d.send_verified_at.is_empty()).then_some(d.send_verified_at),
        })
        .collect();
    ui_schemas::present_custom_domain_cards(&doms)
        .into_iter()
        .map(|c| CustomDomainCardSchemaRecord {
            id: c.id,
            icon_tone: c.icon_tone,
            dns_pills: c.dns_pills.into_iter().map(Into::into).collect(),
        })
        .collect()
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct TrackerFindingCardSchemaRecord {
    pub title: String,
    pub badge: String,
    pub tone: String,
    pub meta_line: String,
    pub technical_summary: String,
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct TrackersReportViewSchemaRecord {
    pub headline: String,
    pub summary_pills: Vec<StatusPillSchemaRecord>,
    pub items: Vec<TrackerFindingCardSchemaRecord>,
}

#[uniffi::export]
pub fn uniffi_present_trackers_report_view(
    report: TrackersReportResult,
) -> TrackersReportViewSchemaRecord {
    let findings: Vec<tracker_db::EnrichedTrackerFinding> = report
        .findings
        .into_iter()
        .map(|f| tracker_db::EnrichedTrackerFinding {
            domain: f.domain,
            element: f.element,
            element_label: f.element_label,
            reason: f.reason,
            reason_label: f.reason_label,
            vendor_name: f.vendor_name,
            category: f.category,
            severity: f.severity,
            technical_summary: f.technical_summary,
        })
        .collect();
    let v = ui_schemas::present_trackers_report_view(
        report.total,
        report.high_severity_count,
        report.pixel_beacon_count,
        report.link_redirect_count,
        &findings,
    );
    TrackersReportViewSchemaRecord {
        headline: v.headline,
        summary_pills: v.summary_pills.into_iter().map(Into::into).collect(),
        items: v
            .items
            .into_iter()
            .map(|i| TrackerFindingCardSchemaRecord {
                title: i.title,
                badge: i.badge,
                tone: i.tone,
                meta_line: i.meta_line,
                technical_summary: i.technical_summary,
            })
            .collect(),
    }
}

#[allow(clippy::too_many_arguments)]
#[uniffi::export]
pub fn uniffi_plan_tab_entry_sync(
    route: Route,
    authenticated: bool,
    is_web_session: bool,
    has_stats: bool,
    has_recipients: bool,
    has_domains: bool,
    has_rules: bool,
    has_blocklist: bool,
) -> Vec<String> {
    ui_schemas::plan_tab_entry_sync(
        route.into(),
        authenticated,
        is_web_session,
        has_stats,
        has_recipients,
        has_domains,
        has_rules,
        has_blocklist,
    )
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct SheetOpenPlanRecord {
    pub allowed: bool,
    pub blocked_toast: Option<String>,
    pub sync_actions: Vec<String>,
}

#[uniffi::export]
pub fn uniffi_plan_sheet_open(
    sheet: Sheet,
    is_web_session: bool,
    has_domains: bool,
) -> SheetOpenPlanRecord {
    let p = ui_schemas::plan_sheet_open(sheet.into(), is_web_session, has_domains);
    SheetOpenPlanRecord {
        allowed: p.allowed,
        blocked_toast: p.blocked_toast,
        sync_actions: p.sync_actions,
    }
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct StepUpPromptSchemaRecord {
    pub title: String,
    pub subtitle: String,
    pub show_passkey_cta: bool,
    pub show_password_or_divider: bool,
    pub password_button_primary: bool,
}

#[uniffi::export]
pub fn uniffi_present_step_up_prompt(
    action_kind: String,
    target_email: String,
    has_password: bool,
    has_passkeys: bool,
) -> StepUpPromptSchemaRecord {
    let s =
        ui_schemas::present_step_up_prompt(&action_kind, &target_email, has_password, has_passkeys);
    StepUpPromptSchemaRecord {
        title: s.title,
        subtitle: s.subtitle,
        show_passkey_cta: s.show_passkey_cta,
        show_password_or_divider: s.show_password_or_divider,
        password_button_primary: s.password_button_primary,
    }
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct QuickCreateCardSchemaRecord {
    pub headline: String,
    pub subtitle: String,
    pub show_created_check: bool,
}

#[uniffi::export]
pub fn uniffi_present_quick_create_card(
    can_create_alias: bool,
    is_quick_creating: bool,
    last_quick_created: Option<String>,
    default_subtitle: String,
) -> QuickCreateCardSchemaRecord {
    let q = ui_schemas::present_quick_create_card(
        can_create_alias,
        is_quick_creating,
        last_quick_created.as_deref(),
        &default_subtitle,
    );
    QuickCreateCardSchemaRecord {
        headline: q.headline,
        subtitle: q.subtitle,
        show_created_check: q.show_created_check,
    }
}

#[uniffi::export]
pub fn uniffi_present_rule_action_input_label(action_type: String) -> String {
    ui_schemas::present_rule_action_input_label(&action_type)
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct RuleSimVerdictViewRecord {
    pub tone: String,
    pub headline: String,
    pub detail_line: Option<String>,
}

#[uniffi::export]
pub fn uniffi_present_rule_sim_verdict(
    matched: bool,
    matched_conditions: u32,
    total_conditions: u32,
    effect_summaries: Vec<String>,
    action_count: u32,
) -> RuleSimVerdictViewRecord {
    let v = ui_schemas::present_rule_sim_verdict(
        matched,
        matched_conditions,
        total_conditions,
        &effect_summaries,
        action_count,
    );
    RuleSimVerdictViewRecord {
        tone: v.tone,
        headline: v.headline,
        detail_line: v.detail_line,
    }
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct AliasWatchNotificationViewRecord {
    pub title: String,
    pub body: String,
}

#[uniffi::export]
pub fn uniffi_present_alias_watch_notification(
    alias_email: String,
    new_forwards: i32,
) -> AliasWatchNotificationViewRecord {
    let n = ui_schemas::present_alias_watch_notification(&alias_email, new_forwards);
    AliasWatchNotificationViewRecord {
        title: n.title,
        body: n.body,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn uniffi_ui_exports_return_complete_catalogs_and_tokens() {
        assert_eq!(uniffi_core_fifty_one_icon_keys().len(), 51);
        assert_eq!(uniffi_icon_catalog().len(), 74);
        assert!(uniffi_icon_spec("NytheMark".into()).is_some());

        let dark = uniffi_resolve_theme_tokens(true, false, "monochrome".into());
        assert_eq!(dark.colors.surface, 0xFF0D0E11);
        let amoled = uniffi_resolve_theme_tokens(true, true, "cobalt".into());
        assert_eq!(amoled.colors.surface, 0xFF000000);
        assert!(uniffi_wcag_contrast_ratio(dark.colors.on_surface, dark.colors.surface) >= 4.5);

        assert_eq!(uniffi_app_icon_palette_catalog().len(), 5);
        assert_eq!(uniffi_typography_scale().len(), 17);
        assert_eq!(uniffi_brand_emblem_geometry().viewport_size, 108.0);
        assert_eq!(uniffi_splash_choreography().emblem_size_dp, 116.0);
        assert_eq!(uniffi_access_key_expiry_options().len(), 5);
        assert_eq!(uniffi_alias_sort_options().len(), 7);
        assert_eq!(uniffi_alias_filter_dialog_options().len(), 8);
        assert_eq!(uniffi_pause_duration_units().len(), 3);
        assert_eq!(uniffi_dark_mode_options().len(), 3);
        assert_eq!(uniffi_default_alias_format_options().len(), 3);
        assert_eq!(
            uniffi_totp_otpauth_uri("".into(), "u@e.co".into(), "JBSWY3DP".into()),
            "otpauth://totp/Nythe:u%40e.co?secret=JBSWY3DP&issuer=Nythe"
        );
    }
}
