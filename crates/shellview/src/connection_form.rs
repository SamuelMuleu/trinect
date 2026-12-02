//! Editor of one catalog connection, in the sections of the mockup:
//! General, SSH and SFTP, Ports, VNC. Passwords typed here go to the vault; the
//! fields start empty and an empty field keeps what is saved. Closing with
//! changes asks first, and "Test connection" probes the ports without
//! saving anything.

use std::io::Read;
use std::net::{TcpStream, ToSocketAddrs};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use eframe::egui::{self, Color32, CornerRadius, Margin, Sense, Stroke, vec2};

use crate::catalog::{Connection, Forward, clean_folder, parse_tags};
use crate::components;
use crate::i18n::t;
use crate::icons::{self, Icon};
use crate::style;
use crate::theme;
use crate::vault::{Change, Secret};

const DIALOG_WIDTH: f32 = 760.0;
const DIALOG_HEIGHT: f32 = 540.0;
const HEADER_HEIGHT: f32 = 44.0;
const FOOTER_HEIGHT: f32 = 48.0;
const MESSAGE_HEIGHT: f32 = 36.0;
const NAV_WIDTH: f32 = 176.0;
const LABEL_WIDTH: f32 = 136.0;
const PROBE_TIMEOUT: Duration = Duration::from_secs(5);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Pane {
    General,
    Ssh,
    Ports,
    Vnc,
}

impl Pane {
    const ALL: [Pane; 4] = [Pane::General, Pane::Ssh, Pane::Ports, Pane::Vnc];

    fn label(self) -> String {
        match self {
            Pane::General => t!("editor-pane-general"),
            Pane::Ssh => t!("editor-pane-ssh"),
            Pane::Ports => t!("editor-pane-ports"),
            Pane::Vnc => "VNC".into(),
        }
    }
}

/// How the SSH login proves who it is. The agent is always tried first by
/// the SSH layer; the mode decides which of the other fields are kept.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Auth {
    Password,
    Key,
    Agent,
}

/// A field that can carry an error, so the editor can jump to its section.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Field {
    Host,
    Services,
    SshPort,
    User,
    KeyFile,
    Jump,
    Forwards,
    VncPort,
}

impl Field {
    fn pane(self) -> Pane {
        match self {
            Field::Host | Field::Services => Pane::General,
            Field::SshPort | Field::User | Field::KeyFile | Field::Jump => Pane::Ssh,
            Field::Forwards => Pane::Ports,
            Field::VncPort => Pane::Vnc,
        }
    }
}

/// Everything the user edits except the secrets, compared with the value
/// it opened with to know whether there is something to lose.
#[derive(Debug, Clone, PartialEq)]
struct Draft {
    connection: Connection,
    vnc_port: String,
    ssh_port: String,
    tags: String,
    key_file: String,
    auth: Auth,
    jump: JumpPick,
    /// The typed `user@host:port` of [`JumpPick::Other`].
    jump_other: String,
    forwards: Vec<ForwardRow>,
}

/// The choice of "Jump host": none, a catalog connection or a typed address.
#[derive(Debug, Clone, PartialEq, Eq)]
enum JumpPick {
    Direct,
    Catalog(String),
    Other,
}

/// One row of the forwards table, with the ports as typed.
#[derive(Debug, Clone, PartialEq)]
struct ForwardRow {
    remote: bool,
    listen: String,
    host: String,
    port: String,
    auto: bool,
    note: String,
}

impl ForwardRow {
    fn new() -> Self {
        Self {
            remote: false,
            listen: String::new(),
            host: "127.0.0.1".into(),
            port: String::new(),
            auto: true,
            note: String::new(),
        }
    }
}

/// A connection that can be the jump of another: it has SSH and no jump of
/// its own, as `hops` in the mockup.
#[derive(Debug, Clone)]
pub struct Hop {
    pub id: String,
    pub name: String,
    pub address: String,
}

impl Hop {
    pub fn list(catalog: &[Connection], except: &str) -> Vec<Hop> {
        catalog
            .iter()
            .filter(|c| c.id != except && c.services.uses_ssh_login() && c.ssh.jump.is_empty())
            .map(|c| Hop {
                id: c.id.clone(),
                name: c.name.clone(),
                address: if c.ssh.user.is_empty() {
                    c.host.clone()
                } else {
                    format!("{}@{}", c.ssh.user, c.host)
                },
            })
            .collect()
    }
}

impl Draft {
    fn new(connection: Connection, hops: &[Hop]) -> Self {
        let key_file =
            connection.ssh.key_file.as_ref().map(|path| path.display().to_string()).unwrap_or_default();
        let jump_spec = connection.ssh.jump.trim();
        let (jump, jump_other) = if jump_spec.is_empty() {
            (JumpPick::Direct, String::new())
        } else if hops.iter().any(|hop| hop.id == jump_spec) {
            (JumpPick::Catalog(jump_spec.to_string()), String::new())
        } else {
            (JumpPick::Other, jump_spec.to_string())
        };
        let forwards = connection
            .ssh
            .forwards
            .iter()
            .map(|f| ForwardRow {
                remote: f.remote,
                listen: f.listen.to_string(),
                host: f.host.clone(),
                port: f.port.to_string(),
                auto: f.auto,
                note: f.note.clone(),
            })
            .collect();
        Self {
            jump,
            jump_other,
            forwards,
            vnc_port: connection.vnc.port.to_string(),
            ssh_port: connection.ssh.port.to_string(),
            tags: connection.tags.join(", "),
            auth: if key_file.is_empty() { Auth::Password } else { Auth::Key },
            key_file,
            connection,
        }
    }

