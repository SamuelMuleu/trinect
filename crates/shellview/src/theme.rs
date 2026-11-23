//! Color themes of the app and of the terminal: the built-in ones and the
//! copies the user edits, saved in the preferences as `#rrggbb` colors.

use alacritty_terminal::vte::ansi::Rgb;
use eframe::egui::{self, Color32};
use serde::{Deserialize, Deserializer, Serialize, Serializer};

use crate::i18n::t;
use crate::terminal::palette::TerminalColors;

/// A color written as `#rrggbb` in the preferences file.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Hex(pub [u8; 3]);

impl Hex {
    const fn new(rgb: u32) -> Self {
        Self([(rgb >> 16) as u8, (rgb >> 8) as u8, rgb as u8])
    }

    pub fn color32(self) -> Color32 {
        Color32::from_rgb(self.0[0], self.0[1], self.0[2])
    }

    fn rgb(self) -> Rgb {
        Rgb { r: self.0[0], g: self.0[1], b: self.0[2] }
    }

    fn parse(text: &str) -> Option<Self> {
        let digits = text.strip_prefix('#')?;
        if digits.len() != 6 {
            return None;
        }
        u32::from_str_radix(digits, 16).ok().map(Self::new)
    }
}

impl Serialize for Hex {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let [r, g, b] = self.0;
        serializer.serialize_str(&format!("#{r:02x}{g:02x}{b:02x}"))
    }
}

impl<'de> Deserialize<'de> for Hex {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let text = String::deserialize(deserializer)?;
        Hex::parse(&text).ok_or_else(|| serde::de::Error::custom(format!("{text}: expected #rrggbb")))
    }
}

/// Colors of the interface around the sessions.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AppTheme {
    pub name: String,
    /// Starts from egui's dark look instead of the light one.
    pub dark: bool,
    pub background: Hex,
    /// Menus, dialogs and other floating windows.
    pub surface: Hex,
    pub text: Hex,
    /// Selection and links.
    pub accent: Hex,
}

/// The value of `Preferences::theme` that follows the system between the
/// built-in light and dark themes.
pub const SYSTEM: &str = "system";
pub const LIGHT: &str = "light";
pub const DARK: &str = "dark";

impl AppTheme {
    /// egui's own colors for `light` and `dark`, so the built-in themes look
    /// as the app did before themes existed.
    pub fn builtin() -> Vec<AppTheme> {
        vec![
            AppTheme {
                name: LIGHT.into(),
                dark: false,
                background: Hex::new(0xf8f8f8),
                surface: Hex::new(0xf8f8f8),
                text: Hex::new(0x505050),
                accent: Hex::new(0x90d1ff),
            },
            AppTheme {
                name: DARK.into(),
                dark: true,
                background: Hex::new(0x1b1b1b),
                surface: Hex::new(0x1b1b1b),
                text: Hex::new(0x8c8c8c),
                accent: Hex::new(0x005c80),
            },
            AppTheme {
                name: "nord".into(),
                dark: true,
                background: Hex::new(0x2e3440),
                surface: Hex::new(0x3b4252),
                text: Hex::new(0xd8dee9),
                accent: Hex::new(0x5e81ac),
            },
        ]
    }

    pub fn egui_theme(&self) -> egui::Theme {
        if self.dark { egui::Theme::Dark } else { egui::Theme::Light }
    }

    pub fn visuals(&self) -> egui::Visuals {
        let mut visuals = if self.dark { egui::Visuals::dark() } else { egui::Visuals::light() };
        let background = self.background.color32();
        visuals.panel_fill = background;
        visuals.widgets.noninteractive.bg_fill = background;
        visuals.widgets.noninteractive.weak_bg_fill = background;
        visuals.window_fill = self.surface.color32();
        visuals.widgets.noninteractive.fg_stroke.color = self.text.color32();
        visuals.selection.bg_fill = self.accent.color32();
        visuals.hyperlink_color = self.accent.color32();
        crate::style::round(&mut visuals);
        visuals
    }
}

/// Colors of the terminal; programs may still change them by OSC 4, 10
/// and 11.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TerminalTheme {
    pub name: String,
    /// The eight basic colors, then their bright versions.
    pub palette: [Hex; 16],
    pub background: Hex,
    pub foreground: Hex,
    pub cursor: Hex,
    pub selection: Hex,
}

pub const SHELLVIEW_TERMINAL: &str = "shellview";

const fn palette(colors: [u32; 16]) -> [Hex; 16] {
    let mut hex = [Hex([0; 3]); 16];
    let mut index = 0;
    while index < 16 {
        hex[index] = Hex::new(colors[index]);
        index += 1;
    }
    hex
}

