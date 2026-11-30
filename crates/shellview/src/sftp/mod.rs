//! The SFTP column: a folder tree of the server, the transfer queue and the
//! files open in the local editor, all on the session's SSH connection.

mod edit;

use std::collections::{HashMap, HashSet};
use std::future::Future;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use eframe::egui;
use shellview_ssh::sftp::{self, Entry, EntryKind, Sftp, Stamp};
use shellview_ssh::transfer::{Direction, JobState, Request};
use shellview_ssh::{Link, Transfers};
use tokio::runtime::Handle;

use edit::{Edit, EditState};

use crate::components;
use crate::i18n::t;
use crate::icons::Icon;
use crate::style;

/// A remote path dragged out of the tree, for the terminal to paste.
pub struct RemotePath(pub String);

/// `path` as one shell word: unchanged when it has no special characters,
/// single-quoted otherwise.
pub fn shell_quote(path: &str) -> String {
    let plain =
        !path.is_empty() && path.chars().all(|c| c.is_ascii_alphanumeric() || "/._-+,:@%=".contains(c));
    if plain { path.to_string() } else { format!("'{}'", path.replace('\'', r"'\''")) }
}

enum Listing {
    Loading,
    Loaded(Vec<Entry>),
    Failed(String),
}

enum Reply {
    Home(String),
    Listed(String, Result<Vec<Entry>, String>),
    /// An operation ended; the listed folders are read again.
    Changed {
        refresh: Vec<String>,
        error: Option<String>,
    },
    Enqueue(Vec<Request>),
    EditReady(Edit),
    EditSent {
        remote: String,
        stamp: Stamp,
        local_modified: SystemTime,
    },
    EditConflict(String),
    EditFailed(String, String),
    Failed(String),
}

enum Dialog {
    NewFolder {
        parent: String,
        name: String,
    },
    Rename {
        path: String,
        name: String,
    },
    Delete {
        path: String,
        dir: bool,
    },
    Permissions {
        path: String,
        mode: u32,
        octal: String,
        uid: String,
        gid: String,
        original: (u32, String, String),
    },
    Upload {
        dir: String,
        local: String,
    },
}

/// What a row of the tree asks for, applied after the tree is drawn.
enum Action {
    Select(String),
    Toggle(String),
    Enter(String),
    Edit(Entry),
    Download(Entry),
    Dialog(Dialog),
    CopyPath(String),
    Refresh(String),
}

type Cache = Arc<tokio::sync::Mutex<Option<Arc<Sftp>>>>;

pub struct SftpColumn {
    link: Arc<Link>,
    runtime: Handle,
    session: Cache,
    tx: Sender<Reply>,
    rx: Receiver<Reply>,
    ctx: egui::Context,
    root: Option<String>,
    path_input: String,
    dirs: HashMap<String, Listing>,
    expanded: HashSet<String>,
    selected: Option<String>,
    show_hidden: bool,
    follow_terminal: bool,
    /// The terminal directory last followed.
    followed: Option<String>,
    dialog: Option<Dialog>,
    error: Option<String>,
    transfers: Transfers,
    download_dir: String,
    edit_dir: PathBuf,
    edits: Vec<Edit>,
    /// Uploads already seen done, whose folders were read again.
    uploaded: HashSet<u64>,
}

impl SftpColumn {
    pub fn new(link: Arc<Link>, runtime: Handle, ctx: &egui::Context) -> Self {
        let (tx, rx) = channel();
        let repaint = ctx.clone();
        let transfers = Transfers::start(Arc::clone(&link), &runtime, move || repaint.request_repaint());
        let download_dir = directories::UserDirs::new()
            .and_then(|dirs| {
                dirs.download_dir().map(Path::to_path_buf).or_else(|| Some(dirs.home_dir().to_path_buf()))
            })
            .unwrap_or_else(|| PathBuf::from("."));
        static SESSIONS: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
        let number = SESSIONS.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let edit_dir = std::env::temp_dir().join(format!("shellview-edit-{}-{number}", std::process::id()));
        let column = Self {
            link,
            runtime,
            session: Arc::new(tokio::sync::Mutex::new(None)),
            tx,
            rx,
            ctx: ctx.clone(),
            root: None,
            path_input: String::new(),
            dirs: HashMap::new(),
            expanded: HashSet::new(),
            selected: None,
            show_hidden: false,
            follow_terminal: true,
            followed: None,
            dialog: None,
            error: None,
            transfers,
            download_dir: download_dir.display().to_string(),
            edit_dir,
            edits: Vec::new(),
            uploaded: HashSet::new(),
        };
        column.task(Reply::Failed, |sftp| async move { Ok(Reply::Home(sftp.canonicalize(".").await?)) });
        column
    }

