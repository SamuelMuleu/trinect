//! The fonts embedded in the binary (Inter and JetBrains Mono, both under
//! the OFL), the monospace fonts installed on the system, for the terminal,
//! and the egui font families the interface and the terminal draw with.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use eframe::egui::{self, FontData, FontDefinitions, FontFamily};
use ttf_parser::{Face, name_id};

use crate::i18n::t;

/// The egui family the terminal uses: the chosen font, then egui's own
/// monospace fonts for the characters it lacks.
pub const TERMINAL_FAMILY: &str = "terminal";
const USER_FONT: &str = "terminal-user";
/// Families for the heavier Inter weights; the regular weight is egui's
/// `Proportional`.
pub const MEDIUM_FAMILY: &str = "inter-medium";
pub const SEMIBOLD_FAMILY: &str = "inter-semibold";

const INTER_REGULAR: &[u8] = include_bytes!("../assets/fonts/Inter-Regular.otf");
const INTER_MEDIUM: &[u8] = include_bytes!("../assets/fonts/Inter-Medium.otf");
const INTER_SEMIBOLD: &[u8] = include_bytes!("../assets/fonts/Inter-SemiBold.otf");
const JETBRAINS_MONO: &[u8] = include_bytes!("../assets/fonts/JetBrainsMono-Regular.ttf");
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

/// The embedded fonts first in every family, egui's own after them for the
/// characters they lack.
fn embedded() -> FontDefinitions {
    let mut definitions = FontDefinitions::default();
    let proportional = definitions.families.get(&FontFamily::Proportional).cloned().unwrap_or_default();
    let monospace = definitions.families.get(&FontFamily::Monospace).cloned().unwrap_or_default();
    for (name, bytes, family) in [
        ("inter-regular", INTER_REGULAR, FontFamily::Proportional),
        ("inter-medium", INTER_MEDIUM, FontFamily::Name(MEDIUM_FAMILY.into())),
        ("inter-semibold", INTER_SEMIBOLD, FontFamily::Name(SEMIBOLD_FAMILY.into())),
        ("jetbrains-mono", JETBRAINS_MONO, FontFamily::Monospace),
    ] {
        definitions.font_data.insert(name.into(), Arc::new(FontData::from_static(bytes)));
        let mut fonts =
            if family == FontFamily::Monospace { monospace.clone() } else { proportional.clone() };
        fonts.insert(0, name.into());
        definitions.families.insert(family, fonts);
    }
    definitions
}

/// Defines the families with `font` first in the terminal one, or JetBrains
/// Mono when `font` is `None` or cannot be read.
pub fn install(ctx: &egui::Context, font: Option<&MonoFont>) -> Result<(), String> {
    let mut definitions = embedded();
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
    fn embedded_fonts_are_readable_and_cover_portuguese() {
        for bytes in [INTER_REGULAR, INTER_MEDIUM, INTER_SEMIBOLD, JETBRAINS_MONO] {
            let face = Face::parse(bytes, 0).expect("embedded font parses");
            for c in "ãçéêíóõúÁÇÉ…“”·×→".chars() {
                assert!(face.glyph_index(c).is_some(), "missing {c}");
            }
        }
    }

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
