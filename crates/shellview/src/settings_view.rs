//! Preferences screen. Changes apply at once and are saved by the app; the
//! VNC and SSH options take effect on the next connection.

use std::path::PathBuf;

use eframe::egui::{self, KeyboardShortcut};
use shellview_ssh::known_hosts;

use crate::catalog::{Catalog, SavedCommand};
use crate::components;
use crate::fonts::MonoFont;
use crate::i18n::t;
use crate::icons::Icon;
use crate::prefs::{
    FONT_SIZES, LAYOUT_WIDTH_MAX, Language, Layout, Preferences, RELEASE_KEYS, SCROLLBACK_LINES,
    ThumbnailQuality, ThumbnailRate, release_key_label,
};
use crate::session_layout;
use crate::shortcuts::{self, Action, Check, Shortcuts};
use crate::style;
use crate::theme::{self, AppTheme, Hex, TerminalTheme};
use crate::theme_editor::{Outcome, ThemeEditor};

const APP_NAME: &str = "shellview";
const VERSION: &str = env!("CARGO_PKG_VERSION");
const LICENSE: &str = env!("CARGO_PKG_LICENSE");
const REPOSITORY: &str = env!("CARGO_PKG_REPOSITORY");

#[derive(Default)]
pub struct SettingsView {
    known_hosts_text: String,
    keys_dir_text: String,
    host_keys: Option<Result<Vec<known_hosts::Entry>, String>>,
    error: Option<String>,
    /// Name field of the edited terminal theme: the theme it belongs to and
    /// the text typed, applied once it is a free name.
    terminal_theme_name: (String, String),
    /// The action whose next key press becomes its shortcut.
    recording: Option<Action>,
    /// What the last recorded combination ran into, under its row.
    shortcut_check: Option<(Action, KeyboardShortcut, Check)>,
    /// Path typed to import a theme file.
    theme_import: String,
    /// Result of the last theme export or import: `true` when it worked.
    theme_message: Option<(bool, String)>,
    pane: Pane,
    /// The theme editor, drawn in place of the settings while open.
    editor: Option<ThemeEditor>,
    /// "Restore default settings" waits for the second click.
    confirm_restore: bool,
    /// The preferences before a restore, for the app to offer Undo.
    restored: Option<Preferences>,
    /// "Restore the default layout" waits for the second click.
    confirm_layout: bool,
    /// The layout before its restore, for the app to offer Undo.
    layout_restored: Option<Layout>,
    /// A saved command changed this frame; the app saves the catalog.
    commands_changed: bool,
    /// Name of the command deleted this frame, for the app to offer Undo.
    command_deleted: Option<String>,
    /// The team being synced, set by the app before `show`.
    pub team_syncing: Option<String>,
    /// "Adicionar catálogo da equipe" form, while open.
    team_form: Option<TeamForm>,
    /// The team whose removal waits for the confirmation.
    team_removing: Option<String>,
    team_request: Option<TeamRequest>,
}

/// What the Team pane asks the app to do.
pub enum TeamRequest {
    Add(crate::team::Source),
    Sync(String),
    Remove(String),
}

#[derive(Default)]
struct TeamForm {
    name: String,
    git: bool,
    source: String,
    editable: bool,
}

impl SettingsView {
    pub fn new(prefs: &Preferences) -> Self {
        let text =
            |path: &Option<PathBuf>| path.as_ref().map(|path| path.display().to_string()).unwrap_or_default();
        Self {
            known_hosts_text: text(&prefs.known_hosts),
            keys_dir_text: text(&prefs.ssh_keys_dir),
            host_keys: None,
            error: None,
            terminal_theme_name: Default::default(),
            recording: None,
            shortcut_check: None,
            theme_import: String::new(),
            theme_message: None,
            pane: Pane::default(),
            editor: None,
            confirm_restore: false,
            restored: None,
            confirm_layout: false,
            layout_restored: None,
            commands_changed: false,
            command_deleted: None,
            team_syncing: None,
            team_form: None,
            team_removing: None,
            team_request: None,
        }
    }

    /// Opens on `pane`, as "Editar comandos…" of the terminal does.
    pub fn at(prefs: &Preferences, pane: Pane) -> Self {
        Self { pane, ..Self::new(prefs) }
    }

    /// Whether the saved commands changed, and the name of one deleted,
    /// since the last call.
    pub fn take_team_request(&mut self) -> Option<TeamRequest> {
        self.team_request.take()
    }

    pub fn take_command_changes(&mut self) -> (bool, Option<String>) {
        (std::mem::take(&mut self.commands_changed), self.command_deleted.take())
    }

    /// The settings window, over the catalog or a session; returns `false`
    /// once the user closes it. `fonts` is `None` while the installed fonts
    /// are still being read.
    pub fn show(
        &mut self,
        ctx: &egui::Context,
        prefs: &mut Preferences,
        fonts: Option<&[MonoFont]>,
        catalog: &mut Catalog,
    ) -> bool {
        if let Some(editor) = &mut self.editor {
            match editor.show(ctx, prefs) {
                Outcome::Open => {}
                Outcome::Close => self.editor = None,
                Outcome::Saved(message) => {
                    self.editor = None;
                    self.theme_message = Some((true, message));
                }
            }
            return true;
        }
        // Esc while recording cancels the recording, not the window.
        let recording = self.recording.is_some();
        let mut open = true;
        let response = components::dialog(ctx, egui::Id::unique("settings"), style::SETTINGS_WIDTH, |ui| {
            if components::dialog_header(ui, Icon::Settings, &t!("settings-title"), None, true) {
                open = false;
            }
            ui.horizontal_top(|ui| {
                self.nav_ui(ui);
                let line = ui.cursor().left();
                ui.painter().vline(
                    line,
                    ui.min_rect().y_range(),
                    egui::Stroke::new(style::STROKE_THIN, theme::current(ui.ctx()).border.color32()),
                );
                // The modal does not bound the row, so the pane takes what the
                // window has left after the section column.
                let width = style::SETTINGS_WIDTH - style::SETTINGS_NAV_WIDTH - style::STROKE_THIN;
                let size = egui::vec2(width, style::SETTINGS_WINDOW_HEIGHT);
                ui.allocate_ui_with_layout(size, egui::Layout::top_down(egui::Align::Min), |ui| {
                    ui.set_min_size(size);
                    egui::ScrollArea::vertical()
                        .id_salt(("settings-pane", self.pane))
                        .max_height(style::SETTINGS_WINDOW_HEIGHT)
                        .auto_shrink(false)
                        .show(ui, |ui| {
                            components::dialog_body(ui, |ui| self.pane_ui(ui, prefs, fonts, catalog));
                        });
                });
            });
        });
        if response.should_close() && !recording {
            open = false;
        }
        open
    }

