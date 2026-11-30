mod address;
mod catalog;
mod catalog_view;
mod components;
mod connection_form;
mod fonts;
mod form;
mod grab;
mod grid;
mod i18n;
mod icons;
mod keyboard;
mod prefs;
mod settings_view;
mod sftp;
mod style;
mod target;
mod terminal;
mod theme;
mod vault;
mod vnc_view;

use std::path::{Path, PathBuf};
use std::sync::{Arc, mpsc};
use std::time::Duration;

use eframe::egui;
use shellview_rfb::{Config, Event, ReconnectPolicy, Session, TlsConfig, Transport};
use shellview_ssh::{HostKeyPrompt, Link, UnknownHostKey};
use tokio::net::TcpStream;
use tokio::runtime::Runtime;
use tokio::sync::oneshot;
use tokio::task::JoinHandle;

use crate::catalog::{Catalog, Connection, Services};
use crate::catalog_view::{CatalogAction, CatalogView};
use crate::connection_form::{ConnectionForm, FormResult};
use crate::fonts::MonoFont;
use crate::form::ConnectForm;
use crate::grab::KeyboardGrab;
use crate::grid::{GridAction, GridView};
use crate::i18n::t;
use crate::icons::Icon;
use crate::prefs::{Language, Preferences};
use crate::settings_view::SettingsView;
use crate::sftp::SftpColumn;
use crate::target::{Secrets, Target};
use crate::terminal::{TerminalColumn, TerminalSettings};
use crate::vault::{Change, Secret};
use crate::vnc_view::{VncView, send_ctrl_alt_del};

const CONNECT_TIMEOUT: Duration = Duration::from_secs(10);
/// The VNC server as the SSH server reaches it.
const TUNNEL_HOST: &str = "localhost";
/// Leaves room for a new SSH login within one RFB reconnect attempt (2 s).
const TUNNEL_OPEN_TIMEOUT: Duration = Duration::from_secs(1);
const CATALOG_FILE: &str = "catalog.toml";
const PREFERENCES_FILE: &str = "preferences.toml";
const EXPORT_FILE: &str = "shellview-catalogo.toml";

fn main() -> eframe::Result {
    let runtime = Runtime::new().expect("failed to start the Tokio runtime");
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("shellview")
            .with_inner_size([1280.0, 860.0])
            .with_min_inner_size([style::WINDOW_MIN_WIDTH, 480.0]),
        ..Default::default()
    };
    // Argument errors and the usage text come before the window, in the
    // language of the preferences.
    if let Some(dir) = config_dir() {
        i18n::set_locale(i18n::Locale::of(Preferences::load(&dir.join(PREFERENCES_FILE)).0.language));
    }
    let args: Vec<String> = std::env::args().skip(1).collect();
    let quick = if args.is_empty() {
        None
    } else {
        match ConnectForm::from_args(args) {
            Ok(parsed) => Some(parsed),
            Err(message) => {
                eprintln!("{message}\n{}", form::usage());
                std::process::exit(2);
            }
        }
    };
    eframe::run_native(
        "ShellView",
        options,
        Box::new(|cc| {
            let mut app = ShellView::new(runtime, config_dir());
            style::apply(&cc.egui_ctx);
            app.sync_theme(&cc.egui_ctx);
            // The terminal family must exist before the first frame; the
            // chosen font replaces it once the installed fonts are read.
            let _ = fonts::install(&cc.egui_ctx, None);
            app.read_fonts(&cc.egui_ctx);
            if let Some((form, connect_now)) = quick {
                app.quick = Some(form);
                if connect_now {
                    app.start_quick_connect(&cc.egui_ctx);
                }
            }
            Ok(Box::new(app))
        }),
    )
}

/// `$XDG_CONFIG_HOME/shellview` on Linux, `%APPDATA%\shellview` on Windows,
/// the same folder as the `known_hosts`.
fn config_dir() -> Option<PathBuf> {
    directories::BaseDirs::new().map(|dirs| dirs.config_dir().join("shellview"))
}

/// A target ready to open, or a catalog connection whose secrets are read
/// from the vault first.
enum PendingTarget {
    Ready(Box<Target>),
    FromVault(Box<Connection>),
}

/// The SSH connection of a session, kept for the terminal and SFTP.
struct SshLink {
    link: Arc<Link>,
    label: String,
}

struct OpenSession {
    name: String,
    services: Services,
    vnc: Option<(Session, Box<VncView>)>,
    ssh: Option<SshLink>,
    terminal: Option<TerminalColumn>,
    sftp: Option<SftpColumn>,
    columns: Columns,
}

/// Which session columns are minimized.
#[derive(Default)]
struct Columns {
    sftp: bool,
    vnc: bool,
    ssh: bool,
}

enum Message {
    Connected(Box<OpenSession>),
    Failed(String),
    HostKey(UnknownHostKey, oneshot::Sender<bool>),
    Session(Event),
    /// A vault operation in the background ended.
    Vault(Result<(), String>),
    Fonts(Vec<MonoFont>),
}

enum State {
    Idle,
    Connecting { name: String, task: JoinHandle<()> },
    Connected(Box<OpenSession>),
}

enum Screen {
    Catalog,
    Settings(SettingsView),
    Grid(GridView),
}

/// The line under the catalog: a failure, or the result of an export or
/// import.
#[derive(Clone)]
struct Status {
    text: String,
    error: bool,
}

