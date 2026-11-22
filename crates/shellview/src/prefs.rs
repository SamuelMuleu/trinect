//! App preferences, in their own TOML file next to the catalog.

use std::path::{Path, PathBuf};

use eframe::egui;
use serde::{Deserialize, Serialize};

use crate::catalog::write_atomically;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Preferences {
    pub language: Language,
    pub theme: Theme,
    /// Name of the key that gives the keyboard back to this machine, as
    /// `egui::Key::name` writes it ("F8", "Pause").
    pub release_key: String,
    /// Tight JPEG quality 0..=9; `None` keeps Tight lossless.
    pub jpeg_quality: Option<u8>,
    /// Tight and ZRLE compression 0..=9; `None` leaves it to the server.
    pub compress_level: Option<u8>,
    pub auto_reconnect: bool,
    /// `None` uses ShellView's own file in the config folder.
    pub known_hosts: Option<PathBuf>,
    /// Where relative key files of the connections are taken from; `None`
    /// is `~/.ssh`.
    pub ssh_keys_dir: Option<PathBuf>,
    /// Family of an installed monospace font; `None` is egui's own.
    pub terminal_font: Option<String>,
    pub terminal_font_size: f32,
    /// Lines of terminal history kept above the screen.
    pub terminal_scrollback: usize,
}

pub const FONT_SIZES: std::ops::RangeInclusive<f32> = 8.0..=32.0;
pub const SCROLLBACK_LINES: std::ops::RangeInclusive<usize> = 0..=100_000;

impl Default for Preferences {
    fn default() -> Self {
        Self {
            language: Language::PtBr,
            theme: Theme::System,
            release_key: egui::Key::F8.name().to_string(),
            jpeg_quality: None,
            compress_level: None,
            auto_reconnect: true,
            known_hosts: None,
            ssh_keys_dir: None,
            terminal_font: None,
            terminal_font_size: 14.0,
            terminal_scrollback: 10_000,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Language {
    #[serde(rename = "pt-BR")]
    PtBr,
    #[serde(rename = "en")]
    En,
}

impl Language {
    pub const ALL: [Language; 2] = [Language::PtBr, Language::En];

    pub fn label(self) -> &'static str {
        match self {
            Language::PtBr => "Português (Brasil)",
            Language::En => "English",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Theme {
    System,
    Light,
    Dark,
}

impl Theme {
    pub const ALL: [Theme; 3] = [Theme::System, Theme::Light, Theme::Dark];

    pub fn label(self) -> &'static str {
        match self {
            Theme::System => "Do sistema",
            Theme::Light => "Claro",
            Theme::Dark => "Escuro",
        }
    }

    pub fn preference(self) -> egui::ThemePreference {
        match self {
            Theme::System => egui::ThemePreference::System,
            Theme::Light => egui::ThemePreference::Light,
            Theme::Dark => egui::ThemePreference::Dark,
        }
    }
}

/// Keys offered for releasing the keyboard: ones remote desktops rarely
/// need.
pub const RELEASE_KEYS: [egui::Key; 6] =
    [egui::Key::F8, egui::Key::F9, egui::Key::F10, egui::Key::F11, egui::Key::F12, egui::Key::Pause];

impl Preferences {
    /// Only one of `RELEASE_KEYS`: a letter edited into the file would
    /// stop reaching the remote screen.
    pub fn release_key(&self) -> egui::Key {
        egui::Key::from_name(&self.release_key)
            .filter(|key| RELEASE_KEYS.contains(key))
            .unwrap_or(egui::Key::F8)
    }

    /// Size and history within their ranges, whatever the file says.
    pub fn terminal(&self) -> crate::terminal::TerminalSettings {
        let size = if self.terminal_font_size.is_finite() { self.terminal_font_size } else { 14.0 };
        crate::terminal::TerminalSettings {
            font_size: size.clamp(*FONT_SIZES.start(), *FONT_SIZES.end()),
            scrollback: self.terminal_scrollback.min(*SCROLLBACK_LINES.end()),
        }
    }

    pub fn known_hosts_path(&self) -> Option<PathBuf> {
        self.known_hosts.clone().or_else(shellview_ssh::known_hosts::default_path)
    }

    pub fn ssh_keys_dir(&self) -> Option<PathBuf> {
        self.ssh_keys_dir.clone().or_else(|| std::env::home_dir().map(|home| home.join(".ssh")))
    }

    /// A relative key file of a connection, found in the keys folder.
    pub fn resolve_key(&self, key_file: &Path) -> PathBuf {
        match self.ssh_keys_dir() {
            Some(dir) if key_file.is_relative() => dir.join(key_file),
            _ => key_file.to_path_buf(),
        }
    }

    /// A missing or unreadable file gives the defaults and the reason.
    pub fn load(path: &Path) -> (Self, Option<String>) {
        match std::fs::read_to_string(path) {
            Ok(text) => match toml::from_str(&text) {
                Ok(prefs) => (prefs, None),
                Err(error) => (Self::default(), Some(format!("{}: {error}", path.display()))),
            },
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => (Self::default(), None),
            Err(error) => (Self::default(), Some(format!("{}: {error}", path.display()))),
        }
    }

    pub fn save(&self, path: &Path) -> Result<(), String> {
        write_atomically(path, &toml::to_string_pretty(self).expect("preferences always serialize"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn toml_round_trip_and_defaults() {
        let prefs = Preferences {
            language: Language::En,
            theme: Theme::Dark,
            release_key: "Pause".into(),
            jpeg_quality: Some(6),
            compress_level: Some(2),
            auto_reconnect: false,
            known_hosts: Some("/tmp/kh".into()),
            ssh_keys_dir: None,
            terminal_font: Some("DejaVu Sans Mono".into()),
            terminal_font_size: 12.5,
            terminal_scrollback: 5000,
        };
        let text = toml::to_string_pretty(&prefs).unwrap();
        assert_eq!(toml::from_str::<Preferences>(&text).unwrap(), prefs);
        assert_eq!(prefs.release_key(), egui::Key::Pause);

        let defaults: Preferences = toml::from_str("theme = \"light\"").unwrap();
        assert_eq!(defaults, Preferences { theme: Theme::Light, ..Preferences::default() });
        assert_eq!(defaults.release_key(), egui::Key::F8);
        assert_eq!(Preferences { release_key: "A".into(), ..defaults.clone() }.release_key(), egui::Key::F8);

        let wild = Preferences { terminal_font_size: 400.0, terminal_scrollback: usize::MAX, ..defaults };
        assert_eq!(wild.terminal().font_size, 32.0);
        assert_eq!(wild.terminal().scrollback, 100_000);
    }

    #[test]
    fn relative_keys_come_from_the_keys_folder() {
        let prefs = Preferences { ssh_keys_dir: Some("/chaves".into()), ..Preferences::default() };
        assert_eq!(prefs.resolve_key(Path::new("id_ed25519")), Path::new("/chaves/id_ed25519"));
        let absolute = std::env::temp_dir().join("id");
        assert_eq!(prefs.resolve_key(&absolute), absolute);
    }
}
