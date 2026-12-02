//! `colorPicker` of the mockup: the saturation and value area, the hue
//! strip, Hex and R, G, B fields and a row of suggestions. Hue runs from 0
//! to 359 and saturation and value from 0 to 100, in whole steps, so the
//! arrow keys land on the same colors as the mockup.

use eframe::egui::{
    self, Color32, CornerRadius, Key, Mesh, Rect, Sense, Shape, Stroke, StrokeKind, pos2, vec2,
};

use crate::components;
use crate::i18n::t;
use crate::style;
use crate::theme::{self, Hex};

const AREA_HEIGHT: f32 = 140.0;
const HUE_HEIGHT: f32 = 16.0;
const FIELD_HEX: f32 = 84.0;
const FIELD_RGB: f32 = 58.0;
/// Width of the "Sugestões" label, `.cp-row > span`.
const ROW_LABEL: f32 = 72.0;
const SUGGESTION: f32 = 24.0;

pub struct ColorPicker {
    hue: f32,
    saturation: f32,
    value: f32,
    hex_text: String,
    rgb_text: [String; 3],
    suggestions: Vec<Hex>,
    /// The color given by `set`, until the picker changes it: hue,
    /// saturation and value in whole steps do not reach every color.
    exact: Option<Hex>,
    /// The Hex field takes the focus on the next frame.
    focus_hex: bool,
    /// The Hex field holds something that is not six hex digits.
    pub hex_invalid: bool,
}

impl ColorPicker {
    pub fn new(color: Hex, suggestions: Vec<Hex>) -> Self {
        let mut picker = Self {
            hue: 0.0,
            saturation: 0.0,
            value: 0.0,
            hex_text: String::new(),
            rgb_text: Default::default(),
            suggestions,
            exact: None,
            focus_hex: true,
            hex_invalid: false,
        };
        picker.set(color);
        picker
    }

    pub fn color(&self) -> Hex {
        self.exact.unwrap_or_else(|| self.shown())
    }

    /// The color the area, the strip and the fields show.
    fn shown(&self) -> Hex {
        Hex(hsv_to_rgb(self.hue, self.saturation, self.value))
    }

    pub fn set(&mut self, color: Hex) {
        [self.hue, self.saturation, self.value] = rgb_to_hsv(color.0);
        self.sync_text();
        self.exact = Some(color);
    }

    fn sync_text(&mut self) {
        let color = self.shown();
        self.hex_text = color.to_string();
        self.rgb_text = color.0.map(|part| part.to_string());
        self.hex_invalid = false;
    }