    /// The preferences replaced by the last restore, once.
    pub fn take_restored(&mut self) -> Option<Preferences> {
        self.restored.take()
    }

    /// The layout replaced by the last layout restore, once.
    pub fn take_layout_restored(&mut self) -> Option<Layout> {
        self.layout_restored.take()
    }

    fn layout_ui(&mut self, ui: &mut egui::Ui, prefs: &mut Preferences) {
        let width = |ui: &mut egui::Ui, value: &mut f32, position: usize| {
            let range = session_layout::COLUMN_MIN[position]..=LAYOUT_WIDTH_MAX;
            ui.add(egui::DragValue::new(value).range(range).speed(1).suffix(" px"));
        };
        let height = |ui: &mut egui::Ui, value: &mut f32| {
            let range = session_layout::ROW_MIN..=session_layout::ROW_MAX;
            ui.add(egui::DragValue::new(value).range(range).speed(1).suffix(" px"));
        };
        let layout = &mut prefs.layout;
        section(ui, &t!("settings-layout-title"));
        egui::Grid::new("layout").num_columns(2).spacing(style::GRID_SETTINGS).show(ui, |ui| {
            ui.label(t!("settings-layout-sftp-width"));
            width(ui, &mut layout.sftp_width, 0);
            ui.end_row();
            ui.label(t!("settings-layout-ssh-width"));
            width(ui, &mut layout.ssh_width, 2);
            ui.end_row();
        });
        ui.weak(t!("settings-layout-hint"));
        section(ui, &t!("settings-narrow-title"));
        egui::Grid::new("narrow").num_columns(2).spacing(style::GRID_SETTINGS).show(ui, |ui| {
            ui.label(t!("settings-layout-sftp-height"));
            height(ui, &mut layout.sftp_height);
            ui.end_row();
            ui.label(t!("settings-layout-ssh-height"));
            height(ui, &mut layout.ssh_height);
            ui.end_row();
        });
        ui.weak(t!("settings-narrow-hint"));
        ui.add_space(style::SPACE_2);
        if !self.confirm_layout {
            if ui.add(components::button(t!("settings-layout-restore")).icon(Icon::Refresh)).clicked() {
                self.confirm_layout = true;
            }
            return;
        }
        let default = Layout::default();
        ui.label(t!(
            "settings-layout-restore-text",
            sftp = default.sftp_width as u32,
            ssh = default.ssh_width as u32
        ));
        ui.horizontal(|ui| {
            if ui.add(components::button(t!("app-cancel"))).clicked() {
                self.confirm_layout = false;
            }
            if ui.add(components::danger(t!("settings-restore-confirm"))).clicked() {
                self.confirm_layout = false;
                self.layout_restored = Some(std::mem::take(&mut prefs.layout));
            }
        });
    }

    fn restore_ui(&mut self, ui: &mut egui::Ui, prefs: &mut Preferences) {
        section(ui, &t!("settings-restore-title"));
        if !self.confirm_restore {
            if ui.add(components::button(t!("settings-restore-button")).icon(Icon::Refresh)).clicked() {
                self.confirm_restore = true;
            }
            return;
        }
        ui.label(t!("settings-restore-reset"));
        ui.weak(t!("settings-restore-kept"));
        ui.horizontal(|ui| {
            if ui.add(components::button(t!("app-cancel"))).clicked() {
                self.confirm_restore = false;
            }
            if ui.add(components::danger(t!("settings-restore-confirm"))).clicked() {
                self.confirm_restore = false;
                self.restored = Some(std::mem::replace(prefs, prefs.restored()));
                *self = Self { restored: self.restored.take(), pane: self.pane, ..Self::new(prefs) };
            }
        });
    }

    fn nav_ui(&mut self, ui: &mut egui::Ui) {
        let size = egui::vec2(style::SETTINGS_NAV_WIDTH, style::SETTINGS_WINDOW_HEIGHT);
        ui.allocate_ui_with_layout(size, egui::Layout::top_down_justified(egui::Align::Min), |ui| {
            ui.set_min_size(size);
            egui::Frame::NONE.inner_margin(egui::Margin::same(style::SPACE_2 as i8)).show(ui, |ui| {
                ui.spacing_mut().item_spacing.y = style::SPACE_1;
                for pane in Pane::ALL {
                    if ui.selectable_label(self.pane == pane, pane.label()).clicked() {
                        self.pane = pane;
                        self.recording = None;
                    }
                }
            });
        });
    }

    fn pane_ui(
        &mut self,
        ui: &mut egui::Ui,
        prefs: &mut Preferences,
        fonts: Option<&[MonoFont]>,
        catalog: &mut Catalog,
    ) {
        match self.pane {
            Pane::Appearance => {
                self.appearance_ui(ui, prefs);
                language_ui(ui, prefs);
            }
            Pane::Catalog => thumbnails_ui(ui, prefs),
            Pane::Session => {
                self.layout_ui(ui, prefs);
                self.vnc_ui(ui, prefs);
                self.ssh_ui(ui, prefs);
            }
            Pane::Terminal => terminal_ui(ui, prefs, fonts),
            Pane::Keyboard => {
                release_key_ui(ui, prefs);
                self.keyboard_ui(ui, prefs);
            }
            Pane::Commands => self.commands_ui(ui, catalog),
            Pane::Team => self.team_ui(ui, catalog),
            Pane::Updates => {
                ui.label(t!("settings-version", version = VERSION));
                ui.weak(t!("settings-updates-note"));
            }
            Pane::Privacy => {
                ui.weak(t!("settings-privacy-note"));
                self.host_keys_ui(ui, prefs);
            }
            Pane::Diagnostics => {
                ui.weak(t!("settings-diagnostics-note"));
                self.restore_ui(ui, prefs);
            }
            Pane::About => about_ui(ui),
        }
    }
}

/// Width of the scope list of a command card, as in the mockup.
const SCOPE_WIDTH: f32 = 184.0;

