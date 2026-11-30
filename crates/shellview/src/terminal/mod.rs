//! SSH terminal column: tabs of `alacritty_terminal` emulators, each on its
//! own PTY channel of the session's SSH connection.

pub mod keys;
pub mod links;
pub mod log;
pub mod osc7;
pub mod palette;
mod view;

use std::path::PathBuf;
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::SystemTime;

use alacritty_terminal::Term;
use alacritty_terminal::event::{Event as TermEvent, EventListener};
use alacritty_terminal::grid::Dimensions;
use alacritty_terminal::term::Config as TermConfig;
use alacritty_terminal::vte::ansi::Processor;
use eframe::egui;
use shellview_ssh::{Link, PtySize};
use tokio::runtime::Handle;
use tokio::sync::mpsc::{UnboundedReceiver, UnboundedSender, WeakUnboundedSender, unbounded_channel};

use self::log::SessionLog;
pub use self::view::Action;
use self::view::TabView;
use crate::components;
use crate::i18n::t;
use crate::icons::Icon;
use crate::sftp::{RemotePath, shell_quote};
use crate::style;

/// What the emulator understands; servers without its terminfo entry fall
/// back to `xterm`.
const TERM: &str = "xterm-256color";

/// Font and history, from the preferences.
#[derive(Debug, Clone, PartialEq)]
pub struct TerminalSettings {
    pub font_size: f32,
    pub scrollback: usize,
}

/// Columns and rows of the visible screen.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct GridSize {
    cols: usize,
    rows: usize,
}

impl Dimensions for GridSize {
    fn total_lines(&self) -> usize {
        self.rows
    }

    fn screen_lines(&self) -> usize {
        self.rows
    }

    fn columns(&self) -> usize {
        self.cols
    }
}

enum Command {
    Write(Vec<u8>),
    Resize(PtySize),
    Log(Option<Box<SessionLog>>),
}

/// Answers the emulator's queries through the channel and keeps the window
/// title a program sets.
struct Proxy {
    /// Weak because the proxy lives in the `Term` that the shell task
    /// holds: a strong sender would keep the task waiting for commands, and
    /// with it the SSH connection, after the tab is closed.
    commands: WeakUnboundedSender<Command>,
    title: Arc<Mutex<Option<String>>>,
}

impl Proxy {
    fn write(&self, bytes: Vec<u8>) {
        if let Some(commands) = self.commands.upgrade() {
            let _ = commands.send(Command::Write(bytes));
        }
    }
}

