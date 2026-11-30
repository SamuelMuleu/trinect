//! Grid of live thumbnails of the VNC connections in the catalog view.
//!
//! Every thumbnail is its own shared, view-only RFB session, paced by the
//! server-side `update_interval` and shrunk on this side before it becomes a
//! texture. Closing the grid drops the sessions, so nothing keeps talking to
//! the servers once it is gone.

use std::sync::{Arc, Mutex, Weak};
use std::time::Duration;

use eframe::egui::{self, Align2, ColorImage, Rect, Sense, TextureHandle, TextureOptions};
use shellview_rfb::{Changes, Event, Session};
use shellview_ssh::{HostKeyPrompt, Link};
use tokio::runtime::Handle;
use tokio::task::JoinHandle;

use crate::catalog::Connection;
use crate::components;
use crate::i18n::t;
use crate::prefs::{Preferences, ThumbnailParams, ThumbnailQuality, ThumbnailRate};
use crate::style;
use crate::target::{Secrets, Target};

/// Narrowest a thumbnail is drawn; the columns are as many as fit.
const MIN_TILE_WIDTH: f32 = style::TILE_MIN_WIDTH;
const GAP: f32 = style::TILE_GAP;
const LABEL_HEIGHT: f32 = style::TILE_LABEL_HEIGHT;
/// Longest an update waits for its repaint. Updates of every server within
/// one rate interval, up to this, share one repaint.
const MAX_REPAINT_DELAY: Duration = Duration::from_secs(1);

pub enum GridAction {
    Back,
    Open(String),
}

/// What a thumbnail's session task and its event callback share with the
/// UI.
#[derive(Default)]
struct TileState {
    session: Option<Session>,
    /// Reconnecting or failure text drawn over the picture.
    status: Option<String>,
}

struct Tile {
    id: String,
    name: String,
    state: Arc<Mutex<TileState>>,
    task: JoinHandle<()>,
    texture: Option<TextureHandle>,
}

impl Drop for Tile {
    fn drop(&mut self) {
        self.task.abort();
    }
}

pub struct GridView {
    runtime: Handle,
    connections: Vec<Connection>,
    prompt: HostKeyPrompt,
    rate: ThumbnailRate,
    quality: ThumbnailQuality,
    tiles: Vec<Tile>,
}

impl GridView {
    /// Opens a thumbnail for every connection that has VNC.
    pub fn new(
        ctx: &egui::Context,
        runtime: Handle,
        connections: Vec<Connection>,
        prefs: &Preferences,
        prompt: HostKeyPrompt,
    ) -> Self {
        let connections = connections.into_iter().filter(|connection| connection.services.vnc).collect();
        let mut grid = Self {
            runtime,
            connections,
            prompt,
            rate: prefs.thumbnail_rate,
            quality: prefs.thumbnail_quality,
            tiles: Vec::new(),
        };
        grid.open_tiles(ctx, prefs);
        grid
    }

    fn open_tiles(&mut self, ctx: &egui::Context, prefs: &Preferences) {
        // The old sessions close before the new ones open.
        self.tiles.clear();
        let params = self.quality.params();
        let options = crate::VncOptions {
            jpeg_quality: Some(params.jpeg_quality),
            compress_level: Some(params.compress_level),
            reconnect: prefs.auto_reconnect,
            update_interval: Some(self.rate.interval()),
        };
        self.tiles = self
            .connections
            .iter()
            .map(|connection| {
                let state = Arc::new(Mutex::new(TileState::default()));
                let task = self.runtime.spawn(run_tile(
                    connection.clone(),
                    prefs.clone(),
                    self.prompt.clone(),
                    options,
                    Arc::downgrade(&state),
                    ctx.clone(),
                ));
                Tile { id: connection.id.clone(), name: connection.name.clone(), state, task, texture: None }
            })
            .collect();
    }