    /// The connection to save, or every field in error in the order of the
    /// sections.
    fn finish(&self) -> Result<Connection, Vec<(Field, String)>> {
        let mut errors = Vec::new();
        let mut connection = self.connection.clone();
        connection.host = connection.host.trim().to_string();
        connection.name = match connection.name.trim() {
            "" => connection.host.clone(),
            name => name.to_string(),
        };
        connection.folder = clean_folder(&connection.folder);
        connection.tags = parse_tags(&self.tags);
        connection.notes = connection.notes.trim().to_string();
        connection.ssh.user = connection.ssh.user.trim().to_string();
        if connection.host.is_empty() {
            errors.push((Field::Host, t!("editor-missing-host")));
        }
        if !connection.services.any() {
            errors.push((Field::Services, t!("catalog-missing-service")));
        }
        if connection.services.uses_ssh_login() {
            match parse_port(&self.ssh_port) {
                Some(port) => connection.ssh.port = port,
                None => errors.push((Field::SshPort, t!("editor-invalid-port"))),
            }
            if connection.ssh.user.is_empty() {
                errors.push((Field::User, t!("catalog-missing-ssh-user")));
            }
            let key_file = self.key_file.trim();
            connection.ssh.key_file = match self.auth {
                Auth::Key if key_file.is_empty() => {
                    errors.push((Field::KeyFile, t!("editor-missing-key")));
                    None
                }
                Auth::Key => Some(PathBuf::from(key_file)),
                Auth::Password | Auth::Agent => None,
            };
            connection.ssh.jump = match &self.jump {
                JumpPick::Direct => String::new(),
                JumpPick::Catalog(id) => id.clone(),
                JumpPick::Other => {
                    let typed = self.jump_other.trim();
                    if crate::target::Jump::resolve(typed, &[]).is_none() {
                        errors.push((Field::Jump, t!("editor-jump-invalid")));
                    }
                    typed.to_string()
                }
            };
            let mut forwards = Vec::new();
            for (index, row) in self.forwards.iter().enumerate() {
                let host = row.host.trim();
                match (parse_port(&row.listen), parse_port(&row.port)) {
                    (Some(listen), Some(port)) if !host.is_empty() => forwards.push(Forward {
                        remote: row.remote,
                        listen,
                        host: host.to_string(),
                        port,
                        auto: row.auto,
                        note: row.note.clone(),
                    }),
                    _ => {
                        errors.push((Field::Forwards, t!("editor-forward-invalid", number = index + 1)));
                        break;
                    }
                }
            }
            connection.ssh.forwards = forwards;
        } else {
            connection.vnc.tunnel = false;
        }
        if connection.services.vnc {
            match parse_port(&self.vnc_port) {
                Some(port) => connection.vnc.port = port,
                None => errors.push((Field::VncPort, t!("editor-invalid-port"))),
            }
        }
        if errors.is_empty() { Ok(connection) } else { Err(errors) }
    }
}

#[derive(Default)]
struct SecretField {
    typed: String,
    forget: bool,
}

impl SecretField {
    fn change(&self) -> Change {
        if !self.typed.is_empty() {
            Change::Set(self.typed.clone())
        } else if self.forget {
            Change::Delete
        } else {
            Change::Keep
        }
    }
}

pub enum FormResult {
    Open,
    /// `connect` is "Save and connect".
    Save {
        connection: Box<Connection>,
        changes: Vec<(Secret, Change)>,
        connect: bool,
    },
    Cancel,
}

pub struct ConnectionForm {
    hops: Vec<Hop>,
    initial: Draft,
    draft: Draft,
    is_new: bool,
    secrets: [SecretField; 3],
    pane: Pane,
    errors: Vec<(Field, String)>,
    /// The "unsaved changes" strip is showing.
    unsaved: bool,
    test: Option<ConnectionTest>,
    /// Focus goes to the first field of the pane on the next frame.
    focus_pane: bool,
    /// The team catalog the connection comes from, and whether it is
    /// read-only there.
    team: Option<(String, bool)>,
    /// The connection was just duplicated: the title says so.
    copy: bool,
}

impl ConnectionForm {
    /// `catalog` gives the connections that can be the jump.
    pub fn new(connection: Connection, is_new: bool, catalog: &[Connection]) -> Self {
        let hops = Hop::list(catalog, &connection.id);
        let draft = Draft::new(connection, &hops);
        Self {
            hops,
            initial: draft.clone(),
            draft,
            is_new,
            secrets: Default::default(),
            pane: Pane::General,
            errors: Vec::new(),
            unsaved: false,
            test: None,
            focus_pane: true,
            team: None,
            copy: false,
        }
    }

    /// The editor of a connection just duplicated, "Editar a cópia".
    pub fn duplicated(mut self) -> Self {
        self.copy = true;
        self
    }

    /// A connection of the team catalog `name`: the editor says so and,
    /// when `read_only`, only shows the data.
    pub fn with_team(mut self, name: String, read_only: bool) -> Self {
        self.team = Some((name, read_only));
        self
    }

    fn read_only(&self) -> bool {
        self.team.as_ref().is_some_and(|(_, read_only)| *read_only)
    }

    pub fn is_dirty(&self) -> bool {
        self.draft != self.initial || self.secrets.iter().any(|secret| secret.change() != Change::Keep)
    }

    /// Whether the editor may close now; with changes it shows the strip
    /// and stays.
    fn request_close(&mut self) -> bool {
        if self.is_dirty() {
            self.unsaved = true;
            self.test = None;
            return false;
        }
        true
    }

    fn save(&mut self, connect: bool) -> FormResult {
        match self.draft.finish() {
            Ok(connection) => {
                let changes = Secret::ALL
                    .iter()
                    .zip(&self.secrets)
                    .map(|(secret, field)| (*secret, field.change()))
                    .collect();
                FormResult::Save { connection: Box::new(connection), changes, connect }
            }
            Err(errors) => {
                self.pane = errors[0].0.pane();
                self.errors = errors;
                self.focus_pane = true;
                FormResult::Open
            }
        }
    }

    fn error(&self, field: Field) -> Option<&str> {
        self.errors.iter().find(|(f, _)| *f == field).map(|(_, text)| text.as_str())
    }

    /// The group the connection had when the editor opened.
    pub fn folder(&self) -> &str {
        &self.initial.connection.folder
    }

