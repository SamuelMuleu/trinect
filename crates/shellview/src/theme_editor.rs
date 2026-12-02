//! The custom theme editor: a window of its own over the settings, with
//! every color token, a preview drawn from the edited colors and the
//! contrast pairs checked as the colors change. Nothing reaches the app
//! until Save.

use eframe::egui::{self, Color32};

use crate::components;
use crate::i18n::t;
use crate::icons::Icon;
use crate::prefs::Preferences;
use crate::style;
use crate::theme::{self, AppTheme, Hex};

/// A color of `AppTheme`, named as its field.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Token {
    Background,
    Panel,
    Surface,
    Raised,
    Hover,
    Selection,
    Scrim,
    Border,
    BorderStrong,
    Text,
    TextStrong,
    TextWeak,
    OnAccent,
    Accent,
    AccentFill,
    Ok,
    Warn,
    Danger,
    Info,
    WarnBg,
    DangerBg,
}

/// The tokens in the order of the list, under their group heading.
const GROUPS: [(&str, &[Token]); 5] = [
    (
        "theme-editor-group-surfaces",
        &[
            Token::Background,
            Token::Panel,
            Token::Surface,
            Token::Raised,
            Token::Hover,
            Token::Selection,
            Token::Scrim,
        ],
    ),
    ("theme-editor-group-lines", &[Token::Border, Token::BorderStrong]),
    ("theme-editor-group-text", &[Token::Text, Token::TextStrong, Token::TextWeak, Token::OnAccent]),
    ("theme-editor-group-accent", &[Token::Accent, Token::AccentFill]),
    (
        "theme-editor-group-states",
        &[Token::Ok, Token::Warn, Token::Danger, Token::Info, Token::WarnBg, Token::DangerBg],
    ),
];

impl Token {
    #[cfg(test)]
    fn all() -> impl Iterator<Item = Token> {
        GROUPS.iter().flat_map(|(_, tokens)| tokens.iter().copied())
    }

    /// The field name, as the contrast pairs and the TOML file write it.
    pub fn name(self) -> &'static str {
        match self {
            Token::Background => "background",
            Token::Panel => "panel",
            Token::Surface => "surface",
            Token::Raised => "raised",
            Token::Hover => "hover",
            Token::Selection => "selection",
            Token::Scrim => "scrim",
            Token::Border => "border",
            Token::BorderStrong => "border_strong",
            Token::Text => "text",
            Token::TextStrong => "text_strong",
            Token::TextWeak => "text_weak",
            Token::OnAccent => "on_accent",
            Token::Accent => "accent",
            Token::AccentFill => "accent_fill",
            Token::Ok => "ok",
            Token::Warn => "warn",
            Token::Danger => "danger",
            Token::Info => "info",
            Token::WarnBg => "warn_bg",
            Token::DangerBg => "danger_bg",
        }
    }

    pub fn get(self, theme: &AppTheme) -> Hex {
        *Self::field(self, &mut theme.clone())
    }

    pub fn set(self, theme: &mut AppTheme, color: Hex) {
        *Self::field(self, theme) = color;
    }

    fn field(self, theme: &mut AppTheme) -> &mut Hex {
        match self {
            Token::Background => &mut theme.background,
            Token::Panel => &mut theme.panel,
            Token::Surface => &mut theme.surface,
            Token::Raised => &mut theme.raised,
            Token::Hover => &mut theme.hover,
            Token::Selection => &mut theme.selection,
            Token::Scrim => &mut theme.scrim,
            Token::Border => &mut theme.border,
            Token::BorderStrong => &mut theme.border_strong,
            Token::Text => &mut theme.text,
            Token::TextStrong => &mut theme.text_strong,
            Token::TextWeak => &mut theme.text_weak,
            Token::OnAccent => &mut theme.on_accent,
            Token::Accent => &mut theme.accent,
            Token::AccentFill => &mut theme.accent_fill,
            Token::Ok => &mut theme.ok,
            Token::Warn => &mut theme.warn,
            Token::Danger => &mut theme.danger,
            Token::Info => &mut theme.info,
            Token::WarnBg => &mut theme.warn_bg,
            Token::DangerBg => &mut theme.danger_bg,
        }
    }

    /// The failing pairs this token is the foreground of.
    pub fn failures(self, failures: &[theme::Failure]) -> Vec<&theme::Failure> {
        failures.iter().filter(|failure| failure.pair.split('/').next() == Some(self.name())).collect()
    }
}

