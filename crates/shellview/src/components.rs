//! Widgets with the states of docs/ux/avaliacao-ux-ui.md, 5.6, drawn from
//! the tokens of `theme::current`: buttons, fields, tabs and sidebar items,
//! the focus ring and the dashed outline of a disabled control.

use eframe::egui::{
    self, Align2, Color32, CornerRadius, FontId, Frame, Margin, Pos2, Rect, Response, Role, Sense, Shape,
    Stroke, StrokeKind, TextEdit, TextWrapMode, Ui, Vec2, Widget, WidgetInfo, WidgetText, vec2,
};

use crate::icons::{self, Icon};
use crate::style;
use crate::theme::{self, AppTheme};

const DASH: f32 = 3.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Kind {
    Normal,
    /// The one main action of a bar or window.
    Primary,
    /// Without fill until the pointer is over it.
    Ghost,
}

/// A push button; `on` marks a pressed toggle.
#[must_use = "add it with `ui.add`"]
pub struct Button {
    kind: Kind,
    text: Option<WidgetText>,
    icon: Option<Icon>,
    on: bool,
    small: bool,
}

pub fn button(text: impl Into<WidgetText>) -> Button {
    Button { kind: Kind::Normal, text: Some(text.into()), icon: None, on: false, small: false }
}

pub fn primary(text: impl Into<WidgetText>) -> Button {
    Button { kind: Kind::Primary, ..button(text) }
}

pub fn ghost(text: impl Into<WidgetText>) -> Button {
    Button { kind: Kind::Ghost, ..button(text) }
}

/// Square ghost button with an icon alone, for the universal actions of
/// 5.5; `hint` names the action for the pointer and the screen reader.
pub fn icon_button(ui: &mut Ui, icon: Icon, hint: impl Into<String>) -> Response {
    let hint = hint.into();
    let button = Button { kind: Kind::Ghost, text: None, icon: Some(icon), on: false, small: true };
    let response = ui.add(button);
    response.widget_info(|| WidgetInfo::labeled(Role::Button, ui.is_enabled(), &hint));
    response.on_hover_text(hint)
}

impl Button {
    pub fn on(mut self, on: bool) -> Self {
        self.on = on;
        self
    }

    pub fn small(mut self) -> Self {
        self.small = true;
        self
    }
}

impl Widget for Button {
    fn ui(self, ui: &mut Ui) -> Response {
        let theme = theme::current(ui.ctx());
        let (height, padding, size) = if self.small {
            (style::CONTROL_HEIGHT_SMALL, style::SPACE_2, style::TEXT_CAPTION)
        } else {
            (style::CONTROL_HEIGHT, style::BUTTON_PADDING, style::TEXT_BODY)
        };
        let font = match self.kind {
            Kind::Primary => style::strong(size),
            Kind::Normal | Kind::Ghost => FontId::new(size, style::medium()),
        };
        let galley = self.text.map(|text| {
            let label = text.text().to_string();
            (label, text.into_galley(ui, Some(TextWrapMode::Extend), f32::INFINITY, font))
        });
        let icon_width = if self.icon.is_some() { style::ICON_SIZE } else { 0.0 };
        let width = match &galley {
            Some((_, galley)) => {
                let gap = if self.icon.is_some() { style::BUTTON_GAP } else { 0.0 };
                2.0 * padding + icon_width + gap + galley.size().x
            }
            None => height,
        };
        let (rect, response) = ui.allocate_exact_size(vec2(width, height), Sense::click());
        let enabled = ui.is_enabled();
        response.widget_info(|| match &galley {
            Some((label, _)) => WidgetInfo::selected(Role::Button, enabled, self.on, label),
            None => WidgetInfo::new(Role::Button),
        });
        if !ui.is_rect_visible(rect) {
            return response;
        }

        let c = |hex: theme::Hex| hex.color32();
        let hovered = response.hovered() && enabled;
        let high_contrast = theme.is_high_contrast();
        let (fill, border, text) = if !enabled {
            let border = if self.kind == Kind::Ghost { Color32::TRANSPARENT } else { c(theme.border_strong) };
            (Color32::TRANSPARENT, border, c(theme.text_weak))
        } else {
            match self.kind {
                Kind::Normal if self.on => (c(theme.selection), c(theme.accent), c(theme.text_strong)),
                Kind::Normal => (
                    c(if hovered { theme.hover } else { theme.raised }),
                    c(theme.border),
                    c(theme.text_strong),
                ),
                Kind::Primary => {
                    let border = if hovered { theme.text_strong } else { theme.accent_fill };
                    (c(theme.accent_fill), c(border), c(theme.on_accent))
                }
                Kind::Ghost => {
                    let fill = if self.on {
                        c(theme.selection)
                    } else if hovered {
                        c(theme.hover)
                    } else {
                        Color32::TRANSPARENT
                    };
                    let border = if high_contrast { c(theme.border) } else { Color32::TRANSPARENT };
                    let text = if hovered || self.on { theme.text_strong } else { theme.text };
                    (fill, border, c(text))
                }
            }
        };
        let painter = ui.painter();
        let radius = CornerRadius::same(style::RADIUS_M);
        painter.rect_filled(rect, radius, fill);
        let outline = Stroke::new(style::STROKE_THIN, border);
        if enabled {
            painter.rect_stroke(rect, radius, outline, StrokeKind::Inside);
        } else {
            dashed_outline(ui, rect, outline);
        }
        let mut x = rect.left() + padding;
        if let Some(icon) = self.icon {
            let icon_rect = if galley.is_some() {
                Rect::from_min_size(Pos2::new(x, rect.center().y - icon_width / 2.0), Vec2::splat(icon_width))
            } else {
                Rect::from_center_size(rect.center(), Vec2::splat(style::ICON_SIZE))
            };
            icons::paint(painter, icon_rect, icon, text);
            x += icon_width + style::BUTTON_GAP;
        }
        if let Some((_, galley)) = galley {
            let top = rect.center().y - galley.size().y / 2.0;
            painter.galley(Pos2::new(x, top), galley, text);
        }
        focus_ring(ui, &response, style::FOCUS_OFFSET);
        response
    }
}