    /// Runs `work` on the session's SFTP channel in the background. A stale
    /// channel (the connection was replaced) is reopened and `work` runs
    /// once more.
    fn task<F, Fut>(&self, fallback: impl FnOnce(String) -> Reply + Send + 'static, work: F)
    where
        F: Fn(Arc<Sftp>) -> Fut + Send + Sync + 'static,
        Fut: Future<Output = Result<Reply, shellview_ssh::Error>> + Send,
    {
        let (link, cache, tx, ctx) =
            (Arc::clone(&self.link), Arc::clone(&self.session), self.tx.clone(), self.ctx.clone());
        self.runtime.spawn(async move {
            let result = async {
                let mut cached = cache.lock().await;
                let reused = cached.is_some();
                let sftp = match cached.as_ref() {
                    Some(sftp) => Arc::clone(sftp),
                    None => Arc::new(link.connection().await?.sftp().await?),
                };
                *cached = Some(Arc::clone(&sftp));
                drop(cached);
                match work(sftp).await {
                    Err(error) if error.is_retryable() => {
                        *cache.lock().await = None;
                        if !reused {
                            return Err(error);
                        }
                        let sftp = Arc::new(link.connection().await?.sftp().await?);
                        *cache.lock().await = Some(Arc::clone(&sftp));
                        work(sftp).await
                    }
                    other => other,
                }
            }
            .await;
            let _ = tx.send(result.unwrap_or_else(|error| fallback(error.to_string())));
            ctx.request_repaint();
        });
    }

    fn load(&mut self, path: &str) {
        self.dirs.insert(path.to_string(), Listing::Loading);
        let path = path.to_string();
        let failed = path.clone();
        self.task(
            move |error| Reply::Listed(failed, Err(error)),
            move |sftp| {
                let path = path.clone();
                async move {
                    let entries = sftp.list(&path).await;
                    Ok(Reply::Listed(path, entries.map_err(|error| error.to_string())))
                }
            },
        );
    }

    fn set_root(&mut self, path: String) {
        self.path_input = path.clone();
        self.expanded.clear();
        self.dirs.clear();
        self.selected = None;
        self.load(&path);
        self.root = Some(path);
    }

    /// Reads the open folders again, keeping what is expanded.
    fn refresh(&mut self) {
        let open: Vec<String> = self.root.iter().cloned().chain(self.expanded.iter().cloned()).collect();
        for path in open {
            self.load(&path);
        }
    }

    /// Follows the terminal's directory when its shell reports it (OSC 7).
    pub fn follow(&mut self, cwd: Option<String>) {
        if self.follow_terminal
            && let Some(cwd) = cwd
            && self.followed.as_ref() != Some(&cwd)
        {
            self.followed = Some(cwd.clone());
            if self.root.as_ref() != Some(&cwd) {
                self.set_root(cwd);
            }
        }
    }

    /// Takes replies and sends edited files back; runs every frame, also
    /// while the column is minimized.
    pub fn poll(&mut self) {
        while let Ok(reply) = self.rx.try_recv() {
            self.reply(reply);
        }
        let saved: Vec<(usize, SystemTime)> = self
            .edits
            .iter()
            .enumerate()
            .filter_map(|(index, edit)| edit.saved().map(|time| (index, time)))
            .collect();
        for (index, time) in saved {
            self.send_edit(index, time, true);
        }
        if !self.edits.is_empty() {
            self.ctx.request_repaint_after(Duration::from_secs(1));
        }
        self.refresh_uploaded();
        self.conflict_ui();
    }

    /// Reads again the shown folders that a finished upload went into.
    fn refresh_uploaded(&mut self) {
        let mut stale = HashSet::new();
        for job in self.transfers.jobs() {
            if job.state == JobState::Done
                && job.request.direction == Direction::Upload
                && self.uploaded.insert(job.id)
            {
                let shown = self.dirs.keys().filter(|dir| {
                    let prefix = if dir.ends_with('/') { dir.to_string() } else { format!("{dir}/") };
                    job.request.remote.starts_with(&prefix)
                });
                stale.extend(shown.cloned());
            }
        }
        for dir in stale {
            self.load(&dir);
        }
    }

    /// Asks what to do with a save whose remote file changed meanwhile;
    /// shown even with the column minimized.
    fn conflict_ui(&mut self) {
        let Some(index) = self.edits.iter().position(|edit| edit.state == EditState::Conflict) else {
            return;
        };
        let remote = self.edits[index].remote.clone();
        let mut answer = None;
        let ctx = self.ctx.clone();
        components::modal(&ctx, egui::Id::unique("sftp-edit-conflict")).show(&ctx, |ui| {
            ui.set_width(style::DIALOG_M);
            ui.heading(t!("sftp-conflict-title"));
            ui.label(t!("sftp-conflict-body", remote = remote.as_str()));
            ui.add_space(style::SPACE_2);
            ui.horizontal(|ui| {
                if ui.add(components::button(t!("sftp-conflict-send-mine"))).clicked() {
                    answer = Some(true);
                }
                if ui
                    .add(components::button(t!("sftp-conflict-keep-server")))
                    .on_hover_text(t!("sftp-conflict-keep-server-hint"))
                    .clicked()
                {
                    answer = Some(false);
                }
            });
        });
        match answer {
            Some(true) => {
                let time = std::fs::metadata(&self.edits[index].local)
                    .and_then(|metadata| metadata.modified())
                    .unwrap_or_else(|_| SystemTime::now());
                self.send_edit(index, time, false);
            }
            Some(false) => {
                self.edits.remove(index);
            }
            None => {}
        }
    }

    fn reply(&mut self, reply: Reply) {
        match reply {
            Reply::Home(path) => {
                if self.root.is_none() {
                    self.set_root(path);
                }
            }
            Reply::Listed(path, result) => {
                if self.dirs.contains_key(&path) {
                    let listing = match result {
                        Ok(entries) => Listing::Loaded(entries),
                        Err(error) => Listing::Failed(error),
                    };
                    self.dirs.insert(path, listing);
                }
            }
            Reply::Changed { refresh, error } => {
                self.error = error;
                for path in refresh {
                    if self.dirs.contains_key(&path) {
                        self.load(&path);
                    }
                }
            }
            Reply::Enqueue(requests) => {
                for request in requests {
                    self.transfers.push(request);
                }
            }
            Reply::EditReady(edit) => {
                self.error = edit::open_with_system(&edit.local).err();
                self.edits.push(edit);
            }
            Reply::EditSent { remote, stamp, local_modified } => {
                if let Some(edit) = self.edits.iter_mut().find(|edit| edit.remote == remote) {
                    edit.remote_stamp = stamp;
                    edit.local_modified = Some(local_modified);
                    edit.state = EditState::Watching;
                }
                let parent = sftp::parent(&remote);
                if self.dirs.contains_key(&parent) {
                    self.load(&parent);
                }
            }
            Reply::EditConflict(remote) => {
                if let Some(edit) = self.edits.iter_mut().find(|edit| edit.remote == remote) {
                    edit.state = EditState::Conflict;
                }
            }
            Reply::EditFailed(remote, error) => {
                if let Some(edit) = self.edits.iter_mut().find(|edit| edit.remote == remote) {
                    edit.state = EditState::Failed(error);
                }
            }
            Reply::Failed(error) => self.error = Some(error),
        }
    }

    /// Changes on the server, then reads `refresh` again.
    fn change<F, Fut>(&self, refresh: Vec<String>, work: F)
    where
        F: Fn(Arc<Sftp>) -> Fut + Send + Sync + 'static,
        Fut: Future<Output = Result<(), shellview_ssh::Error>> + Send,
    {
        let failed = refresh.clone();
        let done = refresh.clone();
        self.task(
            move |error| Reply::Changed { refresh: failed, error: Some(error) },
            move |sftp| {
                let done = done.clone();
                let step = work(sftp);
                async move {
                    let error = step.await.err().map(|error| error.to_string());
                    Ok(Reply::Changed { refresh: done, error })
                }
            },
        );
    }

    fn open_in_editor(&self, entry: Entry) {
        let edit_dir = self.edit_dir.clone();
        let remote = entry.path.clone();
        self.task(
            move |error| {
                Reply::Failed(t!(
                    "sftp-open-remote-failed",
                    remote = remote.as_str(),
                    error = error.to_string()
                ))
            },
            move |sftp| {
                let (edit_dir, entry) = (edit_dir.clone(), entry.clone());
                async move {
                    let contents = sftp.read_file(&entry.path).await?;
                    let stamp = sftp.stamp(&entry.path).await?.unwrap_or(Stamp { size: 0, modified: None });
                    let local = edit::local_copy(&edit_dir, &entry.name)?;
                    std::fs::write(&local, contents)?;
                    Ok(Reply::EditReady(Edit::new(entry.path.clone(), local, stamp)))
                }
            },
        );
    }

    /// Sends the local copy back; with `check`, only if the remote file is
    /// as it was when last read or written.
    fn send_edit(&mut self, index: usize, local_modified: SystemTime, check: bool) {
        let edit = &mut self.edits[index];
        edit.state = EditState::Sending;
        let (remote, local, expected) = (edit.remote.clone(), edit.local.clone(), edit.remote_stamp);
        let failed = remote.clone();
        self.task(
            move |error| Reply::EditFailed(failed, error),
            move |sftp| {
                let (remote, local) = (remote.clone(), local.clone());
                async move {
                    if check && sftp.stamp(&remote).await? != Some(expected) {
                        return Ok(Reply::EditConflict(remote));
                    }
                    let contents = std::fs::read(&local)?;
                    sftp.write_file(&remote, &contents).await?;
                    let stamp = sftp.stamp(&remote).await?.unwrap_or(Stamp { size: 0, modified: None });
                    Ok(Reply::EditSent { remote, stamp, local_modified })
                }
            },
        );
    }

    fn download(&self, entry: Entry) {
        let target = unique_local(Path::new(&self.download_dir), &entry.name);
        if entry.kind != EntryKind::Dir {
            self.transfers.push(Request {
                direction: Direction::Download,
                local: target,
                remote: entry.path,
            });
            return;
        }
        let path = entry.path.clone();
        self.task(
            move |error| {
                Reply::Failed(t!("sftp-read-failed", path = path.as_str(), error = error.to_string()))
            },
            move |sftp| {
                let (root, target) = (entry.path.clone(), target.clone());
                async move {
                    let mut requests = Vec::new();
                    let mut folders = vec![(root, target)];
                    while let Some((remote, local)) = folders.pop() {
                        for item in sftp.list(&remote).await? {
                            let local = local.join(&item.name);
                            match item.kind {
                                // A link to a folder is not followed, so a
                                // loop of links cannot run forever.
                                EntryKind::Dir if !item.symlink => folders.push((item.path, local)),
                                EntryKind::File => requests.push(Request {
                                    direction: Direction::Download,
                                    local,
                                    remote: item.path,
                                }),
                                _ => {}
                            }
                        }
                    }
                    Ok(Reply::Enqueue(requests))
                }
            },
        );
    }

    /// Queues local files and folders to be sent into the remote `dir`.
    fn upload(&mut self, dir: &str, paths: &[PathBuf]) {
        let mut failures = Vec::new();
        for path in paths {
            match upload_requests(path, dir) {
                Ok(requests) => {
                    for request in requests {
                        self.transfers.push(request);
                    }
                }
                Err(error) => failures.push(format!("{}: {error}", path.display())),
            }
        }
        self.error = (!failures.is_empty()).then(|| failures.join("; "));
    }

    /// The folder new files go to: the selected one, or the selected file's
    /// folder, or the root.
    fn target_dir(&self) -> Option<String> {
        match self.selected.as_deref().and_then(|path| self.find(path)) {
            Some(entry) if entry.kind == EntryKind::Dir => Some(entry.path.clone()),
            Some(entry) => Some(sftp::parent(&entry.path)),
            None => self.root.clone(),
        }
    }

    fn find(&self, path: &str) -> Option<&Entry> {
        match self.dirs.get(&sftp::parent(path))? {
            Listing::Loaded(entries) => entries.iter().find(|entry| entry.path == path),
            _ => None,
        }
    }

    pub fn show(&mut self, ui: &mut egui::Ui) {
        let column = ui.max_rect();
        egui::Frame::NONE
            .inner_margin(egui::Margin::same(style::SPACE_2 as i8))
            .show(ui, |ui| self.path_bar(ui));
        if let Some(error) = self.error.clone() {
            ui.horizontal(|ui| {
                if components::icon_button(ui, Icon::X, t!("sftp-dismiss-error")).clicked() {
                    self.error = None;
                }
                ui.colored_label(ui.visuals().warn_fg_color, error);
            });
        }
        let mut actions = Vec::new();
        let transfers_max = transfers_max_height(ui.available_height());
        egui::Panel::bottom("sftp-transfers")
            .resizable(true)
            .default_size(style::TRANSFERS_PANEL.min(transfers_max))
            .size_range(style::CONTROL_HEIGHT_SMALL.min(transfers_max)..=transfers_max)
            .show(ui, |ui| self.transfers_ui(ui));
        egui::ScrollArea::both().auto_shrink(false).show(ui, |ui| {
            if let Some(root) = self.root.clone() {
                self.rows(ui, &root, 0, &mut actions);
            } else {
                ui.weak(t!("sftp-opening"));
            }
        });
        for action in actions {
            self.apply(ui.ctx(), action);
        }
        self.files_from_system(ui, column);
        self.dialog_ui(ui.ctx());
    }

    /// The tools of the SFTP column bar, right to left as in `sftpCol` of
    /// the mockup: the menu holds what does not fit a 32 px bar.
    pub fn toolbar(&mut self, ui: &mut egui::Ui) {
        let more = components::icon_button(ui, Icon::More, t!("sftp-more"));
        egui::Popup::menu(&more).close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside).show(|ui| {
            if ui.button(t!("sftp-new-folder-hint")).clicked()
                && let Some(dir) = self.target_dir()
            {
                self.dialog = Some(Dialog::NewFolder { parent: dir, name: String::new() });
                ui.close();
            }
            ui.separator();
            ui.checkbox(&mut self.show_hidden, t!("sftp-hidden-hint"));
            let can_follow = self.followed.is_some() || !self.follow_terminal;
            let follow = ui
                .add_enabled(
                    can_follow,
                    egui::Checkbox::new(&mut self.follow_terminal, t!("sftp-follow-hint")),
                )
                .on_disabled_hover_text(t!("sftp-follow-unavailable"));
            if follow.changed() && self.follow_terminal {
                // Picks up the terminal's directory on the next frame.
                self.followed = None;
            }
        });
        if components::icon_button(ui, Icon::Upload, t!("sftp-upload-hint")).clicked()
            && let Some(dir) = self.target_dir()
        {
            self.dialog = Some(Dialog::Upload { dir, local: String::new() });
        }
        if components::icon_button(ui, Icon::Refresh, t!("sftp-refresh")).clicked() {
            self.refresh();
        }
        if components::icon_button(ui, Icon::Up, t!("sftp-up-hint")).clicked()
            && let Some(root) = self.root.clone()
        {
            self.set_root(sftp::parent(&root));
        }
    }