/// Why the edited theme was not saved.
#[derive(Debug, PartialEq, Eq)]
pub enum SaveError {
    EmptyName,
    NameTaken,
}

/// Puts the edited theme in the preferences and picks it. `editing` is the
/// name the theme had when the editor opened, `None` for a new theme.
pub fn save(prefs: &mut Preferences, editing: Option<&str>, mut draft: AppTheme) -> Result<(), SaveError> {
    draft.name = draft.name.trim().to_string();
    if draft.name.is_empty() {
        return Err(SaveError::EmptyName);
    }
    let taken = crate::settings_view::theme_names(prefs);
    if Some(draft.name.as_str()) != editing && taken.contains(&draft.name) {
        return Err(SaveError::NameTaken);
    }
    let name = draft.name.clone();
    match editing.and_then(|old| prefs.app_themes.iter().position(|custom| custom.name == old)) {
        Some(index) => prefs.app_themes[index] = draft,
        None => prefs.app_themes.push(draft),
    }
    prefs.theme = name;
    Ok(())
}

/// A button of the footer row.
enum Footer {
    Delete,
    Duplicate,
    Export,
    Cancel,
    Save,
}

/// What the editor asks of the settings when it closes.
#[derive(Debug, PartialEq, Eq)]
pub enum Outcome {
    Open,
    Close,
    /// Saved: the message for the settings window.
    Saved(String),
}

pub struct ThemeEditor {
    draft: AppTheme,
    editing: Option<String>,
    selected: Token,
    /// Save was pressed with pairs below the minimum.
    confirm: bool,
    message: Option<(bool, String)>,
    hex_text: (Token, Hex, String),
}

impl ThemeEditor {
    /// Edits the custom theme `source`, or a copy of a built-in one under a
    /// free name.
    pub fn open(prefs: &Preferences, source: AppTheme) -> Self {
        let custom = prefs.app_themes.iter().any(|custom| custom.name == source.name);
        let mut draft = source;
        let editing = if custom {
            Some(draft.name.clone())
        } else {
            let taken = crate::settings_view::theme_names(prefs);
            draft.name = theme::copy_name(
                &theme::label(&draft.name),
                &taken.iter().map(String::as_str).collect::<Vec<_>>(),
            );
            None
        };
        Self {
            hex_text: (Token::Background, draft.background, draft.background.to_string()),
            draft,
            editing,
            selected: Token::Background,
            confirm: false,
            message: None,
        }
    }

    /// "Criar tema": a copy of `source` under a free name, even of a
    /// custom theme.
    pub fn copy(prefs: &Preferences, mut source: AppTheme) -> Self {
        let taken = crate::settings_view::theme_names(prefs);
        source.name = theme::copy_name(
            &theme::label(&source.name),
            &taken.iter().map(String::as_str).collect::<Vec<_>>(),
        );
        let mut editor = Self::open(prefs, source);
        editor.editing = None;
        editor
    }

