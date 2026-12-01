//! Grid: one tile per connection with the last screen kept when its VNC
//! session closed. It reads files only and never connects; live screens
//! are the wall's (F4).

use chrono::{Local, TimeZone};

use super::*;
use crate::snapshot::{self, Gallery};

const LINE_1: f32 = 32.0;
const LINE_2: f32 = 24.0;
const LINE_3: f32 = 20.0;
/// Width of the three service bars.
const SERVICES_WIDTH: f32 = 32.0;

/// Tiles that fit in `width`, each at least `TILE_MIN_WIDTH` wide, as the
/// mockup's `repeat(auto-fill, minmax(208px, 1fr))`.
pub fn columns(width: f32) -> usize {
    (((width + style::TILE_GAP) / (style::TILE_MIN_WIDTH + style::TILE_GAP)).floor() as usize).max(1)
}

/// The tiles of one group: those with a screen, then those without.
pub struct Section<'a> {
    /// `None` when the filter shows every connection without groups.
    pub folder: Option<&'a str>,
    pub screens: Vec<&'a Connection>,
    pub plain: Vec<&'a Connection>,
}

pub fn sections<'a>(visible: &[&'a Connection], flat: bool) -> Vec<Section<'a>> {
    let mut sections: Vec<Section<'a>> = Vec::new();
    for &connection in visible {
        let folder = (!flat).then_some(connection.folder.as_str());
        if sections.last().is_none_or(|section| section.folder != folder) {
            sections.push(Section { folder, screens: Vec::new(), plain: Vec::new() });
        }
        let section = sections.last_mut().expect("pushed above");
        if connection.services.vnc {
            section.screens.push(connection);
        } else {
            section.plain.push(connection);
        }
    }
    sections
}

/// "imagem de hoje 14:32", "de ontem", "de 28/11", in local time.
pub fn snapshot_when(taken: u64, now: u64) -> String {
    let local = |seconds: u64| Local.timestamp_opt(seconds as i64, 0).single();
    let (Some(taken), Some(now)) = (local(taken), local(now)) else { return String::new() };
    let time = taken.format("%H:%M").to_string();
    match (now.date_naive() - taken.date_naive()).num_days() {
        0 => t!("catalog-snapshot-today", time = time),
        1 => t!("catalog-snapshot-yesterday", time = time),
        _ => t!("catalog-snapshot-day", day = taken.format("%d/%m").to_string(), time = time),
    }
}

