//! Quick connection: the VNC address and, optionally, the SSH login whose
//! connection carries the VNC tunnel, or, for a host reached only by SSH,
//! the SSH login that opens the terminal and SFTP. Nothing typed here is
//! saved.

use std::path::PathBuf;

use eframe::egui;

use crate::address::parse_vnc_address;
use crate::catalog::Services;
use crate::catalog_list::QuickTarget;
use crate::components;
use crate::i18n::t;
use crate::style;
use crate::target::Target;

pub struct ConnectForm {
    /// The host takes only SSH and SFTP: `address` is a plain host and the
    /// SSH login is required.
    pub ssh_only: bool,
    pub address: String,
    pub vnc_password: String,
    pub ssh_enabled: bool,
    pub ssh_user: String,
    pub ssh_port: String,
    pub ssh_password: String,
    pub ssh_key: String,
    pub ssh_passphrase: String,
}

impl Default for ConnectForm {
    fn default() -> Self {
        Self {
            ssh_only: false,
            address: String::new(),
            vnc_password: String::new(),
            ssh_enabled: false,
            ssh_user: String::new(),
            ssh_port: "22".into(),
            ssh_password: String::new(),
            ssh_key: String::new(),
            ssh_passphrase: String::new(),
        }
    }
}

pub fn usage() -> String {
    t!("form-usage")
}

impl ConnectForm {
    /// Fills the form from the command line; with an address the app
    /// connects on start, like vncviewer. Passwords are only typed in the
    /// form, never passed as arguments.
    pub fn from_args(args: impl IntoIterator<Item = String>) -> Result<(Self, bool), String> {
        let mut form = Self::default();
        let mut args = args.into_iter();
        while let Some(arg) = args.next() {
            let mut value = |name: &str| args.next().ok_or_else(|| t!("form-missing-value", option = name));
            match arg.as_str() {
                "--ssh" => {
                    form.ssh_user = value("--ssh")?;
                    form.ssh_enabled = true;
                }
                "--ssh-port" => form.ssh_port = value("--ssh-port")?,
                "--ssh-key" => form.ssh_key = value("--ssh-key")?,
                _ if arg.starts_with('-') => return Err(t!("form-unknown-option", arg = arg.as_str())),
                _ if form.address.is_empty() => form.address = arg,
                _ => return Err(t!("form-extra-argument", arg = arg.as_str())),
            }
        }
        let connect_now = !form.address.is_empty();
        Ok((form, connect_now))
    }

    /// The form "Connect to …" opens: a VNC port goes to VNC, anything
    /// else to SSH and SFTP as `root` unless the text names the user.
    pub fn quick(target: &QuickTarget) -> Self {
        if target.is_vnc_port() {
            let port = target.port.unwrap_or_default();
            return Self { address: format!("{}::{port}", target.host), ..Self::default() };
        }
        Self {
            ssh_only: true,
            address: target.host.clone(),
            ssh_enabled: true,
            ssh_user: if target.user.is_empty() { "root".into() } else { target.user.clone() },
            ssh_port: target.port.unwrap_or(22).to_string(),
            ..Self::default()
        }
    }

    pub fn target(&self) -> Result<Target, String> {
        if self.ssh_only {
            let host = self.address.trim();
            if host.is_empty() {
                return Err(t!("catalog-missing-host"));
            }
            return Ok(Target {
                name: host.to_string(),
                host: host.to_string(),
                services: Services { sftp: true, vnc: false, ssh: true },
                vnc_port: 5900,
                vnc_password: None,
                tunnel: false,
                jump: None,
                forwards: Vec::new(),
                ssh: Some(self.ssh_config(host)?),
            });
        }
        let (host, vnc_port) = parse_vnc_address(&self.address)?;
        let ssh = if self.ssh_enabled { Some(self.ssh_config(&host)?) } else { None };
        Ok(Target {
            name: self.address.trim().to_string(),
            host,
            services: Services { sftp: false, vnc: true, ssh: false },
            vnc_port,
            vnc_password: non_empty(&self.vnc_password),
            tunnel: ssh.is_some(),
            jump: None,
            forwards: Vec::new(),
            ssh,
        })
    }

    fn ssh_config(&self, host: &str) -> Result<shellview_ssh::Config, String> {
        let user = self.ssh_user.trim();
        if user.is_empty() {
            return Err(t!("catalog-missing-ssh-user"));
        }
        let port = self
            .ssh_port
            .trim()
            .parse()
            .map_err(|_| t!("catalog-invalid-port", service = "SSH", text = self.ssh_port.as_str()))?;
        let base = shellview_ssh::Config::new(host, user).map_err(|error| error.to_string())?;
        Ok(shellview_ssh::Config {
            port,
            password: non_empty(&self.ssh_password),
            key_file: non_empty(self.ssh_key.trim()).map(PathBuf::from),
            key_passphrase: non_empty(&self.ssh_passphrase),
            ..base
        })
    }

