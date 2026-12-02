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

    /// `amount` of the way from this color to `other`.
    pub fn mix(self, other: Hex, amount: f32) -> Hex {
        let channel = |a: u8, b: u8| (f32::from(a) + (f32::from(b) - f32::from(a)) * amount).round() as u8;
        Hex(std::array::from_fn(|index| channel(self.0[index], other.0[index])))
    }

    /// This color moved toward `toward` in steps of a tenth until it reads
    /// at `minimum` on `background`, or `toward` itself.
    pub fn readable_on(self, background: Hex, toward: Hex, minimum: f32) -> Hex {
        (0..=10)
            .map(|step| self.mix(toward, step as f32 / 10.0))
            .find(|color| contrast(*color, background) >= minimum)
            .unwrap_or(toward)
    }

    pub fn parse(text: &str) -> Option<Self> {
        let digits = text.strip_prefix('#')?;
        if digits.len() != 6 {
            return None;
        }
        u32::from_str_radix(digits, 16).ok().map(Self::new)
    }
}

impl std::fmt::Display for Hex {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let [r, g, b] = self.0;
        write!(f, "#{r:02x}{g:02x}{b:02x}")
    }
}

impl Serialize for Hex {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&self.to_string())
    }
}

impl<'de> Deserialize<'de> for Hex {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let text = String::deserialize(deserializer)?;
        Hex::parse(&text).ok_or_else(|| serde::de::Error::custom(format!("{text}: expected #rrggbb")))
    }
}

/// Colors of the interface around the sessions (docs/ux/avaliacao-ux-ui.md,
/// 5.4). Each field is one token of the mockup.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(from = "AppThemeFile")]
pub struct AppTheme {
    pub name: String,
    /// Starts from egui's dark look instead of the light one.
    pub dark: bool,
    /// Central area of the catalog and the session.
    pub background: Hex,
    /// Sidebar, bars and status bar.
    pub panel: Hex,
    /// Windows, menus and tiles.
    pub surface: Hex,
    /// Buttons at rest.
    pub raised: Hex,
    pub hover: Hex,
    pub border: Hex,
    /// Field and window outlines.
    pub border_strong: Hex,
    pub text: Hex,
    /// Titles and pressed controls.
    pub text_strong: Hex,
    pub text_weak: Hex,
    /// Focus, selection outline and links.
    pub accent: Hex,
    /// Fill of the main button.
    pub accent_fill: Hex,
    /// Label of the main button.
    pub on_accent: Hex,
    /// Selected row and pressed toggle.
    pub selection: Hex,
    pub ok: Hex,
    pub warn: Hex,
    pub danger: Hex,
    pub info: Hex,
    /// Lost connection strip.
    pub warn_bg: Hex,
    /// Row that failed.
    pub danger_bg: Hex,
    /// Veil behind a window, drawn with `scrim_opacity` percent.
    pub scrim: Hex,
    pub scrim_opacity: u8,
    /// Group colors offered first in the color picker.
    pub groups: [Hex; 6],
}

/// Themes saved before the tokens of the redesign had only `background`,
/// `surface`, `text` and `accent`; the missing tokens come from the
/// built-in theme of the same base.
#[derive(Deserialize)]
struct AppThemeFile {
    name: String,
    dark: bool,
    background: Hex,
    panel: Option<Hex>,
    surface: Hex,
    raised: Option<Hex>,
    hover: Option<Hex>,
    border: Option<Hex>,
    border_strong: Option<Hex>,
    text: Hex,
    text_strong: Option<Hex>,
    text_weak: Option<Hex>,
    accent: Hex,
    accent_fill: Option<Hex>,
    on_accent: Option<Hex>,
    selection: Option<Hex>,
    ok: Option<Hex>,
    warn: Option<Hex>,
    danger: Option<Hex>,
    info: Option<Hex>,
    warn_bg: Option<Hex>,
    danger_bg: Option<Hex>,
    scrim: Option<Hex>,
    scrim_opacity: Option<u8>,
    groups: Option<[Hex; 6]>,
}

