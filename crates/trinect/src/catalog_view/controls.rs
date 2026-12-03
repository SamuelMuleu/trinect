//! Buttons and menu rows of the catalog as the mockup draws them: `.btn`
//! with the 14 point icon of `svg.i.s`, the split halves of "Nova conexão"
//! and the rows of `.menu`, with icon, key cap and danger color.

use eframe::egui::{self, Align2, Color32, CornerRadius, Pos2, Rect, Sense, Stroke, StrokeKind, vec2};

use crate::components;
use crate::icons::{self, Icon};
use crate::style;
use crate::theme::{self, AppTheme};

/// Inner width of a menu: `min-width: 208px` less its 4 point margins.
pub const MENU_WIDTH: f32 = 200.0;
/// Space each side of a key cap's text: the 5 of `kbd { padding: 0 5px }` and its outline.
const KEY_PADDING: f32 = 6.0;
const KEY_HEIGHT: f32 = 16.0;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    Normal,
    Primary,
    Ghost,
    Danger,
}

/// Which side of a split button this is; the corners between the halves stay square.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Side {
    Whole,
    Left,
    Right,
}

/// A `.btn` of the mockup.
#[must_use = "add it with `ui.add`"]
pub struct Btn {
    kind: Kind,
    text: Option<String>,
    icon: Option<Icon>,
    icon_size: f32,
    small: bool,
    key: Option<String>,
    width: Option<f32>,
    side: Side,
    hint: Option<String>,
}

pub fn btn(text: impl Into<String>) -> Btn {
    Btn {
        kind: Kind::Normal,
        text: Some(text.into()),
        icon: None,
        icon_size: style::ICON_SIZE_SMALL,
        small: false,
        key: None,
        width: None,
        side: Side::Whole,
        hint: None,
    }
}

/// A square button with the icon alone; `hint` names it for the pointer
/// and the screen reader.
pub fn icon_btn(icon: Icon, hint: impl Into<String>) -> Btn {
    Btn { text: None, icon: Some(icon), hint: Some(hint.into()), ..btn(String::new()) }
}

impl Btn {
    pub fn primary(mut self) -> Self {
        self.kind = Kind::Primary;
        self
    }

    pub fn ghost(mut self) -> Self {
        self.kind = Kind::Ghost;
        self
    }

    pub fn danger(mut self) -> Self {
        self.kind = Kind::Danger;
        self
    }

    pub fn icon(mut self, icon: Icon) -> Self {
        self.icon = Some(icon);
        self
    }

    /// The 16 point icon of `svg.i`, as the "+" of "Nova conexão".
    pub fn large_icon(mut self) -> Self {
        self.icon_size = style::ICON_SIZE;
        self
    }

    /// `.btn.sm`: 24 high with 12 point text.
    pub fn small(mut self) -> Self {
        self.small = true;
        self
    }

    /// A key cap at the right end; the button then fills `width`.
    pub fn key(mut self, key: impl Into<String>, width: f32) -> Self {
        self.key = Some(key.into());
        self.width = Some(width);
        self
    }

    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(width);
        self
    }

    /// The left half of a split button.
    pub fn split_left(mut self) -> Self {
        self.side = Side::Left;
        self
    }

    /// The right half of a split button, with the dividing line.
    pub fn split_right(mut self) -> Self {
        self.side = Side::Right;
        self
    }

    fn height(&self) -> f32 {
        if self.small { style::CONTROL_HEIGHT_SMALL } else { style::CONTROL_HEIGHT }
    }

    fn font(&self) -> egui::FontId {
        let size = if self.small { style::TEXT_CAPTION } else { style::TEXT_BODY };
        match self.kind {
            Kind::Primary => style::strong(size),
            _ => egui::FontId::new(size, style::medium()),
        }
    }

    /// The width the button takes without `width`.
    pub fn natural_width(&self, ui: &egui::Ui) -> f32 {
        let Some(text) = &self.text else { return self.height() };
        let padding = if self.small { style::SPACE_2 } else { style::BUTTON_PADDING };
        let text = ui.painter().layout_no_wrap(text.clone(), self.font(), Color32::WHITE).size().x;
        let icon = if self.icon.is_some() { self.icon_size + style::BUTTON_GAP } else { 0.0 };
        2.0 * (padding + style::STROKE_THIN) + icon + text
    }
}

