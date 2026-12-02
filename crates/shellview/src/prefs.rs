//! App preferences, in their own TOML file next to the catalog.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use eframe::egui;
use serde::{Deserialize, Serialize};

use crate::catalog::write_atomically;
use crate::i18n::t;
use crate::theme::{self, AppTheme, TerminalTheme};
use crate::{session_layout, style};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Preferences {
    pub language: Language,
    /// Name of the app theme, or `theme::SYSTEM` to follow the system
    /// between the built-in light and dark ones.
    pub theme: String,
    pub terminal_theme: String,
    /// Name of the key that gives the keyboard back to this machine, as
    /// `egui::Key::name` writes it ("ControlRight", "Pause").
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
    /// The user's themes; the built-in ones are not saved.
    pub app_themes: Vec<AppTheme>,
    pub terminal_themes: Vec<TerminalTheme>,
    /// Shortcuts changed from their defaults, by action id
    /// (`shortcuts::Action::id`), as "Ctrl+Shift+K".
    pub shortcuts: BTreeMap<String, String>,
    pub layout: Layout,
    /// The layout a connection keeps ("Fixar layout desta conexão"), by
    /// connection id.
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    pub pinned_layouts: BTreeMap<String, PinnedLayout>,
}

/// The columns a connection opens with when its layout is pinned.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, Default)]
#[serde(default)]
pub struct PinnedLayout {
    /// SFTP, VNC and SSH minimized.
    pub minimized: [bool; 3],
    pub layout: Layout,
}

/// The columns every new session opens with: SFTP and SSH widths side by
/// side and their heights stacked; VNC takes the rest.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Layout {
    pub sftp_width: f32,
    pub ssh_width: f32,
    pub sftp_height: f32,
    pub ssh_height: f32,
}

impl Default for Layout {
    fn default() -> Self {
        Self {
            sftp_width: style::COLUMN_SIDE,
            ssh_width: style::COLUMN_TERMINAL,
            sftp_height: session_layout::ROW_DEFAULT[0],
            ssh_height: session_layout::ROW_DEFAULT[2],
        }
    }
}

/// `terminal_theme` that takes the colors of the app theme.
pub const FOLLOW_APP: &str = "follow";
/// The built-in light terminal theme.
const LIGHT_TERMINAL: &str = "shellview-light";

/// Widest a side column may be set, which the window may still narrow.
pub const LAYOUT_WIDTH_MAX: f32 = 1200.0;

impl Layout {
    /// The widths, by position SFTP, VNC, SSH, within their useful minimum
    /// and `LAYOUT_WIDTH_MAX`; VNC is 0, the rest of the window.
    pub fn widths(&self) -> [f32; 3] {
        let width =
            |value: f32, position: usize| value.clamp(session_layout::COLUMN_MIN[position], LAYOUT_WIDTH_MAX);
        [width(self.sftp_width, 0), 0.0, width(self.ssh_width, 2)]
    }

    /// The stacked heights, by position, within `ROW_MIN..=ROW_MAX`.
    pub fn heights(&self) -> [f32; 3] {
        let height = |value: f32| value.clamp(session_layout::ROW_MIN, session_layout::ROW_MAX);
        [height(self.sftp_height), 0.0, height(self.ssh_height)]
    }
}

pub const FONT_SIZES: std::ops::RangeInclusive<f32> = 8.0..=32.0;
pub const SCROLLBACK_LINES: std::ops::RangeInclusive<usize> = 0..=100_000;