impl From<AppThemeFile> for AppTheme {
    fn from(file: AppThemeFile) -> Self {
        let base = if file.dark { dark() } else { light() };
        AppTheme {
            name: file.name,
            dark: file.dark,
            background: file.background,
            panel: file.panel.unwrap_or(file.background),
            surface: file.surface,
            raised: file.raised.unwrap_or(base.raised),
            hover: file.hover.unwrap_or(base.hover),
            border: file.border.unwrap_or(base.border),
            border_strong: file.border_strong.unwrap_or(base.border_strong),
            text: file.text,
            text_strong: file.text_strong.unwrap_or(base.text_strong),
            text_weak: file.text_weak.unwrap_or(base.text_weak),
            accent: file.accent,
            accent_fill: file.accent_fill.unwrap_or(file.accent),
            on_accent: file.on_accent.unwrap_or(base.on_accent),
            selection: file.selection.unwrap_or(base.selection),
            ok: file.ok.unwrap_or(base.ok),
            warn: file.warn.unwrap_or(base.warn),
            danger: file.danger.unwrap_or(base.danger),
            info: file.info.unwrap_or(base.info),
            warn_bg: file.warn_bg.unwrap_or(base.warn_bg),
            danger_bg: file.danger_bg.unwrap_or(base.danger_bg),
            scrim: file.scrim.unwrap_or(base.scrim),
            scrim_opacity: file.scrim_opacity.unwrap_or(base.scrim_opacity).min(100),
            groups: file.groups.unwrap_or(base.groups),
        }
    }
}

pub const LIGHT: &str = "light";
pub const DARK: &str = "dark";
pub const HIGH_CONTRAST: &str = "high-contrast";
/// The one theme the user edits, "Personalizado".
pub const CUSTOM: &str = "custom";

const DEFAULT_GROUPS: [Hex; 6] = [
    Hex::new(0x6d7cff),
    Hex::new(0x1295ab),
    Hex::new(0x22a06b),
    Hex::new(0xb27d14),
    Hex::new(0xe0607a),
    Hex::new(0x9a78ea),
];

/// Tokens in the order of the struct, from `background` to `danger_bg`.
#[allow(clippy::too_many_arguments)]
fn tokens(
    name: &str,
    dark: bool,
    colors: [u32; 20],
    scrim: u32,
    scrim_opacity: u8,
    groups: [Hex; 6],
) -> AppTheme {
    let [
        background,
        panel,
        surface,
        raised,
        hover,
        border,
        border_strong,
        text,
        text_strong,
        text_weak,
        accent,
        accent_fill,
        on_accent,
        selection,
        ok,
        warn,
        danger,
        info,
        warn_bg,
        danger_bg,
    ] = colors.map(Hex::new);
    AppTheme {
        name: name.into(),
        dark,
        background,
        panel,
        surface,
        raised,
        hover,
        border,
        border_strong,
        text,
        text_strong,
        text_weak,
        accent,
        accent_fill,
        on_accent,
        selection,
        ok,
        warn,
        danger,
        info,
        warn_bg,
        danger_bg,
        scrim: Hex::new(scrim),
        scrim_opacity,
        groups,
    }
}

fn dark() -> AppTheme {
    tokens(
        DARK,
        true,
        [
            0x131717, 0x191d1d, 0x232727, 0x2b3030, 0x333939, 0x373b3b, 0x6c7171, 0xd3d9d9, 0xf2f8f8,
            0xa6acac, 0x52aaab, 0x88c8c9, 0x131717, 0x213738, 0x61b475, 0xdeb775, 0xe98b80, 0x55a6e6,
            0x2f2d24, 0x312726,
        ],
        0x000000,
        60,
        DEFAULT_GROUPS,
    )
}

fn light() -> AppTheme {
    tokens(
        LIGHT,
        false,
        [
            0xffffff, 0xf2f6f6, 0xffffff, 0xe7ecec, 0xdce2e2, 0xd3d9d9, 0x7c8181, 0x373b3b, 0x131717,
            0x5c6161, 0x007071, 0x007071, 0xffffff, 0xdbebeb, 0x017b37, 0x855e00, 0xa73e37, 0x006baa,
            0xeee8db, 0xf3e4e3,
        ],
        0x131717,
        45,
        DEFAULT_GROUPS,
    )
}

/// What "Personalizado" starts with: the official Dracula palette
/// (draculatheme.com, MIT), weak text, strong border and red lightened to
/// pass 4.5:1 and 3:1.
pub fn custom_default() -> AppTheme {
    tokens(
        CUSTOM,
        true,
        [
            0x282a36, 0x21222c, 0x2f3241, 0x44475a, 0x4d5066, 0x44475a, 0x9a9fc6, 0xf8f8f2, 0xffffff,
            0xc6cbe6, 0xbd93f9, 0xbd93f9, 0x21222c, 0x44475a, 0x50fa7b, 0xf1fa8c, 0xffb0b0, 0x8be9fd,
            0x3a3b3a, 0x43303a,
        ],
        0x000000,
        60,
        [
            Hex::new(0xbd93f9),
            Hex::new(0x8be9fd),
            Hex::new(0x50fa7b),
            Hex::new(0xffb86c),
            Hex::new(0xff5555),
            Hex::new(0xff79c6),
        ],
    )
}

