//! The brand at the top of the sidebar (`.brand` of the mockup, from
//! docs/marca): the symbol of three bars on a tile, as the app icon, and
//! the name set in the interface font. The tile keeps the bars from
//! reading as letters of the name beside them.

use eframe::egui::{Color32, CornerRadius, FontId, Painter, Pos2, Rect, TextFormat, text::LayoutJob, vec2};

use crate::style;

/// Side of the tile.
pub const HEIGHT: f32 = 20.0;
/// From the left of the tile to the left of the name.
pub const WORD_OFFSET: f32 = HEIGHT + style::SPACE_2;
const NAME: &str = "shellview";
const NAME_SIZE: f32 = 15.0;
/// Tightens the name a little, as a logotype is set.
const NAME_TRACKING: f32 = -0.2;
/// Bars X, 3X and 2X wide of the symbol, rounded to whole points at this
/// size: left and width inside the tile, 10 tall.
const BARS: [(f32, f32); 3] = [(3.0, 2.0), (7.0, 5.0), (14.0, 3.0)];
const BAR_HEIGHT: f32 = 10.0;

/// The symbol: a tile of `ink` with the three bars cut in `ground`.
pub fn mark(painter: &Painter, origin: Pos2, ink: Color32, ground: Color32) {
    let tile = Rect::from_min_size(origin, vec2(HEIGHT, HEIGHT));
    painter.rect_filled(tile, CornerRadius::same(5), ink);
    let top = (HEIGHT - BAR_HEIGHT) / 2.0;
    for (left, width) in BARS {
        let bar = Rect::from_min_size(origin + vec2(left, top), vec2(width, BAR_HEIGHT));
        painter.rect_filled(bar, CornerRadius::ZERO, ground);
    }
}

/// The name, its left at `origin` and centered on the tile's height.
pub fn word(painter: &Painter, origin: Pos2, color: Color32) {
    let format = TextFormat {
        font_id: FontId::new(NAME_SIZE, style::semibold()),
        extra_letter_spacing: NAME_TRACKING,
        color,
        ..TextFormat::default()
    };
    let galley = painter.layout_job(LayoutJob::single_section(NAME.to_owned(), format));
    let top = origin.y + (HEIGHT - galley.size().y) / 2.0;
    painter.galley(Pos2::new(origin.x, top), galley, color);
}