impl Status {
    fn error(text: impl Into<String>) -> Self {
        Self { text: text.into(), error: true }
    }

    fn info(text: impl Into<String>) -> Self {
        Self { text: text.into(), error: false }
    }
}

/// Import or export of the catalog, with the file path being typed.
enum FileDialog {
    Import(String),
    Export(String),
}

struct ShellView {
    runtime: Runtime,
    state: State,
    screen: Screen,
    config_dir: Option<PathBuf>,
    catalog: Catalog,
    prefs: Preferences,
    saved_prefs: Preferences,
    catalog_view: CatalogView,
    editor: Option<ConnectionForm>,
    /// Open while the quick connection dialog is shown.
    quick: Option<ConnectForm>,
    confirm_delete: Option<String>,
    file_dialog: Option<FileDialog>,
    /// A host key waiting for the user; the SSH handshake waits on the reply.
    host_key_question: Option<(UnknownHostKey, oneshot::Sender<bool>)>,
    status: Option<Status>,
    tx: mpsc::Sender<Message>,
    rx: mpsc::Receiver<Message>,
    /// Created on the first frame, when the window handle exists.
    grab: Option<KeyboardGrab>,
    /// Installed monospace fonts, once read in the background.
    fonts: Option<Vec<MonoFont>>,
    /// The terminal font family installed in egui.
    installed_font: Option<String>,
    /// The settings window over an open session.
    session_settings: Option<SettingsView>,
    /// The language the text is formatted in.
    language: Language,
    /// The app and terminal themes in use, to apply a change once.
    themes: Option<(Option<theme::AppTheme>, theme::TerminalTheme)>,
}

impl ShellView {
    fn new(runtime: Runtime, config_dir: Option<PathBuf>) -> Self {
        let (tx, rx) = mpsc::channel();
        let mut problems = Vec::new();
        let (prefs, catalog) = match &config_dir {
            Some(dir) => {
                let (prefs, error) = Preferences::load(&dir.join(PREFERENCES_FILE));
                problems.extend(error);
                let catalog = Catalog::load(&dir.join(CATALOG_FILE)).unwrap_or_else(|error| {
                    problems.push(error);
                    Catalog::default()
                });
                (prefs, catalog)
            }
            None => (Preferences::default(), Catalog::default()),
        };
        i18n::set_locale(i18n::Locale::of(prefs.language));
        if config_dir.is_none() {
            problems.push(t!("app-no-config-dir"));
        }
        Self {
            runtime,
            state: State::Idle,
            screen: Screen::Catalog,
            config_dir,
            catalog,
            saved_prefs: prefs.clone(),
            language: prefs.language,
            themes: None,
            session_settings: None,
            prefs,
            catalog_view: CatalogView::default(),
            editor: None,
            quick: None,
            confirm_delete: None,
            file_dialog: None,
            host_key_question: None,
            status: (!problems.is_empty()).then(|| Status::error(problems.join("; "))),
            tx,
            rx,
            grab: None,
            fonts: None,
            installed_font: None,
        }
    }

    fn read_fonts(&self, ctx: &egui::Context) {
        let tx = self.tx.clone();
        let ctx = ctx.clone();
        self.runtime.spawn_blocking(move || {
            let _ = tx.send(Message::Fonts(fonts::system_monospace()));
            ctx.request_repaint();
        });
    }

    /// Installs the terminal font of the preferences when it changed and
    /// the installed fonts are known.
    fn sync_terminal_font(&mut self, ctx: &egui::Context) {
        let Some(fonts) = &self.fonts else { return };
        if self.installed_font == self.prefs.terminal_font {
            return;
        }
        self.installed_font = self.prefs.terminal_font.clone();
        let chosen =
            self.prefs.terminal_font.as_ref().map(|family| fonts.iter().find(|font| &font.family == family));
        let result = match chosen {
            Some(None) => {
                Err(t!("app-font-missing", font = self.prefs.terminal_font.as_deref().unwrap_or_default()))
            }
            Some(Some(font)) => fonts::install(ctx, Some(font)),
            None => fonts::install(ctx, None),
        };
        if let Err(error) = result {
            let _ = fonts::install(ctx, None);
            self.status = Some(Status::error(error));
        }
    }

    /// A language picked in the settings applies from the next frame on.
    fn sync_language(&mut self) {
        if self.language != self.prefs.language {
            self.language = self.prefs.language;
            i18n::set_locale(i18n::Locale::of(self.language));
        }
    }

    /// A theme picked or edited in the settings applies from the next
    /// frame on.
    fn sync_theme(&mut self, ctx: &egui::Context) {
        let wanted = (self.prefs.app_theme(), self.prefs.terminal_theme());
        if self.themes.as_ref() == Some(&wanted) {
            return;
        }
        match &wanted.0 {
            Some(chosen) => {
                ctx.set_visuals_of(chosen.egui_theme(), chosen.visuals());
                ctx.set_theme(chosen.egui_theme());
                theme::set_current(ctx, chosen.clone(), chosen.clone());
            }
            None => {
                let builtin = theme::AppTheme::builtin();
                let pick = |name: &str| builtin.iter().find(|theme| theme.name == name).cloned().unwrap();
                let (light, dark) = (pick(theme::LIGHT), pick(theme::DARK));
                ctx.set_visuals_of(light.egui_theme(), light.visuals());
                ctx.set_visuals_of(dark.egui_theme(), dark.visuals());
                ctx.set_theme(egui::ThemePreference::System);
                theme::set_current(ctx, light, dark);
            }
        }
        terminal::palette::set_current(wanted.1.colors());
        ctx.request_repaint();
        self.themes = Some(wanted);
    }