    /// Shows the editor in a modal; `folders`, each path with its label,
    /// feeds the group picker.
    pub fn show(&mut self, ctx: &egui::Context, folders: &[(String, String)]) -> FormResult {
        let theme = theme::current(ctx);
        let mut result = FormResult::Open;
        let mut close = false;
        let frame = egui::Frame::new()
            .fill(theme.surface.color32())
            .stroke(Stroke::new(1.0, theme.border_strong.color32()))
            .corner_radius(CornerRadius::same(style::RADIUS_L));
        let modal =
            components::modal(ctx, egui::Id::unique("connection-form")).frame(frame).show(ctx, |ui| {
                ui.set_width(DIALOG_WIDTH);
                ui.set_height(DIALOG_HEIGHT);
                ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
                let title = if self.read_only() {
                    t!("team-form-title")
                } else if self.is_new {
                    t!("catalog-form-new")
                } else if self.copy {
                    t!("catalog-form-copy")
                } else {
                    t!("catalog-form-edit")
                };
                let subtitle = (!self.is_new).then(|| self.initial.connection.name.clone());
                let icon = if self.is_new { Icon::Plus } else { Icon::Edit };
                close |= components::dialog_header(ui, icon, &title, subtitle.as_deref(), true);
                let message = self.unsaved || self.test.is_some();
                let body_height = DIALOG_HEIGHT
                    - HEADER_HEIGHT
                    - FOOTER_HEIGHT
                    - if message { MESSAGE_HEIGHT } else { 0.0 };
                ui.allocate_ui_with_layout(
                    vec2(DIALOG_WIDTH, body_height),
                    egui::Layout::left_to_right(egui::Align::Min),
                    |ui| {
                        ui.set_height(body_height);
                        self.nav_ui(ui, body_height);
                        self.pane_ui(ui, folders, body_height);
                    },
                );
                if message {
                    result = self.message_ui(ui);
                }
                if let Some(chosen) = self.footer_ui(ui) {
                    result = chosen;
                }
            });
        if (close || modal.should_close()) && matches!(result, FormResult::Open) && self.request_close() {
            result = FormResult::Cancel;
        }
        result
    }