    /// The remote folder field under the bar (`.path` of the mockup).
    fn path_bar(&mut self, ui: &mut egui::Ui) {
        let path = components::field(
            ui,
            egui::TextEdit::singleline(&mut self.path_input)
                .desired_width(f32::INFINITY)
                .hint_text(t!("sftp-path-hint")),
            None,
        );
        if path.lost_focus()
            && ui.input(|input| input.key_pressed(egui::Key::Enter))
            && !self.path_input.is_empty()
        {
            self.set_root(self.path_input.trim_end_matches('/').to_string().max("/".to_string()));
        }
    }

    fn rows(&mut self, ui: &mut egui::Ui, dir: &str, depth: usize, actions: &mut Vec<Action>) {
        let entries = match self.dirs.get(dir) {
            Some(Listing::Loaded(entries)) => entries.clone(),
            Some(Listing::Failed(error)) => {
                ui.horizontal(|ui| {
                    ui.add_space((depth + 1) as f32 * style::TREE_INDENT);
                    ui.colored_label(ui.visuals().warn_fg_color, error);
                });
                return;
            }
            Some(Listing::Loading) | None => {
                ui.horizontal(|ui| {
                    ui.add_space((depth + 1) as f32 * style::TREE_INDENT);
                    ui.weak(t!("sftp-loading"));
                });
                return;
            }
        };
        let visible: Vec<&Entry> =
            entries.iter().filter(|entry| self.show_hidden || !entry.is_hidden()).collect();
        if visible.is_empty() {
            ui.horizontal(|ui| {
                ui.add_space((depth + 1) as f32 * style::TREE_INDENT);
                ui.weak(t!("sftp-empty"));
            });
        }
        for entry in visible {
            let expanded = self.expanded.contains(&entry.path);
            self.row(ui, entry, depth, expanded, actions);
            if expanded {
                self.rows(ui, &entry.path, depth + 1, actions);
            }
        }
    }