impl AppTheme {
    /// The themes that come with the app, without "Personalizado".
    pub fn builtin() -> Vec<AppTheme> {
        vec![
            dark(),
            light(),
            // Meta AAA: text at 7:1, icons and outlines at 4.5:1.
            tokens(
                HIGH_CONTRAST,
                true,
                [
                    0x000000, 0x000000, 0x0a0a0a, 0x1c1c1c, 0x2b2b2b, 0x8c8c8c, 0xc8c8c8, 0xffffff, 0xffffff,
                    0xd6d6d6, 0x4ff2f2, 0x4ff2f2, 0x000000, 0x00393a, 0x5dff7a, 0xffd84a, 0xffb3ab, 0x86c8ff,
                    0x2b2400, 0x330a08,
                ],
                0x000000,
                80,
                [
                    Hex::new(0xa9b4ff),
                    Hex::new(0x4ff2f2),
                    Hex::new(0x5dff7a),
                    Hex::new(0xffd84a),
                    Hex::new(0xff9fb2),
                    Hex::new(0xd4b5ff),
                ],
            ),
        ]
    }

    pub fn egui_theme(&self) -> egui::Theme {
        if self.dark { egui::Theme::Dark } else { egui::Theme::Light }
    }

    pub fn is_high_contrast(&self) -> bool {
        self.name == HIGH_CONTRAST
    }

    pub fn scrim_color(&self) -> Color32 {
        let [r, g, b] = self.scrim.0;
        Color32::from_rgba_unmultiplied(r, g, b, (u16::from(self.scrim_opacity.min(100)) * 255 / 100) as u8)
    }

    /// egui's look filled from the tokens, with the states of
    /// docs/ux/avaliacao-ux-ui.md, 5.6.
    pub fn visuals(&self) -> egui::Visuals {
        use crate::style::STROKE_THIN;
        use egui::Stroke;
        let mut visuals = if self.dark { egui::Visuals::dark() } else { egui::Visuals::light() };
        let c = |hex: Hex| hex.color32();
        visuals.panel_fill = c(self.background);
        visuals.window_fill = c(self.surface);
        visuals.window_stroke = Stroke::new(STROKE_THIN, c(self.border_strong));
        visuals.window_shadow = egui::Shadow::NONE;
        visuals.popup_shadow = egui::Shadow::NONE;
        visuals.faint_bg_color = c(self.panel);
        visuals.extreme_bg_color = c(self.background);
        visuals.text_edit_bg_color = Some(c(self.background));
        visuals.code_bg_color = c(self.raised);
        visuals.weak_text_color = Some(c(self.text_weak));
        visuals.hyperlink_color = c(self.accent);
        visuals.warn_fg_color = c(self.warn);
        visuals.error_fg_color = c(self.danger);
        visuals.selection.bg_fill = c(self.selection);
        visuals.selection.stroke = Stroke::new(STROKE_THIN, c(self.accent));
        visuals.text_cursor.stroke = Stroke::new(crate::style::STROKE_FOCUS, c(self.accent));

        let widgets = &mut visuals.widgets;
        widgets.noninteractive.bg_fill = c(self.background);
        widgets.noninteractive.weak_bg_fill = c(self.background);
        widgets.noninteractive.bg_stroke = Stroke::new(STROKE_THIN, c(self.border));
        widgets.noninteractive.fg_stroke = Stroke::new(STROKE_THIN, c(self.text));
        widgets.inactive.bg_fill = c(self.raised);
        widgets.inactive.weak_bg_fill = c(self.raised);
        widgets.inactive.bg_stroke = Stroke::new(STROKE_THIN, c(self.border_strong));
        widgets.inactive.fg_stroke = Stroke::new(STROKE_THIN, c(self.text_strong));
        widgets.hovered.bg_fill = c(self.hover);
        widgets.hovered.weak_bg_fill = c(self.hover);
        widgets.hovered.bg_stroke = Stroke::new(STROKE_THIN, c(self.border_strong));
        widgets.hovered.fg_stroke = Stroke::new(STROKE_THIN, c(self.text_strong));
        widgets.hovered.expansion = 0.0;
        widgets.active.bg_fill = c(self.selection);
        widgets.active.weak_bg_fill = c(self.selection);
        widgets.active.bg_stroke = Stroke::new(STROKE_THIN, c(self.accent));
        widgets.active.fg_stroke = Stroke::new(STROKE_THIN, c(self.text_strong));
        widgets.active.expansion = 0.0;
        widgets.open.bg_fill = c(self.raised);
        widgets.open.weak_bg_fill = c(self.raised);
        widgets.open.bg_stroke = Stroke::new(STROKE_THIN, c(self.border_strong));
        widgets.open.fg_stroke = Stroke::new(STROKE_THIN, c(self.text_strong));
        crate::style::round(&mut visuals);
        visuals
    }
}