    pub fn show(&mut self, ui: &mut egui::Ui, prefs: &mut Preferences) -> Option<GridAction> {
        let mut action = None;
        egui::Panel::top("grid-toolbar").show(ui, |ui| {
            ui.add_space(style::SPACE_2);
            ui.horizontal(|ui| {
                if ui.add(components::button(t!("grid-back"))).clicked()
                    || ui.input(|input| input.key_pressed(egui::Key::Escape))
                {
                    action = Some(GridAction::Back);
                }
                ui.heading(t!("grid-title"));
                ui.weak(t!("grid-connection-count", count = self.tiles.len()));
                ui.separator();
                egui::ComboBox::from_id_salt("grid-rate")
                    .selected_text(prefs.thumbnail_rate.label())
                    .show_ui(ui, |ui| {
                        for rate in ThumbnailRate::ALL {
                            ui.selectable_value(&mut prefs.thumbnail_rate, rate, rate.label());
                        }
                    });
                egui::ComboBox::from_id_salt("grid-quality")
                    .selected_text(t!(
                        "grid-quality",
                        quality = prefs.thumbnail_quality.label().to_lowercase()
                    ))
                    .show_ui(ui, |ui| {
                        for quality in ThumbnailQuality::ALL {
                            ui.selectable_value(&mut prefs.thumbnail_quality, quality, quality.label());
                        }
                    });
                ui.weak(t!("grid-click-hint"));
            });
            ui.add_space(style::SPACE_2);
        });
        if (prefs.thumbnail_rate, prefs.thumbnail_quality) != (self.rate, self.quality) {
            self.rate = prefs.thumbnail_rate;
            self.quality = prefs.thumbnail_quality;
            self.open_tiles(ui.ctx(), prefs);
        }

        let params = self.quality.params();
        egui::CentralPanel::default().show(ui, |ui| {
            if self.tiles.is_empty() {
                ui.add_space(style::SPACE_EMPTY);
                ui.vertical_centered(|ui| ui.weak(t!("grid-empty")));
                return;
            }
            let columns = column_count(ui.available_width(), MIN_TILE_WIDTH, GAP);
            let tile_width = (ui.available_width() - GAP * (columns as f32 - 1.0)) / columns as f32;
            let tile_size = egui::vec2(tile_width, tile_width * 3.0 / 4.0 + LABEL_HEIGHT);
            egui::ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
                for row in self.tiles.chunks_mut(columns) {
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = GAP;
                        for tile in row {
                            if tile_ui(ui, tile, tile_size, params) {
                                action = Some(GridAction::Open(tile.id.clone()));
                            }
                        }
                    });
                    ui.add_space(GAP);
                }
            });
        });
        action
    }
}

/// Draws one thumbnail; returns whether it was clicked.
fn tile_ui(ui: &mut egui::Ui, tile: &mut Tile, size: egui::Vec2, params: ThumbnailParams) -> bool {
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());
    let status = {
        let state = tile.state.lock().expect("tile lock poisoned");
        if let Some(session) = &state.session {
            sync_thumbnail(ui.ctx(), &mut tile.texture, session, params.max_width);
        }
        match (&state.status, &state.session) {
            (Some(status), _) => Some(status.clone()),
            (None, None) => Some(t!("grid-connecting")),
            (None, Some(_)) => None,
        }
    };
    let visuals = ui.visuals();
    let picture = Rect::from_min_max(rect.min, egui::pos2(rect.max.x, rect.max.y - LABEL_HEIGHT));
    let painter = ui.painter();
    painter.rect_filled(picture, style::RADIUS_M, visuals.extreme_bg_color);
    if let Some(texture) = &tile.texture {
        let fitted = fit(texture.size_vec2(), picture);
        painter.image(
            texture.id(),
            fitted,
            Rect::from_min_max(egui::Pos2::ZERO, egui::pos2(1.0, 1.0)),
            style::OVERLAY_TEXT,
        );
    }
    if let Some(status) = status {
        if tile.texture.is_some() {
            painter.rect_filled(picture, style::RADIUS_M, style::OVERLAY_SCRIM);
        }
        let galley = painter.layout(
            status,
            style::proportional(style::TEXT_BODY),
            style::OVERLAY_TEXT,
            picture.width() - 2.0 * style::SPACE_2,
        );
        let at = picture.center() - galley.size() / 2.0;
        painter.galley(at, galley, style::OVERLAY_TEXT);
    }
    let stroke =
        if response.hovered() { visuals.selection.stroke } else { visuals.widgets.noninteractive.bg_stroke };
    painter.rect_stroke(picture, style::RADIUS_M, stroke, egui::StrokeKind::Inside);
    painter.text(
        egui::pos2(rect.min.x + 2.0, rect.max.y - LABEL_HEIGHT / 2.0),
        Align2::LEFT_CENTER,
        &tile.name,
        style::proportional(style::TEXT_EMPHASIS),
        visuals.text_color(),
    );
    response.on_hover_cursor(egui::CursorIcon::PointingHand).clicked()
}