impl TerminalTheme {
    pub fn builtin() -> Vec<TerminalTheme> {
        vec![
            TerminalTheme {
                name: SHELLVIEW_TERMINAL.into(),
                palette: palette([
                    0x1d1f21, 0xcc6666, 0xb5bd68, 0xf0c674, 0x81a2be, 0xb294bb, 0x8abeb7, 0xc5c8c6, 0x666666,
                    0xd54e53, 0xb9ca4a, 0xe7c547, 0x7aa6da, 0xc397d8, 0x70c0b1, 0xeaeaea,
                ]),
                background: Hex::new(0x181818),
                foreground: Hex::new(0xd8d8d8),
                cursor: Hex::new(0xd8d8d8),
                selection: Hex::new(0x445577),
            },
            TerminalTheme {
                name: "shellview-light".into(),
                palette: palette([
                    0x383a42, 0xe45649, 0x50a14f, 0xc18401, 0x4078f2, 0xa626a4, 0x0184bc, 0xa0a1a7, 0x4f525e,
                    0xe06c75, 0x3e953a, 0xa57000, 0x2f6ae0, 0x9a2a98, 0x0f7fa8, 0x202227,
                ]),
                background: Hex::new(0xfafafa),
                foreground: Hex::new(0x383a42),
                cursor: Hex::new(0x526fff),
                selection: Hex::new(0xc8d6f5),
            },
            TerminalTheme {
                name: "solarized-dark".into(),
                palette: palette([
                    0x073642, 0xdc322f, 0x859900, 0xb58900, 0x268bd2, 0xd33682, 0x2aa198, 0xeee8d5, 0x002b36,
                    0xcb4b16, 0x586e75, 0x657b83, 0x839496, 0x6c71c4, 0x93a1a1, 0xfdf6e3,
                ]),
                background: Hex::new(0x002b36),
                foreground: Hex::new(0x839496),
                cursor: Hex::new(0x93a1a1),
                selection: Hex::new(0x0f4a5a),
            },
            TerminalTheme {
                name: "gruvbox-dark".into(),
                palette: palette([
                    0x282828, 0xcc241d, 0x98971a, 0xd79921, 0x458588, 0xb16286, 0x689d6a, 0xa89984, 0x928374,
                    0xfb4934, 0xb8bb26, 0xfabd2f, 0x83a598, 0xd3869b, 0x8ec07c, 0xebdbb2,
                ]),
                background: Hex::new(0x282828),
                foreground: Hex::new(0xebdbb2),
                cursor: Hex::new(0xebdbb2),
                selection: Hex::new(0x504945),
            },
        ]
    }

    pub fn colors(&self) -> TerminalColors {
        TerminalColors {
            ansi: self.palette.map(Hex::rgb),
            foreground: self.foreground.rgb(),
            background: self.background.rgb(),
            cursor: self.cursor.rgb(),
            selection: self.selection.color32(),
        }
    }
}

/// The name shown for a theme: built-in ones are translated, the user's
/// copies keep the name typed for them.
pub fn label(name: &str) -> String {
    match name {
        SYSTEM => t!("theme-system"),
        LIGHT => t!("theme-light"),
        DARK => t!("theme-dark"),
        "nord" => "Nord".into(),
        SHELLVIEW_TERMINAL => t!("theme-shellview-dark"),
        "shellview-light" => t!("theme-shellview-light"),
        "solarized-dark" => "Solarized Dark".into(),
        "gruvbox-dark" => "Gruvbox Dark".into(),
        custom => custom.to_string(),
    }
}

/// A free name for a copy of `name`: "name 2", "name 3"... among `taken`.
pub fn copy_name(name: &str, taken: &[&str]) -> String {
    let base = label(name);
    (2..)
        .map(|number| format!("{base} {number}"))
        .find(|candidate| !taken.contains(&candidate.as_str()))
        .unwrap()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn colors_round_trip_as_hex_text() {
        let theme = &TerminalTheme::builtin()[2];
        let text = toml::to_string(theme).unwrap();
        assert!(text.contains("background = \"#002b36\""), "{text}");
        assert_eq!(&toml::from_str::<TerminalTheme>(&text).unwrap(), theme);
        assert!(toml::from_str::<Hex>("\"#12345\"").is_err());
        assert_eq!(Hex::parse("#A0b1C2"), Some(Hex([0xa0, 0xb1, 0xc2])));
    }

    #[test]
    fn builtin_dark_and_light_keep_egui_colors() {
        let themes = AppTheme::builtin();
        for (theme, egui) in themes.iter().zip([egui::Visuals::light(), egui::Visuals::dark()]) {
            let visuals = theme.visuals();
            assert_eq!(visuals.panel_fill, egui.panel_fill, "{}", theme.name);
            assert_eq!(visuals.window_fill, egui.window_fill);
            assert_eq!(visuals.text_color(), egui.text_color());
            assert_eq!(visuals.selection.bg_fill, egui.selection.bg_fill);
        }
    }

    #[test]
    fn copies_get_a_free_name() {
        assert_eq!(copy_name("Meu", &["Meu", "Meu 2"]), "Meu 3");
        assert_eq!(copy_name("gruvbox-dark", &[]), "Gruvbox Dark 2");
    }
}