    fn nav_ui(&mut self, ui: &mut egui::Ui, height: f32) {
        let theme = theme::current(ui.ctx());
        let (rect, _) = ui.allocate_exact_size(vec2(NAV_WIDTH, height), Sense::hover());
        ui.painter().rect_filled(
            rect,
            CornerRadius { sw: style::RADIUS_L, ..CornerRadius::ZERO },
            theme.panel.color32(),
        );
        ui.painter().vline(rect.right() - 0.5, rect.y_range(), Stroke::new(1.0, theme.border.color32()));
        let mut child = ui.new_child(
            egui::UiBuilder::new()
                .max_rect(rect.shrink(style::SPACE_2))
                .layout(egui::Layout::top_down(egui::Align::Min)),
        );
        child.spacing_mut().item_spacing.y = 1.0;
        for pane in Pane::ALL {
            let on = pane == self.pane;
            let (item, response) = child.allocate_exact_size(
                vec2(NAV_WIDTH - 2.0 * style::SPACE_2, style::ROW_HEIGHT),
                Sense::click(),
            );
            response.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, on, pane.label()));
            if on || response.hovered() {
                let fill = if on { theme.selection } else { theme.hover };
                child.painter().rect_filled(item, CornerRadius::same(style::RADIUS_M), fill.color32());
            }
            components::high_contrast_outline(&child, &theme, item, on);
            let font = if on {
                style::strong(style::TEXT_BODY)
            } else {
                egui::FontId::proportional(style::TEXT_BODY)
            };
            let color = if on || response.hovered() { theme.text_strong } else { theme.text };
            child.painter().text(
                item.left_center() + vec2(style::SPACE_2, 0.0),
                egui::Align2::LEFT_CENTER,
                pane.label(),
                font,
                color.color32(),
            );
            components::focus_ring(&child, &response, 0.0);
            if response.clicked() {
                self.pane = pane;
            }
        }
    }

    fn pane_ui(&mut self, ui: &mut egui::Ui, folders: &[(String, String)], height: f32) {
        let width = DIALOG_WIDTH - NAV_WIDTH;
        ui.allocate_ui_with_layout(vec2(width, height), egui::Layout::top_down(egui::Align::Min), |ui| {
            egui::ScrollArea::vertical().id_salt("editor-pane").auto_shrink(false).show(ui, |ui| {
                egui::Frame::new()
                    .inner_margin(Margin::symmetric(style::SPACE_6 as i8, style::SPACE_4 as i8))
                    .show(ui, |ui| {
                        ui.set_width(width - 2.0 * style::SPACE_6 - style::SPACE_2);
                        ui.spacing_mut().item_spacing = vec2(style::SPACE_2, style::SPACE_2);
                        if let Some((team, read_only)) = &self.team {
                            let (icon, text) = if *read_only {
                                (Icon::Lock, t!("team-form-ro", team = team.as_str()))
                            } else {
                                (Icon::Users, t!("team-form-rw", team = team.as_str()))
                            };
                            components::note_box(ui, icon, &text);
                            ui.add_space(style::SPACE_2);
                        }
                        // The `fieldset disabled` of the mockup: the data shows, nothing edits.
                        ui.add_enabled_ui(!self.read_only(), |ui| match self.pane {
                            Pane::General => self.general_ui(ui, folders),
                            Pane::Ssh => self.ssh_ui(ui),
                            Pane::Ports => self.ports_ui(ui),
                            Pane::Vnc => self.vnc_ui(ui),
                        });
                    });
            });
        });
    }

    /// A text field of the form grid; takes the focus when the pane opens
    /// and this is the first field, or the field in error.
    fn text_row(
        &mut self,
        ui: &mut egui::Ui,
        label: &str,
        field: Option<Field>,
        first: bool,
        edit: impl FnOnce(&mut Draft) -> egui::TextEdit<'_>,
    ) {
        form_label(ui, label);
        let error = field.and_then(|field| self.error(field)).map(str::to_string);
        let wants_focus = self.focus_pane
            && match &self.errors.first() {
                Some((f, _)) => Some(*f) == field,
                None => first,
            };
        let response = components::field(ui, edit(&mut self.draft), error.as_deref());
        if wants_focus {
            response.request_focus();
            self.focus_pane = false;
        }
        if response.changed()
            && let Some(field) = field
        {
            self.errors.retain(|(f, _)| *f != field);
        }
        ui.end_row();
    }

    fn general_ui(&mut self, ui: &mut egui::Ui, folders: &[(String, String)]) {
        form_grid(ui, "editor-general", |ui| {
            self.text_row(ui, &t!("catalog-form-name"), None, true, |draft| {
                egui::TextEdit::singleline(&mut draft.connection.name)
                    .hint_text(t!("editor-name-hint"))
                    .desired_width(f32::INFINITY)
            });
            self.text_row(ui, &t!("catalog-form-host"), Some(Field::Host), false, |draft| {
                egui::TextEdit::singleline(&mut draft.connection.host)
                    .hint_text(t!("catalog-form-host-hint"))
                    .font(egui::TextStyle::Monospace)
                    .desired_width(f32::INFINITY)
            });
            form_label(ui, &t!("editor-group"));
            let folder = &mut self.draft.connection.folder;
            let shown = match folders.iter().find(|(path, _)| path == folder) {
                _ if folder.is_empty() => t!("editor-no-group"),
                Some((_, label)) => label.clone(),
                None => folder.clone(),
            };
            egui::ComboBox::from_id_salt("editor-folder")
                .selected_text(shown)
                .width(ui.available_width())
                .show_ui(ui, |ui| {
                    ui.selectable_value(folder, String::new(), t!("editor-no-group"));
                    for (path, label) in folders {
                        ui.selectable_value(folder, path.clone(), label);
                    }
                });
            ui.end_row();
            self.text_row(ui, &t!("catalog-form-tags"), None, false, |draft| {
                egui::TextEdit::singleline(&mut draft.tags)
                    .hint_text(t!("catalog-form-tags-hint"))
                    .desired_width(f32::INFINITY)
            });
            form_label(ui, &t!("editor-notes"));
            components::field(
                ui,
                egui::TextEdit::multiline(&mut self.draft.connection.notes)
                    .hint_text(t!("editor-notes-hint"))
                    .desired_rows(2)
                    .desired_width(f32::INFINITY),
                None,
            );
            ui.end_row();
        });
        ui.add_space(style::SPACE_2);
        ui.label(egui::RichText::new(t!("editor-services")).strong());
        let services = &mut self.draft.connection.services;
        let before = *services;
        let gap = style::SPACE_2;
        let width = (ui.available_width() - 2.0 * gap) / 3.0;
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = gap;
            service_pick(ui, width, &mut services.sftp, "SFTP", &t!("editor-service-sftp"));
            service_pick(ui, width, &mut services.vnc, "VNC", &t!("editor-service-vnc"));
            service_pick(ui, width, &mut services.ssh, "SSH", &t!("editor-service-ssh"));
        });
        if *services != before {
            self.errors.retain(|(f, _)| *f != Field::Services);
        }
        if let Some(error) = self.error(Field::Services) {
            ui.label(
                egui::RichText::new(error)
                    .size(style::TEXT_CAPTION)
                    .color(theme::current(ui.ctx()).danger.color32()),
            );
        }
        pane_note(ui, &t!("editor-services-note"));
    }

    fn ssh_ui(&mut self, ui: &mut egui::Ui) {
        let saved_hint = if self.is_new { String::new() } else { t!("catalog-form-saved-hint") };
        if !self.draft.connection.services.uses_ssh_login() {
            pane_note(ui, &t!("editor-ssh-off"));
        }
        ui.add_enabled_ui(self.draft.connection.services.uses_ssh_login(), |ui| {
            form_grid(ui, "editor-ssh", |ui| {
                self.text_row(ui, &t!("catalog-form-port"), Some(Field::SshPort), true, |draft| {
                    egui::TextEdit::singleline(&mut draft.ssh_port)
                        .font(egui::TextStyle::Monospace)
                        .desired_width(style::FIELD_PORT + 10.0)
                });
                self.text_row(ui, &t!("catalog-form-user"), Some(Field::User), false, |draft| {
                    egui::TextEdit::singleline(&mut draft.connection.ssh.user).desired_width(f32::INFINITY)
                });
                form_label(ui, &t!("editor-auth"));
                let modes = [
                    (None, t!("catalog-form-password")),
                    (None, t!("editor-auth-key")),
                    (None, t!("editor-auth-agent")),
                ];
                let chosen = self.draft.auth as usize;
                if let Some(index) = components::segmented(ui, &modes, chosen, &t!("editor-auth")) {
                    self.draft.auth = [Auth::Password, Auth::Key, Auth::Agent][index];
                }
                ui.end_row();
                match self.draft.auth {
                    Auth::Password => secret_row(
                        ui,
                        &t!("catalog-form-password"),
                        &mut self.secrets[1],
                        &saved_hint,
                        self.is_new,
                    ),
                    Auth::Key => {
                        self.text_row(ui, &t!("editor-key-file"), Some(Field::KeyFile), false, |draft| {
                            egui::TextEdit::singleline(&mut draft.key_file)
                                .hint_text(t!("editor-key-file-hint"))
                                .font(egui::TextStyle::Monospace)
                                .desired_width(f32::INFINITY)
                        });
                        let hint =
                            if self.is_new { t!("editor-passphrase-hint") } else { saved_hint.clone() };
                        secret_row(
                            ui,
                            &t!("editor-key-passphrase"),
                            &mut self.secrets[2],
                            &hint,
                            self.is_new,
                        );
                    }
                    Auth::Agent => {
                        ui.label("");
                        note_box(ui, &t!("editor-agent-note"));
                        ui.end_row();
                    }
                }
                self.jump_rows(ui);
            });
        });
    }

    /// "Jump host": a catalog connection with SSH and no jump of its own, or
    /// a typed address.
    fn jump_rows(&mut self, ui: &mut egui::Ui) {
        form_label(ui, &t!("editor-jump"));
        let hop_label = |hop: &Hop| format!("{} ({})", hop.name, hop.address);
        let shown = match &self.draft.jump {
            JumpPick::Direct => t!("editor-jump-direct"),
            JumpPick::Catalog(id) => {
                self.hops.iter().find(|hop| &hop.id == id).map(hop_label).unwrap_or_else(|| id.clone())
            }
            JumpPick::Other => t!("editor-jump-other"),
        };
        let before = self.draft.jump.clone();
        egui::ComboBox::from_id_salt("editor-jump").selected_text(shown).width(ui.available_width()).show_ui(
            ui,
            |ui| {
                ui.selectable_value(&mut self.draft.jump, JumpPick::Direct, t!("editor-jump-direct"));
                for hop in &self.hops {
                    ui.selectable_value(
                        &mut self.draft.jump,
                        JumpPick::Catalog(hop.id.clone()),
                        hop_label(hop),
                    );
                }
                ui.selectable_value(&mut self.draft.jump, JumpPick::Other, t!("editor-jump-other"));
            },
        );
        ui.end_row();
        if self.draft.jump != before {
            self.errors.retain(|(f, _)| *f != Field::Jump);
        }
        if self.draft.jump == JumpPick::Other {
            ui.label("");
            let error = self.error(Field::Jump).map(str::to_string);
            let response = components::field(
                ui,
                egui::TextEdit::singleline(&mut self.draft.jump_other)
                    .hint_text(t!("editor-jump-other-hint"))
                    .font(egui::TextStyle::Monospace)
                    .desired_width(f32::INFINITY),
                error.as_deref(),
            );
            if before != JumpPick::Other || (self.focus_pane && error.is_some()) {
                response.request_focus();
                self.focus_pane = false;
            }
            if response.changed() {
                self.errors.retain(|(f, _)| *f != Field::Jump);
            }
            ui.end_row();
        }
        let hint = match &self.draft.jump {
            JumpPick::Direct => None,
            JumpPick::Catalog(id) => self
                .hops
                .iter()
                .find(|hop| &hop.id == id)
                .map(|hop| t!("editor-jump-hint-catalog", name = hop.name.clone())),
            JumpPick::Other => Some(t!("editor-jump-hint-other")),
        };
        if let Some(hint) = hint {
            ui.label("");
            ui.label(egui::RichText::new(hint).size(style::TEXT_CAPTION).weak());
            ui.end_row();
        }
    }

    /// The forwards of the connection: `-L` listens here, `-R` on the server.
    fn ports_ui(&mut self, ui: &mut egui::Ui) {
        let uses_ssh = self.draft.connection.services.uses_ssh_login();
        if !uses_ssh {
            pane_note(ui, &t!("editor-ssh-off"));
        }
        ui.add_enabled_ui(uses_ssh, |ui| {
            pane_note(ui, &t!("editor-ports-note"));
            let before = self.draft.forwards.clone();
            if self.draft.forwards.is_empty() {
                note_box(ui, &t!("editor-forwards-empty"));
            } else {
                self.forward_table(ui);
                pane_note(ui, &t!("editor-forwards-legend"));
            }
            if self.draft.forwards != before {
                self.errors.retain(|(f, _)| *f != Field::Forwards);
            }
            if let Some(error) = self.error(Field::Forwards) {
                ui.label(
                    egui::RichText::new(error)
                        .size(style::TEXT_CAPTION)
                        .color(theme::current(ui.ctx()).danger.color32()),
                );
            }
            if ui.add(components::button(t!("editor-forward-add")).icon(Icon::Plus)).clicked() {
                self.draft.forwards.push(ForwardRow::new());
                self.focus_pane = true;
            }
        });
    }

    fn forward_table(&mut self, ui: &mut egui::Ui) {
        let focus_last = std::mem::take(&mut self.focus_pane);
        let count = self.draft.forwards.len();
        let mut remove = None;
        egui::Grid::new("editor-forwards").num_columns(6).spacing(vec2(style::SPACE_2, style::SPACE_2)).show(
            ui,
            |ui| {
                for header in [
                    t!("editor-forward-type"),
                    t!("editor-forward-listen"),
                    t!("editor-forward-host"),
                    t!("catalog-form-port"),
                    t!("editor-forward-auto"),
                ] {
                    ui.label(egui::RichText::new(header).size(style::TEXT_CAPTION).weak());
                }
                ui.label("");
                ui.end_row();
                for (index, row) in self.draft.forwards.iter_mut().enumerate() {
                    let kind =
                        if row.remote { t!("editor-forward-remote") } else { t!("editor-forward-local") };
                    egui::ComboBox::from_id_salt(("editor-forward-kind", index))
                        .selected_text(kind)
                        .width(112.0)
                        .show_ui(ui, |ui| {
                            ui.selectable_value(&mut row.remote, false, t!("editor-forward-local"));
                            ui.selectable_value(&mut row.remote, true, t!("editor-forward-remote"));
                        });
                    let listen = components::field(
                        ui,
                        egui::TextEdit::singleline(&mut row.listen)
                            .hint_text("15432")
                            .font(egui::TextStyle::Monospace)
                            .desired_width(style::FIELD_PORT + 10.0),
                        None,
                    );
                    if focus_last && index + 1 == count {
                        listen.request_focus();
                    }
                    components::field(
                        ui,
                        egui::TextEdit::singleline(&mut row.host)
                            .font(egui::TextStyle::Monospace)
                            .desired_width(120.0),
                        None,
                    );
                    components::field(
                        ui,
                        egui::TextEdit::singleline(&mut row.port)
                            .hint_text("5432")
                            .font(egui::TextStyle::Monospace)
                            .desired_width(style::FIELD_PORT + 10.0),
                        None,
                    );
                    ui.checkbox(&mut row.auto, t!("editor-forward-start"));
                    let hint = t!("editor-forward-remove", number = index + 1);
                    if components::icon_button(ui, Icon::Trash, hint).clicked() {
                        remove = Some(index);
                    }
                    ui.end_row();
                }
            },
        );
        if let Some(index) = remove {
            self.draft.forwards.remove(index);
        }
    }

    fn vnc_ui(&mut self, ui: &mut egui::Ui) {
        let saved_hint = if self.is_new { String::new() } else { t!("catalog-form-saved-hint") };
        if !self.draft.connection.services.vnc {
            pane_note(ui, &t!("editor-vnc-off"));
        }
        let uses_ssh = self.draft.connection.services.uses_ssh_login();
        ui.add_enabled_ui(self.draft.connection.services.vnc, |ui| {
            form_grid(ui, "editor-vnc", |ui| {
                self.text_row(ui, &t!("catalog-form-port"), Some(Field::VncPort), true, |draft| {
                    egui::TextEdit::singleline(&mut draft.vnc_port)
                        .font(egui::TextStyle::Monospace)
                        .desired_width(style::FIELD_PORT + 10.0)
                });
                secret_row(ui, &t!("catalog-form-password"), &mut self.secrets[0], &saved_hint, self.is_new);
                form_label(ui, &t!("editor-tunnel"));
                ui.add_enabled(
                    uses_ssh,
                    egui::Checkbox::new(&mut self.draft.connection.vnc.tunnel, t!("editor-tunnel-check")),
                );
                ui.end_row();
                ui.label("");
                let hint = if !uses_ssh {
                    t!("catalog-form-tunnel-disabled")
                } else if self.draft.jump != JumpPick::Direct {
                    t!("editor-tunnel-hint-jump")
                } else {
                    t!("editor-tunnel-hint")
                };
                ui.label(egui::RichText::new(hint).size(style::TEXT_CAPTION).weak());
                ui.end_row();
            });
        });
    }

    /// The strip over the footer: the test result or the unsaved changes.
    fn message_ui(&mut self, ui: &mut egui::Ui) -> FormResult {
        let theme = theme::current(ui.ctx());
        let mut result = FormResult::Open;
        let (rect, _) = ui.allocate_exact_size(vec2(DIALOG_WIDTH, MESSAGE_HEIGHT), Sense::hover());
        ui.painter().rect_filled(rect, CornerRadius::ZERO, theme.panel.color32());
        ui.painter().hline(rect.x_range(), rect.top() + 0.5, Stroke::new(1.0, theme.border.color32()));
        let inner = rect.shrink2(vec2(style::SPACE_4, 0.0));
        let mut child = ui.new_child(
            egui::UiBuilder::new().max_rect(inner).layout(egui::Layout::left_to_right(egui::Align::Center)),
        );
        child.spacing_mut().item_spacing.x = style::SPACE_2;
        if self.unsaved {
            child.label(
                egui::RichText::new(t!("editor-unsaved"))
                    .size(style::TEXT_CAPTION)
                    .color(theme.text_strong.color32()),
            );
            let discard = child.add(components::danger(t!("editor-discard")).small());
            if !child.memory(|memory| memory.focused().is_some()) {
                discard.request_focus();
            }
            if discard.clicked() {
                result = FormResult::Cancel;
            }
            if child.add(components::button(t!("editor-keep-editing")).small()).clicked() {
                self.unsaved = false;
                self.focus_pane = true;
            }
        } else if let Some(test) = &self.test {
            child.spacing_mut().item_spacing.x = style::SPACE_3;
            for probe in test.probes() {
                let (color, text) = match &probe.state {
                    ProbeState::Testing => (theme.warn, t!("editor-test-testing")),
                    ProbeState::Answered(text) => (theme.ok, text.clone()),
                    ProbeState::Failed(text) => (theme.danger, text.clone()),
                };
                child.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = style::SPACE_1 + 2.0;
                    let (dot, _) = ui.allocate_exact_size(vec2(8.0, 8.0), Sense::hover());
                    ui.painter().circle_filled(dot.center(), 4.0, color.color32());
                    ui.label(
                        egui::RichText::new(format!("{} {}: {text}", probe.service, probe.port))
                            .size(style::TEXT_CAPTION),
                    );
                });
            }
            if test.probes().iter().any(|probe| matches!(probe.state, ProbeState::Testing)) {
                ui.ctx().request_repaint_after(Duration::from_millis(200));
            }
        }
        result
    }

    fn footer_ui(&mut self, ui: &mut egui::Ui) -> Option<FormResult> {
        let mut test = false;
        let (cancel, save, save_connect) = components::dialog_footer(
            ui,
            |ui| test = ui.add(components::button(t!("editor-test")).icon(Icon::Activity)).clicked(),
            |ui| {
                (
                    ui.add(components::button(t!("catalog-form-cancel"))).clicked(),
                    ui.add(components::button(t!("catalog-form-save"))).clicked(),
                    ui.add(components::primary(t!("editor-save-connect"))).clicked(),
                )
            },
        );
        if test {
            self.start_test();
        }
        if save_connect {
            Some(self.save(true))
        } else if save {
            Some(self.save(false))
        } else if cancel && self.request_close() {
            Some(FormResult::Cancel)
        } else {
            None
        }
    }

    fn start_test(&mut self) {
        let host = self.draft.connection.host.trim().to_string();
        self.unsaved = false;
        if host.is_empty() {
            self.errors = vec![(Field::Host, t!("editor-test-missing-host"))];
            self.pane = Pane::General;
            self.focus_pane = true;
            self.test = None;
            return;
        }
        let services = &self.draft.connection.services;
        let mut targets = Vec::new();
        if services.uses_ssh_login() {
            targets.push((Service::Ssh, parse_port(&self.draft.ssh_port)));
        }
        if services.vnc {
            let tunnel = services.uses_ssh_login() && self.draft.connection.vnc.tunnel;
            targets.push((
                if tunnel { Service::VncTunnel } else { Service::Vnc },
                parse_port(&self.draft.vnc_port),
            ));
        }
        self.test = Some(ConnectionTest::start(&host, targets));
    }
}