    fn row(&self, ui: &mut egui::Ui, entry: &Entry, depth: usize, expanded: bool, actions: &mut Vec<Action>) {
        let dir = entry.kind == EntryKind::Dir;
        ui.horizontal(|ui| {
            ui.add_space(depth as f32 * style::TREE_INDENT);
            if dir {
                let arrow = if expanded { "▾" } else { "▸" };
                if ui.add(egui::Label::new(arrow).sense(egui::Sense::click())).clicked() {
                    actions.push(Action::Toggle(entry.path.clone()));
                }
            } else {
                ui.add_space(style::SPACE_4);
            }
            let name = if entry.symlink { format!("{} →", entry.name) } else { entry.name.clone() };
            let selected = self.selected.as_ref() == Some(&entry.path);
            let details = match entry.kind {
                EntryKind::File => format!("{}  {}", human_size(entry.size), date(entry.modified)),
                _ => date(entry.modified),
            };
            let button = egui::Button::selectable(selected, name)
                .right_text(egui::RichText::new(details).weak().small())
                .truncate()
                .sense(egui::Sense::click_and_drag());
            let response = ui.add_sized([ui.available_width(), style::TREE_ROW_HEIGHT], button);
            let response = response.on_hover_text(format!(
                "{}\n{} {}",
                entry.path,
                entry.mode.map(mode_string).unwrap_or_default(),
                match (entry.uid, entry.gid) {
                    (Some(uid), Some(gid)) => t!("sftp-owner-ids", uid = uid, gid = gid),
                    _ => String::new(),
                }
            ));
            if response.clicked() || response.secondary_clicked() {
                actions.push(Action::Select(entry.path.clone()));
            }
            if response.double_clicked() {
                actions.push(match entry.kind {
                    EntryKind::Dir => Action::Enter(entry.path.clone()),
                    _ => Action::Edit(entry.clone()),
                });
            }
            response.dnd_set_drag_payload(RemotePath(entry.path.clone()));
            if response.dragged() {
                drag_label(ui.ctx(), &entry.name);
            }
            response.context_menu(|ui| self.menu(ui, entry, actions));
        });
    }