    pub fn show(&mut self, ctx: &egui::Context, prefs: &mut Preferences) -> Outcome {
        let mut outcome = Outcome::Open;
        let failures = self.draft.contrast_failures();
        let response =
            components::dialog_fixed(ctx, egui::Id::unique("theme-editor"), style::DIALOG_WIDE, |ui| {
                if components::dialog_header(ui, Icon::Edit, &t!("theme-editor-title"), None, true) {
                    outcome = Outcome::Close;
                }
                components::dialog_body(ui, |ui| {
                    ui.horizontal_top(|ui| {
                        ui.vertical(|ui| {
                            ui.set_width(style::THEME_EDITOR_LIST);
                            self.list_ui(ui, &failures);
                        });
                        ui.add_space(style::SPACE_4);
                        ui.vertical(|ui| self.side_ui(ui, &failures));
                    });
                    self.message_ui(ui, &failures);
                });
                let editing = self.editing.is_some();
                let mut left = None;
                let mut right = None;
                components::dialog_footer(
                    ui,
                    |ui| {
                        if editing {
                            if ui
                                .add(components::danger(t!("settings-theme-delete")).icon(Icon::Trash))
                                .clicked()
                            {
                                left = Some(Footer::Delete);
                            }
                            if ui.add(components::button(t!("theme-editor-duplicate"))).clicked() {
                                left = Some(Footer::Duplicate);
                            }
                        }
                        if ui
                            .add(components::button(t!("settings-theme-export")).icon(Icon::Export))
                            .clicked()
                        {
                            left = Some(Footer::Export);
                        }
                    },
                    |ui| {
                        if ui.add(components::button(t!("app-cancel"))).clicked() {
                            right = Some(Footer::Cancel);
                        }
                        if ui.add(components::primary(t!("theme-editor-save"))).clicked() {
                            right = Some(Footer::Save);
                        }
                    },
                );
                match left.or(right) {
                    None => {}
                    Some(Footer::Cancel) => outcome = Outcome::Close,
                    Some(Footer::Delete) => {
                        if let Some(name) = &self.editing {
                            prefs.app_themes.retain(|custom| &custom.name != name);
                            if &prefs.theme == name {
                                prefs.theme = theme::SYSTEM.into();
                            }
                        }
                        outcome = Outcome::Close;
                    }
                    Some(Footer::Duplicate) => {
                        let taken = crate::settings_view::theme_names(prefs);
                        self.draft.name = theme::copy_name(
                            &self.draft.name,
                            &taken.iter().map(String::as_str).collect::<Vec<_>>(),
                        );
                        self.editing = None;
                    }
                    Some(Footer::Export) => {
                        self.message = Some(crate::settings_view::export_theme(&self.draft))
                    }
                    Some(Footer::Save) if failures.is_empty() || self.confirm => outcome = self.save(prefs),
                    Some(Footer::Save) => self.confirm = true,
                }
            });
        if response.should_close() && outcome == Outcome::Open {
            outcome = Outcome::Close;
        }
        outcome
    }

    fn save(&mut self, prefs: &mut Preferences) -> Outcome {
        match save(prefs, self.editing.as_deref(), self.draft.clone()) {
            Ok(()) => Outcome::Saved(t!("theme-editor-saved", name = self.draft.name.trim().to_string())),
            Err(error) => {
                let text = match error {
                    SaveError::EmptyName => t!("theme-editor-name-empty"),
                    SaveError::NameTaken => t!("settings-theme-name-taken"),
                };
                self.confirm = false;
                self.message = Some((false, text));
                Outcome::Open
            }
        }
    }