fn form_grid(ui: &mut egui::Ui, id: &str, content: impl FnOnce(&mut egui::Ui)) {
    egui::Grid::new(id)
        .num_columns(2)
        .min_col_width(LABEL_WIDTH)
        .spacing(vec2(style::SPACE_3, style::SPACE_2))
        .show(ui, content);
}

fn form_label(ui: &mut egui::Ui, text: &str) {
    ui.allocate_ui_with_layout(
        vec2(LABEL_WIDTH, style::CONTROL_HEIGHT),
        egui::Layout::left_to_right(egui::Align::Center),
        |ui| ui.label(text),
    );
}

fn pane_note(ui: &mut egui::Ui, text: &str) {
    ui.label(egui::RichText::new(text).size(style::TEXT_CAPTION).weak());
}

fn note_box(ui: &mut egui::Ui, text: &str) {
    let theme = theme::current(ui.ctx());
    egui::Frame::new()
        .fill(theme.panel.color32())
        .stroke(Stroke::new(1.0, theme.border.color32()))
        .corner_radius(CornerRadius::same(style::RADIUS_M))
        .inner_margin(Margin::symmetric(style::SPACE_3 as i8, style::SPACE_2 as i8))
        .show(ui, |ui| ui.label(egui::RichText::new(text).size(style::TEXT_CAPTION)));
}

