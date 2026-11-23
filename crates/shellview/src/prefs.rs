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
    pub thumbnail_rate: ThumbnailRate,
    pub thumbnail_quality: ThumbnailQuality,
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
            language: Language::System,
            theme: Theme::System,
            release_key: egui::Key::F8.name().to_string(),
            jpeg_quality: None,
            compress_level: None,
            auto_reconnect: true,
            thumbnail_rate: ThumbnailRate::PerSecond,
            thumbnail_quality: ThumbnailQuality::Low,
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
    /// Portuguese on a Portuguese system, English on any other.
    #[serde(rename = "system")]
    System,
    #[serde(rename = "pt-BR")]
    PtBr,
    #[serde(rename = "en")]
    En,
}

impl Language {
    pub const ALL: [Language; 3] = [Language::System, Language::PtBr, Language::En];

    pub fn label(self) -> &'static str {
        match self {
            Language::System => "Do sistema",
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

/// How often a thumbnail of the grid asks its server for a new picture.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ThumbnailRate {
    Every5Seconds,
    Every2Seconds,
    PerSecond,
    TwicePerSecond,
    FivePerSecond,
}

impl ThumbnailRate {
    pub const ALL: [ThumbnailRate; 5] = [
        ThumbnailRate::Every5Seconds,
        ThumbnailRate::Every2Seconds,
        ThumbnailRate::PerSecond,
        ThumbnailRate::TwicePerSecond,
        ThumbnailRate::FivePerSecond,
    ];

    pub fn label(self) -> &'static str {
        match self {
            ThumbnailRate::Every5Seconds => "1 quadro a cada 5 s",
            ThumbnailRate::Every2Seconds => "1 quadro a cada 2 s",
            ThumbnailRate::PerSecond => "1 quadro/s",
            ThumbnailRate::TwicePerSecond => "2 quadros/s",
            ThumbnailRate::FivePerSecond => "5 quadros/s",
        }
    }

    pub fn interval(self) -> std::time::Duration {
        std::time::Duration::from_millis(match self {
            ThumbnailRate::Every5Seconds => 5000,
            ThumbnailRate::Every2Seconds => 2000,
            ThumbnailRate::PerSecond => 1000,
            ThumbnailRate::TwicePerSecond => 500,
            ThumbnailRate::FivePerSecond => 200,
        })
    }
}

/// Picture quality of the grid thumbnails: what the server is asked for
/// and how far this client shrinks the screen before drawing it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ThumbnailQuality {
    Minimal,
    Low,
    Medium,
    High,
}

/// Server and client settings behind a [`ThumbnailQuality`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ThumbnailParams {
    /// Tight JPEG quality 0..=9.
    pub jpeg_quality: u8,
    /// Tight and ZRLE compression 0..=9.
    pub compress_level: u8,
    /// Widest thumbnail kept in memory, in pixels.
    pub max_width: u16,
}

impl ThumbnailQuality {
    pub const ALL: [ThumbnailQuality; 4] =
        [ThumbnailQuality::Minimal, ThumbnailQuality::Low, ThumbnailQuality::Medium, ThumbnailQuality::High];

    pub fn label(self) -> &'static str {
        match self {
            ThumbnailQuality::Minimal => "Mínima",
            ThumbnailQuality::Low => "Baixa",
            ThumbnailQuality::Medium => "Média",
            ThumbnailQuality::High => "Alta",
        }
    }

    pub fn params(self) -> ThumbnailParams {
        let (jpeg_quality, compress_level, max_width) = match self {
            ThumbnailQuality::Minimal => (0, 9, 240),
            ThumbnailQuality::Low => (2, 9, 360),
            ThumbnailQuality::Medium => (5, 6, 480),
            ThumbnailQuality::High => (8, 3, 800),
        };
        ThumbnailParams { jpeg_quality, compress_level, max_width }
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
            thumbnail_rate: ThumbnailRate::Every5Seconds,
            thumbnail_quality: ThumbnailQuality::High,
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
    fn thumbnails_default_to_one_frame_per_second_and_strong_jpeg() {
        let prefs = Preferences::default();
        assert_eq!(prefs.thumbnail_rate.interval(), std::time::Duration::from_secs(1));
        let low = prefs.thumbnail_quality.params();
        assert!(low.jpeg_quality <= 2 && low.compress_level == 9);
        // Every step of either setting is slower or faster, worse or better,
        // than the one before it.
        for pair in ThumbnailRate::ALL.windows(2) {
            assert!(pair[0].interval() > pair[1].interval());
        }
        for pair in ThumbnailQuality::ALL.windows(2) {
            let (worse, better) = (pair[0].params(), pair[1].params());
            assert!(worse.jpeg_quality < better.jpeg_quality && worse.max_width < better.max_width);
            assert!(worse.compress_level >= better.compress_level);
        }
        let text = toml::to_string(&prefs).unwrap();
        assert!(
            text.contains("thumbnail_rate = \"per-second\"") && text.contains("thumbnail_quality = \"low\"")
        );
    }

    #[test]
    fn relative_keys_come_from_the_keys_folder() {
        let prefs = Preferences { ssh_keys_dir: Some("/chaves".into()), ..Preferences::default() };
        assert_eq!(prefs.resolve_key(Path::new("id_ed25519")), Path::new("/chaves/id_ed25519"));
        let absolute = std::env::temp_dir().join("id");
        assert_eq!(prefs.resolve_key(&absolute), absolute);
    }
}