impl egui::Widget for Btn {
    fn ui(self, ui: &mut egui::Ui) -> egui::Response {
        let theme = theme::current(ui.ctx());
        let height = self.height();
        let padding = if self.small { style::SPACE_2 } else { style::BUTTON_PADDING };
        let width = self.width.unwrap_or_else(|| self.natural_width(ui));
        let (rect, response) = ui.allocate_exact_size(vec2(width, height), Sense::click());
        let enabled = ui.is_enabled();
        let label = self.text.clone().or(self.hint.clone()).unwrap_or_default();
        response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, enabled, &label));
        let response = match &self.hint {
            Some(hint) => response.on_hover_text(hint),
            None => response,
        };
        if !ui.is_rect_visible(rect) {
            return response;
        }
        let c = |hex: theme::Hex| hex.color32();
        let hovered = response.hovered() && enabled;
        let (fill, border, text) = if !enabled {
            let border = if self.kind == Kind::Ghost { Color32::TRANSPARENT } else { c(theme.border_strong) };
            (Color32::TRANSPARENT, border, c(theme.text_weak))
        } else {
            match self.kind {
                Kind::Normal => (
                    c(if hovered { theme.hover } else { theme.raised }),
                    c(theme.border),
                    c(theme.text_strong),
                ),
                Kind::Primary => {
                    let border = if hovered { theme.text_strong } else { theme.accent_fill };
                    (c(theme.accent_fill), c(border), c(theme.on_accent))
                }
                Kind::Danger => {
                    let fill = if hovered { c(theme.danger_bg) } else { Color32::TRANSPARENT };
                    (fill, c(theme.danger), c(theme.danger))
                }
                Kind::Ghost => {
                    let fill = if hovered { c(theme.hover) } else { Color32::TRANSPARENT };
                    let border =
                        if theme.is_high_contrast() { c(theme.border) } else { Color32::TRANSPARENT };
                    (fill, border, c(if hovered { theme.text_strong } else { theme.text }))
                }
            }
        };
        let r = style::RADIUS_M;
        let radius = match self.side {
            Side::Whole => CornerRadius::same(r),
            Side::Left => CornerRadius { nw: r, sw: r, ne: 0, se: 0 },
            Side::Right => CornerRadius { nw: 0, sw: 0, ne: r, se: r },
        };
        let painter = ui.painter();
        painter.rect_filled(rect, radius, fill);
        let outline = Stroke::new(style::STROKE_THIN, border);
        if enabled || self.kind == Kind::Ghost {
            painter.rect_stroke(rect, radius, outline, StrokeKind::Inside);
        } else {
            painter.extend(egui::Shape::dashed_line(&outline_points(rect), outline, 3.0, 3.0));
        }
        if self.side == Side::Right {
            // `.split > .caret { border-left: 1px solid var(--on-accent) }`
            painter.vline(rect.left() + 0.5, rect.y_range(), Stroke::new(style::STROKE_THIN, text));
        }
        let y = rect.center().y;
        match &self.text {
            None => {
                if let Some(icon) = self.icon {
                    let area = Rect::from_center_size(rect.center(), egui::Vec2::splat(self.icon_size));
                    icons::paint(painter, area, icon, text);
                }
            }
            Some(label) => {
                let galley = painter.layout_no_wrap(label.clone(), self.font(), text);
                let content = galley.size().x
                    + if self.icon.is_some() { self.icon_size + style::BUTTON_GAP } else { 0.0 };
                // `.btn` centers its content; one with a key cap starts at the left.
                let mut x = if self.key.is_some() {
                    rect.left() + padding + style::STROKE_THIN
                } else {
                    rect.center().x - content / 2.0
                };
                if let Some(icon) = self.icon {
                    let area = Rect::from_min_size(
                        Pos2::new(x, y - self.icon_size / 2.0),
                        egui::Vec2::splat(self.icon_size),
                    );
                    icons::paint(painter, area, icon, text);
                    x += self.icon_size + style::BUTTON_GAP;
                }
                painter.galley(Pos2::new(x, y - galley.size().y / 2.0), galley, text);
            }
        }
        // A key cap that would run into the label is left out; the label
        // matters more.
        let label_width = self.text.as_ref().map_or(0.0, |label| {
            painter.layout_no_wrap(label.clone(), self.font(), text).size().x
                + if self.icon.is_some() { self.icon_size + style::BUTTON_GAP } else { 0.0 }
        });
        if let Some(key) = &self.key
            && label_width + style::SPACE_2 + key_cap_width(ui, key)
                <= rect.width() - 2.0 * (padding + style::STROKE_THIN)
        {
            key_cap(ui, Pos2::new(rect.right() - padding - style::STROKE_THIN, y), key);
        }
        components::focus_ring(ui, &response, style::FOCUS_OFFSET);
        response
    }
}

