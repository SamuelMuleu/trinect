use eframe::egui::{
    self, Color32, ColorImage, EventFilter, Key, Modifiers, PointerButton, Pos2, Rect, Sense, TextureHandle,
    TextureOptions, Vec2,
};
use shellview_rfb::{Changes, Input, Session, keysym};

use crate::keyboard::{modifier_changes, shortcut_keysym, special_keysym};

const RELEASE_FOCUS_KEY: Key = Key::F8;
const WHEEL_UP: u8 = 1 << 3;
const WHEEL_DOWN: u8 = 1 << 4;

/// Remote screen widget: keeps the texture in sync with the framebuffer and
/// forwards pointer and keyboard input while focused.
pub struct VncView {
    texture: Option<TextureHandle>,
    pub actual_size: bool,
    last_pointer: Option<(u16, u16, u8)>,
    last_modifiers: Modifiers,
}

impl VncView {
    pub fn new() -> Self {
        Self { texture: None, actual_size: false, last_pointer: None, last_modifiers: Modifiers::NONE }
    }

    pub fn show(&mut self, ui: &mut egui::Ui, session: &Session) {
        self.sync_texture(ui.ctx(), session);
        let Some(texture) = &self.texture else { return };
        let (texture_id, screen_size) = (texture.id(), texture.size_vec2());

        if self.actual_size {
            egui::ScrollArea::both().show(ui, |ui| {
                let (rect, response) = ui.allocate_exact_size(screen_size, Sense::click_and_drag());
                ui.painter().image(texture_id, rect, uv_full(), Color32::WHITE);
                self.handle_input(ui, &response, rect, screen_size, session);
            });
        } else {
            let available = ui.available_rect_before_wrap();
            let scale = (available.width() / screen_size.x).min(available.height() / screen_size.y);
            let rect = Rect::from_center_size(available.center(), screen_size * scale.max(0.01));
            let response = ui.allocate_rect(available, Sense::click_and_drag());
            ui.painter().image(texture_id, rect, uv_full(), Color32::WHITE);
            self.handle_input(ui, &response, rect, screen_size, session);
        }
    }

    fn sync_texture(&mut self, ctx: &egui::Context, session: &Session) {
        let mut fb = session.framebuffer.lock().expect("framebuffer lock poisoned");
        let size = [usize::from(fb.width()), usize::from(fb.height())];
        match (fb.take_changes(), &mut self.texture) {
            (Changes::Full, _) | (_, None) => {
                let image = ColorImage::from_rgba_unmultiplied(size, fb.rgba());
                self.texture = Some(ctx.load_texture("vnc-screen", image, TextureOptions::LINEAR));
            }
            (Changes::Region(rect), Some(texture)) => {
                let region = [usize::from(rect.width), usize::from(rect.height)];
                let image = ColorImage::from_rgba_unmultiplied(region, &fb.region_rgba(rect));
                texture.set_partial(
                    [usize::from(rect.x), usize::from(rect.y)],
                    image,
                    TextureOptions::LINEAR,
                );
            }
            (Changes::None, Some(_)) => {}
        }
    }

    fn handle_input(
        &mut self,
        ui: &mut egui::Ui,
        response: &egui::Response,
        rect: Rect,
        screen_size: Vec2,
        session: &Session,
    ) {
        if response.clicked() || response.drag_started() {
            response.request_focus();
        }
        let focused = response.has_focus();
        if focused {
            // Without this, Tab, arrows and Esc would move egui's focus instead
            // of reaching the remote machine.
            let filter =
                EventFilter { tab: true, horizontal_arrows: true, vertical_arrows: true, escape: true };
            ui.memory_mut(|memory| memory.set_focus_lock_filter(response.id, filter));
        }

        let (events, modifiers, pointer_pos, buttons) = ui.input(|input| {
            let mut buttons = 0u8;
            for (bit, button) in [PointerButton::Primary, PointerButton::Middle, PointerButton::Secondary]
                .into_iter()
                .enumerate()
            {
                if input.pointer.button_down(button) {
                    buttons |= 1 << bit;
                }
            }
            (input.events.clone(), input.modifiers, input.pointer.latest_pos(), buttons)
        });

        if response.hovered() || response.dragged() {
            if let Some(pos) = pointer_pos.and_then(|pos| to_remote(pos, rect, screen_size)) {
                let state = (pos.0, pos.1, buttons);
                if self.last_pointer != Some(state) {
                    session.send(Input::Pointer { x: pos.0, y: pos.1, buttons });
                    self.last_pointer = Some(state);
                }
                for event in &events {
                    if let egui::Event::MouseWheel { delta, .. } = event {
                        if delta.y != 0.0 {
                            let wheel = if delta.y > 0.0 { WHEEL_UP } else { WHEEL_DOWN };
                            session.send(Input::Pointer { x: pos.0, y: pos.1, buttons: buttons | wheel });
                            session.send(Input::Pointer { x: pos.0, y: pos.1, buttons });
                        }
                    }
                }
            }
        }

        if !focused {
            self.release_modifiers(session);
            return;
        }
        for (sym, down) in modifier_changes(self.last_modifiers, modifiers) {
            session.send(Input::Key { keysym: sym, down });
        }
        self.last_modifiers = modifiers;

        for event in events {
            match event {
                egui::Event::Key { key: RELEASE_FOCUS_KEY, pressed: true, .. } => {
                    response.surrender_focus();
                    self.release_modifiers(session);
                    return;
                }
                egui::Event::Key { key, pressed, modifiers, .. } => {
                    let sym = special_keysym(key).or_else(|| {
                        (modifiers.ctrl || modifiers.alt).then(|| shortcut_keysym(key)).flatten()
                    });
                    if let Some(sym) = sym {
                        session.send(Input::Key { keysym: sym, down: pressed });
                    }
                }
                egui::Event::Text(text) => {
                    for c in text.chars() {
                        let sym = keysym::from_char(c);
                        session.send(Input::Key { keysym: sym, down: true });
                        session.send(Input::Key { keysym: sym, down: false });
                    }
                }
                egui::Event::Paste(text) => session.send(Input::CutText(text)),
                _ => {}
            }
        }
    }

    fn release_modifiers(&mut self, session: &Session) {
        for (sym, down) in modifier_changes(self.last_modifiers, Modifiers::NONE) {
            session.send(Input::Key { keysym: sym, down });
        }
        self.last_modifiers = Modifiers::NONE;
    }
}

pub fn send_ctrl_alt_del(session: &Session) {
    for sym in [keysym::CONTROL_L, keysym::ALT_L, keysym::DELETE] {
        session.send(Input::Key { keysym: sym, down: true });
    }
    for sym in [keysym::DELETE, keysym::ALT_L, keysym::CONTROL_L] {
        session.send(Input::Key { keysym: sym, down: false });
    }
}

fn uv_full() -> Rect {
    Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0))
}

fn to_remote(pos: Pos2, rect: Rect, screen_size: Vec2) -> Option<(u16, u16)> {
    if !rect.contains(pos) {
        return None;
    }
    let relative = (pos - rect.min) / rect.size();
    let x = (relative.x * screen_size.x).clamp(0.0, screen_size.x - 1.0);
    let y = (relative.y * screen_size.y).clamp(0.0, screen_size.y - 1.0);
    Some((x as u16, y as u16))
}
