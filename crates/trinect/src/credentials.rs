//! The login prompt, `secretPrompt` in the mockup: asks only what the
//! connection lacks. The user is asked before connecting; the password
//! after the server refuses the login, since a connection without a key
//! file may log in through the agent and saves no hint of it.

use eframe::egui;

use crate::catalog::Connection;
use crate::components;
use crate::i18n::t;
use crate::icons::Icon;
use crate::style;
use crate::tabs::TabId;
use crate::theme;

/// Whether opening the connection must ask the user first.
pub fn missing_user(connection: &Connection) -> bool {
    connection.services.uses_ssh_login() && connection.ssh.user.trim().is_empty()
}

/// Whether a refused login is worth a password prompt: a key file means
/// the key was refused, and a password would not be tried anyway.
pub fn asks_password(connection: &Connection) -> bool {
    connection.services.uses_ssh_login() && connection.ssh.key_file.is_none()
}

/// Times the server refused the login of a tab, and whether the password
/// typed for it goes to the vault once it works.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct Attempt {
    pub refused: u32,
    pub keep: bool,
}

impl Attempt {
    /// A refusal: the count grows and nothing is kept.
    pub fn refuse(&mut self) {
        self.refused += 1;
        self.keep = false;
    }
}

pub struct LoginPrompt {
    pub connection: String,
    /// The failed tab to open again; `None` opens a new one.
    pub tab: Option<TabId>,
    name: String,
    host: String,
    port: u16,
    /// `Some` while the user is asked.
    user: Option<String>,
    known_user: String,
    /// `Some` while the password is asked.
    password: Option<String>,
    keep: bool,
    error: Option<String>,
    /// The group whose credential the connection inherits, to say where
    /// the login comes from.
    inherited: Option<String>,
    focus: bool,
}

pub enum PromptResult {
    Open,
    Cancel,
    Submit { user: Option<String>, password: Option<String>, keep: bool },
}

impl LoginPrompt {
    /// Asks the user of a connection that has none.
    pub fn user(connection: &Connection, tab: Option<TabId>) -> Self {
        Self { user: Some(String::new()), ..Self::new(connection, tab) }
    }

    /// Asks the password after `refused` refusals; the first prompt of a
    /// connection without a saved password has none.
    pub fn password(connection: &Connection, tab: TabId, attempt: Attempt, password_tried: bool) -> Self {
        let error = password_tried.then(|| refusal(&connection.host, attempt.refused));
        Self { password: Some(String::new()), error, ..Self::new(connection, Some(tab)) }
    }

    fn new(connection: &Connection, tab: Option<TabId>) -> Self {
        Self {
            connection: connection.id.clone(),
            tab,
            name: connection.name.clone(),
            host: connection.host.clone(),
            port: connection.ssh.port,
            user: None,
            known_user: connection.ssh.user.clone(),
            password: None,
            keep: true,
            error: None,
            inherited: connection.inherit.then(|| connection.folder.replace('/', " / ")),
            focus: true,
        }
    }