impl SettingsView {
    /// `commandsPane` of the mockup: a card per saved command.
    /// The `equipe` pane of the mockup: one card per source, then the form
    /// to add one.
    fn team_ui(&mut self, ui: &mut egui::Ui, catalog: &Catalog) {
        use crate::team::{Kind, Mode, Source};
        let theme = theme::current(ui.ctx());
        components::note(ui, &t!("settings-team-note"));
        ui.add_space(style::SPACE_3);
        egui::Frame::new()
            .stroke(egui::Stroke::new(style::STROKE_THIN, theme.border.color32()))
            .corner_radius(egui::CornerRadius::same(style::RADIUS_M))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                if catalog.teams.is_empty() {
                    egui::Frame::NONE.inner_margin(egui::Margin::symmetric(12, 8)).show(ui, |ui| {
                        ui.label(t!("team-none"));
                    });
                }
                for (index, source) in catalog.teams.iter().enumerate() {
                    if index > 0 {
                        ui.separator();
                    }
                    egui::Frame::NONE.inner_margin(egui::Margin::symmetric(12, 8)).show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        let count = catalog
                            .connections
                            .iter()
                            .filter(|c| crate::team::team_id(&c.folder) == Some(source.id.as_str()))
                            .count();
                        let syncing = self.team_syncing.as_deref() == Some(source.id.as_str());
                        ui.horizontal(|ui| {
                            ui.vertical(|ui| {
                                ui.set_width(ui.available_width() - 150.0);
                                ui.spacing_mut().item_spacing.y = style::SPACE_1;
                                ui.horizontal(|ui| {
                                    ui.spacing_mut().item_spacing.x = 0.0;
                                    ui.label(
                                        egui::RichText::new(&source.name)
                                            .font(style::strong(style::TEXT_BODY)),
                                    );
                                    let kind = match source.kind {
                                        Kind::Git => t!("team-kind-git"),
                                        Kind::Folder => t!("team-kind-folder"),
                                    };
                                    let mode = if source.read_only() {
                                        t!("team-mode-ro")
                                    } else {
                                        t!("team-mode-rw")
                                    };
                                    ui.weak(format!(" · {} · {}", kind.to_lowercase(), mode.to_lowercase()));
                                });
                                ui.add(
                                    egui::Label::new(
                                        egui::RichText::new(&source.source)
                                            .font(style::monospace(style::TEXT_CAPTION))
                                            .color(theme.text_weak.color32()),
                                    )
                                    .truncate(),
                                );
                                ui.horizontal(|ui| {
                                    let (dot, _) =
                                        ui.allocate_exact_size(egui::vec2(8.0, 8.0), egui::Sense::hover());
                                    let color = if source.synced.is_some() { theme.ok } else { theme.warn };
                                    ui.painter().circle_filled(dot.center(), 3.5, color.color32());
                                    let state = if syncing {
                                        t!("team-syncing")
                                    } else if source.synced.is_some() {
                                        t!("team-synced-at", at = crate::catalog_view::clock(source.synced))
                                    } else {
                                        t!("team-never-synced")
                                    };
                                    ui.label(
                                        egui::RichText::new(t!("team-state", state = state, count = count))
                                            .size(style::TEXT_CAPTION),
                                    );
                                });
                            });
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Min), |ui| {
                                let hint = t!("team-remove-hint", team = source.name.as_str());
                                if components::icon_button(ui, Icon::Trash, hint).clicked() {
                                    self.team_removing = Some(source.id.clone());
                                }
                                let sync = components::button(t!("team-sync")).icon(Icon::Refresh);
                                if ui.add_enabled(self.team_syncing.is_none(), sync).clicked() {
                                    self.team_request = Some(TeamRequest::Sync(source.id.clone()));
                                }
                            });
                        });
                        if self.team_removing.as_deref() == Some(source.id.as_str()) {
                            ui.add_space(style::SPACE_2);
                            ui.label(t!("team-remove-text", count = count));
                            ui.horizontal(|ui| {
                                if ui.add(components::button(t!("app-cancel"))).clicked() {
                                    self.team_removing = None;
                                }
                                if ui.add(components::danger(t!("team-remove"))).clicked() {
                                    self.team_removing = None;
                                    self.team_request = Some(TeamRequest::Remove(source.id.clone()));
                                }
                            });
                        }
                    });
                }
            });
        ui.add_space(style::SPACE_3);
        let Some(form) = &mut self.team_form else {
            if ui.add(components::button(t!("team-add")).icon(Icon::Plus)).clicked() {
                self.team_form = Some(TeamForm::default());
            }
            return;
        };
        let mut close = false;
        egui::Frame::new()
            .stroke(egui::Stroke::new(style::STROKE_THIN, theme.border.color32()))
            .corner_radius(egui::CornerRadius::same(style::RADIUS_M))
            .inner_margin(egui::Margin::same(style::SPACE_3 as i8))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.label(egui::RichText::new(t!("team-add-legend")).font(style::strong(style::TEXT_BODY)));
                ui.add_space(style::SPACE_2);
                egui::Grid::new("team-form").num_columns(2).spacing(style::GRID_SETTINGS).show(ui, |ui| {
                    ui.label(t!("team-name"));
                    let name = egui::TextEdit::singleline(&mut form.name).hint_text(t!("team-name-hint"));
                    components::field(ui, name, None);
                    ui.end_row();
                    ui.label(t!("team-source"));
                    let kind = if form.git { t!("team-kind-git-long") } else { t!("team-kind-folder-long") };
                    egui::ComboBox::from_id_salt("team-kind").width(320.0).selected_text(kind).show_ui(
                        ui,
                        |ui| {
                            ui.selectable_value(&mut form.git, false, t!("team-kind-folder-long"));
                            ui.selectable_value(&mut form.git, true, t!("team-kind-git-long"));
                        },
                    );
                    ui.end_row();
                    ui.label(t!("team-path"));
                    let hint = if form.git {
                        "https://git.example.org/equipe/catalogo.git"
                    } else {
                        "/mnt/rede/equipe/catalogo.toml"
                    };
                    let path = egui::TextEdit::singleline(&mut form.source)
                        .hint_text(hint)
                        .font(style::monospace(style::TEXT_BODY))
                        .desired_width(320.0);
                    components::field(ui, path, None);
                    ui.end_row();
                    ui.label(t!("team-permission"));
                    let mode = if form.editable { t!("team-mode-rw") } else { t!("team-mode-ro") };
                    egui::ComboBox::from_id_salt("team-mode").width(320.0).selected_text(mode).show_ui(
                        ui,
                        |ui| {
                            ui.selectable_value(&mut form.editable, false, t!("team-mode-ro"));
                            ui.selectable_value(&mut form.editable, true, t!("team-mode-rw"));
                        },
                    );
                    ui.end_row();
                    ui.label("");
                    ui.horizontal(|ui| {
                        if ui.add(components::button(t!("app-cancel"))).clicked() {
                            close = true;
                        }
                        let ready = !form.name.trim().is_empty() && !form.source.trim().is_empty();
                        let add = components::primary(t!("team-add-sync"));
                        if ui.add_enabled(ready && self.team_syncing.is_none(), add).clicked() {
                            self.team_request = Some(TeamRequest::Add(Source {
                                id: format!("t{}", crate::catalog::new_id()),
                                name: form.name.trim().to_string(),
                                kind: if form.git { Kind::Git } else { Kind::Folder },
                                source: form.source.trim().to_string(),
                                mode: if form.editable { Mode::Rw } else { Mode::Ro },
                                synced: None,
                            }));
                            close = true;
                        }
                    });
                    ui.end_row();
                });
            });
        if close {
            self.team_form = None;
        }
    }

    fn commands_ui(&mut self, ui: &mut egui::Ui, catalog: &mut Catalog) {
        let theme = theme::current(ui.ctx());
        components::note(ui, &t!("settings-commands-note"));
        ui.add_space(style::SPACE_3);
        let scopes: Vec<String> =
            std::iter::once(String::new()).chain(catalog.folders.iter().cloned()).collect();
        let scope_label = |scope: &str| {
            if scope.is_empty() { t!("terminal-commands-all") } else { scope.replace('/', " / ") }
        };
        let mut delete = None;
        let mut changed = false;
        for (index, command) in catalog.commands.iter_mut().enumerate() {
            egui::Frame::new()
                .stroke(egui::Stroke::new(style::STROKE_THIN, theme.border.color32()))
                .corner_radius(egui::CornerRadius::same(style::RADIUS_M))
                .inner_margin(egui::Margin::same(style::SPACE_2 as i8))
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.spacing_mut().item_spacing = egui::vec2(6.0, 6.0);
                    ui.horizontal(|ui| {
                        let room = ui.available_width() - SCOPE_WIDTH - style::CONTROL_HEIGHT - 12.0;
                        let name = egui::TextEdit::singleline(&mut command.name).desired_width(room);
                        changed |= components::field(ui, name, None).changed();
                        egui::ComboBox::from_id_salt(("command-scope", index))
                            .width(SCOPE_WIDTH)
                            .selected_text(scope_label(&command.scope))
                            .show_ui(ui, |ui| {
                                for scope in &scopes {
                                    let label = scope_label(scope);
                                    changed |= ui
                                        .selectable_value(&mut command.scope, scope.clone(), label)
                                        .changed();
                                }
                            });
                        let hint = t!("settings-command-delete", name = command.name.as_str());
                        if components::icon_button(ui, Icon::Trash, hint).clicked() {
                            delete = Some(index);
                        }
                    });
                    let line = egui::TextEdit::singleline(&mut command.command)
                        .font(style::monospace(style::TEXT_CAPTION))
                        .desired_width(f32::INFINITY);
                    changed |= components::field(ui, line, None).changed();
                    ui.horizontal(|ui| {
                        let options =
                            [(None, t!("settings-command-run")), (None, t!("settings-command-paste"))];
                        let chosen = usize::from(command.paste);
                        if let Some(picked) =
                            components::segmented(ui, &options, chosen, &t!("settings-command-mode"))
                        {
                            changed |= command.paste != (picked == 1);
                            command.paste = picked == 1;
                        }
                        let words = crate::multi_run::danger_words(&command.command);
                        let hint = if command.paste {
                            t!("settings-command-confirm-paste")
                        } else if words.is_empty() {
                            t!("settings-command-confirm-hint")
                        } else {
                            t!("settings-command-confirm-always", words = words.join(", "))
                        };
                        let mut checked = !command.paste && command.needs_confirm();
                        let enabled = !command.paste && words.is_empty();
                        let check = ui.add_enabled(
                            enabled,
                            egui::Checkbox::new(&mut checked, t!("settings-command-confirm")),
                        );
                        if check.on_hover_text(&hint).on_disabled_hover_text(&hint).changed() {
                            command.confirm = checked;
                            changed = true;
                        }
                    });
                });
            ui.add_space(style::SPACE_2);
        }
        if let Some(index) = delete {
            let gone = catalog.commands.remove(index);
            self.command_deleted = Some(gone.name);
            changed = true;
        }
        components::note(ui, &t!("settings-commands-danger"));
        ui.add_space(style::SPACE_3);
        if ui.add(components::button(t!("settings-command-add")).icon(Icon::Plus)).clicked() {
            let name = t!("settings-command-new");
            catalog.commands.push(SavedCommand { name, ..Default::default() });
            changed = true;
        }
        self.commands_changed |= changed;
    }
}