    fn list_ui(&mut self, ui: &mut egui::Ui, failures: &[theme::Failure]) {
        let current = theme::current(ui.ctx());
        ui.spacing_mut().item_spacing.y = style::SPACE_1;
        egui::Grid::new("theme-editor-head").num_columns(2).spacing(style::GRID_SETTINGS).show(ui, |ui| {
            ui.label(t!("settings-theme-name"));
            components::field(
                ui,
                egui::TextEdit::singleline(&mut self.draft.name).desired_width(style::FIELD_S),
                None,
            );
            ui.end_row();
            ui.label(t!("theme-editor-base"));
            let options = [(None, t!("theme-editor-base-dark")), (None, t!("theme-editor-base-light"))];
            if let Some(index) =
                components::segmented(ui, &options, usize::from(!self.draft.dark), &t!("theme-editor-base"))
            {
                self.draft.dark = index == 0;
            }
            ui.end_row();
            ui.label(t!("theme-editor-scrim-opacity"));
            ui.add(egui::Slider::new(&mut self.draft.scrim_opacity, 0..=100).suffix(" %"));
            ui.end_row();
        });
        egui::ScrollArea::vertical().id_salt("theme-editor-tokens").max_height(ui.available_height()).show(
            ui,
            |ui| {
                for (group, tokens) in GROUPS {
                    ui.add_space(style::SPACE_2);
                    ui.weak(crate::i18n::text(group, None));
                    for &token in tokens {
                        let color = token.get(&self.draft);
                        let bad = token.failures(failures);
                        let row = ui.horizontal(|ui| {
                            let (swatch, _) =
                                ui.allocate_exact_size(egui::vec2(14.0, 14.0), egui::Sense::hover());
                            ui.painter().rect_filled(swatch, style::RADIUS_S, color.color32());
                            ui.painter().rect_stroke(
                                swatch,
                                style::RADIUS_S,
                                egui::Stroke::new(style::STROKE_THIN, current.border_strong.color32()),
                                egui::StrokeKind::Inside,
                            );
                            let on = self.selected == token;
                            let clicked = ui
                                .selectable_label(on, egui::RichText::new(token.name()).monospace())
                                .clicked();
                            ui.weak(egui::RichText::new(color.to_string()).monospace());
                            if let Some(worst) = bad.iter().min_by(|a, b| a.ratio.total_cmp(&b.ratio)) {
                                ui.label(
                                    egui::RichText::new(format!("{:.2}", worst.ratio))
                                        .color(current.danger.color32()),
                                )
                                .on_hover_text(
                                    bad.iter()
                                        .map(|failure| failure_text(failure))
                                        .collect::<Vec<_>>()
                                        .join("\n"),
                                );
                            }
                            clicked
                        });
                        if row.inner {
                            self.selected = token;
                        }
                    }
                }
            },
        );
    }

    fn side_ui(&mut self, ui: &mut egui::Ui, failures: &[theme::Failure]) {
        let current = theme::current(ui.ctx());
        ui.horizontal(|ui| {
            ui.weak(t!("theme-editor-editing"));
            ui.strong(egui::RichText::new(self.selected.name()).monospace());
        });
        let mut color = self.selected.get(&self.draft).color32();
        if egui::widgets::color_picker::color_picker_color32(
            ui,
            &mut color,
            egui::color_picker::Alpha::Opaque,
        ) {
            self.selected.set(&mut self.draft, Hex([color.r(), color.g(), color.b()]));
        }
        let shown = self.selected.get(&self.draft);
        if self.hex_text.0 != self.selected || self.hex_text.1 != shown {
            self.hex_text = (self.selected, shown, shown.to_string());
        }
        let edit = components::field(
            ui,
            egui::TextEdit::singleline(&mut self.hex_text.2)
                .font(egui::TextStyle::Monospace)
                .desired_width(90.0),
            None,
        );
        if edit.changed()
            && let Some(hex) = Hex::parse(self.hex_text.2.trim())
        {
            self.selected.set(&mut self.draft, hex);
            self.hex_text.1 = hex;
        }
        preview(ui, &self.draft);
        if failures.is_empty() {
            ui.label(
                egui::RichText::new(t!("theme-editor-contrast-ok", count = theme::pair_count()))
                    .color(current.ok.color32()),
            );
        } else {
            ui.strong(t!("theme-editor-contrast-fails", count = failures.len()));
            for failure in failures {
                ui.label(egui::RichText::new(failure_text(failure)).color(current.danger.color32()));
            }
        }
    }

    fn message_ui(&mut self, ui: &mut egui::Ui, failures: &[theme::Failure]) {
        let current = theme::current(ui.ctx());
        if self.confirm && !failures.is_empty() {
            ui.label(
                egui::RichText::new(t!("theme-editor-confirm", count = failures.len()))
                    .color(current.warn.color32()),
            );
        } else if let Some((ok, text)) = &self.message {
            let color = if *ok { current.ok } else { current.danger };
            ui.label(egui::RichText::new(text).color(color.color32()));
        }
    }
}