    fn menu(&self, ui: &mut egui::Ui, entry: &Entry, actions: &mut Vec<Action>) {
        let dir = entry.kind == EntryKind::Dir;
        if dir && ui.button(t!("sftp-menu-open-as-root")).clicked() {
            actions.push(Action::Enter(entry.path.clone()));
        }
        if !dir && ui.button(t!("sftp-menu-open-in-editor")).clicked() {
            actions.push(Action::Edit(entry.clone()));
        }
        if ui
            .button(t!("sftp-download"))
            .on_hover_text(t!("sftp-to-dir", dir = self.download_dir.as_str()))
            .clicked()
        {
            actions.push(Action::Download(entry.clone()));
        }
        if dir {
            if ui.button(t!("sftp-menu-upload-here")).clicked() {
                actions
                    .push(Action::Dialog(Dialog::Upload { dir: entry.path.clone(), local: String::new() }));
            }
            if ui.button(t!("sftp-menu-new-folder")).clicked() {
                actions.push(Action::Dialog(Dialog::NewFolder {
                    parent: entry.path.clone(),
                    name: String::new(),
                }));
            }
            if ui.button(t!("sftp-refresh")).clicked() {
                actions.push(Action::Refresh(entry.path.clone()));
            }
        }
        ui.separator();
        if ui.button(t!("sftp-menu-rename")).clicked() {
            actions
                .push(Action::Dialog(Dialog::Rename { path: entry.path.clone(), name: entry.name.clone() }));
        }
        if ui.button(t!("sftp-menu-permissions")).clicked() {
            let mode = entry.mode.unwrap_or(0);
            let uid = entry.uid.map(|uid| uid.to_string()).unwrap_or_default();
            let gid = entry.gid.map(|gid| gid.to_string()).unwrap_or_default();
            actions.push(Action::Dialog(Dialog::Permissions {
                path: entry.path.clone(),
                mode,
                octal: format!("{mode:04o}"),
                original: (mode, uid.clone(), gid.clone()),
                uid,
                gid,
            }));
        }
        if ui.button(t!("sftp-menu-copy-path")).clicked() {
            actions.push(Action::CopyPath(entry.path.clone()));
        }
        ui.separator();
        if ui.button(t!("sftp-menu-delete")).clicked() {
            actions.push(Action::Dialog(Dialog::Delete { path: entry.path.clone(), dir }));
        }
    }

    fn apply(&mut self, ctx: &egui::Context, action: Action) {
        match action {
            Action::Select(path) => self.selected = Some(path),
            Action::Toggle(path) => {
                if !self.expanded.remove(&path) {
                    self.expanded.insert(path.clone());
                    self.load(&path);
                }
            }
            Action::Enter(path) => {
                self.follow_terminal = false;
                self.set_root(path);
            }
            Action::Edit(entry) => {
                if let Some(edit) = self.edits.iter().position(|edit| edit.remote == entry.path) {
                    self.error = edit::open_with_system(&self.edits[edit].local).err();
                } else {
                    self.open_in_editor(entry);
                }
            }
            Action::Download(entry) => self.download(entry),
            Action::Dialog(dialog) => self.dialog = Some(dialog),
            Action::CopyPath(path) => ctx.copy_text(path),
            Action::Refresh(path) => self.load(&path),
        }
    }

    /// Files dropped from the system's file manager go to the target folder.
    fn files_from_system(&mut self, ui: &egui::Ui, column: egui::Rect) {
        let (hovering, dropped) = ui.input(|input| {
            (
                !input.raw.hovered_files.is_empty(),
                input.raw.dropped_files.iter().map(|file| file.path().to_path_buf()).collect::<Vec<_>>(),
            )
        });
        let Some(dir) = self.target_dir() else { return };
        if hovering {
            let painter = ui
                .ctx()
                .layer_painter(egui::LayerId::new(egui::Order::Foreground, egui::Id::unique("sftp-drop")));
            painter.rect_filled(column, style::RADIUS_M, style::OVERLAY_SCRIM);
            painter.text(
                column.center(),
                egui::Align2::CENTER_CENTER,
                t!("sftp-drop-to-upload", dir = dir.as_str()),
                style::proportional(style::TEXT_EMPHASIS),
                style::OVERLAY_TEXT,
            );
        }
        if !dropped.is_empty() {
            self.upload(&dir, &dropped);
        }
    }