impl Default for Preferences {
    fn default() -> Self {
        Self {
            language: Language::System,
            theme: theme::SYSTEM.into(),
            terminal_theme: FOLLOW_APP.into(),
            release_key: egui::Key::ControlRight.name().to_string(),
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
            app_themes: Vec::new(),
            terminal_themes: Vec::new(),
            shortcuts: BTreeMap::new(),
            layout: Layout::default(),
            pinned_layouts: BTreeMap::new(),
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

    pub fn label(self) -> String {
        match self {
            Language::System => t!("language-system"),
            Language::PtBr => t!("language-pt-br"),
            Language::En => t!("language-en"),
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

    pub fn label(self) -> String {
        match self {
            ThumbnailRate::Every5Seconds => t!("rate-every-5-seconds"),
            ThumbnailRate::Every2Seconds => t!("rate-every-2-seconds"),
            ThumbnailRate::PerSecond => t!("rate-per-second"),
            ThumbnailRate::TwicePerSecond => t!("rate-twice-per-second"),
            ThumbnailRate::FivePerSecond => t!("rate-five-per-second"),
        }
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

    pub fn label(self) -> String {
        match self {
            ThumbnailQuality::Minimal => t!("quality-minimal"),
            ThumbnailQuality::Low => t!("quality-low"),
            ThumbnailQuality::Medium => t!("quality-medium"),
            ThumbnailQuality::High => t!("quality-high"),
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
/// need. F8 is out: the store checkout app answers it with "Cancel".
pub const RELEASE_KEYS: [egui::Key; 6] = [
    egui::Key::ControlRight,
    egui::Key::F9,
    egui::Key::F10,
    egui::Key::F11,
    egui::Key::F12,
    egui::Key::Pause,
];

/// The name of a release key as the interface writes it.
pub fn release_key_label(key: egui::Key) -> String {
    match key {
        egui::Key::ControlRight => crate::i18n::t!("key-control-right"),
        key => key.name().to_string(),
    }
}

impl Preferences {
    /// Only one of `RELEASE_KEYS`: a letter edited into the file would
    /// stop reaching the remote screen, and the old default F8 becomes the
    /// right Ctrl.
    pub fn release_key(&self) -> egui::Key {
        egui::Key::from_name(&self.release_key)
            .filter(|key| RELEASE_KEYS.contains(key))
            .unwrap_or(egui::Key::ControlRight)
    }

    /// Size and history within their ranges, whatever the file says.
    pub fn terminal(&self) -> crate::terminal::TerminalSettings {
        let size = if self.terminal_font_size.is_finite() { self.terminal_font_size } else { 14.0 };
        crate::terminal::TerminalSettings {
            font_size: size.clamp(*FONT_SIZES.start(), *FONT_SIZES.end()),
            scrollback: self.terminal_scrollback.min(*SCROLLBACK_LINES.end()),
        }
    }

    /// Built-in app themes, then the user's.
    /// The defaults, keeping the themes the user made, as "Restore
    /// default settings" does; the catalog, the vault and the known hosts
    /// live in other files.
    pub fn restored(&self) -> Self {
        Self {
            app_themes: self.app_themes.clone(),
            terminal_themes: self.terminal_themes.clone(),
            ..Self::default()
        }
    }

    pub fn app_themes(&self) -> Vec<AppTheme> {
        AppTheme::builtin().into_iter().chain(self.app_themes.iter().cloned()).collect()
    }

    pub fn terminal_themes(&self) -> Vec<TerminalTheme> {
        TerminalTheme::builtin().into_iter().chain(self.terminal_themes.iter().cloned()).collect()
    }

    /// `None` follows the system; so does a name no theme has.
    pub fn app_theme(&self) -> Option<AppTheme> {
        self.app_themes().into_iter().find(|theme| theme.name == self.theme)
    }

    /// A name no theme has gives ShellView's own. `FOLLOW_APP` is the dark
    /// one here; `terminal_theme_for` resolves it against the app theme.
    pub fn terminal_theme(&self) -> TerminalTheme {
        let mut themes = self.terminal_themes();
        let chosen = themes.iter().position(|theme| theme.name == self.terminal_theme).unwrap_or(0);
        themes.swap_remove(chosen)
    }

    /// The terminal theme with the app showing `app`: the chosen one, or
    /// with `FOLLOW_APP` the background and text of the app theme, as
    /// `--term-bg` and `--term-fg` of the mockup.
    pub fn terminal_theme_for(&self, app: &str) -> TerminalTheme {
        if self.terminal_theme != FOLLOW_APP {
            return self.terminal_theme();
        }
        let builtin = TerminalTheme::builtin();
        let light = app == theme::LIGHT;
        let base = if light { LIGHT_TERMINAL } else { theme::SHELLVIEW_TERMINAL };
        let mut chosen =
            builtin.into_iter().find(|theme| theme.name == base).unwrap_or_else(|| self.terminal_theme());
        let colors = match app {
            theme::NORD => Some(([0x24, 0x29, 0x33], [0xd8, 0xde, 0xe9])),
            theme::DRACULA => Some(([0x21, 0x22, 0x2c], [0xf8, 0xf8, 0xf2])),
            theme::HIGH_CONTRAST => Some(([0x00; 3], [0xff; 3])),
            _ => None,
        };
        if let Some((background, foreground)) = colors {
            chosen.background = theme::Hex(background);
            chosen.foreground = theme::Hex(foreground);
        }
        chosen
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
            Ok(text) => match toml::from_str::<Self>(&text) {
                Ok(mut prefs) => {
                    // A key no longer offered, F8 among them, is written
                    // back as the one in use, so the next save keeps it.
                    prefs.release_key = prefs.release_key().name().to_string();
                    (prefs, None)
                }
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
            theme: theme::DARK.into(),
            terminal_theme: "Meu".into(),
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
            app_themes: vec![AppTheme { name: "Meu app".into(), ..AppTheme::builtin()[2].clone() }],
            terminal_themes: vec![TerminalTheme {
                name: "Meu".into(),
                ..TerminalTheme::builtin()[1].clone()
            }],
            shortcuts: BTreeMap::from([("search".into(), "Ctrl+Shift+K".into())]),
            layout: Layout { sftp_width: 300.0, ssh_width: 500.0, sftp_height: 250.0, ssh_height: 400.0 },
            pinned_layouts: BTreeMap::from([(
                "pdv301".into(),
                PinnedLayout { minimized: [true, false, false], layout: Layout::default() },
            )]),
        };
        let text = toml::to_string_pretty(&prefs).unwrap();
        assert_eq!(toml::from_str::<Preferences>(&text).unwrap(), prefs);
        assert_eq!(prefs.release_key(), egui::Key::Pause);
        assert_eq!(prefs.app_theme().unwrap().name, theme::DARK);
        assert_eq!(prefs.terminal_theme(), prefs.terminal_themes[0]);

        let defaults: Preferences = toml::from_str("theme = \"light\"").unwrap();
        assert_eq!(defaults, Preferences { theme: theme::LIGHT.into(), ..Preferences::default() });
        assert!(Preferences::default().app_theme().is_none());
        let unknown =
            Preferences { theme: "apagado".into(), terminal_theme: "apagado".into(), ..defaults.clone() };
        assert!(unknown.app_theme().is_none());
        assert_eq!(unknown.terminal_theme().name, theme::SHELLVIEW_TERMINAL);
        assert_eq!(defaults.release_key(), egui::Key::ControlRight);
        assert_eq!(
            Preferences { release_key: "A".into(), ..defaults.clone() }.release_key(),
            egui::Key::ControlRight
        );

        let wild = Preferences { terminal_font_size: 400.0, terminal_scrollback: usize::MAX, ..defaults };
        assert_eq!(wild.terminal().font_size, 32.0);
        assert_eq!(wild.terminal().scrollback, 100_000);
    }

    #[test]
    fn layout_reads_its_section_and_keeps_widths_in_range() {
        assert_eq!(Layout::default().widths(), [280.0, 0.0, 420.0]);
        assert_eq!(Layout::default().heights(), [340.0, 0.0, 320.0]);
        let prefs: Preferences =
            toml::from_str("[layout]\nsftp_width = 300.0\nssh_height = 500.0\n").unwrap();
        assert_eq!(prefs.layout, Layout { sftp_width: 300.0, ssh_height: 500.0, ..Layout::default() });
        let text = toml::to_string_pretty(&prefs).unwrap();
        assert_eq!(toml::from_str::<Preferences>(&text).unwrap(), prefs);
        let wild = Layout { sftp_width: 10.0, ssh_width: 9000.0, sftp_height: 0.0, ssh_height: 9000.0 };
        assert_eq!(wild.widths(), [260.0, 0.0, LAYOUT_WIDTH_MAX]);
        assert_eq!(wild.heights(), [200.0, 0.0, 1200.0]);
        let restored = Preferences { layout: wild, ..Preferences::default() }.restored();
        assert_eq!(restored.layout, Layout::default());
    }

    #[test]
    fn saved_f8_moves_to_right_ctrl() {
        let dir = std::env::temp_dir().join(format!("shellview-prefs-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("preferences.toml");
        for (saved, kept) in [("F8", "ControlRight"), ("Pause", "Pause"), ("ControlRight", "ControlRight")] {
            std::fs::write(&path, format!("release_key = \"{saved}\"\n")).unwrap();
            let (prefs, error) = Preferences::load(&path);
            assert_eq!(error, None);
            assert_eq!(prefs.release_key, kept);
        }
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn thumbnails_default_to_one_frame_per_second_and_strong_jpeg() {
        let prefs = Preferences::default();
        assert_eq!(prefs.thumbnail_rate, ThumbnailRate::PerSecond);
        let low = prefs.thumbnail_quality.params();
        assert!(low.jpeg_quality <= 2 && low.compress_level == 9);
        // Every step of either setting is slower or faster, worse or better,
        // than the one before it.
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

    #[test]
    fn restoring_keeps_only_the_custom_themes() {
        let mut changed = Preferences {
            theme: theme::DARK.into(),
            jpeg_quality: Some(3),
            app_themes: vec![AppTheme { name: "Meu".into(), ..AppTheme::builtin()[0].clone() }],
            ..Preferences::default()
        };
        changed.shortcuts.insert("search".into(), "Ctrl+B".into());
        let restored = changed.restored();
        assert_eq!(restored.app_themes, changed.app_themes);
        assert_eq!(Preferences { app_themes: Vec::new(), ..restored }, Preferences::default());
    }

    #[test]
    fn a_following_terminal_takes_the_colors_of_the_app_theme() {
        let prefs = Preferences::default();
        assert_eq!(prefs.terminal_theme, FOLLOW_APP);
        assert_eq!(prefs.terminal_theme_for(theme::LIGHT).name, LIGHT_TERMINAL);
        assert_eq!(prefs.terminal_theme_for(theme::DARK).name, theme::SHELLVIEW_TERMINAL);
        assert_eq!(prefs.terminal_theme_for(theme::NORD).background, theme::Hex([0x24, 0x29, 0x33]));
        let chosen = Preferences { terminal_theme: "gruvbox-dark".into(), ..Preferences::default() };
        assert_eq!(chosen.terminal_theme_for(theme::LIGHT).name, "gruvbox-dark");
    }
}
