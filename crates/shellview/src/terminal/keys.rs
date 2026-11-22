//! Turns egui key presses into the bytes an xterm sends, for keys that do not
//! arrive as text: arrows, function keys, editing keys and Ctrl combinations.

use eframe::egui::{Key, Modifiers};

const ESC: u8 = 0x1b;

/// `app_cursor` is DECCKM, set by full-screen programs such as `vim` and
/// `less`, which then expect `ESC O` instead of `ESC [` for the arrows.
pub fn key_bytes(key: Key, modifiers: Modifiers, app_cursor: bool) -> Option<Vec<u8>> {
    // xterm's modifier parameter: 1 + Shift + 2·Alt + 4·Ctrl.
    let parameter =
        1 + u8::from(modifiers.shift) + 2 * u8::from(modifiers.alt) + 4 * u8::from(modifiers.ctrl);
    let modified = parameter > 1;
    let csi = |body: &str| -> Vec<u8> { [&[ESC, b'['], body.as_bytes()].concat() };
    // Arrows, Home, End and F1..F4 end in a letter.
    let letter = |final_byte: char, ss3: bool| -> Vec<u8> {
        if modified {
            csi(&format!("1;{parameter}{final_byte}"))
        } else if ss3 {
            vec![ESC, b'O', final_byte as u8]
        } else {
            csi(&final_byte.to_string())
        }
    };
    // Insert, Delete, PageUp, PageDown and F5..F12 end in a tilde.
    let tilde = |code: u8| -> Vec<u8> {
        if modified { csi(&format!("{code};{parameter}~")) } else { csi(&format!("{code}~")) }
    };
    let alt_prefixed =
        |bytes: &[u8]| -> Vec<u8> { if modifiers.alt { [&[ESC], bytes].concat() } else { bytes.to_vec() } };

    let bytes = match key {
        Key::ArrowUp => letter('A', app_cursor),
        Key::ArrowDown => letter('B', app_cursor),
        Key::ArrowRight => letter('C', app_cursor),
        Key::ArrowLeft => letter('D', app_cursor),
        Key::Home => letter('H', app_cursor),
        Key::End => letter('F', app_cursor),
        Key::F1 => letter('P', true),
        Key::F2 => letter('Q', true),
        Key::F3 => letter('R', true),
        Key::F4 => letter('S', true),
        Key::Insert => tilde(2),
        Key::Delete => tilde(3),
        Key::PageUp => tilde(5),
        Key::PageDown => tilde(6),
        Key::F5 => tilde(15),
        Key::F6 => tilde(17),
        Key::F7 => tilde(18),
        Key::F8 => tilde(19),
        Key::F9 => tilde(20),
        Key::F10 => tilde(21),
        Key::F11 => tilde(23),
        Key::F12 => tilde(24),
        Key::Enter => alt_prefixed(b"\r"),
        Key::Tab if modifiers.shift => csi("Z"),
        Key::Tab => alt_prefixed(b"\t"),
        Key::Backspace if modifiers.ctrl => alt_prefixed(&[0x08]),
        Key::Backspace => alt_prefixed(&[0x7f]),
        Key::Escape => alt_prefixed(&[ESC]),
        _ if modifiers.ctrl => alt_prefixed(&[control_code(key)?]),
        _ => return None,
    };
    Some(bytes)
}

/// The C0 code of Ctrl with a letter or symbol key, as on a VT220.
fn control_code(key: Key) -> Option<u8> {
    let name = key.name();
    if let [letter @ b'A'..=b'Z'] = name.as_bytes() {
        return Some(letter - b'A' + 1);
    }
    Some(match key {
        Key::Space | Key::Num2 => 0x00,
        Key::OpenBracket | Key::Num3 => 0x1b,
        Key::Backslash | Key::Num4 => 0x1c,
        Key::CloseBracket | Key::Num5 => 0x1d,
        Key::Num6 => 0x1e,
        Key::Slash | Key::Minus | Key::Num7 => 0x1f,
        Key::Num8 => 0x7f,
        _ => return None,
    })
}

/// Text typed with Alt held is sent with an ESC before it, as xterm's
/// `metaSendsEscape` does.
pub fn text_bytes(text: &str, modifiers: Modifiers) -> Vec<u8> {
    if modifiers.alt { [&[ESC], text.as_bytes()].concat() } else { text.as_bytes().to_vec() }
}