    fn save_catalog(&mut self) {
        let Some(dir) = &self.config_dir else { return };
        if let Err(error) = self.catalog.save(&dir.join(CATALOG_FILE)) {
            self.status = Some(Status::error(t!("app-catalog-not-saved", error = error)));
        }
    }

    fn save_prefs_if_changed(&mut self) {
        if self.prefs == self.saved_prefs {
            return;
        }
        self.saved_prefs = self.prefs.clone();
        if let Some(dir) = &self.config_dir
            && let Err(error) = self.prefs.save(&dir.join(PREFERENCES_FILE))
        {
            self.status = Some(Status::error(t!("app-settings-not-saved", error = error)));
        }
    }

    /// Runs a vault operation off the UI thread; failures reach the status
    /// line.
    fn vault_task(&self, ctx: &egui::Context, work: impl FnOnce() -> Result<(), String> + Send + 'static) {
        let tx = self.tx.clone();
        let ctx = ctx.clone();
        self.runtime.spawn_blocking(move || {
            let _ = tx.send(Message::Vault(work()));
            ctx.request_repaint();
        });
    }

    fn start_quick_connect(&mut self, ctx: &egui::Context) {
        let Some(form) = &self.quick else { return };
        match form.target() {
            Ok(mut target) => {
                target.apply(&self.prefs);
                self.start_connect(ctx, target.name.clone(), PendingTarget::Ready(Box::new(target)));
            }
            Err(message) => self.status = Some(Status::error(message)),
        }
    }

    fn open_connection(&mut self, ctx: &egui::Context, id: &str) {
        let Some(connection) = self.catalog.get(id).cloned() else { return };
        let name = connection.name.clone();
        self.start_connect(ctx, name, PendingTarget::FromVault(Box::new(connection)));
    }

    /// `target` is ready (quick connection) or read from the vault in the
    /// background first (catalog).
    fn start_connect(&mut self, ctx: &egui::Context, name: String, target: PendingTarget) {
        let tx = self.tx.clone();
        let ctx = ctx.clone();
        let prompt = self.host_key_prompt(&ctx);
        let options = VncOptions {
            jpeg_quality: self.prefs.jpeg_quality,
            compress_level: self.prefs.compress_level,
            reconnect: self.prefs.auto_reconnect,
            update_interval: None,
        };
        let release_key = self.prefs.release_key();
        let prefs = self.prefs.clone();
        self.status = None;
        let task = self.runtime.spawn(async move {
            let loaded = match target {
                PendingTarget::Ready(target) => Ok((*target, None)),
                // The vault error is kept for the failure message: a missing
                // password then explains a refused login.
                PendingTarget::FromVault(connection) => tokio::task::spawn_blocking(move || {
                    let (secrets, vault_error) = Secrets::load(&connection.id);
                    Target::from_connection(&connection, &prefs, secrets).map(|target| (target, vault_error))
                })
                .await
                .unwrap_or_else(|error| Err(error.to_string())),
            };
            let message = match loaded {
                Ok((target, vault_error)) => {
                    match open_session(target, prompt, options, release_key, &tx, &ctx).await {
                        Ok(session) => Message::Connected(Box::new(session)),
                        Err(error) => Message::Failed(match vault_error {
                            Some(vault) => format!("{error} ({vault})"),
                            None => error,
                        }),
                    }
                }
                Err(error) => Message::Failed(error),
            };
            let _ = tx.send(message);
            ctx.request_repaint();
        });
        self.state = State::Connecting { name, task };
    }

    /// Hands the question to the UI thread and waits for the answer; closing
    /// the dialog any other way refuses the key.
    fn host_key_prompt(&self, ctx: &egui::Context) -> HostKeyPrompt {
        let tx = self.tx.clone();
        let ctx = ctx.clone();
        Arc::new(move |question| {
            let (reply, answer) = oneshot::channel();
            let _ = tx.send(Message::HostKey(question, reply));
            ctx.request_repaint();
            Box::pin(async move { answer.await.unwrap_or(false) })
        })
    }

    fn handle_messages(&mut self, ctx: &egui::Context) {
        while let Ok(message) = self.rx.try_recv() {
            match message {
                Message::Connected(session) => {
                    if !matches!(self.state, State::Connecting { .. }) {
                        continue;
                    }
                    ctx.send_viewport_cmd(egui::ViewportCommand::Title(format!(
                        "{} - ShellView",
                        session.name
                    )));
                    self.quick = None;
                    self.state = State::Connected(session);
                }
                Message::HostKey(question, reply) => self.host_key_question = Some((question, reply)),
                Message::Failed(reason) => {
                    if matches!(self.state, State::Connecting { .. }) {
                        self.state = State::Idle;
                        self.status = Some(Status::error(reason));
                    }
                }
                Message::Vault(result) => {
                    if let Err(error) = result {
                        self.status = Some(Status::error(error));
                    }
                }
                Message::Session(event) => self.session_event(ctx, event),
                Message::Fonts(fonts) => self.fonts = Some(fonts),
            }
        }
    }