    /// `.cpick`: its parts 8 apart.
    pub fn show(&mut self, ui: &mut egui::Ui) {
        let before = [self.hue, self.saturation, self.value];
        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.y = style::SPACE_2;
            self.parts(ui);
        });
        if before != [self.hue, self.saturation, self.value] {
            self.exact = None;
        }
    }

    fn parts(&mut self, ui: &mut egui::Ui) {
        let theme = theme::current(ui.ctx());
        let border = Stroke::new(style::STROKE_THIN, theme.border_strong.color32());
        let radius = CornerRadius::same(style::RADIUS_M);

        let (area, response) =
            ui.allocate_exact_size(vec2(ui.available_width(), AREA_HEIGHT), Sense::click_and_drag());
        let response = response.on_hover_text(t!("color-area-hint"));
        response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Slider, true, t!("color-area")));
        if response.clicked() || response.drag_started() {
            response.request_focus();
        }
        if let Some(pointer) = response.interact_pointer_pos() {
            self.saturation = ((pointer.x - area.left()) / area.width()).clamp(0.0, 1.0) * 100.0;
            self.value = (1.0 - (pointer.y - area.top()) / area.height()).clamp(0.0, 1.0) * 100.0;
            self.saturation = self.saturation.round();
            self.value = self.value.round();
            self.sync_text();
        }
        if response.has_focus() {
            let (dx, dy) = arrows(ui, response.id);
            if dx != 0.0 || dy != 0.0 {
                self.saturation = (self.saturation + dx).clamp(0.0, 100.0);
                self.value = (self.value + dy).clamp(0.0, 100.0);
                self.sync_text();
            }
        }
        ui.painter().add(Shape::mesh(area_mesh(area, self.hue)));
        ui.painter().rect_stroke(area, radius, border, StrokeKind::Inside);
        let dot = pos2(
            area.left() + area.width() * self.saturation / 100.0,
            area.top() + area.height() * (1.0 - self.value / 100.0),
        );
        let painter = ui.painter_at(area.expand(8.0));
        painter.circle_filled(dot, 7.0, self.shown().color32());
        painter.circle_stroke(dot, 6.0, Stroke::new(2.0, Color32::WHITE));
        painter.circle_stroke(dot, 7.5, Stroke::new(1.0, Color32::BLACK));
        components::focus_ring(ui, &response, style::FOCUS_OFFSET);

        let (strip, response) =
            ui.allocate_exact_size(vec2(ui.available_width(), HUE_HEIGHT), Sense::click_and_drag());
        response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Slider, true, t!("color-hue")));
        if response.clicked() || response.drag_started() {
            response.request_focus();
        }
        if let Some(pointer) = response.interact_pointer_pos() {
            self.hue = (((pointer.x - strip.left()) / strip.width()).clamp(0.0, 1.0) * 359.0).round();
            self.sync_text();
        }
        if response.has_focus() {
            let (dx, dy) = arrows(ui, response.id);
            if dx + dy != 0.0 {
                self.hue = (self.hue + dx + dy).rem_euclid(360.0);
                self.sync_text();
            }
        }
        ui.painter().add(Shape::mesh(hue_mesh(strip)));
        ui.painter().rect_stroke(strip, radius, border, StrokeKind::Inside);
        let mark = Rect::from_center_size(
            pos2(strip.left() + strip.width() * self.hue / 359.0, strip.center().y),
            vec2(8.0, 18.0),
        );
        let painter = ui.painter_at(strip.expand(6.0));
        let small = CornerRadius::same(style::RADIUS_S);
        painter.rect_stroke(mark, small, Stroke::new(2.0, Color32::WHITE), StrokeKind::Inside);
        painter.rect_stroke(mark, small, Stroke::new(1.0, Color32::BLACK), StrokeKind::Outside);
        components::focus_ring(ui, &response, style::FOCUS_OFFSET);

        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = style::SPACE_1;
            caption(ui, &theme, "Hex");
            let hex = small_field(ui, &mut self.hex_text, FIELD_HEX, self.hex_invalid);
            // A modal is laid out unseen first: the focus waits for the drawn frame.
            if self.focus_hex && ui.is_visible() {
                self.focus_hex = false;
                hex.request_focus();
            }
            if hex.changed() {
                let text = self.hex_text.trim();
                let text = if text.starts_with('#') { text.to_string() } else { format!("#{text}") };
                match Hex::parse(&text.to_lowercase()) {
                    Some(color) => {
                        [self.hue, self.saturation, self.value] = rgb_to_hsv(color.0);
                        self.rgb_text = color.0.map(|part| part.to_string());
                        self.hex_invalid = false;
                    }
                    None => self.hex_invalid = true,
                }
            }
            if hex.lost_focus() && !self.hex_invalid {
                self.sync_text();
            }
            let hex = hex.on_hover_text(t!("color-hex-hint"));
            hex.widget_info(|| egui::WidgetInfo::labeled(egui::Role::TextInput, true, t!("color-hex")));
            for (index, label) in ["R", "G", "B"].into_iter().enumerate() {
                ui.add_space(style::SPACE_1);
                caption(ui, &theme, label);
                let field = small_field(ui, &mut self.rgb_text[index], FIELD_RGB, false);
                if field.changed() {
                    let mut rgb = self.shown().0;
                    rgb[index] = self.rgb_text[index].trim().parse::<u32>().unwrap_or(0).min(255) as u8;
                    [self.hue, self.saturation, self.value] = rgb_to_hsv(rgb);
                    self.hex_text = Hex(rgb).to_string();
                    self.hex_invalid = false;
                }
                if field.lost_focus() {
                    self.sync_text();
                }
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let (now, _) =
                    ui.allocate_exact_size(egui::Vec2::splat(style::CONTROL_HEIGHT_SMALL), Sense::hover());
                ui.painter().rect(now, radius, self.shown().color32(), border, StrokeKind::Inside);
            });
        });

        if self.suggestions.is_empty() {
            return;
        }
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 6.0;
            let (label, _) = ui.allocate_exact_size(vec2(ROW_LABEL, SUGGESTION), Sense::hover());
            ui.painter().text(
                label.left_center(),
                egui::Align2::LEFT_CENTER,
                t!("color-suggestions"),
                style::proportional(style::TEXT_CAPTION),
                theme.text_weak.color32(),
            );
            for color in self.suggestions.clone() {
                let (rect, response) = ui.allocate_exact_size(egui::Vec2::splat(SUGGESTION), Sense::click());
                let hint = t!("color-suggestion", color = color.to_string());
                response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, &hint));
                ui.painter().rect(
                    rect,
                    CornerRadius::same(style::RADIUS_S),
                    color.color32(),
                    border,
                    StrokeKind::Inside,
                );
                components::focus_ring(ui, &response, style::FOCUS_OFFSET);
                if response.on_hover_text(hint).clicked() {
                    self.set(color);
                }
            }
        });
    }
}