    fn transfers_ui(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.strong(t!("sftp-transfers"));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.small_button(t!("sftp-clear")).on_hover_text(t!("sftp-clear-hint")).clicked() {
                    self.transfers.clear_finished();
                }
            });
        });
        ui.horizontal(|ui| {
            ui.label(t!("sftp-download-to"));
            if ui.small_button(t!("sftp-open-folder")).on_hover_text(t!("sftp-open-folder-hint")).clicked() {
                self.error = edit::open_with_system(Path::new(&self.download_dir)).err();
            }
            components::field(
                ui,
                egui::TextEdit::singleline(&mut self.download_dir).desired_width(f32::INFINITY),
                None,
            );
        });
        egui::ScrollArea::vertical().id_salt("sftp-jobs").auto_shrink(false).show(ui, |ui| {
            let jobs = self.transfers.jobs();
            if jobs.is_empty() && self.edits.is_empty() {
                ui.weak(t!("sftp-transfers-empty"));
            }
            for job in jobs.iter().rev() {
                let arrow = match job.request.direction {
                    Direction::Upload => "↑",
                    Direction::Download => "↓",
                };
                let name = format!("{arrow} {}", job.request.name());
                ui.horizontal(|ui| {
                    ui.label(name).on_hover_text(format!(
                        "{}\n{}",
                        job.request.remote,
                        job.request.local.display()
                    ));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| match &job.state {
                        JobState::Failed(_) | JobState::Cancelled => {
                            if ui.small_button(t!("sftp-retry")).clicked() {
                                self.transfers.retry(job.id);
                            }
                        }
                        JobState::Done => {}
                        _ => {
                            if ui.small_button(t!("sftp-cancel-job")).clicked() {
                                self.transfers.cancel(job.id);
                            }
                        }
                    });
                });
                let fraction = match job.total {
                    Some(total) if total > 0 => job.done as f32 / total as f32,
                    Some(_) => 1.0,
                    None => 0.0,
                };
                let status = match &job.state {
                    JobState::Waiting => t!("sftp-job-waiting"),
                    JobState::Running => {
                        let done = human_size(job.done);
                        let total = job.total.map(human_size).unwrap_or_else(|| "?".into());
                        match job.resumed_from {
                            Some(from) => {
                                t!(
                                    "sftp-job-progress-resumed",
                                    done = done,
                                    total = total,
                                    from = human_size(from)
                                )
                            }
                            None => t!("sftp-job-progress", done = done, total = total),
                        }
                    }
                    JobState::Retrying { attempt, error } => {
                        t!("sftp-job-retrying", error = error.as_str(), attempt = *attempt)
                    }
                    JobState::Done => t!("sftp-job-done", size = human_size(job.done)),
                    JobState::Failed(error) => t!("sftp-job-failed", error = error.as_str()),
                    JobState::Cancelled => t!("sftp-job-cancelled"),
                };
                ui.add(egui::ProgressBar::new(fraction).desired_height(14.0).text(status));
            }
            self.edits_ui(ui);
        });
    }

    fn edits_ui(&mut self, ui: &mut egui::Ui) {
        let mut stop = None;
        let mut force = None;
        for (index, edit) in self.edits.iter().enumerate() {
            ui.separator();
            ui.horizontal(|ui| {
                ui.label(format!("✎ {}", sftp::file_name(&edit.remote))).on_hover_text(format!(
                    "{}\n{}",
                    edit.remote,
                    t!("sftp-edit-local-copy", path = edit.local.display().to_string())
                ));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui
                        .small_button(t!("sftp-edit-stop"))
                        .on_hover_text(t!("sftp-edit-stop-hint"))
                        .clicked()
                    {
                        stop = Some(index);
                    }
                });
            });
            match &edit.state {
                EditState::Watching => ui.weak(t!("sftp-edit-watching")),
                EditState::Sending => ui.weak(t!("sftp-edit-sending")),
                EditState::Conflict => ui.colored_label(ui.visuals().warn_fg_color, t!("sftp-edit-conflict")),
                EditState::Failed(error) => {
                    ui.colored_label(
                        ui.visuals().warn_fg_color,
                        t!("sftp-edit-failed", error = error.as_str()),
                    );
                    if ui.add(components::button(t!("sftp-edit-retry"))).clicked() {
                        force = Some(index);
                    }
                    ui.response()
                }
            };
        }
        if let Some(index) = force {
            let time = std::fs::metadata(&self.edits[index].local)
                .and_then(|metadata| metadata.modified())
                .unwrap_or_else(|_| SystemTime::now());
            self.send_edit(index, time, false);
        }
        if let Some(index) = stop {
            self.edits.remove(index);
        }
    }

    fn dialog_ui(&mut self, ctx: &egui::Context) {
        let Some(dialog) = &mut self.dialog else { return };
        let mut close = false;
        let mut confirm = false;
        let modal = components::modal(ctx, egui::Id::unique("sftp-dialog")).show(ctx, |ui| {
            ui.set_width(style::DIALOG_S);
            match dialog {
                Dialog::NewFolder { parent, name } => {
                    ui.heading(t!("sftp-new-folder-title"));
                    ui.weak(parent.as_str());
                    confirm |= text_field(ui, name);
                }
                Dialog::Rename { path, name } => {
                    ui.heading(t!("sftp-rename-title"));
                    ui.weak(path.as_str());
                    confirm |= text_field(ui, name);
                }
                Dialog::Delete { path, dir } => {
                    ui.heading(t!("sftp-delete"));
                    ui.label(if *dir {
                        t!("sftp-delete-folder-confirm", path = path.as_str())
                    } else {
                        t!("sftp-delete-file-confirm", path = path.as_str())
                    });
                }
                Dialog::Permissions { path, mode, octal, uid, gid, .. } => {
                    ui.heading(t!("sftp-permissions-title"));
                    ui.weak(path.as_str());
                    permissions_grid(ui, mode, octal);
                    ui.horizontal(|ui| {
                        ui.label(t!("sftp-uid"));
                        components::field(
                            ui,
                            egui::TextEdit::singleline(uid).desired_width(style::FIELD_PORT),
                            None,
                        );
                        ui.label(t!("sftp-gid"));
                        components::field(
                            ui,
                            egui::TextEdit::singleline(gid).desired_width(style::FIELD_PORT),
                            None,
                        );
                    });
                    ui.weak(t!("sftp-owner-note"));
                }
                Dialog::Upload { dir, local } => {
                    ui.heading(t!("sftp-upload-title"));
                    ui.weak(t!("sftp-to-dir", dir = dir.as_str()));
                    ui.label(t!("sftp-upload-local"));
                    confirm |= text_field(ui, local);
                }
            }
            ui.add_space(style::SPACE_2);
            ui.horizontal(|ui| {
                let label = match dialog {
                    Dialog::Delete { .. } => t!("sftp-delete"),
                    Dialog::Upload { .. } => t!("sftp-upload-title"),
                    _ => t!("sftp-apply"),
                };
                confirm |= ui.add(components::primary(label)).clicked();
                close |= ui.add(components::button(t!("sftp-cancel"))).clicked();
            });
        });
        close |= modal.should_close();
        if confirm {
            let dialog = self.dialog.take();
            if let Some(dialog) = dialog {
                self.run_dialog(dialog);
            }
        } else if close {
            self.dialog = None;
        }
    }

    fn run_dialog(&mut self, dialog: Dialog) {
        match dialog {
            Dialog::NewFolder { parent, name } => {
                let path = sftp::join(&parent, name.trim());
                self.expanded.insert(parent.clone());
                self.change(vec![parent], move |sftp| {
                    let path = path.clone();
                    async move { sftp.mkdir(&path).await }
                });
            }
            Dialog::Rename { path, name } => {
                let parent = sftp::parent(&path);
                let to = sftp::join(&parent, name.trim());
                if self.selected.as_ref() == Some(&path) {
                    self.selected = Some(to.clone());
                }
                self.change(vec![parent], move |sftp| {
                    let (from, to) = (path.clone(), to.clone());
                    async move { sftp.rename(&from, &to).await }
                });
            }
            Dialog::Delete { path, .. } => {
                let parent = sftp::parent(&path);
                self.expanded.remove(&path);
                self.change(vec![parent], move |sftp| {
                    let path = path.clone();
                    async move { sftp.remove(&path).await }
                });
            }
            Dialog::Permissions { path, mode, uid, gid, original, .. } => {
                let ids = if (uid.as_str(), gid.as_str()) != (original.1.as_str(), original.2.as_str()) {
                    match (uid.trim().parse::<u32>(), gid.trim().parse::<u32>()) {
                        (Ok(uid), Ok(gid)) => Some((uid, gid)),
                        _ => {
                            self.error = Some(t!("sftp-ids-not-numbers"));
                            return;
                        }
                    }
                } else {
                    None
                };
                let mode = (mode != original.0).then_some(mode);
                self.change(vec![sftp::parent(&path)], move |sftp| {
                    let path = path.clone();
                    async move {
                        if let Some(mode) = mode {
                            sftp.chmod(&path, mode).await?;
                        }
                        if let Some((uid, gid)) = ids {
                            sftp.chown(&path, uid, gid).await?;
                        }
                        Ok(())
                    }
                });
            }
            Dialog::Upload { dir, local } => {
                let path = PathBuf::from(local.trim());
                self.upload(&dir, &[path]);
            }
        }
    }
}

