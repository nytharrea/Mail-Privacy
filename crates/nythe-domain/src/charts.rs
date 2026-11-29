//! Normalized chart geometry, cubic Bézier spline generation, paired bar layout,
//! and pointer hit-testing owned by Rust.
//!
//! All coordinates are normalized to `[0.0, 1.0]` inside the plot area (`y = 0.0` at top,
//! `y = 1.0` at baseline) so any renderer can map them cleanly onto pixel dimensions.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChartSeriesSample {
    pub forwards: i64,
    pub blocks: i64,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct ChartNormPoint {
    pub x: f32,
    pub y: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct ChartBezierSegment {
    pub c1x: f32,
    pub c1y: f32,
    pub c2x: f32,
    pub c2y: f32,
    pub x: f32,
    pub y: f32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ChartBarSlot {
    pub day_index: u32,
    pub slot_left_norm: f32,
    pub slot_width_norm: f32,
    pub center_x_norm: f32,
    pub fwd_height_norm: f32,
    pub blk_height_norm: f32,
    pub fwd_positive: bool,
    pub blk_positive: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RelayChartLayout {
    pub max_value: i64,
    pub point_count: u32,
    pub fwd_points: Vec<ChartNormPoint>,
    pub fwd_segments: Vec<ChartBezierSegment>,
    pub blk_points: Vec<ChartNormPoint>,
    pub blk_segments: Vec<ChartBezierSegment>,
    pub bar_slots: Vec<ChartBarSlot>,
}

fn build_series_points(
    points: &[ChartSeriesSample],
    max_val: f32,
    extract: fn(&ChartSeriesSample) -> i64,
) -> (Vec<ChartNormPoint>, Vec<ChartBezierSegment>) {
    let count = points.len();
    let coords: Vec<ChartNormPoint> = points
        .iter()
        .enumerate()
        .map(|(idx, pt)| {
            let x = if count <= 1 {
                0.5
            } else {
                (idx as f32) / ((count - 1) as f32)
            };
            let ratio = ((extract(pt).max(0) as f32) / max_val).clamp(0.0, 1.0);
            ChartNormPoint { x, y: 1.0 - ratio }
        })
        .collect();

    let mut segments = Vec::with_capacity(coords.len().saturating_sub(1));
    for pair in coords.windows(2) {
        let p0 = pair[0];
        let p1 = pair[1];
        let cx = (p0.x + p1.x) * 0.5;
        segments.push(ChartBezierSegment {
            c1x: cx,
            c1y: p0.y,
            c2x: cx,
            c2y: p1.y,
            x: p1.x,
            y: p1.y,
        });
    }
    (coords, segments)
}

/// Computes normalized curve control points and paired bar slot geometry for the 7-day chart.
pub fn compute_relay_chart_layout(points: &[ChartSeriesSample]) -> RelayChartLayout {
    if points.is_empty() {
        return RelayChartLayout {
            max_value: 1,
            point_count: 0,
            fwd_points: Vec::new(),
            fwd_segments: Vec::new(),
            blk_points: Vec::new(),
            blk_segments: Vec::new(),
            bar_slots: Vec::new(),
        };
    }

    let max_value = points
        .iter()
        .map(|p| p.forwards.max(p.blocks).max(1))
        .max()
        .unwrap_or(1)
        .max(1);
    let max_f = max_value as f32;

    let (fwd_points, fwd_segments) = build_series_points(points, max_f, |p| p.forwards);
    let (blk_points, blk_segments) = build_series_points(points, max_f, |p| p.blocks);

    let count = points.len();
    let slot_w = 1.0 / (count as f32);
    let bar_slots = points
        .iter()
        .enumerate()
        .map(|(idx, pt)| {
            let left = slot_w * (idx as f32);
            ChartBarSlot {
                day_index: idx as u32,
                slot_left_norm: left,
                slot_width_norm: slot_w,
                center_x_norm: left + slot_w * 0.5,
                fwd_height_norm: ((pt.forwards.max(0) as f32) / max_f).clamp(0.0, 1.0),
                blk_height_norm: ((pt.blocks.max(0) as f32) / max_f).clamp(0.0, 1.0),
                fwd_positive: pt.forwards > 0,
                blk_positive: pt.blocks > 0,
            }
        })
        .collect();

    RelayChartLayout {
        max_value,
        point_count: count as u32,
        fwd_points,
        fwd_segments,
        blk_points,
        blk_segments,
        bar_slots,
    }
}

/// Maps a horizontal pointer coordinate inside a chart container to a clamped day index.
pub fn resolve_chart_hit_index(touch_x: f32, width: f32, point_count: u32) -> Option<u32> {
    if point_count == 0 || width <= 0.0 || !touch_x.is_finite() || !width.is_finite() {
        return None;
    }
    let slot_w = width / (point_count as f32);
    let raw = (touch_x / slot_w).floor() as i64;
    Some(raw.clamp(0, (point_count - 1) as i64) as u32)
}

/// Formats the compact center badge of the alias activity ring (`"999+"` cap).
pub fn format_activity_ring_total(total: i32) -> String {
    if total > 999 {
        "999+".to_string()
    } else {
        total.max(0).to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pt(fwd: i64, blk: i64) -> ChartSeriesSample {
        ChartSeriesSample {
            forwards: fwd,
            blocks: blk,
        }
    }

    #[test]
    fn computes_normalized_bezier_and_bar_slots() {
        let pts = vec![pt(10, 0), pt(20, 5), pt(0, 10)];
        let layout = compute_relay_chart_layout(&pts);
        assert_eq!(layout.max_value, 20);
        assert_eq!(layout.point_count, 3);
        assert_eq!(layout.fwd_points.len(), 3);
        assert_eq!(layout.fwd_segments.len(), 2);
        assert!((layout.fwd_points[1].y - 0.0).abs() < 0.001);
        assert!((layout.fwd_points[2].y - 1.0).abs() < 0.001);
        assert!((layout.blk_points[2].y - 0.5).abs() < 0.001);
        assert!((layout.bar_slots[1].fwd_height_norm - 1.0).abs() < 0.001);
        assert!((layout.bar_slots[1].blk_height_norm - 0.25).abs() < 0.001);
    }

    #[test]
    fn empty_and_single_point_layouts_are_safe() {
        let empty = compute_relay_chart_layout(&[]);
        assert_eq!(empty.point_count, 0);
        assert_eq!(empty.max_value, 1);

        let single = compute_relay_chart_layout(&[pt(4, 2)]);
        assert_eq!(single.fwd_points.len(), 1);
        assert!((single.fwd_points[0].x - 0.5).abs() < 0.001);
        assert!(single.fwd_segments.is_empty());
    }

    #[test]
    fn hit_testing_and_ring_total_clamp_cleanly() {
        assert_eq!(resolve_chart_hit_index(-10.0, 700.0, 7), Some(0));
        assert_eq!(resolve_chart_hit_index(350.0, 700.0, 7), Some(3));
        assert_eq!(resolve_chart_hit_index(999.0, 700.0, 7), Some(6));
        assert_eq!(resolve_chart_hit_index(10.0, 0.0, 7), None);
        assert_eq!(resolve_chart_hit_index(10.0, 100.0, 0), None);
        assert_eq!(format_activity_ring_total(1050), "999+");
        assert_eq!(format_activity_ring_total(42), "42");
    }
}