fn language_ui(ui: &mut egui::Ui, prefs: &mut Preferences) {
    egui::Grid::new("language").num_columns(2).spacing(style::GRID_SETTINGS).show(ui, |ui| {
        ui.label(t!("settings-language"));
        egui::ComboBox::from_id_salt("language").selected_text(prefs.language.label()).show_ui(ui, |ui| {
            for language in Language::ALL {
                ui.selectable_value(&mut prefs.language, language, language.label());
            }
        });
        ui.end_row();
    });
}

fn about_ui(ui: &mut egui::Ui) {
    ui.strong(APP_NAME);
    ui.label(t!("settings-about-description"));
    egui::Grid::new("about").num_columns(2).spacing(style::GRID_SETTINGS).show(ui, |ui| {
        ui.weak(t!("settings-about-version"));
        ui.label(VERSION);
        ui.end_row();
        ui.weak(t!("settings-about-license"));
        ui.label(LICENSE);
        ui.end_row();
        ui.weak(t!("settings-about-repository"));
        ui.monospace(REPOSITORY);
        ui.end_row();
    });
}

/// The sections of the settings window, in the order of its left column.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
pub enum Pane {
    #[default]
    Appearance,
    Catalog,
    Session,
    Terminal,
    Keyboard,
    Commands,
    Team,
    Updates,
    Privacy,
    Diagnostics,
    About,
}

impl Pane {
    pub const ALL: [Pane; 11] = [
        Pane::Appearance,
        Pane::Catalog,
        Pane::Session,
        Pane::Terminal,
        Pane::Keyboard,
        Pane::Commands,
        Pane::Team,
        Pane::Updates,
        Pane::Privacy,
        Pane::Diagnostics,
        Pane::About,
    ];

