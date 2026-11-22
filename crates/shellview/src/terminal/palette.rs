//! Terminal colors: xterm's 256-color palette on a dark background, with
//! the colors a program sets by OSC 4, 10 and 11 taking precedence.

use alacritty_terminal::term::cell::Flags;
use alacritty_terminal::term::color::Colors;
use alacritty_terminal::vte::ansi::{Color, NamedColor, Rgb};
use eframe::egui::Color32;

const ANSI: [Rgb; 16] = [
    rgb(0x1d, 0x1f, 0x21),
    rgb(0xcc, 0x66, 0x66),
    rgb(0xb5, 0xbd, 0x68),
    rgb(0xf0, 0xc6, 0x74),
    rgb(0x81, 0xa2, 0xbe),
    rgb(0xb2, 0x94, 0xbb),
    rgb(0x8a, 0xbe, 0xb7),
    rgb(0xc5, 0xc8, 0xc6),
    rgb(0x66, 0x66, 0x66),
    rgb(0xd5, 0x4e, 0x53),
    rgb(0xb9, 0xca, 0x4a),
    rgb(0xe7, 0xc5, 0x47),
    rgb(0x7a, 0xa6, 0xda),
    rgb(0xc3, 0x97, 0xd8),
    rgb(0x70, 0xc0, 0xb1),
    rgb(0xea, 0xea, 0xea),
];
pub const FOREGROUND: Rgb = rgb(0xd8, 0xd8, 0xd8);
pub const BACKGROUND: Rgb = rgb(0x18, 0x18, 0x18);
pub const SELECTION: Color32 = Color32::from_rgb(0x44, 0x55, 0x77);
pub const MATCH: Color32 = Color32::from_rgb(0x8a, 0x6d, 0x1f);
pub const CURRENT_MATCH: Color32 = Color32::from_rgb(0xe0, 0x9a, 0x2a);

const fn rgb(r: u8, g: u8, b: u8) -> Rgb {
    Rgb { r, g, b }
}

/// The default color of palette entry `index`, as `Colors` numbers them:
/// 0..=255 indexed, then foreground, background, cursor, dim colors, bright
/// and dim foreground.
pub fn default_rgb(index: usize) -> Rgb {
    const CUBE: [u8; 6] = [0, 95, 135, 175, 215, 255];
    match index {
        0..=15 => ANSI[index],
        16..=231 => {
            let cube = index - 16;
            rgb(CUBE[cube / 36], CUBE[cube / 6 % 6], CUBE[cube % 6])
        }
        232..=255 => {
            let level = 8 + 10 * (index - 232) as u8;
            rgb(level, level, level)
        }
        _ if index == NamedColor::Background as usize => BACKGROUND,
        _ if index == NamedColor::Foreground as usize || index == NamedColor::Cursor as usize => FOREGROUND,
        _ if index == NamedColor::BrightForeground as usize => ANSI[15],
        _ if index == NamedColor::DimForeground as usize => dim(FOREGROUND),
        // DimBlack..=DimWhite follow Cursor.
        _ => match index.checked_sub(NamedColor::DimBlack as usize) {
            Some(offset) if offset < 8 => dim(ANSI[offset]),
            _ => FOREGROUND,
        },
    }
}

fn dim(color: Rgb) -> Rgb {
    let scale = |channel: u8| (u16::from(channel) * 2 / 3) as u8;
    rgb(scale(color.r), scale(color.g), scale(color.b))
}

pub fn lookup(colors: &Colors, index: usize) -> Rgb {
    colors[index].unwrap_or_else(|| default_rgb(index))
}

/// The color a cell is drawn with; bold makes the eight basic colors
/// bright and dim darkens them, as xterm does.
pub fn resolve(colors: &Colors, color: Color, flags: Flags) -> Color32 {
    let index = match color {
        Color::Spec(spec) => return to_color32(spec),
        Color::Named(named) => named as usize,
        Color::Indexed(index) => usize::from(index),
    };
    let index = match index {
        0..=7 if flags.contains(Flags::DIM) => NamedColor::DimBlack as usize + index,
        0..=7 if flags.contains(Flags::BOLD) => index + 8,
        _ if index == NamedColor::Foreground as usize && flags.contains(Flags::DIM) => {
            NamedColor::DimForeground as usize
        }
        _ => index,
    };
    to_color32(lookup(colors, index))
}

pub fn to_color32(color: Rgb) -> Color32 {
    Color32::from_rgb(color.r, color.g, color.b)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn indexed_palette_matches_xterm() {
        assert_eq!(default_rgb(16), rgb(0, 0, 0));
        assert_eq!(default_rgb(196), rgb(255, 0, 0));
        assert_eq!(default_rgb(231), rgb(255, 255, 255));
        assert_eq!(default_rgb(232), rgb(8, 8, 8));
        assert_eq!(default_rgb(255), rgb(238, 238, 238));
    }

    #[test]
    fn bold_brightens_and_programs_override() {
        let mut colors = Colors::default();
        let red = Color::Named(NamedColor::Red);
        assert_eq!(resolve(&colors, red, Flags::BOLD), to_color32(ANSI[9]));
        assert_eq!(resolve(&colors, red, Flags::DIM), to_color32(dim(ANSI[1])));
        colors[NamedColor::Background] = Some(rgb(1, 2, 3));
        assert_eq!(
            resolve(&colors, Color::Named(NamedColor::Background), Flags::empty()),
            Color32::from_rgb(1, 2, 3)
        );
    }
}