fn outline_points(rect: Rect) -> Vec<Pos2> {
    let rect = rect.shrink(0.5);
    vec![rect.left_top(), rect.right_top(), rect.right_bottom(), rect.left_bottom(), rect.left_top()]
}

pub fn key_cap_width(ui: &egui::Ui, key: &str) -> f32 {
    let galley =
        ui.painter().layout_no_wrap(key.to_string(), style::monospace(style::TEXT_CAPTION), Color32::WHITE);
    galley.size().x + 2.0 * KEY_PADDING
}

/// A `kbd` of the mockup ending at `right_center`. Returns its rectangle.
pub fn key_cap(ui: &egui::Ui, right_center: Pos2, key: &str) -> Rect {
    let theme = theme::current(ui.ctx());
    let width = key_cap_width(ui, key);
    let rect = Rect::from_min_size(
        Pos2::new(right_center.x - width, right_center.y - KEY_HEIGHT / 2.0),
        vec2(width, KEY_HEIGHT),
    );
    let painter = ui.painter();
    painter.rect(
        rect,
        CornerRadius::same(style::RADIUS_M),
        theme.panel.color32(),
        Stroke::new(style::STROKE_THIN, theme.border_strong.color32()),
        StrokeKind::Inside,
    );
    painter.text(
        rect.center(),
        Align2::CENTER_CENTER,
        key,
        style::monospace(style::TEXT_CAPTION),
        theme.text.color32(),
    );
    rect
}

/// What a menu row shows before its text.
#[derive(Clone, Copy)]
pub enum Mark {
    None,
    Icon(Icon),
    Swatch(Color32),
    /// The dashed square of "no group".
    NoGroup,
}

/// A row of `.menu`: 28 high, the text at weight 400, an optional key cap
/// or count at the right end.
#[must_use = "add it with `ui.add`"]
pub struct MenuItem {
    mark: Mark,
    /// A state dot after the mark, as the state filter draws.
    dot: Option<super::RowState>,
    text: String,
    key: Option<String>,
    count: Option<String>,
    danger: bool,
    /// A chevron at the right end, for a row that opens a submenu.
    submenu: bool,
}

pub fn menu_item(text: impl Into<String>) -> MenuItem {
    MenuItem {
        mark: Mark::None,
        dot: None,
        text: text.into(),
        key: None,
        count: None,
        danger: false,
        submenu: false,
    }
}

impl MenuItem {
    pub fn icon(mut self, icon: Icon) -> Self {
        self.mark = Mark::Icon(icon);
        self
    }

    pub fn mark(mut self, mark: Mark) -> Self {
        self.mark = mark;
        self
    }

    pub fn dot(mut self, state: super::RowState) -> Self {
        self.dot = Some(state);
        self
    }

    pub fn key(mut self, key: impl Into<String>) -> Self {
        self.key = Some(key.into());
        self
    }

    /// A weak mono count at the right end.
    pub fn count(mut self, count: usize) -> Self {
        self.count = Some(count.to_string());
        self
    }

    pub fn danger(mut self) -> Self {
        self.danger = true;
        self
    }