    fn label(self) -> String {
        match self {
            Pane::Appearance => t!("settings-appearance"),
            Pane::Catalog => t!("settings-pane-catalog"),
            Pane::Session => t!("settings-pane-session"),
            Pane::Terminal => t!("settings-terminal"),
            Pane::Keyboard => t!("settings-pane-keyboard"),
            Pane::Commands => t!("settings-pane-commands"),
            Pane::Team => t!("settings-pane-team"),
            Pane::Updates => t!("settings-pane-updates"),
            Pane::Privacy => t!("settings-pane-privacy"),
            Pane::Diagnostics => t!("settings-pane-diagnostics"),
            Pane::About => t!("settings-pane-about"),
        }
    }
}

fn release_key_ui(ui: &mut egui::Ui, prefs: &mut Preferences) {
    egui::Grid::new("release-key").num_columns(2).spacing(style::GRID_SETTINGS).show(ui, |ui| {
        ui.label(t!("settings-release-key"));
        let current = prefs.release_key();
        egui::ComboBox::from_id_salt("release-key").selected_text(release_key_label(current)).show_ui(
            ui,
            |ui| {
                for key in RELEASE_KEYS {
                    if ui.selectable_label(key == current, release_key_label(key)).clicked() {
                        prefs.release_key = key.name().to_string();
                    }
                }
            },
        );
        ui.end_row();
    });
}

impl SettingsView {
    fn keyboard_ui(&mut self, ui: &mut egui::Ui, prefs: &mut Preferences) {
        section(ui, &t!("settings-shortcuts"));
        let current = Shortcuts::from_prefs(&prefs.shortcuts);
        if let Some(action) = self.recording
            && let Some(combo) = recorded(ui)
        {
            self.recording = None;
            self.shortcut_check = combo.map(|combo| {
                let check = shortcuts::check(&current, action, combo, prefs.release_key());
                if matches!(check, Check::Free | Check::System | Check::CtrlAlt) {
                    shortcuts::assign(&mut prefs.shortcuts, action, combo);
                }
                (action, combo, check)
            });
        }
        let current = Shortcuts::from_prefs(&prefs.shortcuts);
        egui::Grid::new("shortcuts").num_columns(3).spacing(style::GRID_SETTINGS).show(ui, |ui| {
            for action in Action::ALL {
                ui.horizontal(|ui| {
                    ui.label(action.label());
                    ui.weak(format!("· {}", action.group()));
                });
                let combo = current.get(action);
                let text = if self.recording == Some(action) {
                    t!("settings-shortcut-record")
                } else {
                    shortcuts::format(combo)
                };
                let button = ui.add(components::button(text).small().on(self.recording == Some(action)));
                if button.clicked() {
                    self.recording = Some(action);
                    self.shortcut_check = None;
                }
                if prefs.shortcuts.contains_key(action.id())
                    && ui
                        .add(components::ghost(t!("settings-shortcut-default")).small())
                        .on_hover_text(shortcuts::format(action.default_combo()))
                        .clicked()
                {
                    prefs.shortcuts.remove(action.id());
                    self.shortcut_check = None;
                }
                ui.end_row();
                if let Some((checked, combo, check)) = self.shortcut_check.clone()
                    && checked == action
                {
                    self.check_row(ui, prefs, action, combo, &check);
                }
            }
        });
        ui.horizontal(|ui| {
            if ui.add(components::button(t!("settings-shortcut-reset-all"))).clicked() {
                prefs.shortcuts.clear();
                self.shortcut_check = None;
            }
            ui.weak(t!("settings-shortcut-fixed-note"));
        });
    }

    /// The message under a recorded shortcut, with the swap of a conflict.
    fn check_row(
        &mut self,
        ui: &mut egui::Ui,
        prefs: &mut Preferences,
        action: Action,
        combo: KeyboardShortcut,
        check: &Check,
    ) {
        let combo_text = shortcuts::format(combo);
        let message = match check {
            Check::Free => return,
            Check::Conflict(other) => {
                t!("settings-shortcut-conflict", combo = combo_text.clone(), action = other.label())
            }
            Check::ReleaseKey => t!("settings-shortcut-release", combo = combo_text.clone()),
            Check::Fixed => t!("settings-shortcut-fixed", combo = combo_text.clone()),
            Check::System => t!("settings-shortcut-system", combo = combo_text.clone()),
            Check::CtrlAlt => t!("settings-shortcut-ctrl-alt", combo = combo_text.clone()),
        };
        ui.label(egui::RichText::new(message).color(theme::current(ui.ctx()).warn.color32()));
        ui.horizontal(|ui| {
            if let Check::Conflict(_) = check {
                if ui.add(components::button(t!("settings-shortcut-swap")).small()).clicked() {
                    shortcuts::assign(&mut prefs.shortcuts, action, combo);
                    self.shortcut_check = None;
                }
                if ui.add(components::ghost(t!("app-cancel")).small()).clicked() {
                    self.shortcut_check = None;
                }
            }
        });
        ui.end_row();
    }

    fn vnc_ui(&mut self, ui: &mut egui::Ui, prefs: &mut Preferences) {
        section(ui, "VNC");
        egui::Grid::new("vnc").num_columns(2).spacing(style::GRID_SETTINGS).show(ui, |ui| {
            ui.label(t!("settings-jpeg-quality"));
            level_ui(ui, &mut prefs.jpeg_quality, &t!("settings-lossless"), 6, &t!("settings-jpeg-hint"));
            ui.end_row();
            ui.label(t!("settings-compression"));
            level_ui(
                ui,
                &mut prefs.compress_level,
                &t!("settings-server-default"),
                6,
                &t!("settings-compression-hint"),
            );
            ui.end_row();
            ui.label(t!("settings-auto-reconnect"));
            ui.checkbox(&mut prefs.auto_reconnect, t!("settings-auto-reconnect-hint"));
            ui.end_row();
        });
    }

    fn ssh_ui(&mut self, ui: &mut egui::Ui, prefs: &mut Preferences) {
        section(ui, "SSH");
        let default_known_hosts = known_hosts::default_path().map(|path| path.display().to_string());
        let default_keys = std::env::home_dir().map(|home| home.join(".ssh").display().to_string());
        egui::Grid::new("ssh").num_columns(2).spacing(style::GRID_SETTINGS).show(ui, |ui| {
            ui.label(t!("settings-known-hosts"));
            let field = components::field(
                ui,
                egui::TextEdit::singleline(&mut self.known_hosts_text)
                    .hint_text(default_known_hosts.unwrap_or_default())
                    .desired_width(style::FIELD_PATH),
                None,
            );
            if field.changed() {
                prefs.known_hosts = path_or_none(&self.known_hosts_text);
                self.host_keys = None;
            }
            ui.end_row();
            ui.label(t!("settings-keys-dir"));
            let field = components::field(
                ui,
                egui::TextEdit::singleline(&mut self.keys_dir_text)
                    .hint_text(default_keys.unwrap_or_default())
                    .desired_width(style::FIELD_PATH),
                None,
            );
            if field.changed() {
                prefs.ssh_keys_dir = path_or_none(&self.keys_dir_text);
            }
            ui.end_row();
        });
        ui.weak(t!("settings-keys-dir-hint"));
    }