impl EventListener for Proxy {
    fn send_event(&self, event: TermEvent) {
        match event {
            TermEvent::PtyWrite(text) => {
                self.write(text.into_bytes());
            }
            TermEvent::Title(title) => *lock(&self.title) = Some(title),
            TermEvent::ResetTitle => *lock(&self.title) = None,
            TermEvent::ColorRequest(index, format) => {
                // Programs such as vim ask for the background to pick a
                // light or dark scheme.
                let reply = format(palette::current().default_rgb(index));
                self.write(reply.into_bytes());
            }
            _ => {}
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum TabStatus {
    Opening,
    Open,
    Closed(String),
}

/// What the I/O task and the UI share for one tab.
struct Shared {
    term: Mutex<Term<Proxy>>,
    status: Mutex<TabStatus>,
    title: Arc<Mutex<Option<String>>>,
    /// The directory last reported by OSC 7, for the SFTP column.
    cwd: Mutex<Option<String>>,
}

/// A poisoned lock only means a panic elsewhere; the terminal state is
/// still drawable.
fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
}

pub struct Tab {
    number: usize,
    shared: Arc<Shared>,
    commands: UnboundedSender<Command>,
    size: GridSize,
    log_path: Option<PathBuf>,
    view: TabView,
}

impl Tab {
    fn open(
        number: usize,
        link: Arc<Link>,
        runtime: &Handle,
        ctx: &egui::Context,
        settings: &TerminalSettings,
        size: GridSize,
        pixels: (u32, u32),
    ) -> Self {
        let (commands, receiver) = unbounded_channel();
        let title = Arc::new(Mutex::new(None));
        let proxy = Proxy { commands: commands.downgrade(), title: Arc::clone(&title) };
        let config = TermConfig { scrolling_history: settings.scrollback, ..TermConfig::default() };
        let shared = Arc::new(Shared {
            term: Mutex::new(Term::new(config, &size, proxy)),
            status: Mutex::new(TabStatus::Opening),
            title,
            cwd: Mutex::new(None),
        });
        let pty = pty_size(size, pixels);
        runtime.spawn(run(link, Arc::clone(&shared), receiver, pty, ctx.clone()));
        Self { number, shared, commands, size, log_path: None, view: TabView::default() }
    }

    pub fn title(&self) -> String {
        lock(&self.shared.title).clone().unwrap_or_else(|| t!("terminal-tab-title", number = self.number))
    }

    pub fn status(&self) -> TabStatus {
        lock(&self.shared.status).clone()
    }

    pub fn cwd(&self) -> Option<String> {
        lock(&self.shared.cwd).clone()
    }

    /// Resizes the emulator at once and tells the server, which sends
    /// SIGWINCH to the programs in the PTY.
    fn resize(&mut self, size: GridSize, pixels: (u32, u32)) {
        if size == self.size {
            return;
        }
        self.size = size;
        lock(&self.shared.term).resize(size);
        let _ = self.commands.send(Command::Resize(pty_size(size, pixels)));
    }

    fn set_log(&mut self, session_name: &str, on: bool) -> Result<(), String> {
        if !on {
            self.log_path = None;
            let _ = self.commands.send(Command::Log(None));
            return Ok(());
        }
        let dir = log_dir().ok_or_else(|| t!("terminal-no-log-dir"))?;
        let name = format!("{session_name}-terminal{}", self.number);
        let log = SessionLog::create(&dir, &name, SystemTime::now()).map_err(|error| {
            t!("terminal-log-not-created", dir = dir.display().to_string(), error = error.to_string())
        })?;
        self.log_path = Some(log.path().to_path_buf());
        let _ = self.commands.send(Command::Log(Some(Box::new(log))));
        Ok(())
    }

    fn apply(&mut self, settings: &TerminalSettings) {
        let config = TermConfig { scrolling_history: settings.scrollback, ..TermConfig::default() };
        lock(&self.shared.term).set_options(config);
    }
}

fn pty_size(size: GridSize, (width, height): (u32, u32)) -> PtySize {
    PtySize { cols: size.cols as u32, rows: size.rows as u32, width, height }
}

/// `$XDG_DATA_HOME/shellview/logs`, `%APPDATA%\shellview\logs` on Windows.
pub fn log_dir() -> Option<PathBuf> {
    directories::BaseDirs::new().map(|dirs| dirs.data_dir().join("shellview").join("logs"))
}

/// Opens the shell on the session's connection and moves bytes both ways
/// until the channel or the tab closes.
async fn run(
    link: Arc<Link>,
    shared: Arc<Shared>,
    mut commands: UnboundedReceiver<Command>,
    size: PtySize,
    ctx: egui::Context,
) {
    let set_status = |status: TabStatus| {
        *lock(&shared.status) = status;
        ctx.request_repaint();
    };
    let opened = match link.connection().await {
        Ok(connection) => connection.shell(TERM, size).await,
        Err(error) => Err(error),
    };
    let (mut reader, writer) = match opened {
        Ok(shell) => shell,
        Err(error) => {
            return set_status(TabStatus::Closed(t!("terminal-not-opened", error = error.to_string())));
        }
    };
    set_status(TabStatus::Open);
    let mut processor: Processor = Processor::new();
    let mut osc7 = osc7::Osc7Scanner::default();
    let mut log: Option<Box<SessionLog>> = None;
    let mut log_error = None;
    let ended = loop {
        tokio::select! {
            output = reader.read() => {
                let Some(bytes) = output else { break None };
                processor.advance(&mut *lock(&shared.term), &bytes);
                if let Some(cwd) = osc7.feed(&bytes) {
                    *lock(&shared.cwd) = Some(cwd);
                }
                if let Some(file) = &mut log
                    && let Err(error) = file.write(&bytes)
                {
                    log_error = Some(t!("terminal-log-interrupted", error = error.to_string()));
                    log = None;
                }
                ctx.request_repaint();
            }
            command = commands.recv() => match command {
                Some(Command::Write(bytes)) => {
                    if let Err(error) = writer.write(&bytes).await {
                        break Some(error.to_string());
                    }
                }
                Some(Command::Resize(size)) => {
                    if let Err(error) = writer.resize(size).await {
                        break Some(error.to_string());
                    }
                }
                Some(Command::Log(new)) => {
                    if let Some(old) = log.take() {
                        let _ = old.finish();
                    }
                    log = new;
                }
                // The tab was closed or the session ended.
                None => {
                    let _ = writer.close().await;
                    break None;
                }
            }
        }
    };
    if let Some(file) = log {
        let _ = file.finish();
    }
    let reason = match (ended, reader.exit_status()) {
        (Some(error), _) => t!("terminal-connection-lost", error = error),
        (None, Some(code)) => t!("terminal-shell-exited-code", code = code),
        (None, None) => t!("terminal-shell-exited"),
    };
    let reason = match log_error {
        Some(error) => t!("terminal-reason-and-error", reason = reason, error = error),
        None => reason,
    };
    set_status(TabStatus::Closed(reason));
}

/// The terminal column of a session.
pub struct TerminalColumn {
    link: Arc<Link>,
    runtime: Handle,
    session_name: String,
    tabs: Vec<Tab>,
    active: usize,
    next_number: usize,
    settings: Option<TerminalSettings>,
    error: Option<String>,
}

impl TerminalColumn {
    pub fn new(link: Arc<Link>, runtime: Handle, session_name: String) -> Self {
        Self {
            link,
            runtime,
            session_name,
            tabs: Vec::new(),
            active: 0,
            next_number: 1,
            settings: None,
            error: None,
        }
    }

    /// The working directory of the active tab, when its shell reports it.
    pub fn cwd(&self) -> Option<String> {
        self.tabs.get(self.active).and_then(Tab::cwd)
    }

    /// Draws the tab bar and the active terminal.
    pub fn show(
        &mut self,
        ui: &mut egui::Ui,
        settings: &TerminalSettings,
        release_key: egui::Key,
    ) -> Option<Action> {
        if self.settings.as_ref() != Some(settings) {
            for tab in &mut self.tabs {
                tab.apply(settings);
            }
            self.settings = Some(settings.clone());
        }
        let mut new_tab = self.tabs.is_empty() && self.next_number == 1;
        let mut close = None;
        let mut toggle_log = None;
        ui.horizontal(|ui| {
            for (index, tab) in self.tabs.iter().enumerate() {
                let label = match tab.status() {
                    TabStatus::Closed(_) => t!("terminal-tab-closed", title = tab.title()),
                    _ => tab.title(),
                };
                let response = components::tab(ui, label, index == self.active);
                if response.clicked() {
                    self.active = index;
                }
                if response.middle_clicked() {
                    close = Some(index);
                }
                if components::icon_button(ui, Icon::X, t!("terminal-close-tab")).clicked() {
                    close = Some(index);
                }
            }
            if components::icon_button(ui, Icon::Plus, t!("terminal-new-tab")).clicked() {
                new_tab = true;
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if let Some(tab) = self.tabs.get(self.active) {
                    let mut logging = tab.log_path.is_some();
                    let hover = match &tab.log_path {
                        Some(path) => t!("terminal-log-recording", path = path.display().to_string()),
                        None => t!("terminal-log-hint"),
                    };
                    if ui.toggle_value(&mut logging, t!("terminal-log")).on_hover_text(hover).changed() {
                        toggle_log = Some(logging);
                    }
                    if ui
                        .small_button(t!("terminal-search"))
                        .on_hover_text(t!("terminal-search-shortcut"))
                        .clicked()
                    {
                        self.tabs[self.active].view.open_search();
                    }
                }
            });
        });
        if let Some(on) = toggle_log
            && let Some(tab) = self.tabs.get_mut(self.active)
        {
            self.error = tab.set_log(&self.session_name, on).err();
        }
        if let Some(index) = close {
            self.tabs.remove(index);
            self.active = self.active.min(self.tabs.len().saturating_sub(1));
        }
        if let Some(error) = &self.error {
            ui.colored_label(ui.visuals().warn_fg_color, error);
        }

        let font = view::TermFont::new(ui.ctx(), settings.font_size);
        let available = ui.available_rect_before_wrap();
        let (size, pixels) = view::grid_for(
            available.size(),
            &font,
            self.tabs.get(self.active).is_some_and(|tab| tab.view.search_open()),
        );
        if new_tab {
            let tab = Tab::open(
                self.next_number,
                Arc::clone(&self.link),
                &self.runtime,
                ui.ctx(),
                settings,
                size,
                pixels,
            );
            self.next_number += 1;
            self.tabs.push(tab);
            self.active = self.tabs.len() - 1;
            self.tabs[self.active].view.focus_next_frame();
        }
        let Some(tab) = self.tabs.get_mut(self.active) else {
            ui.add_space(style::SPACE_3);
            ui.weak(t!("terminal-no-tabs"));
            return None;
        };
        tab.resize(size, pixels);
        let status = tab.status();
        let (shared, commands) = (Arc::clone(&tab.shared), tab.commands.clone());
        let action = tab.view.show(ui, &shared, &font, release_key, &|bytes| {
            let _ = commands.send(Command::Write(bytes));
        });
        if let Some(path) = sftp_drop(ui, available) {
            let _ = commands.send(Command::Write(format!("{} ", shell_quote(&path.0)).into_bytes()));
        }
        if let TabStatus::Opening | TabStatus::Closed(_) = &status {
            let text = match &status {
                TabStatus::Closed(reason) => reason.clone(),
                _ => t!("terminal-opening"),
            };
            let area = available;
            ui.painter().rect_filled(area, 0.0, style::OVERLAY_SCRIM);
            ui.painter().text(
                area.center(),
                egui::Align2::CENTER_CENTER,
                text,
                style::proportional(style::TEXT_SECTION),
                style::OVERLAY_TEXT,
            );
        }
        action
    }
}

/// A path dragged from the SFTP tree and released over `area`; outlines the
/// area while the path is held over it.
fn sftp_drop(ui: &egui::Ui, area: egui::Rect) -> Option<Arc<RemotePath>> {
    egui::DragAndDrop::payload::<RemotePath>(ui.ctx())?;
    let inside = ui.ctx().pointer_latest_pos().is_some_and(|pos| area.contains(pos));
    if !inside {
        return None;
    }
    if ui.input(|input| input.pointer.any_released()) {
        return egui::DragAndDrop::take_payload::<RemotePath>(ui.ctx());
    }
    ui.painter().rect_stroke(
        area.shrink(2.0),
        4.0,
        egui::Stroke::new(style::STROKE_FOCUS, ui.visuals().selection.stroke.color),
        egui::StrokeKind::Inside,
    );
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn closing_the_tab_ends_the_command_channel_while_the_term_lives() {
        let (commands, mut receiver) = unbounded_channel();
        let proxy = Proxy { commands: commands.downgrade(), title: Arc::default() };
        proxy.send_event(TermEvent::PtyWrite("\x1b[0n".into()));
        assert!(matches!(receiver.try_recv(), Ok(Command::Write(bytes)) if bytes == b"\x1b[0n"));
        drop(commands);
        assert_eq!(receiver.try_recv().err(), Some(tokio::sync::mpsc::error::TryRecvError::Disconnected));
        proxy.send_event(TermEvent::PtyWrite("ignored".into()));
    }
}