/// The app themes in use, kept in the egui context so drawing code reads
/// the tokens egui's `Visuals` has no field for.
#[derive(Clone)]
struct Current {
    light: std::sync::Arc<AppTheme>,
    dark: std::sync::Arc<AppTheme>,
}

/// Makes `light` and `dark` the themes `current` returns for each of
/// egui's two looks; a chosen theme is passed as both.
pub fn set_current(ctx: &egui::Context, light: AppTheme, dark: AppTheme) {
    let current = Current { light: light.into(), dark: dark.into() };
    ctx.data_mut(|data| data.insert_temp(egui::Id::NULL, current));
}

/// The tokens of the theme egui is drawing with.
pub fn current(ctx: &egui::Context) -> std::sync::Arc<AppTheme> {
    let stored = ctx.data(|data| data.get_temp::<Current>(egui::Id::NULL));
    match (stored, ctx.theme()) {
        (Some(current), egui::Theme::Light) => current.light,
        (Some(current), egui::Theme::Dark) => current.dark,
        (None, egui::Theme::Light) => light().into(),
        (None, egui::Theme::Dark) => dark().into(),
    }
}

/// WCAG contrast ratio between two colors, from 1 to 21.
pub fn contrast(a: Hex, b: Hex) -> f32 {
    fn luminance(hex: Hex) -> f32 {
        let channel = |value: u8| {
            let value = f32::from(value) / 255.0;
            if value <= 0.03928 { value / 12.92 } else { ((value + 0.055) / 1.055).powf(2.4) }
        };
        let [r, g, b] = hex.0.map(channel);
        0.2126 * r + 0.7152 * g + 0.0722 * b
    }
    let (la, lb) = (luminance(a), luminance(b));
    (la.max(lb) + 0.05) / (la.min(lb) + 0.05)
}

/// Pairs the interface draws, with the minimum each must reach: 4.5 for
/// text and 3 for outlines and icons, 7 and 4.5 in the high contrast theme.
fn contrast_pairs(theme: &AppTheme) -> Vec<(&'static str, Hex, Hex, f32)> {
    let (text, line) = if theme.is_high_contrast() { (7.0, 4.5) } else { (4.5, 3.0) };
    vec![
        ("text/background", theme.text, theme.background, text),
        ("text/panel", theme.text, theme.panel, text),
        ("text/surface", theme.text, theme.surface, text),
        ("text/selection", theme.text, theme.selection, text),
        ("text_strong/raised", theme.text_strong, theme.raised, text),
        ("text_strong/hover", theme.text_strong, theme.hover, text),
        ("text_weak/background", theme.text_weak, theme.background, text),
        ("text_weak/panel", theme.text_weak, theme.panel, text),
        ("text_weak/surface", theme.text_weak, theme.surface, text),
        ("text_weak/raised", theme.text_weak, theme.raised, text),
        ("text_weak/hover", theme.text_weak, theme.hover, text),
        ("text_weak/selection", theme.text_weak, theme.selection, text),
        ("on_accent/accent_fill", theme.on_accent, theme.accent_fill, text),
        ("ok/panel", theme.ok, theme.panel, text),
        ("warn/surface", theme.warn, theme.surface, text),
        ("danger/raised", theme.danger, theme.raised, text),
        ("danger/background", theme.danger, theme.background, text),
        ("info/background", theme.info, theme.background, text),
        ("text_strong/warn_bg", theme.text_strong, theme.warn_bg, text),
        ("text_strong/danger_bg", theme.text_strong, theme.danger_bg, text),
        ("accent/background", theme.accent, theme.background, line),
        ("accent/panel", theme.accent, theme.panel, line),
        ("accent/selection", theme.accent, theme.selection, line),
        ("border_strong/background", theme.border_strong, theme.background, line),
        ("border_strong/surface", theme.border_strong, theme.surface, line),
    ]
}