    fn host_keys_ui(&mut self, ui: &mut egui::Ui, prefs: &Preferences) {
        section(ui, &t!("settings-host-keys"));
        let Some(path) = prefs.known_hosts_path() else {
            ui.weak(t!("settings-no-config-dir"));
            return;
        };
        let entries = self.host_keys.get_or_insert_with(|| {
            known_hosts::list(&path).map_err(|error| format!("{}: {error}", path.display()))
        });
        let entries = match entries {
            Ok(entries) => entries.clone(),
            Err(error) => {
                ui.colored_label(ui.visuals().error_fg_color, error.as_str());
                return;
            }
        };
        if entries.is_empty() {
            ui.weak(t!("settings-no-host-keys"));
            return;
        }
        let mut remove = None;
        egui::Grid::new("host-keys").num_columns(4).striped(true).spacing(style::GRID_TABLE).show(ui, |ui| {
            ui.strong(t!("settings-host"));
            ui.strong(t!("settings-algorithm"));
            ui.strong(t!("settings-fingerprint"));
            ui.label("");
            ui.end_row();
            for entry in &entries {
                ui.monospace(&entry.hosts);
                ui.label(&entry.algorithm);
                ui.monospace(&entry.fingerprint);
                if ui.small_button(t!("settings-remove")).on_hover_text(t!("settings-remove-hint")).clicked()
                {
                    remove = Some(entry.clone());
                }
                ui.end_row();
            }
        });
        if let Some(entry) = remove {
            self.error = known_hosts::remove(&path, &entry).err().map(|error| error.to_string());
            self.host_keys = None;
        }
        if let Some(error) = &self.error {
            ui.colored_label(ui.visuals().error_fg_color, error);
        }
    }
}

impl SettingsView {
    fn appearance_ui(&mut self, ui: &mut egui::Ui, prefs: &mut Preferences) {
        section(ui, &t!("settings-app-theme"));
        self.theme_grid(ui, prefs);
        ui.horizontal(|ui| {
            if ui.add(components::button(t!("settings-theme-create")).icon(Icon::Plus)).clicked() {
                // "Follow the system" starts from the built-in theme on screen.
                let shown = if ui.visuals().dark_mode { theme::DARK } else { theme::LIGHT };
                let source = prefs.app_theme().unwrap_or_else(|| {
                    prefs
                        .app_themes()
                        .into_iter()
                        .find(|builtin| builtin.name == shown)
                        .expect("built-in theme")
                });
                self.editor = Some(ThemeEditor::open(prefs, source));
            }
            components::field(
                ui,
                egui::TextEdit::singleline(&mut self.theme_import)
                    .hint_text(t!("settings-theme-import-hint"))
                    .desired_width(style::FIELD_S),
                None,
            );
            if ui.add(components::button(t!("settings-theme-import-button")).icon(Icon::Import)).clicked() {
                self.theme_message = Some(import_theme(prefs, &self.theme_import));
            }
        });
        if let Some((ok, message)) = &self.theme_message {
            let theme = theme::current(ui.ctx());
            let color = if *ok { theme.ok } else { theme.danger };
            ui.label(egui::RichText::new(message).color(color.color32()));
        }
        let mut follow = prefs.theme == theme::SYSTEM;
        if ui.checkbox(&mut follow, t!("settings-theme-follow-system")).changed() {
            prefs.theme = if follow { theme::SYSTEM } else { theme::DARK }.into();
        }
        section(ui, &t!("settings-terminal-theme"));
        egui::Grid::new("appearance").num_columns(2).spacing(style::GRID_SETTINGS).show(ui, |ui| {
            ui.label(t!("settings-terminal-theme"));
            self.terminal_theme_picker(ui, prefs);
            ui.end_row();
            if let Some(index) =
                prefs.terminal_themes.iter().position(|custom| custom.name == prefs.terminal_theme)
            {
                let taken = theme_names(prefs);
                let edited = &mut prefs.terminal_themes[index];
                if let Some(name) = name_row(ui, &mut self.terminal_theme_name, &edited.name, &taken) {
                    edited.name = name.clone();
                    prefs.terminal_theme = name;
                }
                let edited = &mut prefs.terminal_themes[index];
                let (normal, bright) = edited.palette.split_at_mut(8);
                for (label, colors) in [
                    (t!("settings-theme-normal-colors"), normal),
                    (t!("settings-theme-bright-colors"), bright),
                ] {
                    ui.label(label);
                    ui.horizontal(|ui| {
                        for color in colors {
                            ui.color_edit_button_srgb(&mut color.0);
                        }
                    });
                    ui.end_row();
                }
                color_row(ui, &t!("settings-theme-background"), &mut edited.background);
                color_row(ui, &t!("settings-theme-text"), &mut edited.foreground);
                color_row(ui, &t!("settings-theme-cursor"), &mut edited.cursor);
                color_row(ui, &t!("settings-theme-selection"), &mut edited.selection);
            }
        });
        terminal_preview(ui, &prefs.terminal_theme());
        ui.weak(t!("settings-theme-hint"));
    }