impl CatalogView {
    /// Draws the grid and returns its tiles in the order the keys walk.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn grid_ui<'a>(
        &mut self,
        ui: &mut egui::Ui,
        catalog: &Catalog,
        gallery: &mut Gallery,
        theme: &AppTheme,
        visible: &[&'a Connection],
        state: &dyn Fn(&str) -> RowState,
        color_of: &dyn Fn(&str) -> Color32,
        action: &mut Option<CatalogAction>,
    ) -> Vec<&'a Connection> {
        let sections = sections(visible, self.filter.is_flat());
        let order: Vec<&Connection> = sections
            .iter()
            .filter(|section| section.folder.is_none_or(|folder| !self.collapsed.contains(folder)))
            .flat_map(|section| section.screens.iter().chain(&section.plain).copied())
            .collect();
        let mut rects = Vec::new();
        egui::ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
            ui.spacing_mut().item_spacing = vec2(style::TILE_GAP, ROW_GAP);
            let width = ui.available_width();
            let count = columns(width);
            let tile_width = (width - style::TILE_GAP * (count - 1) as f32) / count as f32;
            for section in &sections {
                if let Some(folder) = section.folder {
                    let total = section.screens.len() + section.plain.len();
                    self.section_ui(ui, catalog, theme, folder, total, color_of, action);
                    if self.collapsed.contains(folder) {
                        continue;
                    }
                }
                for (tiles, compact) in [(&section.screens, false), (&section.plain, true)] {
                    if tiles.is_empty() {
                        continue;
                    }
                    ui.add_space(if compact { 0.0 } else { style::SPACE_3 });
                    for row in tiles.chunks(count) {
                        ui.horizontal(|ui| {
                            for &connection in row {
                                let rect = self.tile_ui(
                                    ui,
                                    catalog,
                                    gallery,
                                    theme,
                                    connection,
                                    state(&connection.id),
                                    tile_width,
                                    compact,
                                    &order,
                                    action,
                                );
                                rects.push((connection.id.clone(), rect));
                            }
                        });
                        ui.add_space(style::TILE_GAP - ROW_GAP);
                    }
                    ui.add_space(style::SPACE_2 - style::TILE_GAP);
                }
            }
        });
        self.tile_rects = rects;
        order
    }

    #[allow(clippy::too_many_arguments)]
    fn tile_ui(
        &mut self,
        ui: &mut egui::Ui,
        catalog: &Catalog,
        gallery: &mut Gallery,
        theme: &AppTheme,
        connection: &Connection,
        state: RowState,
        width: f32,
        compact: bool,
        order: &[&Connection],
        action: &mut Option<CatalogAction>,
    ) -> Rect {
        let id = &connection.id;
        let thumb_height =
            if compact { 0.0 } else { ((width - 2.0) * 3.0 / 4.0).round() + style::STROKE_THIN };
        let height =
            2.0 * style::STROKE_THIN + thumb_height + LINE_1 + LINE_2 + if compact { 0.0 } else { LINE_3 };
        let (rect, response) = ui.allocate_exact_size(vec2(width, height), Sense::click_and_drag());
        let picked = self.picked.contains(id);
        let cursor = !self.quick_selected && self.selected.as_ref() == Some(id);
        if cursor && self.scroll_to_cursor {
            ui.scroll_to_rect(rect, None);
            self.scroll_to_cursor = false;
        }
        let painter = ui.painter_at(rect.expand(2.0));
        let radius = CornerRadius::same(style::RADIUS_M);
        painter.rect_filled(rect, radius, theme.surface.color32());
        let inner = rect.shrink(style::STROKE_THIN);
        let weak = theme.text_weak.color32();
        let caption = style::proportional(style::TEXT_CAPTION);

        let mut when = last_used(connection.last_used);
        if !compact {
            let thumb =
                Rect::from_min_size(inner.min, vec2(inner.width(), thumb_height - style::STROKE_THIN));
            let top = CornerRadius { nw: style::RADIUS_M - 1, ne: style::RADIUS_M - 1, sw: 0, se: 0 };
            let shown = gallery.get(ui.ctx(), id);
            match shown {
                Some(shown) => {
                    painter.rect_filled(thumb, top, Color32::BLACK);
                    let size = shown.texture.size_vec2();
                    let scale = (thumb.width() / size.x).min(thumb.height() / size.y);
                    let image = Rect::from_min_size(thumb.min, size * scale);
                    let uv = Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0));
                    painter.image(shown.texture.id(), image, uv, Color32::WHITE);
                }
                None => {
                    painter.rect_filled(thumb, top, theme.panel.color32());
                    let center = thumb.center();
                    let lines = [t!("catalog-tile-no-snapshot"), t!("catalog-tile-no-snapshot-note")];
                    for (text, dy) in lines.into_iter().zip([-9.0, 9.0]) {
                        painter.text(
                            center + vec2(0.0, dy),
                            Align2::CENTER_CENTER,
                            text,
                            caption.clone(),
                            weak,
                        );
                    }
                }
            }
            let line = thumb.bottom() + style::STROKE_THIN / 2.0;
            painter.hline(inner.x_range(), line, Stroke::new(style::STROKE_THIN, theme.border.color32()));
            let l3 = Rect::from_min_size(
                Pos2::new(inner.left(), inner.top() + thumb_height + LINE_1 + LINE_2),
                vec2(inner.width(), LINE_3),
            );
            let text = match shown {
                Some(shown) => snapshot_when(shown.taken, snapshot::now()),
                None => t!("catalog-tile-no-snapshot-short"),
            };
            if let Some(shown) = shown {
                when = t!("catalog-tile-not-now", when = snapshot_when(shown.taken, snapshot::now()));
            }
            let clip = painter.with_clip_rect(l3);
            let galley = elided(&clip, text, caption.clone(), weak, l3.width() - 2.0 * style::SPACE_2);
            clip.galley(Pos2::new(l3.left() + style::SPACE_2, l3.top()), galley, weak);
        }

        // First line: star, name, services and Open.
        let l1 = Rect::from_min_size(
            Pos2::new(inner.left(), inner.top() + thumb_height),
            vec2(inner.width(), LINE_1),
        );
        let star_cell = Rect::from_min_size(
            Pos2::new(l1.left() + style::SPACE_1, l1.center().y - style::CONTROL_HEIGHT_SMALL / 2.0),
            vec2(style::CONTROL_HEIGHT_SMALL, style::CONTROL_HEIGHT_SMALL),
        );
        let star_color = if connection.favorite { theme.warn.color32() } else { weak };
        let star =
            Rect::from_center_size(star_cell.center(), vec2(style::ICON_SIZE_SMALL, style::ICON_SIZE_SMALL));
        icons::paint(&painter, star, Icon::Star, star_color);
        components::high_contrast_outline(ui, theme, star_cell, false);
        let mut right = l1.right() - style::SPACE_2;
        let show_open = (response.hovered() || picked || cursor) && self.picked.len() <= 1;
        let mut open_clicked = false;
        if show_open {
            let label =
                if state.is_session() { t!("catalog-tile-go-to-tab") } else { t!("catalog-tile-open") };
            let galley =
                painter.layout_no_wrap(label.clone(), style::proportional(style::TEXT_CAPTION), weak);
            let button_width = galley.size().x + 2.0 * style::SPACE_2;
            let button = Rect::from_min_size(
                Pos2::new(right - button_width, l1.center().y - style::CONTROL_HEIGHT_SMALL / 2.0),
                vec2(button_width, style::CONTROL_HEIGHT_SMALL),
            );
            open_clicked = ui.put(button, components::button(label).small()).clicked();
            right = button.left() - 6.0;
        }
        services_cell(&painter, theme, Pos2::new(right - SERVICES_WIDTH + 4.0, l1.center().y), connection);
        right -= SERVICES_WIDTH + 6.0;
        let name_left = star_cell.right() + 6.0;
        let name_rect = Rect::from_x_y_ranges(name_left..=right, l1.y_range());
        cell_text(
            &painter.with_clip_rect(name_rect),
            name_rect.translate(vec2(-CELL_PADDING, 0.0)),
            &connection.name,
            style::strong(style::TEXT_BODY),
            theme.text_strong.color32(),
        );

        // Second line: host (with the user when there is no screen) and state.
        let l2 = Rect::from_min_size(Pos2::new(inner.left(), l1.bottom()), vec2(inner.width(), LINE_2));
        let y = l2.top() + (LINE_2 - style::SPACE_1) / 2.0;
        let state_width = style::STATE_DOT
            + 6.0
            + painter.layout_no_wrap(state_text(state), caption.clone(), weak).size().x;
        let state_left = (l2.right() - style::SPACE_2 - state_width).max(l2.left() + style::SPACE_2);
        let host_rect = Rect::from_x_y_ranges(l2.left() + style::SPACE_2..=state_left - 6.0, l2.y_range());
        let host_clip = painter.with_clip_rect(host_rect);
        let mut x = host_rect.left();
        if compact && !connection.ssh.user.is_empty() {
            let user = format!("{}@", connection.ssh.user);
            let galley =
                elided(&host_clip, user, style::monospace(style::TEXT_MONO), weak, host_rect.width() / 2.0);
            let size = galley.size();
            host_clip.galley(Pos2::new(x, y - size.y / 2.0), galley, weak);
            x += size.x;
        }
        let host = elided(
            &host_clip,
            connection.host.clone(),
            style::monospace(style::TEXT_MONO),
            theme.text.color32(),
            host_rect.right() - x,
        );
        let jump = crate::target::Jump::resolve(&connection.ssh.jump, &catalog.connections);
        let host = if jump.is_some() {
            elided(
                &host_clip,
                connection.host.clone(),
                style::monospace(style::TEXT_MONO),
                theme.text.color32(),
                host_rect.right() - x - 18.0,
            )
        } else {
            host
        };
        let host_right = x + host.size().x;
        host_clip.galley(Pos2::new(x, y - host.size().y / 2.0), host, theme.text.color32());
        if let Some(jump) = jump {
            let icon = Rect::from_min_size(Pos2::new(host_right + 6.0, y - 6.0), vec2(12.0, 12.0));
            icons::paint(&host_clip, icon, Icon::Route, theme.text_weak.color32());
            if response.hovered() && icon.contains(ui.ctx().pointer_hover_pos().unwrap_or_default()) {
                response.clone().on_hover_text(t!("catalog-via-tile", label = jump.label.clone()));
            }
        }
        state_cell(&painter.with_clip_rect(l2), theme, Pos2::new(state_left, y), state);

        let border = if picked {
            theme.accent.color32()
        } else if response.hovered() {
            theme.border_strong.color32()
        } else {
            theme.border.color32()
        };
        painter.rect_stroke(rect, radius, Stroke::new(style::STROKE_THIN, border), StrokeKind::Inside);
        if picked {
            painter.rect_stroke(rect, radius, Stroke::new(style::STROKE_THIN, border), StrokeKind::Outside);
        }
        if cursor && self.picked.len() > 1 && ui.memory(|memory| memory.focused().is_none()) {
            painter.rect_stroke(
                rect,
                radius,
                Stroke::new(style::STROKE_FOCUS, theme.accent.color32()),
                StrokeKind::Outside,
            );
        }
        components::focus_ring(ui, &response, style::STROKE_THIN);

        let mut hint = vec![connection.name.clone(), connection.host.clone()];
        if compact {
            hint.push(t!("catalog-tile-no-screen"));
        }
        hint.push(when);
        let response = response.on_hover_text(hint.join(" · "));
        if open_clicked {
            *action = Some(CatalogAction::Open(id.clone()));
        }
        self.item_interaction(
            ui,
            catalog,
            connection,
            &response,
            picked,
            star_cell,
            Rect::NOTHING,
            order,
            action,
        );
        rect
    }

    /// Up and Down in the grid go to the tile of the next row nearest to
    /// the cursor's column, as `moveSel` in the mockup.
    pub(super) fn grid_vertical(&self, from: &str, down: bool) -> Option<String> {
        let current = self.tile_rects.iter().find(|(id, _)| id == from)?.1;
        let rows = self.tile_rects.iter().filter(|(_, rect)| {
            if down { rect.top() > current.top() + 4.0 } else { rect.top() < current.top() - 4.0 }
        });
        let row_top =
            rows.map(|(_, rect)| rect.top()).reduce(|a, b| if down { a.min(b) } else { a.max(b) })?;
        self.tile_rects
            .iter()
            .filter(|(_, rect)| (rect.top() - row_top).abs() < 4.0)
            .min_by(|(_, a), (_, b)| {
                let distance = |rect: &Rect| (rect.center().x - current.center().x).abs();
                distance(a).total_cmp(&distance(b))
            })
            .map(|(id, _)| id.clone())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn columns_fit_the_minimum_tile_width() {
        assert_eq!(columns(100.0), 1);
        assert_eq!(columns(208.0), 1);
        assert_eq!(columns(2.0 * 208.0 + 12.0 - 0.5), 1);
        assert_eq!(columns(2.0 * 208.0 + 12.0), 2);
        // 1440 px window: sidebar 232 and 16 on each side leave 1176.
        assert_eq!(columns(1176.0), 5);
        // 720 px window with the rail: 720 - 44 - 32.
        assert_eq!(columns(644.0), 2);
    }
}