    pub fn submenu(mut self) -> Self {
        self.submenu = true;
        self
    }
}

impl egui::Widget for MenuItem {
    fn ui(self, ui: &mut egui::Ui) -> egui::Response {
        let theme = theme::current(ui.ctx());
        let font = style::proportional(style::TEXT_BODY);
        let galley = ui.painter().layout_no_wrap(self.text.clone(), font, Color32::WHITE);
        let mark_width = match self.mark {
            Mark::None => 0.0,
            Mark::Icon(_) => style::ICON_SIZE_SMALL + style::SPACE_2,
            Mark::Swatch(_) | Mark::NoGroup => super::SWATCH + style::SPACE_2,
        };
        let dot_width = if self.dot.is_some() { style::STATE_DOT + style::SPACE_2 } else { 0.0 };
        let tail = match (&self.key, &self.count) {
            (Some(key), _) => style::SPACE_2 + style::SPACE_3 + key_cap_width(ui, key),
            (None, Some(count)) => {
                let font = style::monospace(style::TEXT_CAPTION);
                style::SPACE_2 + ui.painter().layout_no_wrap(count.clone(), font, Color32::WHITE).size().x
            }
            (None, None) if self.submenu => style::SPACE_2 + style::ICON_SIZE_SMALL,
            (None, None) => 0.0,
        };
        let width = 2.0 * style::SPACE_2 + mark_width + dot_width + galley.size().x + tail;
        let (rect, response) = ui.allocate_at_least(
            vec2(width.max(ui.available_width().min(MENU_WIDTH)), style::ROW_HEIGHT),
            Sense::click(),
        );
        let enabled = ui.is_enabled();
        response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, enabled, self.text.as_str()));
        if !ui.is_rect_visible(rect) {
            return response;
        }
        let lit = enabled && (response.hovered() || response.has_focus());
        let painter = ui.painter();
        if lit {
            painter.rect_filled(rect, CornerRadius::same(style::RADIUS_M), theme.hover.color32());
        }
        let color = if !enabled {
            theme.text_weak
        } else if self.danger {
            theme.danger
        } else if lit {
            theme.text_strong
        } else {
            theme.text
        }
        .color32();
        let y = rect.center().y;
        let mut x = rect.left() + style::SPACE_2;
        paint_mark(painter, &theme, self.mark, Pos2::new(x, y), color);
        x += mark_width;
        if let Some(state) = self.dot {
            super::state_dot(painter, &theme, Pos2::new(x + style::STATE_DOT / 2.0, y), state);
            x += dot_width;
        }
        painter.text(
            Pos2::new(x, y),
            Align2::LEFT_CENTER,
            &self.text,
            style::proportional(style::TEXT_BODY),
            color,
        );
        let right = Pos2::new(rect.right() - style::SPACE_2, y);
        if let Some(key) = &self.key {
            key_cap(ui, right, key);
        } else if let Some(count) = &self.count {
            painter.text(
                right,
                Align2::RIGHT_CENTER,
                count,
                style::monospace(style::TEXT_CAPTION),
                theme.text_weak.color32(),
            );
        } else if self.submenu {
            let arrow = Rect::from_min_size(
                right - vec2(style::ICON_SIZE_SMALL, style::ICON_SIZE_SMALL / 2.0),
                egui::Vec2::splat(style::ICON_SIZE_SMALL),
            );
            painter.add(egui::containers::menu::SubMenuButton::arrow_shape(arrow, theme.text_weak.color32()));
        }
        components::focus_ring(ui, &response, -style::STROKE_FOCUS);
        response
    }
}

/// Paints `mark` with its left edge at `left_center`.
pub fn paint_mark(painter: &egui::Painter, theme: &AppTheme, mark: Mark, left_center: Pos2, color: Color32) {
    let square =
        |size: f32| Rect::from_min_size(left_center - vec2(0.0, size / 2.0), egui::Vec2::splat(size));
    match mark {
        Mark::None => {}
        Mark::Icon(icon) => icons::paint(painter, square(style::ICON_SIZE_SMALL), icon, color),
        Mark::Swatch(swatch) => {
            painter.rect_filled(square(super::SWATCH), CornerRadius::same(style::RADIUS_S), swatch);
        }
        Mark::NoGroup => {
            components::dashed_swatch(painter, square(super::SWATCH), theme.border_strong.color32());
        }
    }
}