    /// `.themes` of the mockup: one cell per app theme, the custom ones
    /// with their edit button.
    fn theme_grid(&mut self, ui: &mut egui::Ui, prefs: &mut Preferences) {
        let current = theme::current(ui.ctx());
        let gap = style::SPACE_2;
        let per_row = (((ui.available_width() + gap) / (style::THEME_CELL.x + gap)).floor() as usize).max(1);
        for row in prefs.app_themes().chunks(per_row) {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = gap;
                for choice in row {
                    let on = prefs.theme == choice.name;
                    let custom = prefs.app_themes.iter().any(|custom| custom.name == choice.name);
                    ui.vertical(|ui| {
                        ui.set_width(style::THEME_CELL.x);
                        let (rect, response) =
                            ui.allocate_exact_size(style::THEME_CELL, egui::Sense::click());
                        let painter = ui.painter_at(rect);
                        let third = rect.width() / 3.0;
                        let column = |index: f32| {
                            egui::Rect::from_min_size(
                                rect.min + egui::vec2(third * index, 0.0),
                                egui::vec2(third, rect.height()),
                            )
                        };
                        painter.rect_filled(rect, style::RADIUS_M, choice.background.color32());
                        painter.rect_filled(column(0.0), style::RADIUS_M, choice.panel.color32());
                        painter.rect_filled(
                            column(2.0).shrink(style::SPACE_3),
                            style::RADIUS_S,
                            choice.accent.color32(),
                        );
                        let (width, color) = if on {
                            (style::STROKE_FOCUS, current.accent)
                        } else {
                            (style::STROKE_THIN, current.border_strong)
                        };
                        painter.rect_stroke(
                            rect,
                            style::RADIUS_M,
                            egui::Stroke::new(width, color.color32()),
                            egui::StrokeKind::Inside,
                        );
                        if response.clicked() {
                            prefs.theme = choice.name.clone();
                        }
                        components::focus_ring(ui, &response, style::FOCUS_OFFSET);
                        ui.horizontal(|ui| {
                            ui.label(theme::label(&choice.name));
                            if custom
                                && components::icon_button(ui, Icon::Edit, t!("settings-theme-edit"))
                                    .clicked()
                            {
                                self.editor = Some(ThemeEditor::open(prefs, choice.clone()));
                            }
                        });
                    });
                }
            });
        }
    }

    fn terminal_theme_picker(&mut self, ui: &mut egui::Ui, prefs: &mut Preferences) {
        let themes = prefs.terminal_themes();
        ui.horizontal(|ui| {
            egui::ComboBox::from_id_salt("terminal-theme")
                .selected_text(theme::label(&prefs.terminal_theme().name))
                .width(style::COMBO_WIDTH)
                .show_ui(ui, |ui| {
                    for choice in &themes {
                        ui.selectable_value(
                            &mut prefs.terminal_theme,
                            choice.name.clone(),
                            theme::label(&choice.name),
                        );
                    }
                });
            if ui.add(components::button(t!("settings-theme-copy"))).clicked() {
                let source = prefs.terminal_theme();
                let name = theme::copy_name(
                    &source.name,
                    &theme_names(prefs).iter().map(String::as_str).collect::<Vec<_>>(),
                );
                prefs.terminal_themes.push(TerminalTheme { name: name.clone(), ..source });
                prefs.terminal_theme = name;
            }
            let custom = prefs.terminal_themes.iter().position(|custom| custom.name == prefs.terminal_theme);
            if let Some(index) = custom
                && ui.add(components::button(t!("settings-theme-delete"))).clicked()
            {
                prefs.terminal_themes.remove(index);
                prefs.terminal_theme = theme::SHELLVIEW_TERMINAL.into();
            }
        });
    }
}

/// Every theme name in use, app and terminal alike, so a name always
/// means one theme in the file.
pub(crate) fn theme_names(prefs: &Preferences) -> Vec<String> {
    let app = prefs.app_themes().into_iter().map(|theme| theme.name);
    let terminal = prefs.terminal_themes().into_iter().map(|theme| theme.name);
    std::iter::once(theme::SYSTEM.to_string()).chain(app).chain(terminal).collect()
}

/// The name field of an edited theme; returns the new name once it is
/// free.
fn name_row(ui: &mut egui::Ui, field: &mut (String, String), name: &str, taken: &[String]) -> Option<String> {
    if field.0 != name {
        *field = (name.to_string(), name.to_string());
    }
    ui.label(t!("settings-theme-name"));
    let mut renamed = None;
    ui.horizontal(|ui| {
        let edit = components::field(
            ui,
            egui::TextEdit::singleline(&mut field.1).desired_width(style::FIELD_S),
            None,
        );
        let wanted = field.1.trim();
        let free = !wanted.is_empty() && !taken.iter().any(|used| used == wanted);
        if edit.changed() && free {
            field.0 = wanted.to_string();
            renamed = Some(wanted.to_string());
        } else if wanted != name {
            ui.weak(t!("settings-theme-name-taken"));
        }
    });
    ui.end_row();
    renamed
}

fn color_row(ui: &mut egui::Ui, label: &str, color: &mut Hex) {
    ui.label(label);
    ui.color_edit_button_srgb(&mut color.0);
    ui.end_row();
}

/// A few lines in the terminal theme's colors.
fn terminal_preview(ui: &mut egui::Ui, chosen: &TerminalTheme) {
    let font = style::monospace(style::TEXT_BODY);
    let line_height = ui.fonts_mut(|fonts| fonts.row_height(&font));
    let (rect, _) = ui.allocate_exact_size(
        egui::vec2(ui.available_width().min(520.0), line_height * 3.0 + 12.0),
        egui::Sense::hover(),
    );
    let painter = ui.painter_at(rect);
    painter.rect_filled(rect, style::RADIUS_M, chosen.background.color32());
    let mut position = rect.min + egui::vec2(8.0, 6.0);
    let prompt = [
        ("user@host", chosen.palette[2]),
        (":", chosen.foreground),
        ("~/logs", chosen.palette[4]),
        ("$ ls", chosen.foreground),
    ];
    for (text, color) in prompt {
        let galley = painter.layout_no_wrap(text.to_string(), font.clone(), color.color32());
        let width = galley.size().x;
        painter.galley(position, galley, color.color32());
        position.x += width;
    }
    for (row, colors) in chosen.palette.chunks(8).enumerate() {
        let mut x = rect.min.x + 8.0;
        let y = rect.min.y + 6.0 + line_height * (row + 1) as f32;
        for color in colors {
            let galley = painter.layout_no_wrap("■ ".into(), font.clone(), color.color32());
            let width = galley.size().x;
            painter.galley(egui::pos2(x, y), galley, color.color32());
            x += width;
        }
    }
    let cursor = egui::Rect::from_min_size(position + egui::vec2(4.0, 0.0), egui::vec2(8.0, line_height));
    painter.rect_filled(cursor, 0.0, chosen.cursor.color32());
}