    /// Returns `true` when the user submits with Enter.
    pub fn ui(&mut self, ui: &mut egui::Ui) -> bool {
        let mut fields = Vec::new();
        egui::Grid::new("connect-form").num_columns(2).spacing(style::GRID_COMPACT).show(ui, |ui| {
            if self.ssh_only {
                ui.label(t!("catalog-form-host"));
                fields.push(components::field(ui, egui::TextEdit::singleline(&mut self.address), None));
                ui.end_row();
            } else {
                ui.label(t!("form-vnc-address"));
                fields.push(components::field(
                    ui,
                    egui::TextEdit::singleline(&mut self.address).hint_text(t!("form-vnc-address-hint")),
                    None,
                ));
                ui.end_row();
                ui.label(t!("form-vnc-password"));
                fields.push(components::field(
                    ui,
                    egui::TextEdit::singleline(&mut self.vnc_password).password(true),
                    None,
                ));
                ui.end_row();
                ui.label("");
                ui.checkbox(&mut self.ssh_enabled, t!("form-ssh-tunnel"));
                ui.end_row();
            }
            if self.ssh_enabled {
                ui.label(t!("form-ssh-user"));
                fields.push(components::field(ui, egui::TextEdit::singleline(&mut self.ssh_user), None));
                ui.end_row();
                ui.label(t!("form-ssh-port"));
                fields.push(components::field(
                    ui,
                    egui::TextEdit::singleline(&mut self.ssh_port).desired_width(style::FIELD_TINY),
                    None,
                ));
                ui.end_row();
                ui.label(t!("form-ssh-password"));
                fields.push(components::field(
                    ui,
                    egui::TextEdit::singleline(&mut self.ssh_password).password(true),
                    None,
                ));
                ui.end_row();
                ui.label(t!("catalog-form-key-file"));
                fields.push(components::field(
                    ui,
                    egui::TextEdit::singleline(&mut self.ssh_key).hint_text(t!("catalog-form-key-file-hint")),
                    None,
                ));
                ui.end_row();
                ui.label(t!("catalog-form-passphrase"));
                fields.push(components::field(
                    ui,
                    egui::TextEdit::singleline(&mut self.ssh_passphrase).password(true),
                    None,
                ));
                ui.end_row();
            }
        });
        fields.iter().any(egui::Response::lost_focus) && ui.input(|input| input.key_pressed(egui::Key::Enter))
    }
}

fn non_empty(text: &str) -> Option<String> {
    (!text.is_empty()).then(|| text.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ssh_uses_the_vnc_host() {
        let form = ConnectForm {
            address: "pdv:1".into(),
            ssh_enabled: true,
            ssh_user: " root ".into(),
            ssh_port: "2222".into(),
            ..ConnectForm::default()
        };
        let target = form.target().unwrap();
        assert!(target.tunnel);
        assert_eq!((target.host.as_str(), target.vnc_port), ("pdv", 5901));
        let ssh = target.ssh.unwrap();
        assert_eq!((ssh.host.as_str(), ssh.port, ssh.user.as_str()), ("pdv", 2222, "root"));
        assert_eq!((ssh.password, ssh.key_file), (None, None));
        assert!(ssh.use_agent);

        let missing_user = ConnectForm { ssh_user: String::new(), ..form };
        assert!(missing_user.target().is_err());
    }

    #[test]
    fn connect_to_a_host_without_vnc_port_opens_ssh_only() {
        let parse = |text| ConnectForm::quick(&QuickTarget::parse(text).unwrap());

        let target = parse("10.0.0.5").target().unwrap();
        assert_eq!(target.services, Services { sftp: true, vnc: false, ssh: true });
        assert!(!target.tunnel);
        let ssh = target.ssh.unwrap();
        assert_eq!((ssh.host.as_str(), ssh.port, ssh.user.as_str()), ("10.0.0.5", 22, "root"));

        let ssh = parse("pdv@caixa.local:2222").target().unwrap().ssh.unwrap();
        assert_eq!((ssh.port, ssh.user.as_str()), (2222, "pdv"));

        let vnc = parse("caixa:5901");
        assert!(!vnc.ssh_only && !vnc.ssh_enabled);
        let target = vnc.target().unwrap();
        assert_eq!((target.services.vnc, target.vnc_port, target.ssh.is_none()), (true, 5901, true));
    }

    #[test]
    fn command_line_fills_the_form() {
        let args = ["--ssh", "root", "--ssh-port", "2222", "pdv"].map(String::from);
        let (form, connect_now) = ConnectForm::from_args(args).unwrap();
        assert!(connect_now && form.ssh_enabled);
        assert_eq!(
            (form.ssh_user.as_str(), form.ssh_port.as_str(), form.address.as_str()),
            ("root", "2222", "pdv")
        );
        assert!(!ConnectForm::from_args([]).unwrap().1);
        assert!(ConnectForm::from_args(["--ssh".to_string()]).is_err());
        assert!(ConnectForm::from_args(["--senha".to_string()]).is_err());
    }
}
