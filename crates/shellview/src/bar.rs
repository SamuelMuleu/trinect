//! Tools of a session column bar, `.col-head` of the mockup: small ghost
//! buttons with 12 point icons, and `fit`, which decides what the bar
//! shows when the column is narrow (`fitBar`).

use eframe::egui::{
    self, Color32, CornerRadius, FontId, Pos2, Rect, Response, Sense, Stroke, StrokeKind, Ui, vec2,
};

use crate::components;
use crate::icons::{self, Icon};
use crate::style;
use crate::theme;

/// Icon of a bar button, `icon(…, 's')` of the mockup.
pub const ICON: f32 = 12.0;
/// A square icon button of the bar.
pub const SQUARE: f32 = style::CONTROL_HEIGHT_SMALL;
const PADDING: f32 = style::SPACE_2;
const GAP: f32 = 6.0;

fn font() -> FontId {
    FontId::new(style::TEXT_CAPTION, style::medium())
}

/// Width of a bar button with `label` after the icon.
pub fn width(ui: &Ui, label: &str) -> f32 {
    let galley = ui.painter().layout_no_wrap(label.to_owned(), font(), Color32::PLACEHOLDER);
    2.0 * PADDING + ICON + GAP + galley.size().x
}

/// A ghost button of the bar: `icon` and, when given, `label`; `on` shows
/// a pressed toggle (`aria-pressed`).
pub fn button(ui: &mut Ui, icon: Icon, label: Option<&str>, on: bool, hint: &str) -> Response {
    let mark = Mark::Icon(icon);
    draw(ui, mark, label, on, hint)
}

/// A small ghost button with `label` alone, as the F1 to F7 keys of the
/// "Teclas" menu.
pub fn button_text(ui: &mut Ui, label: &str, hint: &str) -> Response {
    draw(ui, Mark::None, Some(label), false, hint)
}

/// What comes before the label of a bar button.
enum Mark {
    Icon(Icon),
    /// The red dot of "Gravando".
    Dot,
    None,
}

/// The "Gravando" button of a terminal that records its log.
pub fn recording(ui: &mut Ui, label: &str, hint: &str) -> Response {
    draw(ui, Mark::Dot, Some(label), false, hint)
}

fn draw(ui: &mut Ui, mark: Mark, label: Option<&str>, on: bool, hint: &str) -> Response {
    let theme = theme::current(ui.ctx());
    let galley =
        label.map(|label| ui.painter().layout_no_wrap(label.to_owned(), font(), Color32::PLACEHOLDER));
    let mark_width = if matches!(mark, Mark::None) { 0.0 } else { ICON + GAP };
    let size = match &galley {
        Some(galley) => vec2(2.0 * PADDING + mark_width + galley.size().x, SQUARE),
        None => egui::Vec2::splat(SQUARE),
    };
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());
    let enabled = ui.is_enabled();
    let name = label.unwrap_or(hint).to_owned();
    response.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, enabled, on, &name));
    if ui.is_rect_visible(rect) {
        let hovered = enabled && response.hovered();
        let fill = if on {
            theme.selection.color32()
        } else if hovered {
            theme.hover.color32()
        } else {
            Color32::TRANSPARENT
        };
        let border = if on {
            theme.accent.color32()
        } else if theme.is_high_contrast() {
            theme.border.color32()
        } else {
            Color32::TRANSPARENT
        };
        let color = if !enabled {
            theme.text_weak
        } else if hovered || on {
            theme.text_strong
        } else {
            theme.text
        };
        let painter = ui.painter();
        let radius = CornerRadius::same(style::RADIUS_M);
        painter.rect_filled(rect, radius, fill);
        painter.rect_stroke(rect, radius, Stroke::new(style::STROKE_THIN, border), StrokeKind::Inside);
        let left = if galley.is_some() { rect.left() + PADDING } else { rect.center().x - ICON / 2.0 };
        let mark_rect =
            Rect::from_min_size(Pos2::new(left, rect.center().y - ICON / 2.0), egui::Vec2::splat(ICON));
        match mark {
            Mark::Icon(icon) => icons::paint(painter, mark_rect, icon, color.color32()),
            Mark::Dot => {
                painter.circle_filled(mark_rect.center(), style::STATE_DOT / 2.0, theme.danger.color32());
            }
            Mark::None => {}
        }
        if let Some(galley) = galley {
            let at = Pos2::new(left + mark_width, rect.center().y - galley.size().y / 2.0);
            painter.galley(at, galley, color.color32());
        }
        components::focus_ring(ui, &response, style::FOCUS_OFFSET);
    }
    if hint.is_empty() { response } else { response.on_hover_text(hint) }
}

