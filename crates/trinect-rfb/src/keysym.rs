//! X11 keysyms used by RFB key events (values from X11/keysymdef.h).

pub const BACKSPACE: u32 = 0xff08;
pub const TAB: u32 = 0xff09;
pub const RETURN: u32 = 0xff0d;
pub const ESCAPE: u32 = 0xff1b;
pub const HOME: u32 = 0xff50;
pub const LEFT: u32 = 0xff51;
pub const UP: u32 = 0xff52;
pub const RIGHT: u32 = 0xff53;
pub const DOWN: u32 = 0xff54;
pub const PAGE_UP: u32 = 0xff55;
pub const PAGE_DOWN: u32 = 0xff56;
pub const END: u32 = 0xff57;
pub const INSERT: u32 = 0xff63;
pub const MENU: u32 = 0xff67;
pub const PRINT: u32 = 0xff61;
pub const DELETE: u32 = 0xffff;
pub const F1: u32 = 0xffbe;
pub const SHIFT_L: u32 = 0xffe1;
pub const CONTROL_L: u32 = 0xffe3;
pub const ALT_L: u32 = 0xffe9;
pub const SUPER_L: u32 = 0xffeb;
pub const SUPER_R: u32 = 0xffec;

/// Keysym for function key `n` (1 to 35).
pub fn function_key(n: u8) -> u32 {
    F1 + u32::from(n.clamp(1, 35)) - 1
}

/// Keysym for a printable character: Latin-1 maps directly, anything else
/// uses the Unicode keysym range.
pub fn from_char(c: char) -> u32 {
    let code = u32::from(c);
    if (0x20..=0x7e).contains(&code) || (0xa0..=0xff).contains(&code) { code } else { 0x0100_0000 | code }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chars_map_to_latin1_or_unicode_range() {
        assert_eq!(from_char('a'), 0x61);
        assert_eq!(from_char('ç'), 0xe7);
        assert_eq!(from_char('€'), 0x0100_20ac);
        assert_eq!(function_key(12), 0xffc9);
    }
}