fn failure_text(failure: &theme::Failure) -> String {
    t!(
        "settings-theme-contrast-fail",
        pair = failure.pair.replace('/', " / "),
        ratio = format!("{:.2}", failure.ratio),
        minimum = format!("{}", failure.minimum)
    )
}

/// A catalog and session in miniature, painted only with the edited
/// colors.
fn preview(ui: &mut egui::Ui, draft: &AppTheme) {
    let c = |hex: Hex| -> Color32 { hex.color32() };
    let (rect, _) = ui.allocate_exact_size(egui::vec2(ui.available_width(), 132.0), egui::Sense::hover());
    let painter = ui.painter_at(rect);
    let font = egui::FontId::proportional(style::TEXT_BODY);
    let stroke = |hex: Hex| egui::Stroke::new(style::STROKE_THIN, c(hex));
    painter.rect(rect, style::RADIUS_M, c(draft.background), stroke(draft.border), egui::StrokeKind::Inside);
    let side = egui::Rect::from_min_size(rect.min, egui::vec2(110.0, rect.height()));
    painter.rect(side, style::RADIUS_M, c(draft.panel), stroke(draft.border), egui::StrokeKind::Inside);
    let rows = [
        (t!("theme-editor-preview-all"), draft.text_strong, Some(draft.selection)),
        (t!("theme-editor-preview-stores"), draft.text, None),
        (t!("theme-editor-preview-servers"), draft.text_weak, None),
    ];
    for (index, (label, color, fill)) in rows.into_iter().enumerate() {
        let row = egui::Rect::from_min_size(
            side.min + egui::vec2(6.0, 8.0 + 24.0 * index as f32),
            egui::vec2(side.width() - 12.0, 22.0),
        );
        if let Some(fill) = fill {
            painter.rect_filled(row, style::RADIUS_S, c(fill));
        }
        painter.text(
            row.left_center() + egui::vec2(6.0, 0.0),
            egui::Align2::LEFT_CENTER,
            label,
            font.clone(),
            c(color),
        );
    }
    let left = side.right() + 10.0;
    let button = egui::Rect::from_min_size(egui::pos2(left, rect.top() + 8.0), egui::vec2(100.0, 24.0));
    painter.rect_filled(button, style::RADIUS_S, c(draft.accent_fill));
    painter.text(
        button.center(),
        egui::Align2::CENTER_CENTER,
        t!("theme-editor-preview-new"),
        font.clone(),
        c(draft.on_accent),
    );
    let field =
        egui::Rect::from_min_size(egui::pos2(button.right() + 8.0, button.top()), egui::vec2(120.0, 24.0));
    painter.rect_stroke(field, style::RADIUS_S, stroke(draft.border_strong), egui::StrokeKind::Inside);
    painter.text(
        field.left_center() + egui::vec2(6.0, 0.0),
        egui::Align2::LEFT_CENTER,
        t!("theme-editor-preview-search"),
        font.clone(),
        c(draft.text_weak),
    );
    let card = egui::Rect::from_min_size(
        egui::pos2(left, button.bottom() + 8.0),
        egui::vec2(rect.right() - left - 10.0, 44.0),
    );
    painter.rect(card, style::RADIUS_M, c(draft.surface), stroke(draft.border), egui::StrokeKind::Inside);
    painter.text(
        card.min + egui::vec2(8.0, 6.0),
        egui::Align2::LEFT_TOP,
        "PDV 301",
        font.clone(),
        c(draft.text_strong),
    );
    painter.text(
        card.min + egui::vec2(8.0, 24.0),
        egui::Align2::LEFT_TOP,
        "192.0.2.31  ●",
        font.clone(),
        c(draft.ok),
    );
    let states = [
        (t!("theme-editor-preview-down"), draft.danger),
        (t!("theme-editor-preview-ssh"), draft.warn),
        (t!("theme-editor-preview-accent"), draft.accent),
    ];
    let mut x = left;
    for (label, color) in states {
        let galley = painter.layout_no_wrap(label, font.clone(), c(color));
        let width = galley.size().x;
        painter.galley(egui::pos2(x, card.bottom() + 10.0), galley, c(color));
        x += width + 12.0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dark() -> AppTheme {
        AppTheme::builtin().into_iter().find(|builtin| builtin.name == theme::DARK).unwrap()
    }

    #[test]
    fn every_color_field_is_one_token() {
        let names: Vec<_> = Token::all().map(Token::name).collect();
        assert_eq!(names.len(), 21);
        let mut unique = names.clone();
        unique.sort();
        unique.dedup();
        assert_eq!(unique.len(), 21);
        // Each token reaches its own field: the TOML key of that name changes.
        for token in Token::all() {
            let mut edited = dark();
            token.set(&mut edited, Hex([1, 2, 3]));
            assert_eq!(token.get(&edited), Hex([1, 2, 3]));
            let line = edited
                .to_toml()
                .lines()
                .find(|line| line.starts_with(&format!("{} =", token.name())))
                .map(str::to_string);
            assert_eq!(line, Some(format!("{} = \"#010203\"", token.name())), "{}", token.name());
        }
    }

    #[test]
    fn failures_follow_the_edited_color() {
        let mut edited = dark();
        assert!(edited.contrast_failures().is_empty());
        let background = edited.background;
        Token::TextWeak.set(&mut edited, background);
        let failures = edited.contrast_failures();
        assert!(!Token::TextWeak.failures(&failures).is_empty());
        assert!(Token::Text.failures(&failures).is_empty());
        assert!(Token::Background.failures(&failures).is_empty());
    }

    #[test]
    fn save_adds_a_new_theme_and_picks_it() {
        let mut prefs = Preferences::default();
        let draft = AppTheme { name: " Meu ".into(), ..dark() };
        assert_eq!(save(&mut prefs, None, draft), Ok(()));
        assert_eq!(prefs.theme, "Meu");
        assert_eq!(prefs.app_themes.len(), 1);
    }

    #[test]
    fn save_replaces_the_edited_theme_even_renamed() {
        let mut prefs = Preferences::default();
        prefs.app_themes.push(AppTheme { name: "Meu".into(), ..dark() });
        let draft = AppTheme { name: "Outro".into(), accent: Hex([9, 9, 9]), ..dark() };
        assert_eq!(save(&mut prefs, Some("Meu"), draft), Ok(()));
        assert_eq!(prefs.app_themes.len(), 1);
        assert_eq!(prefs.app_themes[0].name, "Outro");
        assert_eq!(prefs.theme, "Outro");
    }

    #[test]
    fn save_refuses_an_empty_or_taken_name() {
        let mut prefs = Preferences::default();
        prefs.app_themes.push(AppTheme { name: "Meu".into(), ..dark() });
        assert_eq!(
            save(&mut prefs, None, AppTheme { name: "  ".into(), ..dark() }),
            Err(SaveError::EmptyName)
        );
        assert_eq!(
            save(&mut prefs, None, AppTheme { name: "Meu".into(), ..dark() }),
            Err(SaveError::NameTaken)
        );
        assert_eq!(
            save(&mut prefs, None, AppTheme { name: theme::DARK.into(), ..dark() }),
            Err(SaveError::NameTaken)
        );
        assert_eq!(prefs.app_themes.len(), 1);
    }

    #[test]
    fn opening_a_builtin_theme_edits_a_copy() {
        let prefs = Preferences::default();
        let editor = ThemeEditor::open(&prefs, dark());
        assert_eq!(editor.editing, None);
        assert_ne!(editor.draft.name, theme::DARK);
    }
}