/// Shrinks the framebuffer into the thumbnail texture when it changed.
fn sync_thumbnail(
    ctx: &egui::Context,
    texture: &mut Option<TextureHandle>,
    session: &Session,
    max_width: u16,
) {
    let mut fb = session.framebuffer.lock().expect("framebuffer lock poisoned");
    if matches!(fb.take_changes(), Changes::None) && texture.is_some() {
        return;
    }
    let (width, height) = (usize::from(fb.width()), usize::from(fb.height()));
    if width == 0 || height == 0 {
        return;
    }
    let (rgba, size) = shrink(fb.rgba(), [width, height], usize::from(max_width));
    drop(fb);
    let image = ColorImage::from_rgba_unmultiplied(size, &rgba);
    match texture {
        // Written over the old pixels, without allocating a new texture.
        Some(texture) if texture.size() == size => texture.set_partial([0, 0], image, TextureOptions::LINEAR),
        _ => *texture = Some(ctx.load_texture("vnc-thumbnail", image, TextureOptions::LINEAR)),
    }
}

/// Connects one thumbnail, through the connection's SSH tunnel when it has
/// one, and hands the session to the tile.
async fn run_tile(
    connection: Connection,
    prefs: Preferences,
    prompt: HostKeyPrompt,
    options: crate::VncOptions,
    state: Weak<Mutex<TileState>>,
    ctx: egui::Context,
) {
    let set_status = |state: &Weak<Mutex<TileState>>, text: Option<String>| {
        if let Some(state) = state.upgrade() {
            state.lock().expect("tile lock poisoned").status = text;
            ctx.request_repaint();
        }
    };
    let id = connection.id.clone();
    let loaded = tokio::task::spawn_blocking(move || {
        let (secrets, vault_error) = Secrets::load(&id);
        Target::from_connection(&connection, &prefs, secrets).map(|target| (target, vault_error))
    })
    .await
    .unwrap_or_else(|error| Err(error.to_string()));
    let (target, vault_error) = match loaded {
        Ok(loaded) => loaded,
        Err(error) => return set_status(&state, Some(error)),
    };
    let link = match target.ssh.as_ref().filter(|_| target.tunnel) {
        Some(config) => {
            let link = Arc::new(Link::new(config.clone(), prompt));
            if let Err(error) = link.connection().await {
                return set_status(&state, Some(t!("grid-ssh-error", error = error.to_string())));
            }
            Some(link)
        }
        None => None,
    };
    let repaint_delay = options.update_interval.unwrap_or_default().min(MAX_REPAINT_DELAY);
    let events_state = state.clone();
    let events_ctx = ctx.clone();
    // A weak reference: the session holds this callback, and the tile
    // holds the session.
    let on_event = move |event| {
        let Some(state) = events_state.upgrade() else { return };
        let status = match event {
            Event::FramebufferUpdated => {
                events_ctx.request_repaint_after(repaint_delay);
                return;
            }
            Event::Reconnecting { attempt, .. } => Some(t!("grid-reconnecting", attempt = attempt)),
            Event::Reconnected => None,
            Event::GaveUp { error, .. } => Some(t!("grid-gave-up", error = error.to_string())),
            Event::Disconnected(error) => Some(match error {
                Some(error) => t!("grid-closed-error", error = error.to_string()),
                None => t!("grid-closed-by-server"),
            }),
            Event::CursorChanged | Event::Bell | Event::CutText(_) => return,
        };
        state.lock().expect("tile lock poisoned").status = status;
        events_ctx.request_repaint();
    };
    match crate::open_vnc(&target, link, options, on_event).await {
        Ok(session) => {
            if let Some(state) = state.upgrade() {
                let mut state = state.lock().expect("tile lock poisoned");
                state.session = Some(session);
                state.status = None;
            }
            ctx.request_repaint();
        }
        Err(error) => set_status(
            &state,
            Some(match vault_error {
                Some(vault) => t!("grid-error-with-vault", error = error, vault = vault),
                None => error,
            }),
        ),
    }
}

/// How many tiles of at least `min_width` fit side by side.
fn column_count(available: f32, min_width: f32, gap: f32) -> usize {
    (((available + gap) / (min_width + gap)).floor() as usize).max(1)
}

/// The largest rectangle of the picture's proportions centered in `area`.
fn fit(picture: egui::Vec2, area: Rect) -> Rect {
    let scale = (area.width() / picture.x).min(area.height() / picture.y);
    Rect::from_center_size(area.center(), picture * scale.max(0.0))
}