    fn session_event(&mut self, ctx: &egui::Context, event: Event) {
        let State::Connected(session) = &mut self.state else { return };
        let Some((_, view)) = &mut session.vnc else { return };
        match event {
            Event::CutText(text) => view.remote_clipboard(ctx, text),
            Event::CursorChanged => view.cursor_changed(),
            Event::Reconnecting { attempt, error } => {
                view.status = Some(t!("app-reconnecting", error = error.to_string(), attempt = attempt));
            }
            Event::GaveUp { failures, error } => {
                view.status = Some(t!("app-gave-up", error = error.to_string(), failures = failures));
                view.gave_up = true;
            }
            Event::Reconnected => {
                view.status = None;
                view.gave_up = false;
            }
            Event::Disconnected(error) => {
                self.status = Some(Status::error(match error {
                    Some(error) => t!("app-disconnected", error = error.to_string()),
                    None => t!("app-disconnected-by-server"),
                }));
                self.close_session(ctx);
            }
            Event::FramebufferUpdated | Event::Bell => {}
        }
    }

    fn close_session(&mut self, ctx: &egui::Context) {
        if let Some(grab) = &mut self.grab {
            grab.set_active(false);
        }
        // Dropping the session closes the input channel, which ends the
        // writer task and with it the TCP connection or the tunnel; the SSH
        // connection closes with the last reference to its link.
        self.state = State::Idle;
        self.session_settings = None;
        ctx.send_viewport_cmd(egui::ViewportCommand::Title("ShellView".into()));
    }

    fn catalog_action(&mut self, ctx: &egui::Context, action: CatalogAction) {
        match action {
            CatalogAction::Open(id) => self.open_connection(ctx, &id),
            CatalogAction::New => {
                let connection = Connection { folder: self.catalog_view.folder.clone(), ..Connection::new() };
                self.editor = Some(ConnectionForm::new(connection, true));
            }
            CatalogAction::Edit(id) => {
                if let Some(connection) = self.catalog.get(&id) {
                    self.editor = Some(ConnectionForm::new(connection.clone(), false));
                }
            }
            CatalogAction::Duplicate(id) => {
                let Some(original) = self.catalog.get(&id) else { return };
                let copy = Connection {
                    id: catalog::new_id(),
                    name: t!("app-copy-of", name = original.name.as_str()),
                    ..original.clone()
                };
                let new_id = copy.id.clone();
                self.catalog.upsert(copy);
                self.catalog_view.selected = Some(new_id.clone());
                self.save_catalog();
                self.vault_task(ctx, move || vault::copy_all(&id, &new_id));
            }
            CatalogAction::Delete(id) => self.confirm_delete = Some(id),
            CatalogAction::Move(id, folder) => {
                if let Some(connection) = self.catalog.get(&id) {
                    let moved = Connection { folder, ..connection.clone() };
                    self.catalog.upsert(moved);
                    self.save_catalog();
                }
            }
            CatalogAction::NewFolder(folder) => {
                self.catalog.folders.push(folder.clone());
                self.catalog.normalize();
                self.catalog_view.folder = catalog::clean_folder(&folder);
                self.save_catalog();
            }
            CatalogAction::DeleteFolder(folder) => {
                if self.catalog.remove_folder(&folder) {
                    if catalog::is_within(&self.catalog_view.folder, &folder) {
                        self.catalog_view.folder.clear();
                    }
                    self.save_catalog();
                }
            }
            CatalogAction::QuickConnect => self.quick = Some(ConnectForm::default()),
            CatalogAction::Import => self.file_dialog = Some(FileDialog::Import(default_export_path())),
            CatalogAction::Export => self.file_dialog = Some(FileDialog::Export(default_export_path())),
            CatalogAction::Settings => self.screen = Screen::Settings(SettingsView::new(&self.prefs)),
            CatalogAction::Grid => {
                let connections = self
                    .catalog
                    .filtered(&self.catalog_view.folder, &self.catalog_view.query)
                    .into_iter()
                    .cloned()
                    .collect();
                let prompt = self.host_key_prompt(ctx);
                let runtime = self.runtime.handle().clone();
                self.screen = Screen::Grid(GridView::new(ctx, runtime, connections, &self.prefs, prompt));
            }
        }
    }

    fn dialogs_ui(&mut self, ctx: &egui::Context) {
        if let Some(editor) = &mut self.editor {
            match editor.show(ctx, &self.catalog.folders) {
                FormResult::Open => {}
                FormResult::Cancel => self.editor = None,
                FormResult::Save(connection, changes) => {
                    self.editor = None;
                    self.save_connection(ctx, *connection, changes);
                }
            }
        }
        if let Some(id) = self.confirm_delete.clone() {
            let name = self.catalog.get(&id).map(|connection| connection.name.clone()).unwrap_or_default();
            let mut answer = None;
            let modal = components::modal(ctx, egui::Id::unique("confirm-delete")).show(ctx, |ui| {
                ui.heading(t!("app-delete-title"));
                ui.label(t!("app-delete-question", name = name.as_str()));
                ui.add_space(style::SPACE_2);
                ui.horizontal(|ui| {
                    if ui.add(components::button(t!("app-delete"))).clicked() {
                        answer = Some(true);
                    }
                    if ui.add(components::button(t!("app-cancel"))).clicked() {
                        answer = Some(false);
                    }
                });
            });
            if modal.should_close() && answer.is_none() {
                answer = Some(false);
            }
            if let Some(delete) = answer {
                self.confirm_delete = None;
                if delete {
                    self.catalog.remove(&id);
                    self.save_catalog();
                    self.vault_task(ctx, move || vault::delete_all(&id));
                }
            }
        }
        self.file_dialog_ui(ctx);
        self.quick_ui(ctx);
    }