/// A 28 point button with an icon alone on `raised`, as the layout
/// button of the session header (`.btn.icon`).
pub fn raised_icon(ui: &mut Ui, icon: Icon, hint: &str) -> Response {
    let theme = theme::current(ui.ctx());
    let (rect, response) = ui.allocate_exact_size(egui::Vec2::splat(style::CONTROL_HEIGHT), Sense::click());
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, ui.is_enabled(), hint));
    let fill = if response.hovered() { theme.hover } else { theme.raised };
    let painter = ui.painter();
    let radius = CornerRadius::same(style::RADIUS_M);
    painter.rect_filled(rect, radius, fill.color32());
    painter.rect_stroke(
        rect,
        radius,
        Stroke::new(style::STROKE_THIN, theme.border.color32()),
        StrokeKind::Inside,
    );
    let mark = Rect::from_center_size(rect.center(), egui::Vec2::splat(style::ICON_SIZE));
    icons::paint(painter, mark, icon, theme.text_strong.color32());
    components::focus_ring(ui, &response, style::FOCUS_OFFSET);
    response.on_hover_text(hint)
}

/// A 24 point text field of a column, `.col-head .field` and `.path`:
/// `border_strong` at rest, the `accent` ring while editing.
pub fn field(ui: &mut Ui, edit: egui::TextEdit<'_>) -> Response {
    let theme = theme::current(ui.ctx());
    let background = ui.painter().add(egui::Shape::Noop);
    let response = ui.add(
        edit.frame(egui::Frame::NONE.inner_margin(egui::Margin::symmetric(6, 0)))
            .min_size(vec2(0.0, SQUARE))
            .align(egui::Align2::LEFT_CENTER)
            .text_color(theme.text_strong.color32()),
    );
    let rect = response.rect;
    let radius = CornerRadius::same(style::RADIUS_M);
    ui.painter().set(background, egui::Shape::rect_filled(rect, radius, theme.background.color32()));
    if response.has_focus() {
        let ring = Stroke::new(style::STROKE_FOCUS, theme.accent.color32());
        ui.painter().rect_stroke(rect.expand(1.0), radius, ring, StrokeKind::Inside);
    } else {
        let outline = Stroke::new(style::STROKE_THIN, theme.border_strong.color32());
        ui.painter().rect_stroke(rect, radius, outline, StrokeKind::Inside);
    }
    response
}

const SEG_PADDING: f32 = style::SPACE_2;
const SEG_HEIGHT: f32 = SQUARE - 2.0;

/// Width of `segmented` with `labels`.
pub fn segmented_width(ui: &Ui, labels: &[&str]) -> f32 {
    let text: f32 = labels
        .iter()
        .map(|label| ui.painter().layout_no_wrap((*label).to_owned(), font(), Color32::PLACEHOLDER).size().x)
        .sum();
    text + labels.len() as f32 * 2.0 * SEG_PADDING + (labels.len() + 1) as f32 * style::STROKE_THIN
}

/// `.col-head .seg`: options in text only, 22 points high inside a
/// `border_strong` outline; the chosen one on `selection` with a 2 point
/// `accent` line at the bottom. Returns the option clicked.
pub fn segmented(ui: &mut Ui, labels: &[&str], chosen: usize, name: &str) -> Option<usize> {
    let theme = theme::current(ui.ctx());
    let width = segmented_width(ui, labels);
    let (outer, _) = ui.allocate_exact_size(vec2(width, SQUARE), Sense::hover());
    let radius = CornerRadius::same(style::RADIUS_M);
    let line = Stroke::new(style::STROKE_THIN, theme.border_strong.color32());
    let mut clicked = None;
    let mut x = outer.left() + style::STROKE_THIN;
    for (index, label) in labels.iter().enumerate() {
        let on = index == chosen;
        let galley = ui.painter().layout_no_wrap((*label).to_owned(), font(), Color32::PLACEHOLDER);
        let rect = Rect::from_min_size(
            Pos2::new(x, outer.top() + style::STROKE_THIN),
            vec2(galley.size().x + 2.0 * SEG_PADDING, SEG_HEIGHT),
        );
        let response = ui.interact(rect, ui.scope_id().with((name, index)), Sense::click());
        response.widget_info(|| egui::WidgetInfo::selected(egui::Role::RadioButton, true, on, *label));
        let hovered = response.hovered();
        let fill = if on {
            theme.selection.color32()
        } else if hovered {
            theme.hover.color32()
        } else {
            Color32::TRANSPARENT
        };
        let painter = ui.painter();
        painter.rect_filled(rect, CornerRadius::ZERO, fill);
        if on {
            let bottom = Rect::from_min_max(Pos2::new(rect.left(), rect.bottom() - 2.0), rect.max);
            painter.rect_filled(bottom, CornerRadius::ZERO, theme.accent.color32());
        }
        let color = if on || hovered { theme.text_strong } else { theme.text };
        painter.galley(rect.center() - galley.size() / 2.0, galley, color.color32());
        if index > 0 {
            painter.vline(rect.left() - 0.5, rect.y_range(), line);
        }
        components::focus_ring(ui, &response, -style::STROKE_FOCUS);
        if response.clicked() {
            clicked = Some(index);
        }
        x = rect.right() + style::STROKE_THIN;
    }
    ui.painter().rect_stroke(outer, radius, line, StrokeKind::Inside);
    clicked
}