/// One line text field with the outline of 5.6: `border_strong` at rest,
/// `accent` while editing, `danger` when `error` is set, dashed when
/// disabled. The error message goes under the field.
pub fn field(ui: &mut Ui, edit: TextEdit<'_>, error: Option<&str>) -> Response {
    if let Some(error) = error {
        return ui
            .vertical(|ui| {
                let response = field_box(ui, edit, true);
                ui.label(
                    egui::RichText::new(error)
                        .size(style::TEXT_CAPTION)
                        .color(theme::current(ui.ctx()).danger.color32()),
                );
                response
            })
            .inner;
    }
    field_box(ui, edit, false)
}

fn field_box(ui: &mut Ui, edit: TextEdit<'_>, invalid: bool) -> Response {
    let theme = theme::current(ui.ctx());
    let enabled = ui.is_enabled();
    let background = ui.painter().add(Shape::Noop);
    let text_color = if enabled { theme.text_strong } else { theme.text_weak };
    let response = ui.add(
        edit.frame(Frame::NONE.inner_margin(Margin::symmetric(style::SPACE_2 as i8, 0)))
            .min_size(vec2(0.0, style::CONTROL_HEIGHT))
            .align(Align2::LEFT_CENTER)
            .text_color(text_color.color32()),
    );
    let rect = response.rect;
    let radius = CornerRadius::same(style::RADIUS_M);
    let fill = if enabled { theme.background.color32() } else { Color32::TRANSPARENT };
    ui.painter().set(background, Shape::rect_filled(rect, radius, fill));
    let outline = if invalid { theme.danger } else { theme.border_strong };
    let outline = Stroke::new(style::STROKE_THIN, outline.color32());
    if !enabled {
        dashed_outline(ui, rect, outline);
    } else if response.has_focus() {
        let ring = Stroke::new(style::STROKE_FOCUS, theme.accent.color32());
        // The 2 point ring straddles the edge, as `outline-offset: -1px`.
        ui.painter().rect_stroke(rect.expand(1.0), radius, ring, StrokeKind::Inside);
    } else {
        ui.painter().rect_stroke(rect, radius, outline, StrokeKind::Inside);
    }
    response
}

/// A tab of a bar: weak text, the active one on `background` with a 2
/// point `accent` line on top and weight 600.
pub fn tab(ui: &mut Ui, text: impl Into<WidgetText>, active: bool) -> Response {
    let theme = theme::current(ui.ctx());
    let font = if active { style::strong(style::TEXT_BODY) } else { style::proportional(style::TEXT_BODY) };
    let text = text.into();
    let label = text.text().to_string();
    let galley = text.into_galley(ui, Some(TextWrapMode::Extend), f32::INFINITY, font);
    let size = vec2(galley.size().x + 2.0 * style::SPACE_3, style::CONTROL_HEIGHT);
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());
    response.widget_info(|| WidgetInfo::selected(Role::Tab, ui.is_enabled(), active, &label));
    let hovered = response.hovered();
    let c = |hex: theme::Hex| hex.color32();
    let painter = ui.painter();
    let fill = if active {
        c(theme.background)
    } else if hovered {
        c(theme.hover)
    } else {
        Color32::TRANSPARENT
    };
    painter.rect_filled(rect, CornerRadius::ZERO, fill);
    let border = Stroke::new(style::STROKE_THIN, c(theme.border));
    painter.vline(rect.right() - 0.5, rect.y_range(), border);
    if active {
        let top = Rect::from_min_size(rect.min, vec2(rect.width(), style::STROKE_FOCUS));
        painter.rect_filled(top, CornerRadius::ZERO, c(theme.accent));
    }
    high_contrast_outline(ui, &theme, rect, active);
    let color = if active || hovered { theme.text_strong } else { theme.text_weak };
    let top = rect.center().y - galley.size().y / 2.0;
    painter.galley(Pos2::new(rect.left() + style::SPACE_3, top), galley, c(color));
    focus_ring(ui, &response, -style::STROKE_FOCUS);
    response
}

