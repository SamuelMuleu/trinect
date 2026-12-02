//! Design tokens: spacing, sizes, corner radii, type sizes and the colors
//! that do not change with the theme. The theme colors live in `theme`;
//! no other module writes a visual number of its own.

use eframe::egui::{self, Color32, CornerRadius, FontFamily, FontId, Margin, TextStyle, vec2};

/// Gaps on the grid of 4, smallest to largest.
pub const SPACE_1: f32 = 4.0;
pub const SPACE_2: f32 = 8.0;
pub const SPACE_3: f32 = 12.0;
pub const SPACE_4: f32 = 16.0;
pub const SPACE_6: f32 = 24.0;
/// Above a message that fills an empty list.
pub const SPACE_EMPTY: f32 = 64.0;

/// Column and row gaps of label/field grids.
pub const GRID_COMPACT: [f32; 2] = [SPACE_2, SPACE_2];
pub const GRID_SETTINGS: [f32; 2] = [SPACE_4, SPACE_3];

/// Group color swatch.
pub const RADIUS_S: u8 = 2;
/// Button, field, tile, menu item, notice.
pub const RADIUS_M: u8 = 4;
/// Window and menu.
pub const RADIUS_L: u8 = 6;

pub const STROKE_THIN: f32 = 1.0;
/// Focus ring and selected tile.
pub const STROKE_FOCUS: f32 = 2.0;
/// Focus ring of the high contrast theme.
pub const STROKE_FOCUS_STRONG: f32 = 3.0;
/// Width of an icon stroke in its 24 point box.
pub const ICON_STROKE: f32 = 1.5;
pub const ICON_SIZE: f32 = 16.0;
/// Icon inside a tab and a notice.
pub const ICON_SIZE_SMALL: f32 = 14.0;

/// Support text, table headers, status bar and monospace.
pub const TEXT_CAPTION: f32 = 12.0;
pub const TEXT_BODY: f32 = 13.0;
/// Session name and window title.
pub const TEXT_EMPHASIS: f32 = 14.0;
/// Screen title.
pub const TEXT_SECTION: f32 = 16.0;
pub const TEXT_MONO: f32 = TEXT_CAPTION;

/// Label column of a `.form` grid.
pub const FORM_LABEL: f32 = 136.0;
/// Side of a check box.
pub const CHECK_SIZE: f32 = 16.0;

/// Height of buttons and fields.
pub const CONTROL_HEIGHT: f32 = 28.0;
/// Buttons in the bars of a column.
pub const CONTROL_HEIGHT_SMALL: f32 = 24.0;
/// Row of a list and of the sidebar.
pub const ROW_HEIGHT: f32 = 28.0;
pub const BUTTON_PADDING: f32 = 10.0;
/// Between the icon and the label of a button.
pub const BUTTON_GAP: f32 = 6.0;
/// Gap between a widget and its focus ring.
pub const FOCUS_OFFSET: f32 = 1.0;
pub const FOCUS_OFFSET_STRONG: f32 = 2.0;

/// Widths of text fields.
pub const FIELD_TINY: f32 = 60.0;
pub const FIELD_PORT: f32 = 70.0;
pub const FIELD_S: f32 = 200.0;
pub const FIELD_L: f32 = 250.0;

/// Dialog widths; the settings window is `SETTINGS_WIDTH`.
pub const DIALOG_S: f32 = 420.0;
pub const DIALOG_M: f32 = 480.0;
pub const DIALOG_L: f32 = 760.0;

/// Rows and trees.
pub const TREE_INDENT: f32 = 14.0;
pub const TREE_ROW_HEIGHT: f32 = 24.0;
pub const SEARCH_BAR_HEIGHT: f32 = 30.0;

/// Tab bar of the sessions.
pub const TAB_BAR_HEIGHT: f32 = 36.0;
pub const TAB_MAX_WIDTH: f32 = 240.0;
/// The `Ctrl+number` badge, at least this wide and tall.
pub const TAB_NUMBER: f32 = 16.0;
/// Close button of a tab and the icon in it.
pub const TAB_CLOSE: f32 = 24.0;
pub const TAB_CLOSE_ICON: f32 = 12.0;
/// The connection state dot.
pub const STATE_DOT: f32 = 8.0;