/// One box of "Services of this machine": checked takes the accent border
/// and the selection fill, as `.svc-pick` in the mockup.
fn service_pick(ui: &mut egui::Ui, width: f32, on: &mut bool, name: &str, what: &str) {
    let theme = theme::current(ui.ctx());
    let (rect, response) = ui.allocate_exact_size(vec2(width, 36.0), Sense::click());
    response.widget_info(|| egui::WidgetInfo::selected(egui::Role::CheckBox, ui.is_enabled(), *on, name));
    if response.clicked() {
        *on = !*on;
    }
    let painter = ui.painter();
    let radius = CornerRadius::same(style::RADIUS_M);
    if *on {
        painter.rect_filled(rect, radius, theme.selection.color32());
    } else if response.hovered() {
        painter.rect_filled(rect, radius, theme.hover.color32());
    }
    let border = if *on { theme.accent } else { theme.border_strong };
    painter.rect_stroke(rect, radius, Stroke::new(1.0, border.color32()), egui::StrokeKind::Inside);
    let check =
        egui::Rect::from_center_size(rect.left_center() + vec2(style::SPACE_3 + 7.0, 0.0), vec2(14.0, 14.0));
    if *on {
        painter.rect_filled(check, CornerRadius::same(style::RADIUS_S), theme.accent_fill.color32());
        icons::paint(painter, check.shrink(1.0), Icon::Check, theme.on_accent.color32());
    } else {
        painter.rect_stroke(
            check,
            CornerRadius::same(style::RADIUS_S),
            Stroke::new(1.0, theme.border_strong.color32()),
            egui::StrokeKind::Inside,
        );
    }
    let name_pos = check.right_center() + vec2(style::SPACE_2, 0.0);
    let galley =
        painter.layout_no_wrap(name.into(), style::strong(style::TEXT_BODY), theme.text_strong.color32());
    let name_width = galley.size().x;
    painter.galley(name_pos - vec2(0.0, galley.size().y / 2.0), galley, Color32::PLACEHOLDER);
    painter.text(
        name_pos + vec2(name_width + style::SPACE_1 + 2.0, 0.0),
        egui::Align2::LEFT_CENTER,
        what,
        egui::FontId::proportional(style::TEXT_CAPTION),
        theme.text_weak.color32(),
    );
    components::focus_ring(ui, &response, 0.0);
}

