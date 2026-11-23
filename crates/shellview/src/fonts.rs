//! Monospace fonts installed on the system, for the terminal, and the egui
//! font family the terminal draws with.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use eframe::egui::{self, FontData, FontDefinitions, FontFamily};
use ttf_parser::{Face, name_id};

use crate::i18n::t;

/// The egui family the terminal uses: the chosen font, then egui's own
/// monospace fonts for the characters it lacks.
pub const TERMINAL_FAMILY: &str = "terminal";
const USER_FONT: &str = "terminal-user";
/// Monospace fonts with a large CJK or emoji set are left out: reading them
/// is slow and they are rarely chosen for a terminal.
const MAX_FONT_BYTES: u64 = 8 * 1024 * 1024;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MonoFont {
    pub family: String,
    pub path: PathBuf,
}

/// Regular upright monospace fonts, one per family, sorted by name.
pub fn system_monospace() -> Vec<MonoFont> {
    let mut fonts = Vec::new();
    for dir in font_dirs() {
        collect(&dir, &mut fonts, 0);
    }
    fonts.sort_by_key(|font| font.family.to_lowercase());
    fonts.dedup_by(|a, b| a.family == b.family);
    fonts
}

fn font_dirs() -> Vec<PathBuf> {
    let mut dirs = Vec::new();
    if cfg!(windows) {
        if let Some(windir) = std::env::var_os("WINDIR") {
            dirs.push(PathBuf::from(windir).join("Fonts"));
        }
        if let Some(local) = std::env::var_os("LOCALAPPDATA") {
            dirs.push(PathBuf::from(local).join("Microsoft/Windows/Fonts"));
        }
    } else {
        dirs.extend(["/usr/share/fonts", "/usr/local/share/fonts"].map(PathBuf::from));
        if let Some(data) = directories::BaseDirs::new().map(|dirs| dirs.data_dir().join("fonts")) {
            dirs.push(data);
        }
        if let Some(home) = std::env::home_dir() {
            dirs.push(home.join(".fonts"));
        }
    }
    dirs
}

fn collect(dir: &Path, fonts: &mut Vec<MonoFont>, depth: usize) {
    let Ok(entries) = std::fs::read_dir(dir) else { return };
    for entry in entries.flatten() {
        let path = entry.path();
        let Ok(metadata) = entry.metadata() else { continue };
        if metadata.is_dir() && depth < 6 {
            collect(&path, fonts, depth + 1);
        } else if metadata.len() <= MAX_FONT_BYTES
            && path
                .extension()
                .is_some_and(|ext| ext.eq_ignore_ascii_case("ttf") || ext.eq_ignore_ascii_case("otf"))
            && let Ok(bytes) = std::fs::read(&path)
            && let Some(family) = regular_monospace_family(&bytes)
        {
            fonts.push(MonoFont { family, path });
        }
    }
}

fn regular_monospace_family(bytes: &[u8]) -> Option<String> {
    let face = Face::parse(bytes, 0).ok()?;
    if !face.is_monospaced() || face.is_bold() || face.is_italic() || face.is_oblique() {
        return None;
    }
    let name = |id| {
        face.names()
            .into_iter()
            .filter(|name| name.name_id == id && name.is_unicode())
            .find_map(|name| name.to_string())
    };
    name(name_id::TYPOGRAPHIC_FAMILY).or_else(|| name(name_id::FAMILY))
}

/// Defines the terminal family with `font` first, or egui's monospace font
/// alone when `font` is `None` or cannot be read.
pub fn install(ctx: &egui::Context, font: Option<&MonoFont>) -> Result<(), String> {
    let mut definitions = FontDefinitions::default();
    let mut family = definitions.families.get(&FontFamily::Monospace).cloned().unwrap_or_default();
    let mut result = Ok(());
    if let Some(font) = font {
        match std::fs::read(&font.path) {
            Ok(bytes) => {
                definitions.font_data.insert(USER_FONT.into(), Arc::new(FontData::from_owned(bytes)));
                family.insert(0, USER_FONT.into());
            }
            Err(error) => {
                result = Err(t!(
                    "vnc-font-not-read",
                    path = font.path.display().to_string(),
                    error = error.to_string()
                ))
            }
        }
    }
    definitions.families.insert(FontFamily::Name(TERMINAL_FAMILY.into()), family);
    ctx.set_fonts(definitions);
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_monospace_fonts_when_the_system_has_them() {
        let fonts = system_monospace();
        assert!(fonts.windows(2).all(|pair| pair[0].family != pair[1].family));
        for font in &fonts {
            let bytes = std::fs::read(&font.path).unwrap();
            assert_eq!(regular_monospace_family(&bytes).as_deref(), Some(font.family.as_str()));
        }
    }

    #[test]
    fn rejects_proportional_fonts() {
        assert_eq!(regular_monospace_family(b"not a font"), None);
    }
}