/// Status bar, its notice and the buttons in it.
pub const STATUS_BAR_HEIGHT: f32 = 24.0;
pub const NOTICE_HEIGHT: f32 = 23.0;
pub const STATUS_BUTTON_HEIGHT: f32 = 20.0;
/// Gap between the icon and the text of a notice.
pub const NOTICE_GAP: f32 = 6.0;

/// Catalog grid.
pub const TILE_MIN_WIDTH: f32 = 208.0;
pub const TILE_GAP: f32 = SPACE_3;

/// `.dialog.wide`: the settings, the connection editor and the theme
/// editor, border included.
pub const DIALOG_WIDE: egui::Vec2 = egui::vec2(760.0, 540.0);
/// Height of a dialog's title row, `.dh`.
pub const DIALOG_HEADER: f32 = 44.0;
/// Height of a dialog's button row, `.df`.
pub const DIALOG_FOOTER: f32 = 48.0;
/// The left column of the settings window and of the connection editor.
pub const SETTINGS_NAV_WIDTH: f32 = 176.0;
/// Token list of the theme editor.
pub const THEME_EDITOR_LIST: f32 = 340.0;
/// Height of the theme preview in the Appearance grid.
pub const THEME_PREVIEW: f32 = 56.0;
pub const FOLDERS_PANEL: f32 = 232.0;
pub const TRANSFERS_PANEL: f32 = 190.0;
pub const COLUMN_SIDE: f32 = 280.0;
pub const COLUMN_TERMINAL: f32 = 420.0;
pub const COLUMN_MINIMIZED: f32 = 28.0;
/// Narrowest window.
pub const WINDOW_MIN_WIDTH: f32 = 720.0;
/// Header of a session: state, name, address, columns and the way out.
pub const SESSION_HEAD_HEIGHT: f32 = 40.0;
/// One bar per session column: title, tools, minimize.
pub const COLUMN_BAR_HEIGHT: f32 = 32.0;

/// Text and veil drawn over a remote screen or a thumbnail, whatever the
/// theme.
pub const OVERLAY_TEXT: Color32 = Color32::WHITE;
pub const OVERLAY_SCRIM: Color32 = Color32::from_black_alpha(150);
pub const OVERLAY_SCRIM_STRONG: Color32 = Color32::from_black_alpha(200);

pub fn proportional(size: f32) -> FontId {
    FontId::proportional(size)
}

pub fn medium() -> FontFamily {
    FontFamily::Name(crate::fonts::MEDIUM_FAMILY.into())
}

pub fn semibold() -> FontFamily {
    FontFamily::Name(crate::fonts::SEMIBOLD_FAMILY.into())
}

/// Weight 600: names, row titles, window and screen titles.
pub fn strong(size: f32) -> FontId {
    FontId::new(size, semibold())
}

pub fn monospace(size: f32) -> FontId {
    FontId::monospace(size)
}

/// Widget spacing and text styles for every theme; egui's own values
/// unless a token says otherwise.
pub fn apply(ctx: &egui::Context) {
    ctx.all_styles_mut(|style| {
        style.spacing.item_spacing = vec2(SPACE_2, SPACE_1);
        style.spacing.button_padding = vec2(BUTTON_PADDING, 5.0);
        style.spacing.interact_size.y = CONTROL_HEIGHT;
        style.spacing.window_margin = Margin::same(SPACE_4 as i8);
        style.spacing.menu_margin = Margin::same(SPACE_1 as i8);
        style.text_styles = [
            (TextStyle::Small, FontId::new(TEXT_CAPTION, FontFamily::Proportional)),
            (TextStyle::Body, FontId::new(TEXT_BODY, FontFamily::Proportional)),
            (TextStyle::Button, FontId::new(TEXT_BODY, medium())),
            (TextStyle::Heading, FontId::new(TEXT_SECTION, semibold())),
            (TextStyle::Monospace, FontId::new(TEXT_MONO, FontFamily::Monospace)),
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
        widget.corner_radius = CornerRadius::same(RADIUS_M);
    }
}