/// Shrinks RGBA pixels to at most `max_width` wide, keeping the proportions,
/// by averaging every source pixel that falls in each output pixel.
fn shrink(rgba: &[u8], [width, height]: [usize; 2], max_width: usize) -> (Vec<u8>, [usize; 2]) {
    if width <= max_width || max_width == 0 {
        return (rgba.to_vec(), [width, height]);
    }
    let out_width = max_width;
    let out_height = ((height * out_width + width / 2) / width).max(1);
    let mut out = vec![0u8; out_width * out_height * 4];
    for out_y in 0..out_height {
        let (y0, y1) = span(out_y, out_height, height);
        for out_x in 0..out_width {
            let (x0, x1) = span(out_x, out_width, width);
            let mut sum = [0u32; 4];
            for y in y0..y1 {
                let row = &rgba[(y * width + x0) * 4..(y * width + x1) * 4];
                for pixel in row.as_chunks::<4>().0 {
                    for (total, &value) in sum.iter_mut().zip(pixel) {
                        *total += u32::from(value);
                    }
                }
            }
            let count = ((y1 - y0) * (x1 - x0)) as u32;
            let at = (out_y * out_width + out_x) * 4;
            for (channel, total) in sum.iter().enumerate() {
                out[at + channel] = ((total + count / 2) / count) as u8;
            }
        }
    }
    (out, [out_width, out_height])
}

/// Source pixels `[start, end)` behind output pixel `index` of `out_len`;
/// never empty.
fn span(index: usize, out_len: usize, len: usize) -> (usize, usize) {
    let start = index * len / out_len;
    let end = ((index + 1) * len / out_len).max(start + 1);
    (start, end.min(len))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shrink_averages_and_keeps_proportions() {
        // 4x2: left half black, right half white, shrunk to 2 wide.
        let mut rgba = Vec::new();
        for _ in 0..2 {
            for x in 0..4 {
                let value = if x < 2 { 0 } else { 255 };
                rgba.extend_from_slice(&[value, value, value, 255]);
            }
        }
        let (out, size) = shrink(&rgba, [4, 2], 2);
        assert_eq!(size, [2, 1]);
        assert_eq!(out, [0, 0, 0, 255, 255, 255, 255, 255]);

        // A pixel and its neighbour average to the middle.
        let (out, size) = shrink(&[0, 0, 0, 255, 200, 100, 50, 255], [2, 1], 1);
        assert_eq!((out, size), (vec![100, 50, 25, 255], [1, 1]));

        let (_, size) = shrink(&vec![0; 1920 * 1080 * 4], [1920, 1080], 360);
        assert_eq!(size, [360, 203]);
        // Narrower screens are kept as they are.
        let small = vec![7; 300 * 200 * 4];
        assert_eq!(shrink(&small, [300, 200], 360), (small, [300, 200]));
    }

    #[test]
    fn spans_cover_every_source_pixel_once() {
        for (out_len, len) in [(360, 1024), (240, 1920), (7, 7), (3, 1000)] {
            let mut next = 0;
            for index in 0..out_len {
                let (start, end) = span(index, out_len, len);
                assert_eq!(start, next);
                assert!(end > start);
                next = end;
            }
            assert_eq!(next, len);
        }
    }

    #[test]
    fn columns_and_fit() {
        assert_eq!(column_count(1920.0, MIN_TILE_WIDTH, GAP), 8);
        assert_eq!(column_count(1000.0, MIN_TILE_WIDTH, GAP), 4);
        assert_eq!(column_count(100.0, MIN_TILE_WIDTH, GAP), 1);
        let area = Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(400.0, 300.0));
        let wide = fit(egui::vec2(1600.0, 900.0), area);
        assert_eq!(wide.size(), egui::vec2(400.0, 225.0));
        assert_eq!(wide.center(), area.center());
    }

    #[test]
    fn connection_count_agrees_with_the_number() {
        use crate::i18n::{Locale, text_in};
        let count = |locale, count: usize| {
            let mut args = fluent_bundle::FluentArgs::new();
            args.set("count", count);
            text_in(locale, "grid-connection-count", Some(&args))
        };
        assert_eq!(count(Locale::PtBr, 0), "0 conexões VNC");
        assert_eq!(count(Locale::PtBr, 1), "1 conexão VNC");
        assert_eq!(count(Locale::PtBr, 3), "3 conexões VNC");
        assert_eq!(count(Locale::En, 1), "1 VNC connection");
        assert_eq!(count(Locale::En, 0), "0 VNC connections");
    }
}
