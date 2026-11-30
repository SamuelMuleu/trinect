//! Start screen: folder tree on the left, connections on the right, search
//! on top. Returns what the user asked for; the app does it.

use eframe::egui::{self, Align2, Color32, CornerRadius, Key, Sense, Stroke, StrokeKind, vec2};

use crate::catalog::{Catalog, Connection, FOLDER_SEPARATOR};
use crate::components;
use crate::i18n::t;
use crate::icons::Icon;
use crate::style;
use crate::theme;

pub enum CatalogAction {
    Open(String),
    New,
    Edit(String),
    Duplicate(String),
    Delete(String),
    Move(String, String),
    NewFolder(String),
    DeleteFolder(String),
    QuickConnect,
    Import,
    Export,
    Settings,
    /// Thumbnails of the VNC connections listed.
    Grid,
}

#[derive(Default)]
pub struct CatalogView {
    pub query: String,
    /// Empty shows every connection.
    pub folder: String,
    pub selected: Option<String>,
    /// Text of the new folder being typed, with its parent.
    new_folder: Option<(String, String)>,
}

const ROW_HEIGHT: f32 = style::CATALOG_ROW_HEIGHT;

impl CatalogView {
    /// `keyboard` is false while a dialog is open over the screen;
    /// `tab_bar` draws the tabs over the toolbar, right of the folders.
    pub fn show(
        &mut self,
        ui: &mut egui::Ui,
        catalog: &Catalog,
        keyboard: bool,
        tab_bar: impl FnOnce(&mut egui::Ui),
    ) -> Option<CatalogAction> {
        let mut action = None;
        let mut search_id = None;
        egui::Panel::left("catalog-folders").resizable(true).default_size(style::FOLDERS_PANEL).show(
            ui,
            |ui| {
                ui.add_space(style::SPACE_2);
                egui::ScrollArea::vertical().show(ui, |ui| self.folders_ui(ui, catalog, &mut action));
            },
        );

        egui::Panel::top("tab-bar")
            .exact_size(style::TAB_BAR_HEIGHT)
            .resizable(false)
            .frame(egui::Frame::NONE.fill(theme::current(ui.ctx()).panel.color32()))
            .show(ui, tab_bar);
        egui::Panel::top("catalog-toolbar").show(ui, |ui| {
            ui.add_space(style::SPACE_2);
            ui.horizontal(|ui| {
                ui.heading("ShellView");
                ui.add_space(style::SPACE_3);
                let search = components::field(
                    ui,
                    egui::TextEdit::singleline(&mut self.query)
                        .hint_text(t!("catalog-search-hint"))
                        .desired_width(style::FIELD_SEARCH),
                    None,
                );
                search_id = Some(search.id);
                if !self.query.is_empty()
                    && components::icon_button(ui, Icon::X, t!("catalog-clear-search")).clicked()
                {
                    self.query.clear();
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.add(components::button(t!("catalog-settings"))).clicked() {
                        action = Some(CatalogAction::Settings);
                    }
                    ui.menu_button(t!("catalog-file-menu"), |ui| {
                        if ui.button(t!("catalog-import")).clicked() {
                            action = Some(CatalogAction::Import);
                        }
                        if ui.button(t!("catalog-export")).clicked() {
                            action = Some(CatalogAction::Export);
                        }
                    });
                    if ui
                        .add(components::button(t!("catalog-grid")))
                        .on_hover_text(t!("catalog-grid-hint"))
                        .clicked()
                    {
                        action = Some(CatalogAction::Grid);
                    }
                    if ui.add(components::button(t!("catalog-quick-connect"))).clicked() {
                        action = Some(CatalogAction::QuickConnect);
                    }
                    if ui.add(components::primary(t!("catalog-new-connection"))).clicked() {
                        action = Some(CatalogAction::New);
                    }
                });
            });
            ui.add_space(style::SPACE_2);
        });