    pub fn show(&mut self, ctx: &egui::Context) -> PromptResult {
        let mut submit = false;
        let mut cancel = false;
        let title = t!("login-title", name = self.name.as_str());
        let modal = components::dialog(ctx, egui::Id::unique("login-prompt"), style::DIALOG_M, |ui| {
            components::dialog_header(ui, Icon::Key, &title, None, false);
            components::dialog_body(ui, |ui| {
                let what = match (self.user.is_some(), self.password.is_some()) {
                    (true, true) => t!("login-missing-both"),
                    (true, false) => t!("login-missing-user"),
                    _ => t!("login-missing-password"),
                };
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing.x = 0.0;
                    ui.label(what);
                    mono_strong(ui, &format!("{}:{}", self.host, self.port));
                    ui.label(".");
                });
                egui::Grid::new("login-grid")
                    .num_columns(2)
                    .min_col_width(LABEL_WIDTH)
                    .spacing(egui::vec2(style::SPACE_3, style::SPACE_2))
                    .show(ui, |ui| submit = self.fields(ui));
            });
            components::dialog_footer(
                ui,
                |_| {},
                |ui| {
                    cancel = ui.add(components::button(t!("app-cancel"))).clicked();
                    submit |= ui.add(components::primary(t!("app-connect"))).clicked();
                },
            );
        });
        if cancel || (modal.should_close() && !submit) {
            return PromptResult::Cancel;
        }
        if !submit {
            return PromptResult::Open;
        }
        let user = self.user.as_ref().map(|user| user.trim().to_string());
        if user.as_ref().is_some_and(String::is_empty) || self.password.as_ref().is_some_and(String::is_empty)
        {
            self.focus = true;
            return PromptResult::Open;
        }
        PromptResult::Submit { user, password: self.password.clone(), keep: self.keep }
    }

    /// The rows of the grid; returns whether Enter was pressed in a field.
    fn fields(&mut self, ui: &mut egui::Ui) -> bool {
        let mut enter = false;
        let mut focus = std::mem::take(&mut self.focus);
        label(ui, &t!("login-user"));
        match &mut self.user {
            Some(user) => {
                let field =
                    components::field(ui, egui::TextEdit::singleline(user).desired_width(FIELD_WIDTH), None);
                if std::mem::take(&mut focus) {
                    field.request_focus();
                }
                enter |= field.lost_focus() && ui.input(|input| input.key_pressed(egui::Key::Enter));
            }
            None => mono_strong(ui, &format!("{}@{}", self.known_user, self.host)),
        }
        ui.end_row();
        if let Some(password) = &mut self.password {
            // With an error under the field the row grows; the label stays
            // on the field line, as in the mockup.
            ui.with_layout(egui::Layout::top_down(egui::Align::Min), |ui| label(ui, &t!("login-password")));
            let edit = egui::TextEdit::singleline(password).password(true).desired_width(FIELD_WIDTH);
            let field = components::field(ui, edit, self.error.as_deref());
            if focus {
                field.request_focus();
            }
            enter |= field.lost_focus() && ui.input(|input| input.key_pressed(egui::Key::Enter));
            ui.end_row();
            ui.label("");
            ui.checkbox(&mut self.keep, t!("login-keep"));
            ui.end_row();
        }
        if self.user.is_some() {
            ui.label("");
            components::note(ui, &t!("login-user-saved"));
            ui.end_row();
        }
        if let Some(group) = &self.inherited {
            ui.label("");
            components::note(ui, &t!("login-inherited", group = group.as_str()));
            ui.end_row();
        }
        enter
    }
}

/// The refusal under the password field; from the second on it counts.
fn refusal(host: &str, refused: u32) -> String {
    t!("login-refused", host = host, tries = refused)
}

/// The label column of `.form` in the mockup, the field takes the rest.
const LABEL_WIDTH: f32 = 136.0;
const FIELD_WIDTH: f32 = f32::INFINITY;

fn label(ui: &mut egui::Ui, text: &str) {
    ui.allocate_ui_with_layout(
        egui::vec2(LABEL_WIDTH, style::CONTROL_HEIGHT),
        egui::Layout::left_to_right(egui::Align::Center),
        |ui| ui.label(text),
    );
}

fn mono_strong(ui: &mut egui::Ui, text: &str) {
    let color = theme::current(ui.ctx()).text_strong.color32();
    ui.label(egui::RichText::new(text).font(egui::FontId::monospace(style::TEXT_BODY)).color(color));
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ssh_connection(user: &str, key: Option<&str>) -> Connection {
        let mut connection = Connection::new();
        connection.host = "web401".into();
        connection.services.ssh = true;
        connection.ssh.user = user.into();
        connection.ssh.key_file = key.map(Into::into);
        connection
    }

    #[test]
    fn asks_the_user_only_when_the_ssh_login_has_none() {
        assert!(missing_user(&ssh_connection("", None)));
        assert!(missing_user(&ssh_connection("  ", None)));
        assert!(!missing_user(&ssh_connection("ops", None)));
        let mut vnc_only = ssh_connection("", None);
        vnc_only.services.ssh = false;
        vnc_only.services.sftp = false;
        vnc_only.services.vnc = true;
        vnc_only.vnc.tunnel = false;
        assert!(!missing_user(&vnc_only));
    }

    #[test]
    fn an_inherited_login_names_its_group() {
        let mut connection = ssh_connection("ops", None);
        assert_eq!(LoginPrompt::user(&connection, None).inherited, None);
        connection.folder = "Filiais/Filial 117".into();
        connection.inherit = true;
        assert_eq!(LoginPrompt::user(&connection, None).inherited.as_deref(), Some("Filiais / Filial 117"));
    }

    #[test]
    fn a_refused_key_asks_no_password() {
        assert!(asks_password(&ssh_connection("ops", None)));
        assert!(!asks_password(&ssh_connection("ops", Some("id_ed25519"))));
    }

    #[test]
    fn a_refusal_counts_and_keeps_nothing() {
        let mut attempt = Attempt { refused: 0, keep: true };
        attempt.refuse();
        assert_eq!(attempt, Attempt { refused: 1, keep: false });
        attempt.refuse();
        assert_eq!(attempt.refused, 2);
    }
}