    fn save_connection(
        &mut self,
        ctx: &egui::Context,
        connection: Connection,
        changes: Vec<(Secret, Change)>,
    ) {
        let id = connection.id.clone();
        self.catalog.upsert(connection);
        self.catalog_view.selected = Some(id.clone());
        self.save_catalog();
        if changes.iter().any(|(_, change)| *change != Change::Keep) {
            self.vault_task(ctx, move || {
                changes.iter().try_for_each(|(secret, change)| vault::apply(&id, *secret, change))
            });
        }
    }

    fn file_dialog_ui(&mut self, ctx: &egui::Context) {
        let Some(dialog) = &mut self.file_dialog else { return };
        let (title, action, path) = match dialog {
            FileDialog::Import(path) => (t!("app-import-title"), t!("app-import"), path),
            FileDialog::Export(path) => (t!("app-export-title"), t!("app-export"), path),
        };
        let mut done = None;
        let modal = components::modal(ctx, egui::Id::unique("catalog-file")).show(ctx, |ui| {
            ui.set_width(style::DIALOG_M);
            ui.heading(title);
            ui.label(t!("app-catalog-file-hint"));
            let field =
                components::field(ui, egui::TextEdit::singleline(path).desired_width(f32::INFINITY), None);
            if ui.memory(|memory| memory.focused().is_none()) {
                field.request_focus();
            }
            let enter = field.lost_focus() && ui.input(|input| input.key_pressed(egui::Key::Enter));
            ui.add_space(style::SPACE_2);
            ui.horizontal(|ui| {
                if ui.add(components::primary(action)).clicked() || enter {
                    done = Some(true);
                }
                if ui.add(components::button(t!("app-cancel"))).clicked() {
                    done = Some(false);
                }
            });
        });
        if modal.should_close() && done.is_none() {
            done = Some(false);
        }
        let Some(confirmed) = done else { return };
        let dialog = self.file_dialog.take().expect("dialog is open");
        if !confirmed {
            return;
        }
        self.status = Some(match dialog {
            FileDialog::Export(path) => match self.catalog.save(Path::new(path.trim())) {
                Ok(()) => Status::info(t!(
                    "app-exported",
                    count = self.catalog.connections.len(),
                    path = path.trim()
                )),
                Err(error) => Status::error(t!("app-export-failed", error = error)),
            },
            FileDialog::Import(path) => match std::fs::read_to_string(path.trim())
                .map_err(|error| error.to_string())
                .and_then(|text| Catalog::from_toml(&text))
            {
                Ok(imported) => {
                    let count = self.catalog.import(imported);
                    self.save_catalog();
                    Status::info(t!("app-imported", count = count, path = path.trim()))
                }
                Err(error) => Status::error(t!("app-import-failed", path = path.trim(), error = error)),
            },
        });
    }

    fn quick_ui(&mut self, ctx: &egui::Context) {
        let Some(form) = &mut self.quick else { return };
        let connecting = matches!(self.state, State::Connecting { .. });
        let mut connect = false;
        let mut close = false;
        let modal = components::modal(ctx, egui::Id::unique("quick-connect")).show(ctx, |ui| {
            ui.heading(t!("app-quick-connect"));
            ui.weak(t!("app-quick-connect-hint"));
            ui.add_space(style::SPACE_2);
            connect = form.ui(ui);
            ui.add_space(style::SPACE_2);
            ui.horizontal(|ui| {
                connect |= ui.add_enabled(!connecting, components::primary(t!("app-connect"))).clicked();
                close = ui.add(components::button(t!("app-close"))).clicked();
            });
        });
        if close || (modal.should_close() && !connecting) {
            self.quick = None;
        } else if connect && !connecting {
            self.start_quick_connect(ctx);
        }
    }