fn caption(ui: &mut egui::Ui, theme: &theme::AppTheme, text: &str) {
    let galley = ui.painter().layout_no_wrap(
        text.to_string(),
        style::proportional(style::TEXT_CAPTION),
        theme.text.color32(),
    );
    let (rect, _) =
        ui.allocate_exact_size(vec2(galley.size().x, style::CONTROL_HEIGHT_SMALL), Sense::hover());
    ui.painter().galley(
        pos2(rect.left(), rect.center().y - galley.size().y / 2.0),
        galley,
        theme.text.color32(),
    );
}

/// `.cp-fields .field`: 24 high, 12 point mono.
fn small_field(ui: &mut egui::Ui, text: &mut String, width: f32, invalid: bool) -> egui::Response {
    let theme = theme::current(ui.ctx());
    let background = ui.painter().add(Shape::Noop);
    let response = ui.add(
        egui::TextEdit::singleline(text)
            .font(style::monospace(style::TEXT_CAPTION))
            .frame(egui::Frame::NONE.inner_margin(egui::Margin::symmetric(style::SPACE_2 as i8, 0)))
            .desired_width(width)
            .min_size(vec2(0.0, style::CONTROL_HEIGHT_SMALL))
            .align(egui::Align2::LEFT_CENTER)
            .text_color(theme.text_strong.color32()),
    );
    let radius = CornerRadius::same(style::RADIUS_M);
    ui.painter().set(background, Shape::rect_filled(response.rect, radius, theme.background.color32()));
    if response.has_focus() {
        let ring = Stroke::new(style::STROKE_FOCUS, theme.accent.color32());
        ui.painter().rect_stroke(response.rect.expand(1.0), radius, ring, StrokeKind::Inside);
    } else {
        let outline = if invalid { theme.danger } else { theme.border_strong };
        let outline = Stroke::new(style::STROKE_THIN, outline.color32());
        ui.painter().rect_stroke(response.rect, radius, outline, StrokeKind::Inside);
    }
    response
}

/// The arrow keys of a focused slider, as `cpKey`: one step, ten with Shift.
/// Returns the horizontal and vertical change, up positive.
fn arrows(ui: &egui::Ui, id: egui::Id) -> (f32, f32) {
    let filter = egui::EventFilter { horizontal_arrows: true, vertical_arrows: true, ..Default::default() };
    ui.memory_mut(|memory| memory.set_focus_lock_filter(id, filter));
    ui.input_mut(|input| {
        let step = if input.modifiers.shift { 10.0 } else { 1.0 };
        let mut pressed = |key| {
            let count = input.count_and_consume_key(input.modifiers, key);
            count as f32 * step
        };
        (pressed(Key::ArrowRight) - pressed(Key::ArrowLeft), pressed(Key::ArrowUp) - pressed(Key::ArrowDown))
    })
}

const AREA_COLUMNS: usize = 24;
const AREA_ROWS: usize = 12;

/// The hue at full strength under white from the left and black from below.
fn area_mesh(rect: Rect, hue: f32) -> Mesh {
    let mut mesh = Mesh::default();
    for row in 0..=AREA_ROWS {
        for column in 0..=AREA_COLUMNS {
            let (s, v) = (column as f32 / AREA_COLUMNS as f32, 1.0 - row as f32 / AREA_ROWS as f32);
            let [r, g, b] = hsv_to_rgb(hue, s * 100.0, v * 100.0);
            mesh.colored_vertex(
                pos2(rect.left() + rect.width() * s, rect.top() + rect.height() * (1.0 - v)),
                Color32::from_rgb(r, g, b),
            );
        }
    }
    let stride = (AREA_COLUMNS + 1) as u32;
    for row in 0..AREA_ROWS as u32 {
        for column in 0..AREA_COLUMNS as u32 {
            let corner = row * stride + column;
            mesh.add_triangle(corner, corner + 1, corner + stride);
            mesh.add_triangle(corner + 1, corner + stride + 1, corner + stride);
        }
    }
    mesh
}

fn hue_mesh(rect: Rect) -> Mesh {
    const STEPS: u32 = 36;
    let mut mesh = Mesh::default();
    for step in 0..=STEPS {
        let part = step as f32 / STEPS as f32;
        let [r, g, b] = hsv_to_rgb(part * 360.0, 100.0, 100.0);
        let x = rect.left() + rect.width() * part;
        mesh.colored_vertex(pos2(x, rect.top()), Color32::from_rgb(r, g, b));
        mesh.colored_vertex(pos2(x, rect.bottom()), Color32::from_rgb(r, g, b));
    }
    for step in 0..STEPS {
        let corner = step * 2;
        mesh.add_triangle(corner, corner + 2, corner + 1);
        mesh.add_triangle(corner + 2, corner + 3, corner + 1);
    }
    mesh
}