        let visible = catalog.filtered(&self.folder, &self.query);
        if !visible.iter().any(|connection| Some(&connection.id) == self.selected.as_ref()) {
            self.selected = visible.first().map(|connection| connection.id.clone());
        }
        egui::CentralPanel::default().show(ui, |ui| {
            let title =
                if self.folder.is_empty() { t!("catalog-all-connections") } else { self.folder.clone() };
            ui.horizontal(|ui| {
                ui.label(egui::RichText::new(title).strong());
                ui.weak(t!(
                    "catalog-shown-of-total",
                    shown = visible.len(),
                    total = catalog.connections.len()
                ));
            });
            ui.add_space(style::SPACE_1);
            if visible.is_empty() {
                ui.add_space(style::SPACE_EMPTY);
                ui.vertical_centered(|ui| {
                    ui.weak(if catalog.connections.is_empty() {
                        t!("catalog-empty")
                    } else {
                        t!("catalog-nothing-found")
                    });
                });
                return;
            }
            egui::ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
                for connection in &visible {
                    self.row_ui(ui, catalog, connection, &mut action);
                }
            });
        });

        if keyboard && action.is_none() {
            action = self.keys(ui.ctx(), &visible, search_id);
        }
        action
    }

    fn keys(
        &mut self,
        ctx: &egui::Context,
        visible: &[&Connection],
        search_id: Option<egui::Id>,
    ) -> Option<CatalogAction> {
        let focused = ctx.memory(|memory| memory.focused());
        // Another text field has the keys; the search box lets Enter and the
        // arrows through, so typing and opening flow without the mouse.
        if focused.is_some() && focused != search_id {
            return None;
        }
        let (enter, up, down, find) = ctx.input_mut(|input| {
            (
                input.consume_key(egui::Modifiers::NONE, Key::Enter),
                input.consume_key(egui::Modifiers::NONE, Key::ArrowUp),
                input.consume_key(egui::Modifiers::NONE, Key::ArrowDown),
                input.consume_key(egui::Modifiers::COMMAND, Key::F),
            )
        });
        if find && let Some(id) = search_id {
            ctx.memory_mut(|memory| memory.request_focus(id));
        }
        let index = visible.iter().position(|connection| Some(&connection.id) == self.selected.as_ref());
        let step = |index: usize| visible.get(index).map(|connection| connection.id.clone());
        match index {
            Some(index) if down => self.selected = step((index + 1).min(visible.len() - 1)),
            Some(index) if up => self.selected = step(index.saturating_sub(1)),
            _ => {}
        }
        if enter { self.selected.clone().map(CatalogAction::Open) } else { None }
    }

    fn folders_ui(&mut self, ui: &mut egui::Ui, catalog: &Catalog, action: &mut Option<CatalogAction>) {
        let all = components::nav_item(
            ui,
            t!("catalog-all-connections-count", count = catalog.connections.len()),
            self.folder.is_empty(),
        );
        if all.clicked() {
            self.folder.clear();
        }
        all.context_menu(|ui| {
            if ui.button(t!("catalog-new-folder")).clicked() {
                self.new_folder = Some((String::new(), String::new()));
            }
        });
        for folder in &catalog.folders {
            let depth = folder.matches(FOLDER_SEPARATOR).count();
            let name = folder.rsplit(FOLDER_SEPARATOR).next().unwrap_or(folder);
            let count = catalog.connections.iter().filter(|connection| connection.in_folder(folder)).count();
            let response = ui
                .horizontal(|ui| {
                    ui.add_space(style::SPACE_3 + style::TREE_INDENT * depth as f32);
                    components::nav_item(
                        ui,
                        t!("catalog-folder-row", name = name, count = count),
                        self.folder == *folder,
                    )
                })
                .inner;
            if response.clicked() {
                self.folder = folder.clone();
            }
            response.context_menu(|ui| {
                if ui.button(t!("catalog-new-subfolder")).clicked() {
                    self.new_folder = Some((folder.clone(), String::new()));
                }
                let delete = ui
                    .add_enabled(count == 0, egui::Button::new(t!("catalog-delete-folder")))
                    .on_disabled_hover_text(t!("catalog-delete-folder-disabled"));
                if delete.clicked() {
                    *action = Some(CatalogAction::DeleteFolder(folder.clone()));
                }
            });
        }
        ui.add_space(style::SPACE_2);
        if let Some((parent, name)) = &mut self.new_folder {
            let label = if parent.is_empty() {
                t!("catalog-new-folder")
            } else {
                t!("catalog-new-folder-in", parent = parent.as_str())
            };
            ui.weak(label);
            let field = components::field(ui, egui::TextEdit::singleline(name), None);
            field.request_focus();
            let submitted = field.lost_focus() && ui.input(|input| input.key_pressed(Key::Enter));
            let cancelled = ui.input(|input| input.key_pressed(Key::Escape));
            if submitted && !name.trim().is_empty() {
                let path = if parent.is_empty() {
                    name.trim().to_string()
                } else {
                    format!("{parent}{FOLDER_SEPARATOR}{}", name.trim())
                };
                *action = Some(CatalogAction::NewFolder(path));
            }
            if submitted || cancelled {
                self.new_folder = None;
            }
        } else if ui.add(components::ghost(t!("catalog-add-folder")).small()).clicked() {
            self.new_folder = Some((String::new(), String::new()));
        }
    }

    fn row_ui(
        &mut self,
        ui: &mut egui::Ui,
        catalog: &Catalog,
        connection: &Connection,
        action: &mut Option<CatalogAction>,
    ) {
        let selected = self.selected.as_ref() == Some(&connection.id);
        let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), ROW_HEIGHT), Sense::click());
        let visuals = ui.visuals();
        let painter = ui.painter_at(rect);
        let fill = if selected {
            visuals.selection.bg_fill.gamma_multiply(0.35)
        } else if response.hovered() {
            visuals.widgets.hovered.weak_bg_fill
        } else {
            Color32::TRANSPARENT
        };
        let inner = rect.shrink2(vec2(2.0, 2.0));
        painter.rect(inner, CornerRadius::same(style::RADIUS_L), fill, Stroke::NONE, StrokeKind::Inside);
        if selected {
            let bar = egui::Rect::from_min_size(inner.min, vec2(3.0, inner.height()));
            painter.rect_filled(bar, CornerRadius::same(style::RADIUS_S), visuals.selection.bg_fill);
        }
        let text = visuals.strong_text_color();
        let weak = visuals.weak_text_color();
        let left = inner.left() + 14.0;
        let name = painter.text(
            egui::pos2(left, inner.top() + 8.0),
            Align2::LEFT_TOP,
            &connection.name,
            style::proportional(style::TEXT_EMPHASIS),
            text,
        );
        painter.text(
            egui::pos2(name.right() + 10.0, inner.top() + 10.0),
            Align2::LEFT_TOP,
            &connection.host,
            style::monospace(style::TEXT_CAPTION),
            weak,
        );
        let mut x = left;
        let line = inner.top() + 30.0;
        if !connection.folder.is_empty() && self.folder != connection.folder {
            let folder = painter.text(
                egui::pos2(x, line),
                Align2::LEFT_TOP,
                &connection.folder,
                style::proportional(style::TEXT_CAPTION),
                weak,
            );
            x = folder.right() + 10.0;
        }
        for tag in &connection.tags {
            let tag = painter.text(
                egui::pos2(x, line),
                Align2::LEFT_TOP,
                format!("#{tag}"),
                style::proportional(style::TEXT_CAPTION),
                visuals.hyperlink_color,
            );
            x = tag.right() + 8.0;
        }
        let services = connection.services;
        let mut right = inner.right() - 12.0;
        for (on, label) in [(services.ssh, "SSH"), (services.vnc, "VNC"), (services.sftp, "SFTP")] {
            if on {
                right = badge(&painter, right, inner.center().y, label, visuals);
            }
        }

        if response.clicked() {
            self.selected = Some(connection.id.clone());
        }
        if response.double_clicked() {
            *action = Some(CatalogAction::Open(connection.id.clone()));
        }
        response.context_menu(|ui| {
            self.selected = Some(connection.id.clone());
            let id = &connection.id;
            if ui.button(t!("catalog-open")).clicked() {
                *action = Some(CatalogAction::Open(id.clone()));
            }
            if ui.button(t!("catalog-edit")).clicked() {
                *action = Some(CatalogAction::Edit(id.clone()));
            }
            if ui.button(t!("catalog-duplicate")).clicked() {
                *action = Some(CatalogAction::Duplicate(id.clone()));
            }
            ui.menu_button(t!("catalog-move-to-folder"), |ui| {
                for folder in std::iter::once("").chain(catalog.folders.iter().map(String::as_str)) {
                    let label = if folder.is_empty() { t!("catalog-root") } else { folder.to_string() };
                    let button = ui.add_enabled(folder != connection.folder, egui::Button::new(label));
                    if button.clicked() {
                        *action = Some(CatalogAction::Move(id.clone(), folder.to_string()));
                    }
                }
            });
            ui.separator();
            if ui.button(t!("catalog-delete")).clicked() {
                *action = Some(CatalogAction::Delete(id.clone()));
            }
        });
    }
}

/// Draws a service badge ending at `right`; returns where the next one ends.
fn badge(painter: &egui::Painter, right: f32, center_y: f32, label: &str, visuals: &egui::Visuals) -> f32 {
    let galley = painter.layout_no_wrap(
        label.to_string(),
        style::monospace(style::TEXT_LABEL),
        visuals.strong_text_color(),
    );
    let size = galley.size() + 2.0 * style::BADGE_PADDING;
    let rect = egui::Rect::from_min_size(egui::pos2(right - size.x, center_y - size.y / 2.0), size);
    painter.rect(
        rect,
        CornerRadius::same(style::RADIUS_M),
        visuals.extreme_bg_color,
        Stroke::new(style::STROKE_THIN, visuals.widgets.noninteractive.bg_stroke.color),
        StrokeKind::Inside,
    );
    painter.galley(rect.min + style::BADGE_PADDING, galley, visuals.strong_text_color());
    rect.left() - 6.0
}