    fn connecting_ui(&mut self, ctx: &egui::Context) {
        let State::Connecting { name, task } = &self.state else { return };
        if self.host_key_question.is_some() {
            return;
        }
        let mut cancel = false;
        components::modal(ctx, egui::Id::unique("connecting")).show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.spinner();
                ui.label(t!("app-connecting", name = name.as_str()));
            });
            ui.add_space(style::SPACE_2);
            cancel = ui.add(components::button(t!("app-cancel"))).clicked();
        });
        if cancel {
            task.abort();
            self.state = State::Idle;
        }
    }

    fn host_key_ui(&mut self, ctx: &egui::Context) {
        let Some((question, _)) = &self.host_key_question else {
            return;
        };
        let mut trust = None;
        let modal = components::modal(ctx, egui::Id::unique("host-key")).show(ctx, |ui| {
            ui.heading(t!("app-host-key-title"));
            ui.label(t!(
                "app-host-key-first",
                host = question.host.as_str(),
                port = question.port,
                algorithm = question.algorithm.as_str()
            ));
            ui.monospace(&question.fingerprint);
            ui.label(t!("app-host-key-check"));
            ui.add_space(style::SPACE_2);
            ui.horizontal(|ui| {
                if ui.add(components::button(t!("app-host-key-trust"))).clicked() {
                    trust = Some(true);
                }
                if ui.add(components::button(t!("app-cancel"))).clicked() {
                    trust = Some(false);
                }
            });
        });
        if modal.should_close() && trust.is_none() {
            trust = Some(false);
        }
        if let Some(trust) = trust
            && let Some((_, reply)) = self.host_key_question.take()
        {
            let _ = reply.send(trust);
        }
    }

    fn home_ui(&mut self, ui: &mut egui::Ui) {
        let ctx = ui.ctx().clone();
        if let Screen::Settings(settings) = &mut self.screen {
            if settings.show(ui, &mut self.prefs, self.fonts.as_deref()) {
                self.screen = Screen::Catalog;
            }
            self.save_prefs_if_changed();
            return;
        }
        if let Screen::Grid(grid) = &mut self.screen {
            let action = grid.show(ui, &mut self.prefs);
            self.save_prefs_if_changed();
            match action {
                // Leaving the grid drops its sessions.
                Some(GridAction::Back) => self.screen = Screen::Catalog,
                Some(GridAction::Open(id)) => {
                    self.screen = Screen::Catalog;
                    self.open_connection(&ctx, &id);
                }
                None => return,
            }
        }
        if let Some(status) = self.status.clone() {
            egui::Panel::bottom("status").show(ui, |ui| {
                ui.horizontal(|ui| {
                    let color =
                        if status.error { ui.visuals().warn_fg_color } else { ui.visuals().text_color() };
                    ui.colored_label(color, status.text);
                    if components::icon_button(ui, Icon::X, t!("app-close")).clicked() {
                        self.status = None;
                    }
                });
            });
        }
        let dialog_open = self.editor.is_some()
            || self.quick.is_some()
            || self.confirm_delete.is_some()
            || self.file_dialog.is_some()
            || !matches!(self.state, State::Idle);
        if let Some(action) = self.catalog_view.show(ui, &self.catalog, !dialog_open) {
            self.catalog_action(&ctx, action);
        }
        self.dialogs_ui(&ctx);
        self.connecting_ui(&ctx);
    }
}

impl eframe::App for ShellView {
    fn ui(&mut self, ui: &mut egui::Ui, frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        self.handle_messages(&ctx);
        self.sync_language();
        self.sync_theme(&ctx);
        self.sync_terminal_font(&ctx);
        self.host_key_ui(&ctx);
        let grab = self.grab.get_or_insert_with(|| KeyboardGrab::new(frame, &ctx));

        let State::Connected(session) = &mut self.state else {
            self.home_ui(ui);
            return;
        };
        let terminal = self.prefs.terminal();
        let (disconnect, open_settings, action) =
            session_ui(ui, session, grab, self.prefs.release_key(), &terminal);
        if open_settings && self.session_settings.is_none() {
            // The settings take the keyboard the remote screen holds.
            grab.set_active(false);
            self.session_settings = Some(SettingsView::new(&self.prefs));
        }
        if let Some(settings) = &mut self.session_settings
            && !settings.show_window(&ctx, &mut self.prefs, self.fonts.as_deref())
        {
            self.session_settings = None;
        }
        self.save_prefs_if_changed();
        if let Some(terminal::Action::QuickConnect(target)) = action {
            self.status = quick_connect_window(&target).err().map(Status::error);
        }
        if disconnect {
            self.close_session(&ctx);
        }
    }
}

fn default_export_path() -> String {
    let dir = directories::UserDirs::new()
        .map(|dirs| dirs.home_dir().to_path_buf())
        .unwrap_or_else(|| PathBuf::from("."));
    dir.join(EXPORT_FILE).display().to_string()
}

/// Opens a host clicked in the terminal as a quick connection in a new
/// ShellView window, leaving this session as it is.
fn quick_connect_window(target: &terminal::links::Target) -> Result<(), String> {
    let terminal::links::Target::Host { user, host, port } = target else { return Ok(()) };
    let mut command = std::process::Command::new(std::env::current_exe().map_err(|error| error.to_string())?);
    if let Some(user) = user {
        command.args(["--ssh", user]);
    }
    let address = match port {
        Some(port) => format!("{host}::{port}"),
        None => host.clone(),
    };
    command.arg(address);
    command.spawn().map(drop).map_err(|error| t!("app-new-window-failed", error = error.to_string()))
}