impl Drop for SftpColumn {
    fn drop(&mut self) {
        // The copies of files open in the editor go with the session.
        let _ = std::fs::remove_dir_all(&self.edit_dir);
    }
}

/// A single-line field focused when the dialog opens; `true` on Enter.
fn text_field(ui: &mut egui::Ui, text: &mut String) -> bool {
    let response = components::field(ui, egui::TextEdit::singleline(text).desired_width(f32::INFINITY), None);
    // Read before focusing again: Enter is what took the focus away.
    let submitted = response.lost_focus() && ui.input(|input| input.key_pressed(egui::Key::Enter));
    if !submitted && !response.has_focus() && ui.memory(|memory| memory.focused().is_none()) {
        response.request_focus();
    }
    submitted
}

fn permissions_grid(ui: &mut egui::Ui, mode: &mut u32, octal: &mut String) {
    egui::Grid::new("sftp-permissions").show(ui, |ui| {
        ui.label("");
        for title in [t!("sftp-permission-read"), t!("sftp-permission-write"), t!("sftp-permission-execute")]
        {
            ui.label(title);
        }
        ui.end_row();
        for (row, who) in
            [t!("sftp-permission-owner"), t!("sftp-permission-group"), t!("sftp-permission-others")]
                .into_iter()
                .enumerate()
        {
            ui.label(who);
            for column in 0..3 {
                let bit = 1 << (8 - (row * 3 + column));
                let mut on = *mode & bit != 0;
                if ui.checkbox(&mut on, "").changed() {
                    *mode ^= bit;
                    *octal = format!("{:04o}", *mode);
                }
            }
            ui.end_row();
        }
    });
    ui.horizontal(|ui| {
        ui.label(t!("sftp-octal"));
        if components::field(ui, egui::TextEdit::singleline(octal).desired_width(style::FIELD_TINY), None)
            .changed()
            && let Ok(parsed) = u32::from_str_radix(octal.trim(), 8)
            && parsed <= 0o7777
        {
            *mode = parsed;
        }
    });
}