/// How many pairs `AppTheme::contrast_failures` checks.
pub fn pair_count() -> usize {
    contrast_pairs(&AppTheme::builtin()[0]).len()
}

/// A pair of colors below its minimum contrast.
#[derive(Debug, Clone, PartialEq)]
pub struct Failure {
    pub pair: &'static str,
    pub ratio: f32,
    pub minimum: f32,
}

impl AppTheme {
    /// The pairs the interface draws that fall below their minimum.
    pub fn contrast_failures(&self) -> Vec<Failure> {
        contrast_pairs(self)
            .into_iter()
            .map(|(pair, a, b, minimum)| Failure { pair, ratio: contrast(a, b), minimum })
            .filter(|failure| failure.ratio < failure.minimum - 0.005)
            .collect()
    }

    /// The theme as a file of its own, to share or keep.
    pub fn to_toml(&self) -> String {
        format!("# shellview theme\n{}", toml::to_string_pretty(self).expect("themes always serialize"))
    }

    /// Reads a theme file; one below the minimum contrast is refused with
    /// the pairs that fail.
    pub fn from_toml(text: &str) -> Result<Self, ImportError> {
        let theme: Self =
            toml::from_str(text).map_err(|error| ImportError::Invalid(error.message().into()))?;
        let failures = theme.contrast_failures();
        if failures.is_empty() { Ok(theme) } else { Err(ImportError::Contrast(failures)) }
    }

    /// File name offered on export: the name in lowercase letters and
    /// digits.
    pub fn file_name(&self) -> String {
        let slug: String = self
            .name
            .to_lowercase()
            .chars()
            .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
            .collect::<String>()
            .split('-')
            .filter(|part| !part.is_empty())
            .collect::<Vec<_>>()
            .join("-");
        format!("{}.shellview-theme.toml", if slug.is_empty() { "theme" } else { &slug })
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum ImportError {
    Invalid(String),
    Contrast(Vec<Failure>),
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
                    0x1d1f21, 0xe98b80, 0x61b475, 0xdeb775, 0x55a6e6, 0xb294bb, 0x52aaab, 0xc5c8c6, 0x6c7171,
                    0xf0a69d, 0x7fc890, 0xe9ca94, 0x7dbcef, 0xc397d8, 0x88c8c9, 0xf2f8f8,
                ]),
                background: Hex::new(0x0e1111),
                foreground: Hex::new(0xd3d9d9),
                cursor: Hex::new(0xd3d9d9),
                selection: Hex::new(0x213738),
            },
            TerminalTheme {
                name: "shellview-light".into(),
                // Every color at 4.5:1 or more on the background.
                palette: palette([
                    0x383a42, 0xc93c32, 0x2f7d32, 0x8a6100, 0x2f5fd0, 0x9a2a98, 0x0b7285, 0x6b6f76, 0x4f525e,
                    0xb3352c, 0x2a6e2c, 0x7a5600, 0x2a55bb, 0x8a2588, 0x0a6676, 0x202227,
                ]),
                background: Hex::new(0xfbfcfc),
                foreground: Hex::new(0x232727),
                cursor: Hex::new(0x007071),
                selection: Hex::new(0xdbebeb),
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

    /// The terminal in the colors of the app theme `app`: its background a
    /// shade apart, its text, its accent as cursor, its selection, and the
    /// ANSI colors from the state tokens (red `danger`, green `ok`, yellow
    /// `warn`, blue `info`, cyan `accent`), as `--term-*` of the mockup.
    /// Each color is pushed toward the strong text until it reads at 4.5:1.
    pub fn from_app(app: &AppTheme) -> TerminalTheme {
        let background =
            if app.dark { app.background.mix(Hex([0; 3]), 0.25) } else { app.background.mix(app.panel, 0.3) };
        let readable = |color: Hex| color.readable_on(background, app.text_strong, 4.5);
        let bright = |color: Hex| readable(color.mix(app.text_strong, 0.25));
        let normal = [app.danger, app.ok, app.warn, app.info, app.groups[5], app.accent];
        let (black, white) = if app.dark { (app.raised, app.text) } else { (app.text, app.text_weak) };
        let mut colors = [Hex([0; 3]); 16];
        colors[0] = black;
        colors[7] = readable(white);
        colors[8] = readable(app.text_weak);
        colors[15] = app.text_strong;
        for (index, color) in normal.into_iter().enumerate() {
            colors[1 + index] = readable(color);
            colors[9 + index] = bright(color);
        }
        TerminalTheme {
            name: crate::prefs::FOLLOW_APP.into(),
            palette: colors,
            background,
            foreground: app.text,
            cursor: app.accent,
            selection: app.selection,
        }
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
        LIGHT => t!("theme-light"),
        DARK => t!("theme-dark"),
        HIGH_CONTRAST => t!("theme-high-contrast"),
        CUSTOM => t!("theme-custom"),
        SHELLVIEW_TERMINAL => t!("theme-shellview-dark"),
        "shellview-light" => t!("theme-shellview-light"),
        "solarized-dark" => "Solarized Dark".into(),
        "gruvbox-dark" => "Gruvbox Dark".into(),
        custom => custom.to_string(),
    }
}