/// Draws the session; returns whether the user disconnects or opens the
/// settings, and what the terminal asks of the app.
fn session_ui(
    ui: &mut egui::Ui,
    session: &mut OpenSession,
    grab: &mut KeyboardGrab,
    release_key: egui::Key,
    terminal: &TerminalSettings,
) -> (bool, bool, Option<terminal::Action>) {
    let mut disconnect = false;
    let mut open_settings = false;
    let mut action = None;
    egui::Panel::top("toolbar").show(ui, |ui| {
        ui.horizontal(|ui| {
            ui.strong(&session.name);
            if let Some((vnc, view)) = &mut session.vnc {
                if ui.add(components::button("1:1").on(view.actual_size)).clicked() {
                    view.actual_size = !view.actual_size;
                }
                monitor_picker(ui, view);
                if ui.add(components::button("Ctrl+Alt+Del")).clicked() {
                    send_ctrl_alt_del(vnc);
                }
                ui.separator();
                let capture = if grab.available() { t!("app-grab-full") } else { t!("app-grab-none") };
                ui.label(format!("{}  ·  {}", vnc.name, vnc.security));
                ui.weak(t!("app-grab-release", capture = capture, key = release_key.name()));
            }
            if let Some(ssh) = &session.ssh {
                ui.separator();
                ui.label(&ssh.label);
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.add(components::button(t!("app-disconnect"))).clicked() {
                    disconnect = true;
                }
                open_settings = ui.add(components::button(t!("app-settings"))).clicked();
            });
        });
    });

    if let Some(sftp) = &mut session.sftp {
        sftp.poll();
        sftp.follow(session.terminal.as_ref().and_then(TerminalColumn::cwd));
    }
    let services = session.services;
    let columns = &mut session.columns;
    // The first open column of VNC, SSH and SFTP fills the middle; the
    // others sit beside it in their fixed order.
    let main = [
        (services.vnc && !columns.vnc, 1),
        (services.ssh && !columns.ssh, 2),
        (services.sftp && !columns.sftp, 0),
    ]
    .into_iter()
    .find_map(|(open, position)| open.then_some(position));
    let present = [services.sftp, services.vnc, services.ssh];
    let mut minimized = [&mut columns.sftp, &mut columns.vnc, &mut columns.ssh];
    // Panels added first sit outermost: left ones from the left edge in,
    // right ones from the right edge in.
    // With every column minimized, SSH keeps to the right.
    let split = main.unwrap_or(2);
    let beside = |position: usize| present[position] && Some(position) != main;
    let left: Vec<usize> = (0..split).filter(|&position| beside(position)).collect();
    let right: Vec<usize> = (split..3).rev().filter(|&position| beside(position)).collect();
    if main != Some(1) {
        // The screen is not drawn, so it cannot release the grab itself.
        grab.set_active(false);
    }
    for (side_left, positions) in [(true, left), (false, right)] {
        for position in positions {
            let title = COLUMN_TITLES[position];
            let is_minimized = *minimized[position];
            let id = format!("column-{title}-{is_minimized}");
            let panel = if side_left { egui::Panel::left(id) } else { egui::Panel::right(id) };
            let panel = if is_minimized {
                panel.exact_size(style::COLUMN_MINIMIZED).resizable(false)
            } else {
                panel.resizable(true).default_size(if position == 2 {
                    style::COLUMN_TERMINAL
                } else {
                    style::COLUMN_SIDE
                })
            };
            panel.show(ui, |ui| {
                if is_minimized {
                    minimized_strip(ui, title, minimized[position]);
                } else {
                    column_header(ui, title, minimized[position]);
                    column_body(
                        ui,
                        position,
                        &mut session.terminal,
                        &mut session.sftp,
                        terminal,
                        release_key,
                        &mut action,
                    );
                }
            });
        }
    }
    egui::CentralPanel::default().frame(egui::Frame::NONE).show(ui, |ui| match main {
        Some(1) => {
            if let Some((vnc, view)) = &mut session.vnc {
                egui::Frame::NONE
                    .fill(ui.visuals().panel_fill)
                    .inner_margin(style::COLUMN_HEADER_MARGIN)
                    .show(ui, |ui| {
                        column_header(ui, COLUMN_TITLES[1], minimized[1]);
                    });
                view.show(ui, vnc, grab);
            }
        }
        Some(position) => {
            egui::Frame::central_panel(ui.style()).show(ui, |ui| {
                column_header(ui, COLUMN_TITLES[position], minimized[position]);
                column_body(
                    ui,
                    position,
                    &mut session.terminal,
                    &mut session.sftp,
                    terminal,
                    release_key,
                    &mut action,
                );
            });
        }
        None => {
            ui.centered_and_justified(|ui| ui.weak(t!("app-all-minimized")));
        }
    });
    (disconnect, open_settings, action)
}

/// Shows one remote monitor or all of them, when the server has several.
fn monitor_picker(ui: &mut egui::Ui, view: &mut VncView) {
    let screens = view.screens().to_vec();
    if screens.is_empty() {
        return;
    }
    let label = |index: usize, screen: &shellview_rfb::Screen| {
        t!("app-monitor", number = index + 1, width = screen.rect.width, height = screen.rect.height)
    };
    let selected = match screens.iter().position(|screen| Some(screen.id) == view.monitor) {
        Some(index) => label(index, &screens[index]),
        None => t!("app-all-monitors", count = screens.len()),
    };
    egui::ComboBox::from_id_salt("monitor").selected_text(selected).show_ui(ui, |ui| {
        ui.selectable_value(&mut view.monitor, None, t!("app-all"));
        for (index, screen) in screens.iter().enumerate() {
            ui.selectable_value(&mut view.monitor, Some(screen.id), label(index, screen));
        }
    });
}

const COLUMN_TITLES: [&str; 3] = ["SFTP", "VNC", "SSH"];

fn column_header(ui: &mut egui::Ui, title: &str, minimized: &mut bool) {
    ui.horizontal(|ui| {
        ui.strong(title);
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if components::icon_button(ui, Icon::Minus, t!("app-minimize-column")).clicked() {
                *minimized = true;
            }
        });
    });
}