fn drag_label(ctx: &egui::Context, name: &str) {
    let Some(pointer) = ctx.pointer_latest_pos() else { return };
    ctx.set_cursor_icon(egui::CursorIcon::Grabbing);
    let painter = ctx.layer_painter(egui::LayerId::new(egui::Order::Tooltip, egui::Id::unique("sftp-drag")));
    let text =
        painter.layout_no_wrap(name.to_string(), style::proportional(style::TEXT_BODY), style::OVERLAY_TEXT);
    let rect = egui::Rect::from_min_size(pointer + egui::vec2(14.0, 6.0), text.size()).expand(style::SPACE_1);
    painter.rect_filled(rect, style::RADIUS_M, style::OVERLAY_SCRIM_STRONG);
    painter.galley(rect.min + egui::Vec2::splat(style::SPACE_1), text, style::OVERLAY_TEXT);
}

/// One request per file under `path`, keeping the folder structure below
/// `dir`.
fn upload_requests(path: &Path, dir: &str) -> std::io::Result<Vec<Request>> {
    let name = path
        .file_name()
        .and_then(|name| name.to_str())
        .ok_or_else(|| std::io::Error::other(t!("sftp-invalid-file-name")))?;
    let remote = sftp::join(dir, name);
    let metadata = std::fs::metadata(path)?;
    if !metadata.is_dir() {
        return Ok(vec![Request { direction: Direction::Upload, local: path.to_path_buf(), remote }]);
    }
    let mut requests = Vec::new();
    let mut entries: Vec<_> = std::fs::read_dir(path)?.collect::<Result<_, _>>()?;
    entries.sort_by_key(|entry| entry.file_name());
    for entry in entries {
        requests.extend(upload_requests(&entry.path(), &remote)?);
    }
    Ok(requests)
}

/// `dir/name`, or `dir/name (2).ext` and so on when it exists.
fn unique_local(dir: &Path, name: &str) -> PathBuf {
    let first = dir.join(name);
    if !first.exists() {
        return first;
    }
    let (stem, extension) = match name.rsplit_once('.') {
        Some((stem, extension)) if !stem.is_empty() => (stem, format!(".{extension}")),
        _ => (name, String::new()),
    };
    (2..)
        .map(|number| dir.join([stem, &format!(" ({number})"), &extension].concat()))
        .find(|candidate| !candidate.exists())
        .unwrap_or(first)
}

/// The transfer queue takes at most a third of the column below the path
/// bar, as `.transfers { max-height: 33% }`, so a short column keeps the tree.
fn transfers_max_height(below_path: f32) -> f32 {
    (below_path / 3.0).max(0.0)
}

fn human_size(bytes: u64) -> String {
    const UNITS: [&str; 5] = ["B", "KB", "MB", "GB", "TB"];
    let mut value = bytes as f64;
    let mut unit = 0;
    while value >= 1024.0 && unit < UNITS.len() - 1 {
        value /= 1024.0;
        unit += 1;
    }
    if unit == 0 { format!("{bytes} B") } else { format!("{value:.1} {}", UNITS[unit]).replace('.', ",") }
}

/// `AAAA-MM-DD HH:MM` in UTC.
fn date(modified: Option<u32>) -> String {
    match modified {
        Some(seconds) => {
            let time = UNIX_EPOCH + Duration::from_secs(u64::from(seconds));
            crate::terminal::log::utc(time)[..16].to_string()
        }
        None => String::new(),
    }
}

fn mode_string(mode: u32) -> String {
    (0..9).map(|bit| if mode & (1 << (8 - bit)) != 0 { ['r', 'w', 'x'][bit % 3] } else { '-' }).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quotes_paths_for_the_shell_only_when_needed() {
        assert_eq!(shell_quote("/var/log/syslog"), "/var/log/syslog");
        assert_eq!(shell_quote("/tmp/a b"), "'/tmp/a b'");
        assert_eq!(shell_quote("/tmp/it's"), r"'/tmp/it'\''s'");
        assert_eq!(shell_quote("/tmp/$HOME;rm"), "'/tmp/$HOME;rm'");
    }

    #[test]
    fn a_short_column_keeps_two_thirds_for_the_tree() {
        assert_eq!(transfers_max_height(120.0), 40.0);
        assert_eq!(transfers_max_height(900.0), 300.0);
        assert_eq!(transfers_max_height(-8.0), 0.0);
    }

    #[test]
    fn formats_sizes_modes_and_dates() {
        assert_eq!(human_size(512), "512 B");
        assert_eq!(human_size(1536), "1,5 KB");
        assert_eq!(human_size(1 << 30), "1,0 GB");
        assert_eq!(mode_string(0o754), "rwxr-xr--");
        assert_eq!(date(Some(0)), "1970-01-01 00:00");
    }

    #[test]
    fn local_names_do_not_overwrite_existing_files() {
        let dir = std::env::temp_dir().join(format!("shellview-unique-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        assert_eq!(unique_local(&dir, "a.txt"), dir.join("a.txt"));
        std::fs::write(dir.join("a.txt"), "").unwrap();
        std::fs::write(dir.join("a (2).txt"), "").unwrap();
        assert_eq!(unique_local(&dir, "a.txt"), dir.join("a (3).txt"));
        std::fs::write(dir.join(".bashrc"), "").unwrap();
        assert_eq!(unique_local(&dir, ".bashrc"), dir.join(".bashrc (2)"));
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn uploads_keep_the_folder_structure() {
        let dir = std::env::temp_dir().join(format!("shellview-upload-{}", std::process::id()));
        std::fs::create_dir_all(dir.join("pasta/sub")).unwrap();
        std::fs::write(dir.join("pasta/a.txt"), "a").unwrap();
        std::fs::write(dir.join("pasta/sub/b.txt"), "b").unwrap();
        let remotes: Vec<String> = upload_requests(&dir.join("pasta"), "/tmp")
            .unwrap()
            .into_iter()
            .map(|request| request.remote)
            .collect();
        assert_eq!(remotes, ["/tmp/pasta/a.txt", "/tmp/pasta/sub/b.txt"]);
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