/// Wraps pasted text in bracketed-paste markers when the shell asked for
/// them, so a pasted command is not run before the user presses Enter.
/// Line breaks become CR, which is what Enter sends.
pub fn paste_bytes(text: &str, bracketed: bool) -> Vec<u8> {
    let text = text.replace("\r\n", "\r").replace('\n', "\r");
    if bracketed {
        // A paste must not end the bracket early.
        let text = text.replace("\x1b[201~", "");
        format!("\x1b[200~{text}\x1b[201~").into_bytes()
    } else {
        text.into_bytes()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const CTRL: Modifiers = Modifiers { ctrl: true, command: true, ..Modifiers::NONE };

    fn bytes(key: Key, modifiers: Modifiers, app_cursor: bool) -> Vec<u8> {
        key_bytes(key, modifiers, app_cursor).unwrap()
    }

    #[test]
    fn arrows_follow_cursor_key_mode() {
        assert_eq!(bytes(Key::ArrowUp, Modifiers::NONE, false), b"\x1b[A");
        assert_eq!(bytes(Key::ArrowUp, Modifiers::NONE, true), b"\x1bOA");
        assert_eq!(bytes(Key::ArrowLeft, Modifiers::NONE, true), b"\x1bOD");
        assert_eq!(bytes(Key::Home, Modifiers::NONE, false), b"\x1b[H");
        assert_eq!(bytes(Key::End, Modifiers::NONE, true), b"\x1bOF");
    }

    #[test]
    fn modifiers_use_the_xterm_parameter() {
        assert_eq!(bytes(Key::ArrowRight, CTRL, true), b"\x1b[1;5C");
        assert_eq!(bytes(Key::ArrowUp, Modifiers::SHIFT, false), b"\x1b[1;2A");
        assert_eq!(bytes(Key::Delete, Modifiers::ALT, false), b"\x1b[3;3~");
        assert_eq!(bytes(Key::F1, Modifiers::NONE, false), b"\x1bOP");
        assert_eq!(bytes(Key::F1, CTRL | Modifiers::SHIFT, false), b"\x1b[1;6P");
        assert_eq!(bytes(Key::F5, Modifiers::NONE, false), b"\x1b[15~");
        assert_eq!(bytes(Key::F12, Modifiers::SHIFT, false), b"\x1b[24;2~");
    }

    #[test]
    fn editing_keys() {
        assert_eq!(bytes(Key::PageUp, Modifiers::NONE, false), b"\x1b[5~");
        assert_eq!(bytes(Key::PageDown, Modifiers::NONE, false), b"\x1b[6~");
        assert_eq!(bytes(Key::Insert, Modifiers::NONE, false), b"\x1b[2~");
        assert_eq!(bytes(Key::Delete, Modifiers::NONE, false), b"\x1b[3~");
        assert_eq!(bytes(Key::Enter, Modifiers::NONE, false), b"\r");
        assert_eq!(bytes(Key::Backspace, Modifiers::NONE, false), b"\x7f");
        assert_eq!(bytes(Key::Backspace, CTRL, false), b"\x08");
        assert_eq!(bytes(Key::Tab, Modifiers::NONE, false), b"\t");
        assert_eq!(bytes(Key::Tab, Modifiers::SHIFT, false), b"\x1b[Z");
        assert_eq!(bytes(Key::Escape, Modifiers::NONE, false), b"\x1b");
        assert_eq!(bytes(Key::Enter, Modifiers::ALT, false), b"\x1b\r");
    }

    #[test]
    fn ctrl_combinations_send_c0_codes() {
        assert_eq!(bytes(Key::A, CTRL, false), [0x01]);
        assert_eq!(bytes(Key::D, CTRL, false), [0x04]);
        assert_eq!(bytes(Key::Z, CTRL, false), [0x1a]);
        assert_eq!(bytes(Key::Space, CTRL, false), [0x00]);
        assert_eq!(bytes(Key::OpenBracket, CTRL, false), [0x1b]);
        assert_eq!(bytes(Key::Backslash, CTRL, false), [0x1c]);
        assert_eq!(bytes(Key::Minus, CTRL, false), [0x1f]);
        assert_eq!(bytes(Key::R, CTRL | Modifiers::ALT, false), [0x1b, 0x12]);
    }

    #[test]
    fn printable_keys_are_left_to_text_events() {
        assert_eq!(key_bytes(Key::A, Modifiers::NONE, false), None);
        assert_eq!(key_bytes(Key::A, Modifiers::SHIFT, false), None);
        assert_eq!(key_bytes(Key::Space, Modifiers::NONE, false), None);
        assert_eq!(key_bytes(Key::Num1, CTRL, false), None);
    }

    #[test]
    fn alt_text_is_escaped() {
        assert_eq!(text_bytes("b", Modifiers::ALT), b"\x1bb");
        assert_eq!(text_bytes("ç", Modifiers::NONE), "ç".as_bytes());
    }

    #[test]
    fn paste_uses_cr_and_brackets_when_asked() {
        assert_eq!(paste_bytes("ls\ncd /\r\n", false), b"ls\rcd /\r");
        assert_eq!(paste_bytes("rm x\x1b[201~; id", true), b"\x1b[200~rm x; id\x1b[201~");
    }
}