/// A row of the sidebar as wide as the sidebar; the current one on
/// `selection` at weight 600, with no colored strip.
pub fn nav_item(ui: &mut Ui, text: impl Into<WidgetText>, current: bool) -> Response {
    let theme = theme::current(ui.ctx());
    let font = if current { style::strong(style::TEXT_BODY) } else { style::proportional(style::TEXT_BODY) };
    let text = text.into();
    let label = text.text().to_string();
    let galley =
        text.into_galley(ui, Some(TextWrapMode::Truncate), ui.available_width() - 2.0 * style::SPACE_2, font);
    let size = vec2(ui.available_width(), style::ROW_HEIGHT);
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());
    response.widget_info(|| WidgetInfo::selected(Role::Button, ui.is_enabled(), current, &label));
    let hovered = response.hovered();
    let c = |hex: theme::Hex| hex.color32();
    let fill = if current {
        c(theme.selection)
    } else if hovered {
        c(theme.hover)
    } else {
        Color32::TRANSPARENT
    };
    let painter = ui.painter();
    painter.rect_filled(rect, CornerRadius::same(style::RADIUS_M), fill);
    high_contrast_outline(ui, &theme, rect, current);
    let color = if current || hovered { theme.text_strong } else { theme.text };
    let top = rect.center().y - galley.size().y / 2.0;
    painter.galley(Pos2::new(rect.left() + style::SPACE_2, top), galley, c(color));
    focus_ring(ui, &response, -style::STROKE_FOCUS);
    response
}

/// The high contrast theme outlines tabs and sidebar items, and the
/// selected one with a 2 point `accent` line inside.
fn high_contrast_outline(ui: &Ui, theme: &AppTheme, rect: Rect, selected: bool) {
    if !theme.is_high_contrast() {
        return;
    }
    let radius = CornerRadius::same(style::RADIUS_M);
    let stroke = if selected {
        Stroke::new(style::STROKE_FOCUS, theme.accent.color32())
    } else {
        Stroke::new(style::STROKE_THIN, theme.border.color32())
    };
    ui.painter().rect_stroke(rect, radius, stroke, StrokeKind::Inside);
}

/// The keyboard focus ring: 2 points of `accent` drawn `offset` points
/// outside the widget (inside when negative); 3 points, 2 away, in the
/// high contrast theme.
pub fn focus_ring(ui: &Ui, response: &Response, offset: f32) {
    if !response.has_focus() {
        return;
    }
    let theme = theme::current(ui.ctx());
    let (width, offset) = if theme.is_high_contrast() {
        let offset = if offset >= 0.0 { style::FOCUS_OFFSET_STRONG } else { offset };
        (style::STROKE_FOCUS_STRONG, offset)
    } else {
        (style::STROKE_FOCUS, offset)
    };
    let stroke = Stroke::new(width, theme.accent.color32());
    let radius = CornerRadius::same(style::RADIUS_M);
    if offset >= 0.0 {
        ui.painter().rect_stroke(response.rect.expand(offset), radius, stroke, StrokeKind::Outside);
    } else {
        ui.painter().rect_stroke(response.rect, radius, stroke, StrokeKind::Inside);
    }
}

/// The outline of a disabled control: dashed, so the control keeps its
/// contrast instead of fading.
fn dashed_outline(ui: &Ui, rect: Rect, stroke: Stroke) {
    if stroke.color == Color32::TRANSPARENT {
        return;
    }
    let mut points = icons::rounded_rect(rect.shrink(stroke.width / 2.0), f32::from(style::RADIUS_M));
    points.push(points[0]);
    ui.painter().extend(Shape::dashed_line(&points, stroke, DASH, DASH));
}

/// A modal window over the `scrim` veil of the theme.
pub fn modal(ctx: &egui::Context, id: egui::Id) -> egui::Modal {
    egui::Modal::new(id).backdrop_color(theme::current(ctx).scrim_color())
}