fn minimized_strip(ui: &mut egui::Ui, title: &str, minimized: &mut bool) {
    ui.vertical_centered(|ui| {
        if components::icon_button(ui, Icon::Plus, t!("app-show-column", column = title)).clicked() {
            *minimized = false;
        }
        ui.add_space(style::SPACE_2);
        for letter in title.chars() {
            ui.weak(letter.to_string());
        }
    });
}

/// The SFTP or SSH column below its header.
fn column_body(
    ui: &mut egui::Ui,
    position: usize,
    terminal: &mut Option<TerminalColumn>,
    sftp: &mut Option<SftpColumn>,
    settings: &TerminalSettings,
    release_key: egui::Key,
    action: &mut Option<terminal::Action>,
) {
    match (position, terminal, sftp) {
        (2, Some(terminal), _) => *action = terminal.show(ui, settings, release_key).or(action.take()),
        (0, _, Some(sftp)) => sftp.show(ui),
        _ => {
            ui.add_space(style::SPACE_3);
            ui.weak(t!("app-no-ssh-login"));
        }
    }
}

#[derive(Clone, Copy)]
struct VncOptions {
    jpeg_quality: Option<u8>,
    compress_level: Option<u8>,
    reconnect: bool,
    /// Shortest time between update requests; `None` for a full session.
    update_interval: Option<Duration>,
}

/// Opens the SSH connection when the session has a login, then VNC when it
/// is one of the services. A session without VNC only checks the login.
async fn open_session(
    target: Target,
    prompt: HostKeyPrompt,
    options: VncOptions,
    release_key: egui::Key,
    tx: &mpsc::Sender<Message>,
    ctx: &egui::Context,
) -> Result<OpenSession, String> {
    let ssh = target.ssh.as_ref().map(|config| SshLink {
        link: Arc::new(Link::new(config.clone(), prompt)),
        label: format!("SSH {}@{}", config.user, config.host),
    });
    if let Some(ssh) = &ssh {
        // Outside the VNC timeout: it may wait for the user to accept the
        // host key.
        ssh.link.connection().await.map_err(|error| format!("SSH {}: {error}", target.host))?;
    }
    let vnc = if target.services.vnc {
        let events_tx = tx.clone();
        let repaint = ctx.clone();
        let on_event = move |event| {
            let _ = events_tx.send(Message::Session(event));
            repaint.request_repaint();
        };
        let link = ssh.as_ref().filter(|_| target.tunnel).map(|ssh| Arc::clone(&ssh.link));
        let session = open_vnc(&target, link, options, on_event).await?;
        Some((session, Box::new(VncView::new(release_key))))
    } else {
        None
    };
    let terminal = ssh.as_ref().filter(|_| target.services.ssh).map(|ssh| {
        TerminalColumn::new(Arc::clone(&ssh.link), tokio::runtime::Handle::current(), target.name.clone())
    });
    let sftp = ssh
        .as_ref()
        .filter(|_| target.services.sftp)
        .map(|ssh| SftpColumn::new(Arc::clone(&ssh.link), tokio::runtime::Handle::current(), ctx));
    Ok(OpenSession {
        name: target.name,
        services: target.services,
        vnc,
        ssh,
        terminal,
        sftp,
        columns: Columns::default(),
    })
}

/// Opens the RFB session, through the SSH tunnel when there is a link.
async fn open_vnc(
    target: &Target,
    link: Option<Arc<Link>>,
    options: VncOptions,
    on_event: impl Fn(Event) + Send + Sync + 'static,
) -> Result<Session, String> {
    let host = target.host.clone();
    let vnc_port = target.vnc_port;
    let config = Config {
        password: target.vnc_password.clone(),
        shared: true,
        jpeg_quality: options.jpeg_quality,
        compress_level: options.compress_level,
        update_interval: options.update_interval,
        tls: TlsConfig { server_name: Some(host.clone()), ca_pem: None },
        ..Config::default()
    };
    let described = match link {
        Some(_) => t!("app-via-tunnel", address = format!("{TUNNEL_HOST}:{vnc_port}"), host = host.as_str()),
        None => format!("{host}:{vnc_port}"),
    };
    let dial = move || {
        let host = host.clone();
        let link = link.clone();
        async move {
            let stream: Box<dyn Transport> = match link {
                Some(link) => Box::new(
                    link.tunnel(TUNNEL_HOST, vnc_port, TUNNEL_OPEN_TIMEOUT).await.map_err(|error| {
                        // Tells the reconnect loop not to try again.
                        let kind = match error.is_retryable() {
                            true => std::io::ErrorKind::Other,
                            false => std::io::ErrorKind::PermissionDenied,
                        };
                        std::io::Error::new(kind, error)
                    })?,
                ),
                None => {
                    let stream = TcpStream::connect((host.as_str(), vnc_port)).await?;
                    stream.set_nodelay(true)?;
                    Box::new(stream)
                }
            };
            Ok(stream)
        }
    };
    let connecting = async move {
        if options.reconnect {
            shellview_rfb::connect_with_reconnect(dial, config, ReconnectPolicy::default(), on_event).await
        } else {
            let stream = dial().await.map_err(shellview_rfb::Error::from)?;
            shellview_rfb::connect(stream, config, on_event).await
        }
    };
    match tokio::time::timeout(CONNECT_TIMEOUT, connecting).await {
        Ok(result) => result.map_err(|error| format!("{described}: {error}")),
        Err(_) => Err(t!("app-connect-timeout", address = described)),
    }
}
