//! Design tokens: spacing, sizes, corner radii, type sizes and the colors
//! that do not change with the theme. The theme colors live in `theme`;
//! no other module writes a visual number of its own.

use eframe::egui::{self, Color32, CornerRadius, FontFamily, FontId, Margin, TextStyle, vec2};

/// Gaps between blocks, smallest to largest.
pub const SPACE_XS: f32 = 4.0;
pub const SPACE_S: f32 = 6.0;
pub const SPACE_M: f32 = 8.0;
pub const SPACE_L: f32 = 10.0;
pub const SPACE_XL: f32 = 12.0;
/// Above a section title.
pub const SPACE_SECTION: f32 = 14.0;
/// Above a message that fills an empty list.
pub const SPACE_EMPTY: f32 = 40.0;

/// Column and row gaps of label/field grids.
pub const GRID_FORM: [f32; 2] = [SPACE_L, SPACE_M];
pub const GRID_COMPACT: [f32; 2] = [SPACE_M, SPACE_M];
pub const GRID_SETTINGS: [f32; 2] = [16.0, SPACE_L];
pub const GRID_TABLE: [f32; 2] = [16.0, SPACE_S];

pub const RADIUS_S: u8 = 2;
pub const RADIUS_M: u8 = 4;
pub const RADIUS_L: u8 = 6;

pub const STROKE_THIN: f32 = 1.0;
pub const STROKE_FOCUS: f32 = 2.0;

/// Type sizes in points.
pub const TEXT_SMALL: f32 = 11.0;
pub const TEXT_CAPTION: f32 = 12.0;
pub const TEXT_BODY: f32 = 13.0;
pub const TEXT_EMPHASIS: f32 = 14.0;
pub const TEXT_TITLE: f32 = 15.0;
pub const TEXT_SECTION: f32 = 16.0;
pub const TEXT_HEADING: f32 = 18.0;
pub const TEXT_OVERLAY: f32 = 20.0;

/// Widths of text fields.
pub const FIELD_TINY: f32 = 60.0;
pub const FIELD_PORT: f32 = 70.0;
pub const FIELD_S: f32 = 200.0;
pub const FIELD_M: f32 = 220.0;
pub const FIELD_L: f32 = 250.0;
pub const FIELD_SEARCH: f32 = 320.0;
pub const FIELD_PATH: f32 = 420.0;
pub const COMBO_WIDTH: f32 = 200.0;
pub const COMBO_WIDE: f32 = 260.0;

/// Dialog widths.
pub const DIALOG_S: f32 = 380.0;
pub const DIALOG_M: f32 = 420.0;
pub const DIALOG_L: f32 = 460.0;
pub const DIALOG_XL: f32 = 480.0;

/// Rows and trees.
pub const TREE_INDENT: f32 = 14.0;
pub const TREE_ROW_HEIGHT: f32 = 18.0;
pub const CATALOG_ROW_HEIGHT: f32 = 52.0;
pub const BADGE_PADDING: egui::Vec2 = vec2(6.0, 3.0);
pub const SEARCH_BAR_HEIGHT: f32 = 30.0;

/// Thumbnail grid.
pub const TILE_MIN_WIDTH: f32 = 260.0;
pub const TILE_GAP: f32 = SPACE_L;
pub const TILE_LABEL_HEIGHT: f32 = 22.0;

/// Panels and session columns.
pub const SETTINGS_WIDTH: f32 = 760.0;
pub const SETTINGS_WINDOW_HEIGHT: f32 = 560.0;
pub const FOLDERS_PANEL: f32 = 220.0;
pub const TRANSFERS_PANEL: f32 = 190.0;
pub const COLUMN_SIDE: f32 = 330.0;
pub const COLUMN_TERMINAL: f32 = 420.0;
pub const COLUMN_MINIMIZED: f32 = 34.0;
pub const COLUMN_HEADER_MARGIN: Margin = Margin::symmetric(6, 2);

/// Text and veil drawn over a remote screen or a thumbnail, whatever the
/// theme.
pub const OVERLAY_TEXT: Color32 = Color32::WHITE;
pub const OVERLAY_SCRIM: Color32 = Color32::from_black_alpha(150);
pub const OVERLAY_SCRIM_STRONG: Color32 = Color32::from_black_alpha(200);

pub fn proportional(size: f32) -> FontId {
    FontId::proportional(size)
}

pub fn monospace(size: f32) -> FontId {
    FontId::monospace(size)
}

/// Widget spacing and text styles for every theme; egui's own values
/// unless a token says otherwise.
pub fn apply(ctx: &egui::Context) {
    ctx.all_styles_mut(|style| {
        style.spacing.item_spacing = vec2(SPACE_M, 3.0);
        style.spacing.button_padding = vec2(SPACE_M, 2.0);
        style.spacing.window_margin = Margin::same(SPACE_S as i8);
        style.spacing.menu_margin = Margin::same(SPACE_S as i8);
        style.text_styles = [
            (TextStyle::Small, FontId::new(9.0, FontFamily::Proportional)),
            (TextStyle::Body, FontId::new(TEXT_BODY, FontFamily::Proportional)),
            (TextStyle::Button, FontId::new(TEXT_BODY, FontFamily::Proportional)),
            (TextStyle::Heading, FontId::new(TEXT_HEADING, FontFamily::Proportional)),
            (TextStyle::Monospace, FontId::new(TEXT_BODY, FontFamily::Monospace)),
        ]
        .into();
    });
}

/// Corner radii of widgets, windows and menus.
pub fn round(visuals: &mut egui::Visuals) {
    visuals.window_corner_radius = CornerRadius::same(RADIUS_L);
    visuals.menu_corner_radius = CornerRadius::same(RADIUS_L);
    visuals.widgets.noninteractive.corner_radius = CornerRadius::same(RADIUS_M);
    for widget in [
        &mut visuals.widgets.inactive,
        &mut visuals.widgets.hovered,
        &mut visuals.widgets.active,
        &mut visuals.widgets.open,
    ] {
        widget.corner_radius = CornerRadius::same(RADIUS_L);
    }
}