/// Starts a menu: rows touch each other and the menu is at least 208 wide.
pub fn menu_start(ui: &mut egui::Ui) {
    ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
    ui.set_min_width(MENU_WIDTH);
}

/// `.mh`: the head line of a menu, 11 point capitals.
pub fn menu_head(ui: &mut egui::Ui, icon: Option<Icon>, text: &str) {
    let theme = theme::current(ui.ctx());
    let font = style::strong(super::SECTION_TITLE);
    let mut job = egui::text::LayoutJob::default();
    let format = egui::TextFormat {
        font_id: font,
        color: theme.text_weak.color32(),
        extra_letter_spacing: super::SECTION_TITLE * 0.04,
        ..Default::default()
    };
    job.append(&text.to_uppercase(), 0.0, format);
    let galley = ui.painter().layout_job(job);
    let icon_width = if icon.is_some() { style::ICON_SIZE_SMALL + 6.0 } else { 0.0 };
    let width = 2.0 * style::SPACE_2 + icon_width + galley.size().x;
    let height =
        style::SPACE_2 + galley.size().y.max(icon_width.min(style::ICON_SIZE_SMALL)) + style::SPACE_1;
    let (rect, _) = ui.allocate_at_least(vec2(width, height), Sense::hover());
    let mut x = rect.left() + style::SPACE_2;
    let y = rect.top() + style::SPACE_2 + (height - style::SPACE_2 - style::SPACE_1) / 2.0;
    if let Some(icon) = icon {
        let area = Rect::from_min_size(
            Pos2::new(x, y - style::ICON_SIZE_SMALL / 2.0),
            egui::Vec2::splat(style::ICON_SIZE_SMALL),
        );
        icons::paint(ui.painter(), area, icon, theme.text_weak.color32());
        x += icon_width;
    }
    ui.painter().galley(Pos2::new(x, y - galley.size().y / 2.0), galley, theme.text_weak.color32());
}

/// `.menu hr`: a line with 4 points above and below.
pub fn menu_separator(ui: &mut egui::Ui) {
    let theme = theme::current(ui.ctx());
    let (rect, _) =
        ui.allocate_at_least(vec2(1.0, 2.0 * style::SPACE_1 + style::STROKE_THIN), Sense::hover());
    ui.painter().hline(
        rect.x_range(),
        rect.center().y,
        Stroke::new(style::STROKE_THIN, theme.border.color32()),
    );
}

/// `.menu .hint`: a weak note under a row, wrapped at 280 points.
pub fn menu_hint(ui: &mut egui::Ui, text: &str) {
    let theme = theme::current(ui.ctx());
    egui::Frame::NONE.inner_margin(egui::Margin { left: 30, right: 8, top: 0, bottom: 6 }).show(ui, |ui| {
        ui.set_max_width(242.0);
        ui.add(
            egui::Label::new(
                egui::RichText::new(text).size(style::TEXT_CAPTION).color(theme.text_weak.color32()),
            )
            .wrap_mode(egui::TextWrapMode::Wrap),
        );
    });
}

const VIEW_ICONS: [Icon; 2] = [Icon::Grid, Icon::List];

fn view_option_width(ui: &egui::Ui, label: &str, on: bool, compact: bool) -> f32 {
    if compact {
        return 2.0 * style::SPACE_2 + style::ICON_SIZE_SMALL;
    }
    let font = if on {
        style::strong(style::TEXT_BODY)
    } else {
        egui::FontId::new(style::TEXT_BODY, style::medium())
    };
    let text = ui.painter().layout_no_wrap(label.to_string(), font, Color32::WHITE).size().x;
    2.0 * style::BUTTON_PADDING + style::ICON_SIZE_SMALL + style::BUTTON_GAP + text
}

