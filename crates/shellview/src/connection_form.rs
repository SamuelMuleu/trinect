//! Editor of one catalog connection. Passwords typed here go to the vault;
//! the fields start empty and an empty field keeps what is saved.

use std::path::PathBuf;

use eframe::egui;

use crate::catalog::{Connection, clean_folder, parse_tags};
use crate::components;
use crate::i18n::t;
use crate::style;
use crate::vault::{Change, Secret};

pub struct ConnectionForm {
    connection: Connection,
    is_new: bool,
    vnc_port: String,
    ssh_port: String,
    tags: String,
    key_file: String,
    secrets: [SecretField; 3],
    error: Option<String>,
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
    Save(Box<Connection>, Vec<(Secret, Change)>),
    Cancel,
}

impl ConnectionForm {
    pub fn new(connection: Connection, is_new: bool) -> Self {
        Self {
            vnc_port: connection.vnc.port.to_string(),
            ssh_port: connection.ssh.port.to_string(),
            tags: connection.tags.join(", "),
            key_file: connection
                .ssh
                .key_file
                .as_ref()
                .map(|path| path.display().to_string())
                .unwrap_or_default(),
            connection,
            is_new,
            secrets: Default::default(),
            error: None,
        }
    }

    fn finish(&self) -> Result<FormResult, String> {
        let mut connection = self.connection.clone();
        connection.name = connection.name.trim().to_string();
        connection.host = connection.host.trim().to_string();
        connection.folder = clean_folder(&connection.folder);
        connection.tags = parse_tags(&self.tags);
        connection.ssh.user = connection.ssh.user.trim().to_string();
        connection.vnc.port = parse_port(&self.vnc_port, "VNC")?;
        connection.ssh.port = parse_port(&self.ssh_port, "SSH")?;
        let key_file = self.key_file.trim();
        connection.ssh.key_file = (!key_file.is_empty()).then(|| PathBuf::from(key_file));
        connection.validate()?;
        let changes =
            Secret::ALL.iter().zip(&self.secrets).map(|(secret, field)| (*secret, field.change())).collect();
        Ok(FormResult::Save(Box::new(connection), changes))
    }

    /// Shows the form in a modal; `folders` feeds the folder picker.
    pub fn show(&mut self, ctx: &egui::Context, folders: &[String]) -> FormResult {
        let mut result = FormResult::Open;
        let modal = components::modal(ctx, egui::Id::unique("connection-form")).show(ctx, |ui| {
            ui.set_width(style::DIALOG_M);
            ui.heading(if self.is_new { t!("catalog-form-new") } else { t!("catalog-form-edit") });
            ui.add_space(style::SPACE_2);
            let enter = self.fields_ui(ui, folders);
            ui.add_space(style::SPACE_3);
            if let Some(error) = &self.error {
                ui.colored_label(ui.visuals().error_fg_color, error);
            }
            ui.horizontal(|ui| {
                if ui.add(components::primary(t!("catalog-form-save"))).clicked() || enter {
                    match self.finish() {
                        Ok(done) => result = done,
                        Err(error) => self.error = Some(error),
                    }
                }
                if ui.add(components::button(t!("catalog-form-cancel"))).clicked() {
                    result = FormResult::Cancel;
                }
            });
        });
        if modal.should_close() && matches!(result, FormResult::Open) {
            result = FormResult::Cancel;
        }
        result
    }

