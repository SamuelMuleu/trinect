use eframe::egui::{Event, Key, Modifiers};
use shellview_rfb::keysym;

/// Keysym for keys that produce no text event: navigation, editing,
/// function and Super keys.
pub fn special_keysym(key: Key) -> Option<u32> {
    Some(match key {
        Key::Enter => keysym::RETURN,
        Key::Backspace => keysym::BACKSPACE,
        Key::Tab => keysym::TAB,
        Key::Escape => keysym::ESCAPE,
        Key::Delete => keysym::DELETE,
        Key::Insert => keysym::INSERT,
        Key::Home => keysym::HOME,
        Key::End => keysym::END,
        Key::PageUp => keysym::PAGE_UP,
        Key::PageDown => keysym::PAGE_DOWN,
        Key::ArrowLeft => keysym::LEFT,
        Key::ArrowRight => keysym::RIGHT,
        Key::ArrowUp => keysym::UP,
        Key::ArrowDown => keysym::DOWN,
        Key::F1 => keysym::function_key(1),
        Key::F2 => keysym::function_key(2),
        Key::F3 => keysym::function_key(3),
        Key::F4 => keysym::function_key(4),
        Key::F5 => keysym::function_key(5),
        Key::F6 => keysym::function_key(6),
        Key::F7 => keysym::function_key(7),
        Key::F8 => keysym::function_key(8),
        Key::F9 => keysym::function_key(9),
        Key::F10 => keysym::function_key(10),
        Key::F11 => keysym::function_key(11),
        Key::F12 => keysym::function_key(12),
        // egui tracks no Super modifier outside macOS, but reports the keys.
        Key::SuperLeft => keysym::SUPER_L,
        Key::SuperRight => keysym::SUPER_R,
        _ => return None,
    })
}

/// With Ctrl or Alt held the platform sends no text event, so shortcuts like
/// Ctrl+C need the keysym of the key itself.
pub fn shortcut_keysym(key: Key) -> Option<u32> {
    let name = key.name();
    let mut chars = name.chars();
    match (chars.next(), chars.next()) {
        (Some(c), None) if c.is_ascii_alphanumeric() => Some(keysym::from_char(c.to_ascii_lowercase())),
        _ => None,
    }
}

/// Modifier key transitions between two frames, as (keysym, pressed).
pub fn modifier_changes(before: Modifiers, now: Modifiers) -> Vec<(u32, bool)> {
    [
        (keysym::SHIFT_L, before.shift, now.shift),
        (keysym::CONTROL_L, before.ctrl, now.ctrl),
        (keysym::ALT_L, before.alt, now.alt),
    ]
    .into_iter()
    .filter(|(_, was, is)| was != is)
    .map(|(sym, _, is)| (sym, is))
    .collect()
}

/// Tells when the release key asks for the keyboard back. A function key
/// counts on press; right Ctrl counts when let go with nothing typed since it
/// went down, so it still works as Ctrl in shortcuts.
#[derive(Debug, Default, Clone, Copy)]
pub struct ReleaseTap {
    armed: bool,
}

impl ReleaseTap {
    pub fn fires(&mut self, release_key: Key, event: &Event) -> bool {
        let tapped = matches!(release_key, Key::ControlRight);
        match event {
            Event::Key { key, pressed, repeat, .. } if *key == release_key => {
                if !tapped {
                    return *pressed;
                }
                if *pressed {
                    self.armed |= !repeat;
                    false
                } else {
                    std::mem::take(&mut self.armed)
                }
            }
            Event::Key { pressed: true, .. }
            | Event::Text(_)
            | Event::Copy
            | Event::Cut
            | Event::Paste(_) => {
                self.armed = false;
                false
            }
            _ => false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shortcut_uses_lowercase_letter() {
        assert_eq!(shortcut_keysym(Key::C), Some(u32::from('c')));
        assert_eq!(shortcut_keysym(Key::Num5), Some(u32::from('5')));
        assert_eq!(shortcut_keysym(Key::Enter), None);
    }

    #[test]
    fn reports_only_changed_modifiers() {
        let ctrl = Modifiers { ctrl: true, ..Modifiers::NONE };
        assert_eq!(modifier_changes(Modifiers::NONE, ctrl), vec![(keysym::CONTROL_L, true)]);
        assert_eq!(modifier_changes(ctrl, ctrl), vec![]);
    }

    fn key(key: Key, pressed: bool) -> Event {
        Event::Key { key, physical_key: Some(key), pressed, repeat: false, modifiers: Modifiers::NONE }
    }

    #[test]
    fn right_ctrl_releases_on_a_lone_tap() {
        let mut tap = ReleaseTap::default();
        assert!(!tap.fires(Key::ControlRight, &key(Key::ControlRight, true)));
        assert!(tap.fires(Key::ControlRight, &key(Key::ControlRight, false)));

        assert!(!tap.fires(Key::ControlRight, &key(Key::ControlRight, true)));
        assert!(!tap.fires(Key::ControlRight, &Event::Copy));
        assert!(!tap.fires(Key::ControlRight, &key(Key::ControlRight, false)));
    }

    #[test]
    fn function_key_releases_on_press() {
        let mut tap = ReleaseTap::default();
        assert!(tap.fires(Key::F9, &key(Key::F9, true)));
        assert!(!tap.fires(Key::F9, &key(Key::F9, false)));
        assert!(!tap.fires(Key::F9, &key(Key::ControlRight, false)));
    }
}