/// `hsv2hex` of the mockup: hue in degrees, saturation and value in percent.
pub fn hsv_to_rgb(hue: f32, saturation: f32, value: f32) -> [u8; 3] {
    let (s, v) = (saturation / 100.0, value / 100.0);
    let part = |n: f32| {
        let k = (n + hue / 60.0) % 6.0;
        let level = v - v * s * k.min(4.0 - k).clamp(0.0, 1.0);
        (level * 255.0).round() as u8
    };
    [part(5.0), part(3.0), part(1.0)]
}

/// `rgb2hsv` of the mockup, rounded to whole degrees and percents.
pub fn rgb_to_hsv([r, g, b]: [u8; 3]) -> [f32; 3] {
    let (r, g, b) = (f32::from(r) / 255.0, f32::from(g) / 255.0, f32::from(b) / 255.0);
    let (max, min) = (r.max(g).max(b), r.min(g).min(b));
    let delta = max - min;
    let hue = if delta == 0.0 {
        0.0
    } else if max == r {
        ((g - b) / delta).rem_euclid(6.0)
    } else if max == g {
        (b - r) / delta + 2.0
    } else {
        (r - g) / delta + 4.0
    };
    let saturation = if max == 0.0 { 0.0 } else { delta / max };
    [(hue * 60.0).round().rem_euclid(360.0), (saturation * 100.0).round(), (max * 100.0).round()]
}

/// Black or white, whichever reads better over `color` (`onColor`).
pub fn text_over(color: Hex) -> Hex {
    let (black, white) = (Hex([0, 0, 0]), Hex([255, 255, 255]));
    if theme::contrast(color, black) >= theme::contrast(color, white) { black } else { white }
}

/// `fixColor`: `color` made lighter or darker, one value step at a time,
/// until it reaches `minimum` contrast against `background`.
pub fn fixed_color(color: Hex, background: Hex, minimum: f32) -> Hex {
    let [hue, saturation, value] = rgb_to_hsv(color.0);
    let lighter = luminance(background) < 0.18;
    let mut value = value;
    for _ in 0..=100 {
        let candidate = Hex(hsv_to_rgb(hue, saturation, value.clamp(0.0, 100.0)));
        if theme::contrast(candidate, background) >= minimum {
            return candidate;
        }
        value += if lighter { 1.0 } else { -1.0 };
    }
    if lighter { Hex([255, 255, 255]) } else { Hex([0, 0, 0]) }
}

fn luminance(color: Hex) -> f32 {
    // From the contrast against black: (L + 0.05) / 0.05.
    theme::contrast(color, Hex([0, 0, 0])) * 0.05 - 0.05
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hsv_and_rgb_round_trip_on_the_theme_colors() {
        assert_eq!(hsv_to_rgb(0.0, 100.0, 100.0), [255, 0, 0]);
        assert_eq!(hsv_to_rgb(120.0, 100.0, 100.0), [0, 255, 0]);
        assert_eq!(hsv_to_rgb(240.0, 100.0, 50.0), [0, 0, 128]);
        assert_eq!(rgb_to_hsv([255, 0, 0]), [0.0, 100.0, 100.0]);
        assert_eq!(rgb_to_hsv([0, 0, 0]), [0.0, 0.0, 0.0]);
        assert_eq!(rgb_to_hsv([255, 255, 255]), [0.0, 0.0, 100.0]);
        let [h, s, v] = rgb_to_hsv([0x52, 0xaa, 0xab]);
        assert_eq!([h, s, v], [181.0, 52.0, 67.0]);
    }

    #[test]
    fn text_over_a_color_is_black_or_white() {
        assert_eq!(text_over(Hex([0xde, 0xb7, 0x75])), Hex([0, 0, 0]));
        assert_eq!(text_over(Hex([0x1f, 0x2a, 0x6b])), Hex([255, 255, 255]));
    }

    #[test]
    fn a_fixed_color_reaches_the_minimum_contrast() {
        let (dark, light) = (Hex([0x19, 0x1d, 0x1d]), Hex([0xf2, 0xf6, 0xf6]));
        let low = Hex([0x20, 0x30, 0x30]);
        assert!(theme::contrast(low, dark) < 3.0);
        let fixed = fixed_color(low, dark, 3.0);
        assert!(theme::contrast(fixed, dark) >= 3.0);
        let pale = Hex([0xe0, 0xf0, 0xf0]);
        assert!(theme::contrast(fixed_color(pale, light, 3.0), light) >= 3.0);
        let fine = Hex([0x52, 0xaa, 0xab]);
        assert_eq!(fixed_color(fine, dark, 3.0), Hex(hsv_to_rgb(181.0, 52.0, 67.0)));
    }
}
