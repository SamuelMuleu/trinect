//! The brand at the top of the sidebar (`.brand` of the mockup, from
//! docs/marca): the symbol of three bars and the "shellview" logotype,
//! drawn at their 16 point size.

use eframe::egui::{Color32, CornerRadius, Painter, Pos2, Rect, Shape, Stroke, pos2, vec2};

use crate::icons;

pub const HEIGHT: f32 = 16.0;
/// From the left of the symbol to the left of the logotype.
pub const WORD_OFFSET: f32 = 20.0;
const WORD_WIDTH: f32 = 77.0;
const STROKE: f32 = 2.0;

/// The center lines of "v" and "w", filled shapes in the source; cut at
/// the top and bottom of the x height they give the same letters.
const SLANTED: [&[[f32; 2]]; 2] = [
    &[[40.1, 6.0], [43.0, 16.0], [45.9, 6.0]],
    &[[66.05, 6.0], [68.6, 16.0], [71.0, 6.0], [73.4, 16.0], [75.95, 6.0]],
];
/// Slope of the slanted strokes, to give them the horizontal width of the source.
const SLANTED_STROKE: f32 = 2.05;

/// The symbol: bars 2, 6 and 4 wide, 2 apart.
pub fn mark(painter: &Painter, origin: Pos2, color: Color32) {
    for (x, width) in [(0.0, 2.0), (4.0, 6.0), (12.0, 4.0)] {
        let bar = Rect::from_min_size(origin + vec2(x, 0.0), vec2(width, HEIGHT));
        painter.rect_filled(bar, CornerRadius::ZERO, color);
    }
}

/// The logotype, 77 wide.
pub fn word(painter: &Painter, origin: Pos2, color: Color32) {
    let stroke = Stroke::new(STROKE, color);
    let place = |points: Vec<Pos2>| points.into_iter().map(|p| origin + p.to_vec2()).collect::<Vec<_>>();
    for points in icons::wordmark_lines() {
        painter.add(Shape::line(place(points), stroke));
    }
    let dot = Rect::from_min_size(origin + vec2(49.0, 1.0), vec2(2.0, 2.0));
    painter.rect_filled(dot, CornerRadius::ZERO, color);
    let x_height = Rect::from_min_max(origin + vec2(0.0, 6.0), origin + vec2(WORD_WIDTH, HEIGHT));
    let clipped = painter.with_clip_rect(x_height.intersect(painter.clip_rect()));
    for line in SLANTED {
        let points = line.iter().map(|&[x, y]| pos2(x, y)).collect();
        // Past the cut, so the joins and the ends are flat as in the source.
        let points = extend_ends(points);
        clipped.add(Shape::line(place(points), Stroke::new(SLANTED_STROKE, color)));
    }
}

/// Makes the first and last segments a little longer.
fn extend_ends(mut points: Vec<Pos2>) -> Vec<Pos2> {
    let count = points.len();
    if count >= 2 {
        let first = points[0] + (points[0] - points[1]).normalized() * 2.0;
        let last = points[count - 1] + (points[count - 1] - points[count - 2]).normalized() * 2.0;
        points[0] = first;
        points[count - 1] = last;
    }
    points
}