/// A free name for a copy of `name`: "name (cópia)", then "name (cópia 2)"...
/// among `taken`.
pub fn copy_name(name: &str, taken: &[&str]) -> String {
    let base = label(name);
    (1..)
        .map(|number| match number {
            1 => t!("theme-copy-name", name = base.as_str()),
            number => t!("theme-copy-name-n", name = base.as_str(), number = number),
        })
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
    fn builtin_themes_pass_their_contrast_pairs() {
        let failures: Vec<String> = AppTheme::builtin()
            .iter()
            .flat_map(|theme| {
                contrast_pairs(theme).into_iter().filter_map(move |(pair, a, b, minimum)| {
                    let ratio = contrast(a, b);
                    (ratio < minimum).then(|| format!("{} {pair}: {ratio:.2} < {minimum}", theme.name))
                })
            })
            .collect();
        assert!(failures.is_empty(), "{failures:#?}");
    }

    #[test]
    fn light_terminal_colors_are_readable() {
        let light = &TerminalTheme::builtin()[1];
        for (index, color) in
            light.palette.iter().enumerate().filter(|(index, _)| *index != 0 && *index != 15)
        {
            let ratio = contrast(*color, light.background);
            assert!(ratio >= 4.5, "color {index}: {ratio:.2}");
        }
    }

    #[test]
    fn a_custom_theme_goes_to_toml_and_back() {
        let builtin = AppTheme::builtin();
        let theme = AppTheme { name: "Areia do PDV".into(), ..builtin[0].clone() };
        let text = theme.to_toml();
        assert!(text.starts_with("# shellview theme"), "{text}");
        assert_eq!(AppTheme::from_toml(&text), Ok(theme.clone()));
        assert_eq!(theme.file_name(), "areia-do-pdv.shellview-theme.toml");
    }

    #[test]
    fn a_theme_below_the_minimum_contrast_is_refused() {
        let mut theme = AppTheme { name: "Apagado".into(), ..AppTheme::builtin()[0].clone() };
        theme.text = theme.background;
        let Err(ImportError::Contrast(failures)) = AppTheme::from_toml(&theme.to_toml()) else {
            panic!("a text the color of the background passes");
        };
        assert!(failures.iter().any(|failure| failure.pair == "text/background" && failure.ratio < 1.01));
        assert!(matches!(AppTheme::from_toml("name = 3"), Err(ImportError::Invalid(_))));
    }

    #[test]
    fn contrast_matches_known_ratios() {
        assert!((contrast(Hex::new(0x000000), Hex::new(0xffffff)) - 21.0).abs() < 0.01);
        assert!((contrast(Hex::new(0xd3d9d9), Hex::new(0x131717)) - 12.64).abs() < 0.05);
    }

    #[test]
    fn a_theme_saved_with_four_colors_takes_the_rest_from_its_base() {
        let text = "name = \"Meu\"\ndark = true\nbackground = \"#101010\"\nsurface = \"#202020\"\ntext = \"#e0e0e0\"\naccent = \"#40a0a0\"\n";
        let theme: AppTheme = toml::from_str(text).unwrap();
        assert_eq!(theme.background, Hex::new(0x101010));
        assert_eq!(theme.panel, Hex::new(0x101010));
        assert_eq!(theme.accent_fill, Hex::new(0x40a0a0));
        assert_eq!(theme.raised, dark().raised);
        let saved = toml::to_string(&theme).unwrap();
        assert_eq!(toml::from_str::<AppTheme>(&saved).unwrap(), theme);
    }

    #[test]
    fn copies_get_a_free_name() {
        assert_eq!(copy_name("Meu", &["Meu", "Meu (cópia)"]), "Meu (cópia 2)");
        assert_eq!(copy_name("gruvbox-dark", &[]), "Gruvbox Dark (cópia)");
    }
}