/// Width of `view_switch`: the two options, the line between them and the
/// outline, as `.seg`.
pub fn view_switch_width(ui: &egui::Ui, labels: &[String; 2], chosen: usize, compact: bool) -> f32 {
    let options: f32 = labels
        .iter()
        .enumerate()
        .map(|(index, label)| view_option_width(ui, label, index == chosen, compact))
        .sum();
    options + 3.0 * style::STROKE_THIN
}

/// The Grade or Lista switch, `.seg` of the mockup with 14 point icons: the
/// chosen option on `selection` over a 2 point `accent` line. A compact one
/// shows the icons alone. Returns the option clicked.
pub fn view_switch(
    ui: &mut egui::Ui,
    labels: &[String; 2],
    chosen: usize,
    compact: bool,
    hint: &str,
) -> Option<usize> {
    let theme = theme::current(ui.ctx());
    let width = view_switch_width(ui, labels, chosen, compact);
    let (outer, _) = ui.allocate_exact_size(vec2(width, style::CONTROL_HEIGHT), Sense::hover());
    let border = Stroke::new(style::STROKE_THIN, theme.border_strong.color32());
    let mut clicked = None;
    let mut left = outer.left() + style::STROKE_THIN;
    for (index, label) in labels.iter().enumerate() {
        let on = index == chosen;
        let width = view_option_width(ui, label, on, compact);
        let rect = Rect::from_min_max(
            Pos2::new(left, outer.top() + style::STROKE_THIN),
            Pos2::new(left + width, outer.bottom() - style::STROKE_THIN),
        );
        let response = ui.interact(rect, ui.scope_id().with(("view", index)), Sense::click());
        response.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, on, label));
        let response = response.on_hover_text(hint);
        let hovered = response.hovered();
        let painter = ui.painter();
        if on || hovered {
            let fill = if on { theme.selection } else { theme.hover };
            painter.rect_filled(rect, CornerRadius::ZERO, fill.color32());
        }
        if on {
            let line = Rect::from_min_max(Pos2::new(rect.left(), rect.bottom() - 2.0), rect.right_bottom());
            painter.rect_filled(line, CornerRadius::ZERO, theme.accent.color32());
        }
        let color = if on || hovered { theme.text_strong } else { theme.text }.color32();
        let padding = if compact { style::SPACE_2 } else { style::BUTTON_PADDING };
        let icon = Rect::from_min_size(
            Pos2::new(rect.left() + padding, rect.center().y - style::ICON_SIZE_SMALL / 2.0),
            egui::Vec2::splat(style::ICON_SIZE_SMALL),
        );
        icons::paint(painter, icon, VIEW_ICONS[index], color);
        if !compact {
            let font = if on {
                style::strong(style::TEXT_BODY)
            } else {
                egui::FontId::new(style::TEXT_BODY, style::medium())
            };
            painter.text(
                Pos2::new(icon.right() + style::BUTTON_GAP, rect.center().y),
                Align2::LEFT_CENTER,
                label,
                font,
                color,
            );
        }
        components::focus_ring(ui, &response, -style::STROKE_FOCUS);
        if response.clicked() {
            clicked = Some(index);
        }
        left = rect.right();
        if index == 0 {
            painter.vline(left + style::STROKE_THIN / 2.0, rect.y_range(), border);
            left += style::STROKE_THIN;
        }
    }
    ui.painter().rect_stroke(outer, CornerRadius::same(style::RADIUS_M), border, StrokeKind::Inside);
    clicked
}

/// Adds `widget` at `rect` without moving the cursor of `ui`, which
/// `Ui::put` does: after it the next widget of a row or a column would
/// start beside `rect`.
pub fn place(ui: &mut egui::Ui, rect: Rect, widget: impl egui::Widget) -> egui::Response {
    place_enabled(ui, rect, true, widget)
}

pub fn place_enabled(
    ui: &mut egui::Ui,
    rect: Rect,
    enabled: bool,
    widget: impl egui::Widget,
) -> egui::Response {
    let layout = egui::Layout::left_to_right(egui::Align::Center);
    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(rect).layout(layout));
    child.add_enabled(enabled, widget)
}