fn secret_row(ui: &mut egui::Ui, label: &str, field: &mut SecretField, hint: &str, is_new: bool) {
    form_label(ui, label);
    ui.horizontal(|ui| {
        ui.add_enabled_ui(!field.forget, |ui| {
            components::field(
                ui,
                egui::TextEdit::singleline(&mut field.typed)
                    .password(true)
                    .hint_text(hint)
                    .desired_width(style::FIELD_L),
                None,
            );
        });
        if !is_new {
            ui.checkbox(&mut field.forget, t!("catalog-form-forget"));
        }
    });
    ui.end_row();
}

fn parse_port(text: &str) -> Option<u16> {
    text.trim().parse().ok().filter(|port| *port > 0)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Service {
    Ssh,
    Vnc,
    /// VNC through the SSH tunnel: the port is only reachable from the
    /// server, so the probe does not try it directly.
    VncTunnel,
}

#[derive(Debug, Clone, PartialEq)]
enum ProbeState {
    Testing,
    Answered(String),
    Failed(String),
}

#[derive(Debug, Clone)]
struct Probe {
    service: &'static str,
    port: String,
    state: ProbeState,
}

/// Probes run in threads of their own; the editor reads the shared list
/// each frame.
struct ConnectionTest {
    probes: Arc<Mutex<Vec<Probe>>>,
}

impl ConnectionTest {
    fn start(host: &str, targets: Vec<(Service, Option<u16>)>) -> Self {
        let probes: Vec<Probe> = targets
            .iter()
            .map(|(service, port)| Probe {
                service: if *service == Service::Ssh { "SSH" } else { "VNC" },
                port: port.map(|port| port.to_string()).unwrap_or_else(|| "?".into()),
                state: match (service, port) {
                    (_, None) => ProbeState::Failed(t!("editor-invalid-port")),
                    (Service::VncTunnel, _) => ProbeState::Answered(t!("editor-test-tunnel")),
                    _ => ProbeState::Testing,
                },
            })
            .collect();
        let shared = Arc::new(Mutex::new(probes));
        for (index, (service, port)) in targets.into_iter().enumerate() {
            let (Some(port), true) = (port, service != Service::VncTunnel) else { continue };
            let shared = Arc::clone(&shared);
            let host = host.to_string();
            std::thread::spawn(move || {
                let state = match probe(&host, port, PROBE_TIMEOUT) {
                    Ok(banner) => describe_banner(service, &banner),
                    Err(error) => ProbeState::Failed(error),
                };
                if let Ok(mut probes) = shared.lock() {
                    probes[index].state = state;
                }
            });
        }
        Self { probes: shared }
    }

    fn probes(&self) -> Vec<Probe> {
        self.probes.lock().map(|probes| probes.clone()).unwrap_or_default()
    }
}

/// Connects and reads the first line the server sends: SSH and VNC both
/// greet first.
fn probe(host: &str, port: u16, timeout: Duration) -> Result<String, String> {
    let address = (host, port)
        .to_socket_addrs()
        .map_err(|_| t!("editor-test-no-host"))?
        .next()
        .ok_or_else(|| t!("editor-test-no-host"))?;
    let mut stream = TcpStream::connect_timeout(&address, timeout).map_err(|error| match error.kind() {
        std::io::ErrorKind::TimedOut => t!("editor-test-timeout", seconds = timeout.as_secs()),
        _ => t!("editor-test-closed"),
    })?;
    stream.set_read_timeout(Some(timeout)).map_err(|error| error.to_string())?;
    let mut buffer = [0u8; 256];
    let read = stream.read(&mut buffer).map_err(|_| t!("editor-test-silent"))?;
    let text = String::from_utf8_lossy(&buffer[..read]);
    Ok(text.lines().next().unwrap_or_default().trim().to_string())
}

/// "SSH-2.0-OpenSSH_9.2p1 Debian" answers as "OpenSSH_9.2p1", "RFB
/// 003.008" as "RFB 3.8"; anything else is the wrong service on the port.
fn describe_banner(service: Service, banner: &str) -> ProbeState {
    match service {
        Service::Ssh => match banner.strip_prefix("SSH-2.0-").or_else(|| banner.strip_prefix("SSH-1.99-")) {
            Some(software) => ProbeState::Answered(t!(
                "editor-test-answered",
                server = software.split_whitespace().next().unwrap_or(software)
            )),
            None => ProbeState::Failed(t!("editor-test-not-service", service = "SSH")),
        },
        Service::Vnc | Service::VncTunnel => {
            let version = banner.strip_prefix("RFB ").and_then(|version| {
                let (major, minor) = version.split_once('.')?;
                Some(format!("RFB {}.{}", major.parse::<u32>().ok()?, minor.parse::<u32>().ok()?))
            });
            match version {
                Some(version) => ProbeState::Answered(t!("editor-test-answered", server = version.as_str())),
                None => ProbeState::Failed(t!("editor-test-not-service", service = "VNC")),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use std::io::Write;
    use std::net::TcpListener;

    use super::*;
    use crate::catalog::Services;

    fn ssh_form() -> ConnectionForm {
        let mut connection = Connection::new();
        connection.name = "PDV 301".into();
        connection.host = "192.0.2.10".into();
        connection.services = Services { sftp: false, vnc: false, ssh: true };
        connection.ssh.user = "root".into();
        ConnectionForm::new(connection, false, &[])
    }

    #[test]
    fn finish_cleans_fields_and_reports_secret_changes() {
        let mut form = ssh_form();
        form.draft.connection.name = " PDV 301 ".into();
        form.draft.connection.folder = "Loja 117/".into();
        form.draft.tags = "pdv, self".into();
        form.draft.auth = Auth::Key;
        form.draft.key_file = "id_ed25519".into();
        form.secrets[0].typed = "vnc".into();
        form.secrets[2].forget = true;
        let FormResult::Save { connection, changes, connect } = form.save(true) else { panic!() };
        assert!(connect);
        assert_eq!((connection.name.as_str(), connection.folder.as_str()), ("PDV 301", "Loja 117"));
        assert_eq!(connection.tags, ["pdv", "self"]);
        assert_eq!(connection.ssh.key_file, Some(PathBuf::from("id_ed25519")));
        assert_eq!(
            changes,
            [
                (Secret::VncPassword, Change::Set("vnc".into())),
                (Secret::SshPassword, Change::Keep),
                (Secret::SshKeyPassphrase, Change::Delete)
            ]
        );
    }

    #[test]
    fn empty_name_takes_the_host_and_password_mode_drops_the_key() {
        let mut form = ssh_form();
        form.draft.connection.name = "  ".into();
        form.draft.key_file = "id_ed25519".into();
        form.draft.auth = Auth::Password;
        let connection = form.draft.finish().unwrap();
        assert_eq!(connection.name, "192.0.2.10");
        assert_eq!(connection.ssh.key_file, None);
    }

    #[test]
    fn jump_and_forwards_round_trip_and_bad_ones_open_their_pane() {
        let mut via = Connection::new();
        via.name = "Salto".into();
        via.host = "198.51.100.1".into();
        via.services.ssh = true;
        via.ssh.user = "pdv".into();
        let mut connection = ssh_form().draft.connection;
        connection.ssh.jump = via.id.clone();
        connection.ssh.forwards = vec![Forward {
            remote: true,
            listen: 15432,
            host: "127.0.0.1".into(),
            port: 5432,
            auto: true,
            note: String::new(),
        }];
        let mut form = ConnectionForm::new(connection.clone(), false, std::slice::from_ref(&via));
        assert_eq!(form.draft.jump, JumpPick::Catalog(via.id.clone()));
        assert_eq!(form.draft.finish().unwrap().ssh, connection.ssh);

        form.draft.jump = JumpPick::Other;
        form.draft.jump_other = " root@salto.lan:2222 ".into();
        assert_eq!(form.draft.finish().unwrap().ssh.jump, "root@salto.lan:2222");
        form.draft.jump_other = "x:porta".into();
        form.draft.forwards.push(ForwardRow::new());
        assert!(matches!(form.save(false), FormResult::Open));
        let fields: Vec<Field> = form.errors.iter().map(|(field, _)| *field).collect();
        assert_eq!(fields, [Field::Jump, Field::Forwards]);
        assert_eq!(form.pane, Pane::Ssh);
        assert!(Hop::list(std::slice::from_ref(&via), &via.id).is_empty());
    }

    #[test]
    fn errors_name_each_field_and_open_its_pane() {
        let mut form = ssh_form();
        form.draft.connection.host = " ".into();
        form.draft.connection.services.vnc = true;
        form.draft.connection.ssh.user.clear();
        form.draft.vnc_port = "0".into();
        form.draft.auth = Auth::Key;
        assert!(matches!(form.save(false), FormResult::Open));
        let fields: Vec<Field> = form.errors.iter().map(|(field, _)| *field).collect();
        assert_eq!(fields, [Field::Host, Field::User, Field::KeyFile, Field::VncPort]);
        assert_eq!(form.pane, Pane::General);

        let mut form = ssh_form();
        form.draft.ssh_port = "70000".into();
        assert!(matches!(form.save(false), FormResult::Open));
        assert_eq!(form.pane, Pane::Ssh);
    }

    #[test]
    fn ports_of_unchecked_services_are_not_checked() {
        let mut form = ssh_form();
        form.draft.vnc_port = "x".into();
        assert!(form.draft.finish().is_ok());
        form.draft.connection.services.vnc = true;
        assert!(form.draft.finish().is_err());
    }

    #[test]
    fn no_service_is_an_error() {
        let mut form = ssh_form();
        form.draft.connection.services.ssh = false;
        assert!(matches!(form.draft.finish(), Err(errors) if errors[0].0 == Field::Services));
    }

    #[test]
    fn closing_with_changes_asks_first() {
        let mut form = ssh_form();
        assert!(!form.is_dirty());
        assert!(form.request_close());

        form.draft.connection.name.push('x');
        assert!(form.is_dirty());
        assert!(!form.request_close());
        assert!(form.unsaved);
        form.draft.connection.name.pop();
        assert!(form.request_close(), "typing back the old value leaves nothing to lose");

        form.secrets[1].typed = "s".into();
        assert!(!form.request_close(), "a typed password counts");
        form.secrets[1].typed.clear();
        form.secrets[2].forget = true;
        assert!(!form.request_close(), "forgetting a saved secret counts");
    }

    #[test]
    fn banners_name_the_server() {
        assert_eq!(
            describe_banner(Service::Ssh, "SSH-2.0-OpenSSH_9.2p1 Debian-2"),
            ProbeState::Answered(t!("editor-test-answered", server = "OpenSSH_9.2p1"))
        );
        assert_eq!(
            describe_banner(Service::Vnc, "RFB 003.008"),
            ProbeState::Answered(t!("editor-test-answered", server = "RFB 3.8"))
        );
        assert!(matches!(describe_banner(Service::Vnc, "SSH-2.0-x"), ProbeState::Failed(_)));
        assert!(matches!(describe_banner(Service::Ssh, "RFB 003.008"), ProbeState::Failed(_)));
    }

    #[test]
    fn probe_reads_the_greeting_and_reports_a_closed_port() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        let server = std::thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            stream.write_all(b"SSH-2.0-OpenSSH_9.6\r\n").unwrap();
        });
        assert_eq!(probe("127.0.0.1", port, Duration::from_secs(2)).unwrap(), "SSH-2.0-OpenSSH_9.6");
        server.join().unwrap();
        assert_eq!(probe("127.0.0.1", port, Duration::from_secs(2)), Err(t!("editor-test-closed")));
    }
}
