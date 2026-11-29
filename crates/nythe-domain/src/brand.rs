//! Canonical geometry & animation choreography for the Nythe Envelope-Slash brand emblem.
//!
//! All coordinates live in the 108x108 adaptive-icon viewport space matching the
//! Android adaptive launcher vector XMLs and splash mark pixel-for-pixel.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Point2D {
    pub x: f32,
    pub y: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct LineSegment {
    pub start: Point2D,
    pub end: Point2D,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BrandEmblemGeometry {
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
    pub left_fold: LineSegment,
    pub right_fold: LineSegment,
    pub upper_flap: Vec<Point2D>,
    pub ul_corner_start: Point2D,
    pub ul_corner_pre_arc: Point2D,
    pub ul_corner_arc_left: f32,
    pub ul_corner_arc_top: f32,
    pub ul_corner_arc_right: f32,
    pub ul_corner_arc_bottom: f32,
    pub ul_corner_end: Point2D,
    pub left_flap_accent: LineSegment,
    pub left_wall_knockout: Vec<Point2D>,
    pub inward_chevron: Vec<Point2D>,
    pub slash_knockout: Vec<Point2D>,
    pub slash_bar: Vec<Point2D>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SplashChoreographySpec {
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

const fn pt(x: f32, y: f32) -> Point2D {
    Point2D { x, y }
}

pub fn nythe_brand_emblem_geometry() -> BrandEmblemGeometry {
    BrandEmblemGeometry {
        viewport_size: 108.0,
        squircle_corner_radius: 26.0,
        tiled_art_scale: 0.86,
        border_dark_argb: 0x1AFFFFFF,
        border_light_argb: 0x1F0F171E,
        envelope_x: 20.65,
        envelope_y: 29.65,
        envelope_w: 66.6,
        envelope_h: 48.6,
        envelope_corner_radius: 3.8,
        envelope_stroke_width: 5.3,
        accent_stroke_width: 5.45,
        left_fold: LineSegment {
            start: pt(20.65, 78.15),
            end: pt(44.4, 54.4),
        },
        right_fold: LineSegment {
            start: pt(87.25, 78.15),
            end: pt(63.5, 54.4),
        },
        upper_flap: vec![pt(20.65, 30.65), pt(54.0, 64.0), pt(87.25, 30.65)],
        ul_corner_start: pt(20.65, 43.0),
        ul_corner_pre_arc: pt(20.65, 33.45),
        ul_corner_arc_left: 20.65,
        ul_corner_arc_top: 29.65,
        ul_corner_arc_right: 28.25,
        ul_corner_arc_bottom: 37.25,
        ul_corner_end: pt(66.0, 29.65),
        left_flap_accent: LineSegment {
            start: pt(20.65, 30.65),
            end: pt(51.5, 61.5),
        },
        left_wall_knockout: vec![
            pt(16.0, 35.4),
            pt(23.8, 43.2),
            pt(23.8, 64.8),
            pt(16.0, 72.6),
        ],
        inward_chevron: vec![
            pt(18.0, 40.3),
            pt(31.75, 54.0),
            pt(18.0, 67.7),
            pt(18.0, 60.4),
            pt(24.4, 54.0),
            pt(18.0, 47.6),
        ],
        slash_knockout: vec![
            pt(67.15, 14.5),
            pt(78.45, 14.5),
            pt(40.75, 93.5),
            pt(29.45, 93.5),
        ],
        slash_bar: vec![
            pt(69.8, 16.24),
            pt(75.8, 16.24),
            pt(38.1, 91.65),
            pt(32.1, 91.65),
        ],
    }
}

pub fn nythe_splash_choreography() -> SplashChoreographySpec {
    SplashChoreographySpec {
        reduced_hold_ms: 160,
        replay_entry_ms: 340,
        replay_gap_ms: 40,
        cold_start_hold_ms: 90,
        accent_delay_ms: 70,
        accent_duration_ms: 250,
        pulse_delay_ms: 230,
        pulse_peak_scale: 1.038,
        pulse_up_ms: 120,
        pulse_down_ms: 160,
        slash_duration_ms: 370,
        wordmark_duration_ms: 280,
        exit_hold_ms: 150,
        wordmark_offset_dp: 94.0,
        emblem_size_dp: 116.0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn brand_emblem_coordinates_fit_inside_108_viewport() {
        let g = nythe_brand_emblem_geometry();
        let all_pts = g
            .upper_flap
            .iter()
            .chain(g.left_wall_knockout.iter())
            .chain(g.inward_chevron.iter())
            .chain(g.slash_knockout.iter())
            .chain(g.slash_bar.iter());
        for p in all_pts {
            assert!((0.0..=g.viewport_size).contains(&p.x));
            assert!((0.0..=g.viewport_size).contains(&p.y));
        }
        assert!(g.slash_knockout[0].x < g.slash_bar[0].x);
        assert!(g.slash_knockout[1].x > g.slash_bar[1].x);
        assert_eq!(g.inward_chevron.len(), 6);
    }

    #[test]
    fn splash_choreography_durations_are_bounded() {
        let s = nythe_splash_choreography();
        assert!(s.pulse_peak_scale > 1.0 && s.pulse_peak_scale < 1.1);
        assert!(s.slash_duration_ms > s.accent_duration_ms);
        assert_eq!(s.emblem_size_dp, 116.0);
    }
}