    /// Returns `true` when Enter leaves a text field.
    fn fields_ui(&mut self, ui: &mut egui::Ui, folders: &[String]) -> bool {
        let saved_hint = if self.is_new { String::new() } else { t!("catalog-form-saved-hint") };
        let mut fields = Vec::new();
        let connection = &mut self.connection;
        egui::Grid::new("connection-fields").num_columns(2).spacing(style::GRID_FORM).show(ui, |ui| {
            ui.label(t!("catalog-form-name"));
            let name = components::field(
                ui,
                egui::TextEdit::singleline(&mut connection.name).hint_text(t!("catalog-form-name-hint")),
                None,
            );
            if self.is_new && connection.name.is_empty() && !ui.memory(|memory| memory.has_focus(name.id)) {
                name.request_focus();
            }
            fields.push(name);
            ui.end_row();
            ui.label(t!("catalog-form-host"));
            fields.push(components::field(
                ui,
                egui::TextEdit::singleline(&mut connection.host).hint_text(t!("catalog-form-host-hint")),
                None,
            ));
            ui.end_row();
            ui.label(t!("catalog-form-folder"));
            ui.horizontal(|ui| {
                fields.push(components::field(
                    ui,
                    egui::TextEdit::singleline(&mut connection.folder)
                        .hint_text(t!("catalog-form-folder-hint"))
                        .desired_width(style::FIELD_L),
                    None,
                ));
                egui::ComboBox::from_id_salt("folder-pick").selected_text("").width(24.0).show_ui(ui, |ui| {
                    ui.selectable_value(&mut connection.folder, String::new(), t!("catalog-root"));
                    for folder in folders {
                        ui.selectable_value(&mut connection.folder, folder.clone(), folder);
                    }
                });
            });
            ui.end_row();
            ui.label(t!("catalog-form-tags"));
            fields.push(components::field(
                ui,
                egui::TextEdit::singleline(&mut self.tags).hint_text(t!("catalog-form-tags-hint")),
                None,
            ));
            ui.end_row();
            ui.label(t!("catalog-form-services"));
            ui.horizontal(|ui| {
                ui.checkbox(&mut connection.services.sftp, "SFTP");
                ui.checkbox(&mut connection.services.vnc, "VNC");
                ui.checkbox(&mut connection.services.ssh, "SSH");
            });
            ui.end_row();
        });

        let uses_ssh = connection.services.uses_ssh_login();
        if connection.services.vnc {
            section(ui, "VNC");
            egui::Grid::new("vnc-fields").num_columns(2).spacing(style::GRID_FORM).show(ui, |ui| {
                ui.label(t!("catalog-form-port"));
                fields.push(components::field(
                    ui,
                    egui::TextEdit::singleline(&mut self.vnc_port).desired_width(style::FIELD_PORT),
                    None,
                ));
                ui.end_row();
                secret_row(
                    ui,
                    &t!("catalog-form-password"),
                    &mut self.secrets[0],
                    &saved_hint,
                    self.is_new,
                    &mut fields,
                );
                ui.label("");
                ui.add_enabled(
                    uses_ssh,
                    egui::Checkbox::new(&mut connection.vnc.tunnel, t!("catalog-form-tunnel")),
                )
                .on_disabled_hover_text(t!("catalog-form-tunnel-disabled"));
                ui.end_row();
            });
        }
        if uses_ssh {
            section(ui, &t!("catalog-form-ssh-section"));
            egui::Grid::new("ssh-fields").num_columns(2).spacing(style::GRID_FORM).show(ui, |ui| {
                ui.label(t!("catalog-form-port"));
                fields.push(components::field(
                    ui,
                    egui::TextEdit::singleline(&mut self.ssh_port).desired_width(style::FIELD_PORT),
                    None,
                ));
                ui.end_row();
                ui.label(t!("catalog-form-user"));
                fields.push(components::field(
                    ui,
                    egui::TextEdit::singleline(&mut connection.ssh.user),
                    None,
                ));
                ui.end_row();
                secret_row(
                    ui,
                    &t!("catalog-form-password"),
                    &mut self.secrets[1],
                    &saved_hint,
                    self.is_new,
                    &mut fields,
                );
                ui.label(t!("catalog-form-key-file"));
                fields.push(components::field(
                    ui,
                    egui::TextEdit::singleline(&mut self.key_file)
                        .hint_text(t!("catalog-form-key-file-hint")),
                    None,
                ));
                ui.end_row();
                secret_row(
                    ui,
                    &t!("catalog-form-passphrase"),
                    &mut self.secrets[2],
                    &saved_hint,
                    self.is_new,
                    &mut fields,
                );
            });
        }
        fields.iter().any(egui::Response::lost_focus) && ui.input(|input| input.key_pressed(egui::Key::Enter))
    }
}

fn section(ui: &mut egui::Ui, title: &str) {
    ui.add_space(style::SPACE_3);
    ui.label(egui::RichText::new(title).strong());
    ui.separator();
}

fn secret_row(
    ui: &mut egui::Ui,
    label: &str,
    field: &mut SecretField,
    hint: &str,
    is_new: bool,
    fields: &mut Vec<egui::Response>,
) {
    ui.label(label);
    ui.horizontal(|ui| {
        fields.push(
            ui.add_enabled(
                !field.forget,
                egui::TextEdit::singleline(&mut field.typed)
                    .password(true)
                    .hint_text(hint)
                    .desired_width(style::FIELD_M),
            ),
        );
        if !is_new {
            ui.checkbox(&mut field.forget, t!("catalog-form-forget"));
        }
    });
    ui.end_row();
}

fn parse_port(text: &str, service: &str) -> Result<u16, String> {
    text.trim()
        .parse()
        .ok()
        .filter(|port| *port > 0)
        .ok_or_else(|| t!("catalog-invalid-port", service = service, text = text))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finish_cleans_fields_and_reports_secret_changes() {
        let mut form = ConnectionForm::new(Connection::new(), false);
        form.connection.name = " PDV 301 ".into();
        form.connection.host = "192.0.2.10".into();
        form.connection.folder = "Loja 117/".into();
        form.connection.services.ssh = true;
        form.connection.ssh.user = "root".into();
        form.tags = "pdv, self".into();
        form.key_file = "id_ed25519".into();
        form.secrets[0].typed = "vnc".into();
        form.secrets[2].forget = true;
        let FormResult::Save(connection, changes) = form.finish().unwrap() else { panic!() };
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
        form.vnc_port = "0".into();
        assert!(form.finish().is_err());
    }
}