/// One tool of a bar, measured for `fit`.
#[derive(Debug, Clone, Copy)]
pub struct Slot {
    /// Width with its label.
    pub full: f32,
    /// Width as an icon alone, for a tool that never leaves the bar
    /// (`data-compact`); the same as `full` for the others.
    pub compact: f32,
    /// Rank to leave for the "…" menu (`data-ov`), the highest first;
    /// `None` keeps it in the bar. A slot of no width is a tool the bar
    /// does not have now.
    pub overflow: Option<u8>,
}

impl Slot {
    pub fn compact(full: f32) -> Self {
        Self { full, compact: SQUARE, overflow: None }
    }

    pub fn overflow(width: f32, rank: u8) -> Self {
        Self { full: width, compact: width, overflow: Some(rank) }
    }
}

/// What the bar shows: `hidden[i]` went to the "…" menu, `compact` drops
/// the labels of the fixed tools.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Fit {
    pub hidden: Vec<bool>,
    pub compact: bool,
}

impl Fit {
    /// Some tool went to the "…" menu, which then shows.
    pub fn more(&self) -> bool {
        self.hidden.contains(&true)
    }
}

/// `fitBar` of the mockup: with `fixed` taken by the rest of the bar and
/// `gap` between items, the tools of highest rank leave for the "…" menu
/// first; when that is not enough the fixed tools lose their labels.
pub fn fit(slots: &[Slot], fixed: f32, room: f32, gap: f32) -> Fit {
    fit_more(slots, fixed, room, gap, SQUARE)
}

/// `fit` with a "…" button `more` points wide, as the 28 point one of the
/// session header.
pub fn fit_more(slots: &[Slot], fixed: f32, room: f32, gap: f32, more: f32) -> Fit {
    let mut hidden = vec![false; slots.len()];
    let need = |hidden: &[bool], compact: bool, shows_more: bool| {
        let tools: f32 = slots
            .iter()
            .zip(hidden)
            .filter(|(slot, hidden)| !**hidden && slot.full > 0.0)
            .map(|(slot, _)| gap + if compact { slot.compact } else { slot.full })
            .sum();
        fixed + tools + if shows_more { gap + more } else { 0.0 }
    };
    let over = |hidden: &[bool], compact: bool| need(hidden, compact, hidden.contains(&true)) > room + 0.5;
    if over(&hidden, false) {
        let mut order: Vec<usize> = (0..slots.len())
            .filter(|&index| slots[index].overflow.is_some() && slots[index].full > 0.0)
            .collect();
        order.sort_by_key(|&index| std::cmp::Reverse(slots[index].overflow));
        for index in order {
            if !over(&hidden, false) {
                break;
            }
            hidden[index] = true;
        }
    }
    let compact = over(&hidden, false);
    Fit { hidden, compact }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The SSH bar of 420 points: Commands and "Em várias" (fixed), Log
    /// (2) and Search (1).
    fn ssh() -> Vec<Slot> {
        vec![Slot::compact(94.0), Slot::compact(89.0), Slot::overflow(56.0, 2), Slot::overflow(24.0, 1)]
    }

    #[test]
    fn a_wide_bar_shows_every_tool_with_its_label() {
        let fit = fit(&ssh(), 200.0, 800.0, 4.0);
        assert_eq!(fit, Fit { hidden: vec![false; 4], compact: false });
        assert!(!fit.more());
    }

    #[test]
    fn the_highest_rank_leaves_first() {
        // 200 + 4 * 4 + 94 + 89 + 56 + 24 = 479: without Log and with the
        // "…" it is 200 + 3 * 4 + 94 + 89 + 24 + 28 = 447.
        let fit = fit(&ssh(), 200.0, 450.0, 4.0);
        assert_eq!(fit.hidden, vec![false, false, true, false]);
        assert!(!fit.compact);
    }

    #[test]
    fn fixed_tools_lose_their_labels_only_after_the_others_left() {
        let fit = fit(&ssh(), 200.0, 380.0, 4.0);
        assert_eq!(fit.hidden, vec![false, false, true, true]);
        assert!(fit.compact);
        assert!(fit.more());
    }

    #[test]
    fn fixed_tools_never_leave() {
        let fit = fit(&ssh(), 400.0, 300.0, 4.0);
        assert_eq!(fit.hidden, vec![false, false, true, true]);
        assert!(fit.compact);
    }
}