fn terminal_ui(ui: &mut egui::Ui, prefs: &mut Preferences, fonts: Option<&[MonoFont]>) {
    section(ui, &t!("settings-terminal"));
    egui::Grid::new("terminal").num_columns(2).spacing(style::GRID_SETTINGS).show(ui, |ui| {
        ui.label(t!("settings-font"));
        ui.horizontal(|ui| {
            let selected = prefs.terminal_font.clone().unwrap_or_else(|| t!("settings-default-font"));
            egui::ComboBox::from_id_salt("terminal-font")
                .selected_text(selected)
                .width(style::COMBO_WIDE)
                .show_ui(ui, |ui| {
                    ui.selectable_value(&mut prefs.terminal_font, None, t!("settings-default-font"));
                    for font in fonts.unwrap_or_default() {
                        ui.selectable_value(
                            &mut prefs.terminal_font,
                            Some(font.family.clone()),
                            &font.family,
                        );
                    }
                });
            match fonts {
                None => {
                    ui.spinner();
                    ui.weak(t!("settings-reading-fonts"));
                }
                Some(fonts) => {
                    ui.weak(t!("settings-font-count", count = fonts.len()));
                }
            }
        });
        ui.end_row();
        ui.label(t!("settings-font-size"));
        ui.add(egui::Slider::new(&mut prefs.terminal_font_size, FONT_SIZES).step_by(0.5).suffix(" pt"));
        ui.end_row();
        ui.label(t!("settings-scrollback"));
        ui.add(
            egui::DragValue::new(&mut prefs.terminal_scrollback)
                .range(SCROLLBACK_LINES)
                .speed(100)
                .suffix(format!(" {}", t!("settings-lines"))),
        );
        ui.end_row();
    });
    ui.weak(t!("settings-terminal-hint"));
}

fn thumbnails_ui(ui: &mut egui::Ui, prefs: &mut Preferences) {
    section(ui, &t!("settings-thumbnails"));
    egui::Grid::new("thumbnails").num_columns(2).spacing(style::GRID_SETTINGS).show(ui, |ui| {
        ui.label(t!("settings-thumbnail-rate"));
        egui::ComboBox::from_id_salt("thumbnail-rate").selected_text(prefs.thumbnail_rate.label()).show_ui(
            ui,
            |ui| {
                for rate in ThumbnailRate::ALL {
                    ui.selectable_value(&mut prefs.thumbnail_rate, rate, rate.label());
                }
            },
        );
        ui.end_row();
        ui.label(t!("settings-thumbnail-quality"));
        ui.horizontal(|ui| {
            for quality in ThumbnailQuality::ALL {
                ui.radio_value(&mut prefs.thumbnail_quality, quality, quality.label());
            }
        });
        ui.end_row();
        ui.label("");
        let params = prefs.thumbnail_quality.params();
        ui.weak(t!(
            "settings-thumbnail-params",
            jpeg = params.jpeg_quality,
            compression = params.compress_level,
            width = params.max_width
        ));
        ui.end_row();
    });
}

/// Writes the theme to the home folder, under `AppTheme::file_name`.
pub(crate) fn export_theme(edited: &AppTheme) -> (bool, String) {
    let Some(home) = std::env::home_dir() else {
        return (false, t!("settings-theme-no-home"));
    };
    let path = home.join(edited.file_name());
    match crate::catalog::write_atomically(&path, &edited.to_toml()) {
        Ok(()) => (true, t!("settings-theme-exported", path = path.display().to_string())),
        Err(error) => (false, error),
    }
}

/// Adds the theme in the file at `path` and picks it; a taken name gets a
/// copy name.
fn import_theme(prefs: &mut Preferences, path: &str) -> (bool, String) {
    let path = path.trim();
    let path = match path.strip_prefix("~/") {
        Some(rest) => std::env::home_dir().map(|home| home.join(rest)).unwrap_or_else(|| PathBuf::from(path)),
        None => PathBuf::from(path),
    };
    let text = match std::fs::read_to_string(&path) {
        Ok(text) => text,
        Err(error) => return (false, format!("{}: {error}", path.display())),
    };
    match AppTheme::from_toml(&text) {
        Ok(mut imported) => {
            let taken = theme_names(prefs);
            if taken.contains(&imported.name) {
                imported.name =
                    theme::copy_name(&imported.name, &taken.iter().map(String::as_str).collect::<Vec<_>>());
            }
            let message = t!("settings-theme-imported", name = imported.name.clone());
            prefs.theme = imported.name.clone();
            prefs.app_themes.push(imported);
            (true, message)
        }
        Err(theme::ImportError::Invalid(error)) => (false, format!("{}: {error}", path.display())),
        Err(theme::ImportError::Contrast(failures)) => (
            false,
            t!(
                "settings-theme-import-contrast",
                count = failures.len(),
                pairs = failures.iter().map(|failure| failure.pair).collect::<Vec<_>>().join(", ")
            ),
        ),
    }
}

/// The first key press while recording, taken from the frame's events so
/// nothing else answers it: `Some(None)` for Esc, which cancels. Tab still
/// moves the focus out.
fn recorded(ui: &egui::Ui) -> Option<Option<KeyboardShortcut>> {
    ui.input_mut(|input| {
        let position = input.events.iter().position(|event| {
            matches!(event, egui::Event::Key { key, pressed: true, repeat: false, .. }
                if *key != egui::Key::Tab && !is_modifier(*key))
        })?;
        let egui::Event::Key { key, modifiers, .. } = input.events.remove(position) else { unreachable!() };
        Some((key != egui::Key::Escape).then(|| KeyboardShortcut::new(modifiers, key)))
    })
}

/// egui also reports Ctrl, Shift and Alt pressed alone; the recording
/// waits for the key they go with.
fn is_modifier(key: egui::Key) -> bool {
    ["Control", "Shift", "Alt", "Meta", "Super"].iter().any(|prefix| key.name().starts_with(prefix))
}

fn section(ui: &mut egui::Ui, title: &str) {
    ui.add_space(style::SPACE_4);
    ui.label(egui::RichText::new(title).strong().size(style::TEXT_SECTION));
    ui.separator();
}

/// A 0..=9 level that may be left unset.
fn level_ui(ui: &mut egui::Ui, level: &mut Option<u8>, unset: &str, initial: u8, hint: &str) {
    ui.horizontal(|ui| {
        let mut set = level.is_some();
        if ui.checkbox(&mut set, "").changed() {
            *level = set.then_some(initial);
        }
        match level {
            Some(value) => {
                ui.add(egui::Slider::new(value, 0..=9));
                ui.weak(hint);
            }
            None => {
                ui.weak(unset);
            }
        }
    });
}

fn path_or_none(text: &str) -> Option<PathBuf> {
    let text = text.trim();
    (!text.is_empty()).then(|| PathBuf::from(text))
}
