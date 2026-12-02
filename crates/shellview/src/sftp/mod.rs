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
use crate::icons::{self, Icon};
use crate::{bar, menu, style, theme};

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
    /// "Abrir como raiz": the tree starts at the folder.
    Root(String),
    Sort(Sort),
    Edit(Entry),
    Download(Entry),
    Dialog(Dialog),
    CopyPath(String),
}

/// The columns of the tree besides the name, `FS_COLS` of the mockup.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Sort {
    Name,
    Size,
    Modified,
    Permissions,
    Owner,
}

const COLUMNS: [Sort; 4] = [Sort::Size, Sort::Modified, Sort::Permissions, Sort::Owner];

impl Sort {
    fn width(self) -> f32 {
        match self {
            Sort::Name => 0.0,
            Sort::Size => 64.0,
            Sort::Modified => 116.0,
            Sort::Permissions => 84.0,
            Sort::Owner => 72.0,
        }
    }

    fn title(self) -> String {
        match self {
            Sort::Name => t!("sftp-column-name"),
            Sort::Size => t!("sftp-column-size"),
            Sort::Modified => t!("sftp-column-modified"),
            Sort::Permissions => t!("sftp-column-permissions"),
            Sort::Owner => t!("sftp-column-owner"),
        }
    }

    /// The text of `entry` in this column.
    fn text(self, entry: &Entry) -> String {
        match self {
            Sort::Name => entry.name.clone(),
            Sort::Size if entry.kind == EntryKind::Dir => String::new(),
            Sort::Size => human_size(entry.size),
            Sort::Modified => date(entry.modified),
            Sort::Permissions => entry.mode.map(mode_string).unwrap_or_default(),
            Sort::Owner => match (entry.uid, entry.gid) {
                (Some(uid), Some(gid)) => format!("{uid}:{gid}"),
                _ => String::new(),
            },
        }
    }
}

/// Folders first, then by `key`, backwards when not `ascending`.
fn sorted<'a>(entries: &'a [Entry], key: Sort, ascending: bool) -> Vec<&'a Entry> {
    let mut entries: Vec<&Entry> = entries.iter().collect();
    entries.sort_by(|a, b| {
        let folders = (b.kind == EntryKind::Dir).cmp(&(a.kind == EntryKind::Dir));
        let order = match key {
            Sort::Name => a.name.to_lowercase().cmp(&b.name.to_lowercase()),
            Sort::Size => a.size.cmp(&b.size),
            Sort::Modified => a.modified.cmp(&b.modified),
            Sort::Permissions => a.mode.cmp(&b.mode),
            Sort::Owner => (a.uid, a.gid).cmp(&(b.uid, b.gid)),
        };
        folders.then(if ascending { order } else { order.reverse() })
    });
    entries
}

/// `dir` and each folder between it and `path`, the last one included.
fn chain(root: &str, path: &str) -> Vec<String> {
    let mut folders = Vec::new();
    let mut current = path.to_string();
    while current != root && current.len() > root.len() && current.starts_with(root) {
        folders.push(current.clone());
        current = sftp::parent(&current);
    }
    folders.reverse();
    folders
}

type Cache = Arc<tokio::sync::Mutex<Option<Arc<Sftp>>>>;

pub struct SftpColumn {
    link: Arc<Link>,
    runtime: Handle,
    session: Cache,
    tx: Sender<Reply>,
    rx: Receiver<Reply>,
    ctx: egui::Context,
    /// Where the tree starts, `/` until "Abrir como raiz".
    root: Option<String>,
    /// The folder of the path field, open in the tree.
    path: Option<String>,
    path_input: String,
    sort: (Sort, bool),
    /// Size, modified, permissions and owner shown.
    columns: [bool; 4],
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
            path: None,
            path_input: String::new(),
            sort: (Sort::Name, true),
            columns: [true, false, false, false],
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

    /// The tree starts at `path`, open there.
    fn set_root(&mut self, path: String) {
        self.expanded.clear();
        self.dirs.clear();
        self.load(&path);
        self.root = Some(path.clone());
        self.go(path);
    }

    /// Opens `path` in the tree, with each folder above it, and shows it in
    /// the path field, as `fsGo` of the mockup. A folder outside the root
    /// takes the tree back to `/`.
    fn go(&mut self, path: String) {
        let root = self.root.clone().unwrap_or_else(|| "/".into());
        if path != root && chain(&root, &path).is_empty() {
            self.expanded.clear();
            self.dirs.clear();
            self.root = Some("/".into());
            self.load("/");
            return self.go(path);
        }
        if !self.dirs.contains_key(&root) {
            self.load(&root);
        }
        for folder in chain(&root, &path) {
            self.expanded.insert(folder.clone());
            if !matches!(self.dirs.get(&folder), Some(Listing::Loaded(_))) {
                self.load(&folder);
            }
        }
        self.path_input = path.clone();
        self.selected = Some(path.clone());
        self.path = Some(path);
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
            if self.path.as_ref() != Some(&cwd) {
                self.go(cwd);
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

    /// The transfers still under way, as "download de app.log", which a
    /// disconnect would interrupt.
    pub fn busy(&self) -> Vec<String> {
        self.transfers
            .jobs()
            .iter()
            .filter(|job| {
                matches!(job.state, JobState::Waiting | JobState::Running | JobState::Retrying { .. })
            })
            .map(|job| match job.request.direction {
                Direction::Download => t!("sftp-busy-download", name = job.request.name()),
                Direction::Upload => t!("sftp-busy-upload", name = job.request.name()),
            })
            .collect()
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
                    self.root = Some("/".into());
                    self.go(path);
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
            None => self.path.clone().or_else(|| self.root.clone()),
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
        let theme = theme::current(ui.ctx());
        ui.spacing_mut().item_spacing.y = 0.0;
        egui::Frame::NONE
            .inner_margin(egui::Margin::same(style::SPACE_2 as i8))
            .show(ui, |ui| self.path_bar(ui));
        let mut actions = Vec::new();
        if let Some(root) = self.root.clone().filter(|root| root != "/") {
            self.root_bar(ui, &root, &mut actions);
        }
        if let Some(error) = self.error.clone() {
            ui.horizontal(|ui| {
                ui.add_space(style::SPACE_2);
                if bar::button(ui, Icon::X, None, false, &t!("sftp-dismiss-error")).clicked() {
                    self.error = None;
                }
                ui.add(
                    egui::Label::new(
                        egui::RichText::new(error).color(theme.danger.color32()).size(style::TEXT_CAPTION),
                    )
                    .wrap(),
                );
            });
        }
        let transfers_max = transfers_max_height(ui.available_height());
        egui::Panel::bottom("sftp-transfers")
            .resizable(true)
            .frame(egui::Frame::NONE.fill(theme.panel.color32()))
            .default_size(style::TRANSFERS_PANEL.min(transfers_max))
            .size_range(style::COLUMN_BAR_HEIGHT.min(transfers_max)..=transfers_max)
            .show(ui, |ui| self.transfers_ui(ui));
        let shown: Vec<Sort> =
            COLUMNS.iter().zip(self.columns).filter(|(_, on)| *on).map(|(sort, _)| *sort).collect();
        self.header(ui, &shown, &mut actions);
        egui::ScrollArea::both().auto_shrink(false).show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 0.0;
            if let Some(root) = self.root.clone() {
                self.rows(ui, &root, 0, &shown, &mut actions);
            } else {
                ui.add_space(style::SPACE_2);
                ui.horizontal(|ui| {
                    ui.add_space(style::SPACE_2);
                    ui.weak(t!("sftp-opening"));
                });
            }
        });
        let typing = ui.ctx().egui_wants_keyboard_input();
        let pointer_in = ui.ctx().pointer_hover_pos().is_some_and(|pos| column.contains(pos));
        if pointer_in
            && !typing
            && ui.input_mut(|input| input.consume_key(egui::Modifiers::NONE, egui::Key::F2))
            && let Some(entry) = self.selected.as_deref().and_then(|path| self.find(path))
        {
            actions
                .push(Action::Dialog(Dialog::Rename { path: entry.path.clone(), name: entry.name.clone() }));
        }
        for action in actions {
            self.apply(ui.ctx(), action);
        }
        self.files_from_system(ui, column);
        self.dialog_ui(ui.ctx());
    }

    /// `.root-bar`: the tree starts elsewhere than `/`, with the way back.
    fn root_bar(&self, ui: &mut egui::Ui, root: &str, actions: &mut Vec<Action>) {
        let theme = theme::current(ui.ctx());
        ui.horizontal(|ui| {
            ui.set_height(bar::SQUARE);
            ui.add_space(style::SPACE_2);
            ui.spacing_mut().item_spacing.x = 6.0;
            let (rect, _) = ui.allocate_exact_size(egui::Vec2::splat(bar::ICON), egui::Sense::hover());
            icons::paint(ui.painter(), rect, Icon::Folder, theme.text_weak.color32());
            ui.label(
                egui::RichText::new(t!("sftp-root"))
                    .size(style::TEXT_CAPTION)
                    .color(theme.text_weak.color32()),
            );
            ui.label(
                egui::RichText::new(root).monospace().size(style::TEXT_CAPTION).color(theme.text.color32()),
            );
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.add_space(style::SPACE_2);
                if bar::button_text(ui, &t!("sftp-root-back"), "").clicked() {
                    actions.push(Action::Root("/".into()));
                }
            });
        });
    }

    /// The tools of the SFTP column bar, right to left as in `sftpCol` of
    /// the mockup: up, refresh, upload and the menu.
    pub fn toolbar(&mut self, ui: &mut egui::Ui) {
        let more = bar::button(ui, Icon::More, None, false, &t!("sftp-more"));
        egui::Popup::menu(&more).close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside).show(|ui| {
            let dir = self.target_dir();
            let base =
                dir.as_deref().map(|dir| sftp::file_name(dir).to_string()).filter(|name| !name.is_empty());
            let label = t!("sftp-new-folder-in", dir = base.unwrap_or_else(|| "/".into()));
            if menu::item(ui, &label, menu::Item::new(Icon::Plus).enabled(dir.is_some())).clicked()
                && let Some(dir) = dir
            {
                self.dialog = Some(Dialog::NewFolder { parent: dir, name: String::new() });
            }
            menu::separator(ui);
            if menu::check(ui, &t!("sftp-hidden-hint"), self.show_hidden).clicked() {
                self.show_hidden = !self.show_hidden;
            }
            let can_follow = self.followed.is_some() || !self.follow_terminal;
            let follow = ui
                .add_enabled_ui(can_follow, |ui| {
                    menu::check(ui, &t!("sftp-follow-hint"), self.follow_terminal)
                })
                .inner
                .on_disabled_hover_text(t!("sftp-follow-unavailable"));
            if follow.clicked() {
                self.follow_terminal = !self.follow_terminal;
                // Picks up the terminal's directory on the next frame.
                self.followed = None;
            }
            menu::head(ui, None, &t!("sftp-columns"));
            for (index, sort) in COLUMNS.iter().enumerate() {
                if menu::check(ui, &sort.title(), self.columns[index]).clicked() {
                    self.columns[index] = !self.columns[index];
                }
            }
        });
        if bar::button(
            ui,
            Icon::Upload,
            None,
            false,
            &t!("sftp-upload-to", dir = self.target_dir().unwrap_or_default()),
        )
        .clicked()
            && let Some(dir) = self.target_dir()
        {
            self.dialog = Some(Dialog::Upload { dir, local: String::new() });
        }
        if bar::button(ui, Icon::Refresh, None, false, &t!("sftp-refresh")).clicked() {
            self.refresh();
        }
        if bar::button(ui, Icon::Up, None, false, &t!("sftp-up-hint")).clicked()
            && let Some(path) = self.path.clone()
        {
            self.go(sftp::parent(&path));
        }
    }

    /// The remote folder field under the bar (`.path` of the mockup): 24
    /// points high, in mono.
    fn path_bar(&mut self, ui: &mut egui::Ui) {
        let path = bar::field(
            ui,
            egui::TextEdit::singleline(&mut self.path_input)
                .font(style::monospace(style::TEXT_MONO))
                .desired_width(f32::INFINITY)
                .hint_text(t!("sftp-path-hint")),
        )
        .on_hover_text(t!("sftp-path-tip"));
        if path.lost_focus()
            && ui.input(|input| input.key_pressed(egui::Key::Enter))
            && !self.path_input.is_empty()
        {
            self.go(self.path_input.trim_end_matches('/').to_string().max("/".to_string()));
        }
    }

    /// The 24 point head of the tree: "Nome" and the other columns shown,
    /// each sorting the tree on click, with an arrow on the one in use.
    fn header(&self, ui: &mut egui::Ui, shown: &[Sort], actions: &mut Vec<Action>) {
        let theme = theme::current(ui.ctx());
        let (rect, _) =
            ui.allocate_exact_size(egui::vec2(ui.available_width(), TREE_ROW), egui::Sense::hover());
        let mut right = rect.right() - style::SPACE_2;
        let mut cells: Vec<(Sort, egui::Rect)> = shown
            .iter()
            .rev()
            .map(|&sort| {
                let cell = egui::Rect::from_x_y_ranges(right - sort.width()..=right, rect.y_range());
                right = cell.left() - style::SPACE_2;
                (sort, cell)
            })
            .collect();
        cells.push((
            Sort::Name,
            egui::Rect::from_x_y_ranges(rect.left() + style::SPACE_2..=right, rect.y_range()),
        ));
        for (sort, cell) in cells {
            let response =
                ui.interact(cell, ui.scope_id().with(("sftp-sort", sort as u8)), egui::Sense::click());
            let active = self.sort.0 == sort;
            let color = if response.hovered() || active { theme.text_strong } else { theme.text_weak };
            let mut title = sort.title();
            if active {
                title.push_str(if self.sort.1 { " ↑" } else { " ↓" });
            }
            let font = egui::FontId::new(style::TEXT_CAPTION, style::medium());
            let align =
                if sort == Sort::Name { egui::Align2::LEFT_CENTER } else { egui::Align2::RIGHT_CENTER };
            let at = if sort == Sort::Name { cell.left_center() } else { cell.right_center() };
            ui.painter().text(at, align, title, font, color.color32());
            if response.on_hover_text(t!("sftp-sort-hint")).clicked() {
                actions.push(Action::Sort(sort));
            }
        }
    }

    fn rows(
        &mut self,
        ui: &mut egui::Ui,
        dir: &str,
        depth: usize,
        shown: &[Sort],
        actions: &mut Vec<Action>,
    ) {
        let note = |ui: &mut egui::Ui, text: String, color: egui::Color32| {
            ui.horizontal(|ui| {
                ui.set_height(TREE_ROW);
                ui.add_space(style::SPACE_2 + (depth + 1) as f32 * style::TREE_INDENT + bar::ICON);
                ui.label(egui::RichText::new(text).size(style::TEXT_CAPTION).color(color));
            });
        };
        let theme = theme::current(ui.ctx());
        let entries = match self.dirs.get(dir) {
            Some(Listing::Loaded(entries)) => entries.clone(),
            Some(Listing::Failed(error)) => return note(ui, error.clone(), theme.danger.color32()),
            Some(Listing::Loading) | None => return note(ui, t!("sftp-loading"), theme.text_weak.color32()),
        };
        let visible: Vec<&Entry> = sorted(&entries, self.sort.0, self.sort.1)
            .into_iter()
            .filter(|entry| self.show_hidden || !entry.is_hidden())
            .collect();
        if visible.is_empty() {
            note(ui, t!("sftp-empty"), theme.text_weak.color32());
        }
        for entry in visible {
            let expanded = self.expanded.contains(&entry.path);
            self.row(ui, entry, depth, expanded, shown, actions);
            if expanded {
                self.rows(ui, &entry.path, depth + 1, shown, actions);
            }
        }
    }

    /// A row of `.ftree`: 24 points, 14 of indent per level, the arrow of a
    /// folder, its icon, the name and the columns in mono at the right.
    fn row(
        &self,
        ui: &mut egui::Ui,
        entry: &Entry,
        depth: usize,
        expanded: bool,
        shown: &[Sort],
        actions: &mut Vec<Action>,
    ) {
        let theme = theme::current(ui.ctx());
        let dir = entry.kind == EntryKind::Dir;
        let width = ui.available_width().max(self.min_width(shown));
        let (rect, response) =
            ui.allocate_exact_size(egui::vec2(width, TREE_ROW), egui::Sense::click_and_drag());
        let selected = self.selected.as_ref() == Some(&entry.path);
        let hovered = response.hovered();
        let painter = ui.painter();
        if selected || hovered {
            let fill = if selected { theme.selection } else { theme.hover };
            painter.rect_filled(rect, 0.0, fill.color32());
        }
        let color = if selected || hovered { theme.text_strong } else { theme.text };
        let y = rect.center().y;
        let mut x = rect.left() + style::SPACE_2 + depth as f32 * style::TREE_INDENT;
        let arrow =
            egui::Rect::from_center_size(egui::pos2(x + bar::ICON / 2.0, y), egui::Vec2::splat(bar::ICON));
        if dir {
            let toggle = ui.interact(arrow.expand(4.0), response.id.with("toggle"), egui::Sense::click());
            let icon = if expanded { Icon::Down } else { Icon::Right };
            icons::paint(painter, arrow, icon, theme.text_weak.color32());
            if toggle.clicked() {
                actions.push(Action::Toggle(entry.path.clone()));
            }
        }
        x = arrow.right() + 6.0;
        let kind =
            egui::Rect::from_center_size(egui::pos2(x + bar::ICON / 2.0, y), egui::Vec2::splat(bar::ICON));
        icons::paint(painter, kind, if dir { Icon::Folder } else { Icon::File }, theme.text_weak.color32());
        x = kind.right() + 6.0;
        let mut right = rect.right() - style::SPACE_2;
        for &sort in shown.iter().rev() {
            let text = sort.text(entry);
            painter.text(
                egui::pos2(right, y),
                egui::Align2::RIGHT_CENTER,
                text,
                style::monospace(style::TEXT_MONO),
                theme.text_weak.color32(),
            );
            right -= sort.width() + style::SPACE_2;
        }
        let name = if entry.symlink { format!("{} →", entry.name) } else { entry.name.clone() };
        let mut job = egui::text::LayoutJob::simple_singleline(
            name,
            style::proportional(style::TEXT_CAPTION),
            color.color32(),
        );
        job.wrap = egui::text::TextWrapping::truncate_at_width((right - x).max(style::SPACE_6));
        let galley = painter.layout_job(job);
        painter.galley(egui::pos2(x, y - galley.size().y / 2.0), galley, color.color32());
        components::focus_ring(ui, &response, -style::STROKE_FOCUS);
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
                EntryKind::Dir => Action::Toggle(entry.path.clone()),
                _ => Action::Edit(entry.clone()),
            });
        }
        response.dnd_set_drag_payload(RemotePath(entry.path.clone()));
        if response.dragged() {
            drag_label(ui.ctx(), &entry.name);
        }
        response.context_menu(|ui| self.menu(ui, entry, actions));
    }

    /// Narrowest row: the name and the columns shown, so the tree scrolls
    /// sideways instead of cutting them.
    fn min_width(&self, shown: &[Sort]) -> f32 {
        2.0 * style::SPACE_2 + 160.0 + shown.iter().map(|sort| sort.width() + style::SPACE_2).sum::<f32>()
    }

    /// `fsMenu` of the mockup: the name, then what can be done with it.
    fn menu(&self, ui: &mut egui::Ui, entry: &Entry, actions: &mut Vec<Action>) {
        let dir = entry.kind == EntryKind::Dir;
        menu::head(ui, None, &entry.name);
        if dir && menu::item(ui, &t!("sftp-menu-open-as-root"), menu::Item::new(Icon::Folder)).clicked() {
            actions.push(Action::Root(entry.path.clone()));
        }
        if !dir && menu::item(ui, &t!("sftp-menu-open-in-editor"), menu::Item::new(Icon::Edit)).clicked() {
            actions.push(Action::Edit(entry.clone()));
        }
        if dir {
            if menu::item(ui, &t!("sftp-menu-upload-here"), menu::Item::new(Icon::Upload)).clicked() {
                actions
                    .push(Action::Dialog(Dialog::Upload { dir: entry.path.clone(), local: String::new() }));
            }
            if menu::item(ui, &t!("sftp-menu-new-folder"), menu::Item::new(Icon::Plus)).clicked() {
                actions.push(Action::Dialog(Dialog::NewFolder {
                    parent: entry.path.clone(),
                    name: String::new(),
                }));
            }
        }
        let download = t!("sftp-download-in", dir = home_short(&self.download_dir));
        if menu::item(ui, &download, menu::Item::new(Icon::Download)).clicked() {
            actions.push(Action::Download(entry.clone()));
        }
        if menu::item(ui, &t!("sftp-menu-rename"), menu::Item::new(Icon::Edit).shortcut("F2")).clicked() {
            actions
                .push(Action::Dialog(Dialog::Rename { path: entry.path.clone(), name: entry.name.clone() }));
        }
        if menu::item(ui, &t!("sftp-menu-permissions"), menu::Item::new(Icon::Key)).clicked() {
            let mode = entry.mode.unwrap_or(0);
            let uid = entry.uid.map(|uid| uid.to_string()).unwrap_or_default();
            let gid = entry.gid.map(|gid| gid.to_string()).unwrap_or_default();
            actions.push(Action::Dialog(Dialog::Permissions {
                path: entry.path.clone(),
                mode,
                octal: format!("{:03o}", mode & 0o777),
                original: (mode, uid.clone(), gid.clone()),
                uid,
                gid,
            }));
        }
        if menu::item(ui, &t!("sftp-menu-copy-path"), menu::Item::new(Icon::Copy)).clicked() {
            actions.push(Action::CopyPath(entry.path.clone()));
        }
        menu::separator(ui);
        if menu::item(ui, &t!("sftp-menu-delete"), menu::Item::new(Icon::Trash).danger()).clicked() {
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
                self.selected = Some(path);
            }
            Action::Root(path) => {
                self.follow_terminal = false;
                self.set_root(path);
            }
            Action::Sort(sort) => {
                self.sort = if self.sort.0 == sort { (sort, !self.sort.1) } else { (sort, true) };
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

    /// `.transfers` of the mockup: a 32 point bar with the title, how many
    /// run, failed and ended, and "Limpar"; then one item per job.
    fn transfers_ui(&mut self, ui: &mut egui::Ui) {
        let theme = theme::current(ui.ctx());
        let jobs = self.transfers.jobs();
        let running = jobs
            .iter()
            .filter(|job| {
                matches!(job.state, JobState::Waiting | JobState::Running | JobState::Retrying { .. })
            })
            .count();
        let failed =
            jobs.iter().filter(|job| matches!(job.state, JobState::Failed(_) | JobState::Cancelled)).count();
        let done = jobs.iter().filter(|job| job.state == JobState::Done).count();
        let (rect, _) = ui.allocate_exact_size(
            egui::vec2(ui.available_width(), style::COLUMN_BAR_HEIGHT),
            egui::Sense::hover(),
        );
        let painter = ui.painter();
        painter.hline(
            rect.x_range(),
            rect.top() + 0.5,
            egui::Stroke::new(style::STROKE_THIN, theme.border.color32()),
        );
        painter.hline(
            rect.x_range(),
            rect.bottom() - 0.5,
            egui::Stroke::new(style::STROKE_THIN, theme.border.color32()),
        );
        let inner = rect.shrink2(egui::vec2(style::SPACE_3, 0.0));
        let mut bar_ui = ui.new_child(
            egui::UiBuilder::new().max_rect(inner).layout(egui::Layout::left_to_right(egui::Align::Center)),
        );
        bar_ui.spacing_mut().item_spacing.x = style::SPACE_2;
        bar_ui.label(
            egui::RichText::new(t!("sftp-transfers"))
                .font(style::strong(style::TEXT_CAPTION))
                .color(theme.text_strong.color32()),
        );
        let parts: Vec<String> = [
            (running, t!("sftp-transfers-running", count = running)),
            (failed, t!("sftp-transfers-failed", count = failed)),
            (done, t!("sftp-transfers-done", count = done)),
        ]
        .into_iter()
        .filter(|(count, _)| *count > 0)
        .map(|(_, text)| text)
        .collect();
        let summary = if parts.is_empty() { t!("sftp-transfers-none") } else { parts.join(", ") };
        bar_ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if done > 0 && bar::button_text(ui, &t!("sftp-clear"), &t!("sftp-clear-hint")).clicked() {
                self.transfers.clear_finished();
            }
            ui.add(
                egui::Label::new(
                    egui::RichText::new(summary).size(style::TEXT_CAPTION).color(theme.text_weak.color32()),
                )
                .truncate(),
            );
        });
        egui::ScrollArea::vertical().id_salt("sftp-jobs").auto_shrink(false).show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 0.0;
            if jobs.is_empty() && self.edits.is_empty() {
                egui::Frame::NONE.inner_margin(egui::Margin::symmetric(12, 8)).show(ui, |ui| {
                    ui.add(
                        egui::Label::new(
                            egui::RichText::new(t!("sftp-transfers-empty"))
                                .size(style::TEXT_CAPTION)
                                .color(theme.text_weak.color32()),
                        )
                        .wrap(),
                    );
                });
            }
            for job in jobs.iter().rev() {
                self.job_ui(ui, job);
            }
            self.edits_ui(ui);
        });
    }

    /// One transfer: icon, name in mono and its button, a thin bar and
    /// what came of it.
    fn job_ui(&mut self, ui: &mut egui::Ui, job: &shellview_ssh::transfer::Job) {
        let theme = theme::current(ui.ctx());
        let download = job.request.direction == Direction::Download;
        egui::Frame::NONE.inner_margin(egui::Margin::symmetric(12, 6)).show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = style::SPACE_1;
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 6.0;
                let (rect, _) = ui.allocate_exact_size(egui::Vec2::splat(bar::ICON), egui::Sense::hover());
                let icon = if download { Icon::Download } else { Icon::Upload };
                icons::paint(ui.painter(), rect, icon, theme.text.color32());
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    match &job.state {
                        JobState::Failed(_) | JobState::Cancelled => {
                            if bar::button_text(ui, &t!("sftp-retry"), "").clicked() {
                                self.transfers.retry(job.id);
                            }
                        }
                        JobState::Done if download => {
                            if bar::button_text(ui, &t!("sftp-open-folder"), &t!("sftp-open-folder-hint"))
                                .clicked()
                            {
                                let folder =
                                    job.request.local.parent().unwrap_or(Path::new(&self.download_dir));
                                self.error = edit::open_with_system(folder).err();
                            }
                        }
                        JobState::Done => {}
                        _ => {
                            if bar::button_text(ui, &t!("sftp-cancel-job"), "").clicked() {
                                self.transfers.cancel(job.id);
                            }
                        }
                    }
                    ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                        let name = egui::RichText::new(job.request.name())
                            .monospace()
                            .size(style::TEXT_CAPTION)
                            .color(theme.text_strong.color32());
                        ui.add(egui::Label::new(name).truncate()).on_hover_text(format!(
                            "{}\n{}",
                            job.request.remote,
                            job.request.local.display()
                        ));
                    });
                });
            });
            let fraction = match job.total {
                Some(total) if total > 0 => job.done as f32 / total as f32,
                Some(_) => 1.0,
                None => 0.0,
            };
            let failed = matches!(job.state, JobState::Failed(_));
            let fill = match job.state {
                JobState::Done => theme.ok,
                JobState::Failed(_) | JobState::Cancelled => theme.danger,
                _ => theme.accent,
            };
            let (track, _) =
                ui.allocate_exact_size(egui::vec2(ui.available_width(), 4.0), egui::Sense::hover());
            ui.painter().rect_filled(track, 2.0, theme.border.color32());
            let filled = egui::Rect::from_min_size(
                track.min,
                egui::vec2(track.width() * fraction.clamp(0.0, 1.0), track.height()),
            );
            ui.painter().rect_filled(filled, 2.0, fill.color32());
            let target = if download {
                home_short(
                    &job.request.local.parent().map(|dir| dir.display().to_string()).unwrap_or_default(),
                )
            } else {
                sftp::parent(&job.request.remote)
            };
            let status = match &job.state {
                JobState::Waiting => t!("sftp-job-waiting"),
                JobState::Running => {
                    let done = human_size(job.done);
                    let total = job.total.map(human_size).unwrap_or_else(|| "?".into());
                    match job.resumed_from {
                        Some(from) => t!(
                            "sftp-job-progress-resumed",
                            done = done,
                            total = total,
                            from = human_size(from)
                        ),
                        None => t!("sftp-job-progress", done = done, total = total),
                    }
                }
                JobState::Retrying { attempt, error } => {
                    t!("sftp-job-retrying", error = error.as_str(), attempt = *attempt)
                }
                JobState::Done => t!("sftp-job-done", size = human_size(job.done), dir = target),
                JobState::Failed(error) => t!("sftp-job-failed", error = error.as_str()),
                JobState::Cancelled => t!("sftp-job-cancelled"),
            };
            let color = if failed { theme.danger } else { theme.text_weak };
            ui.add(
                egui::Label::new(
                    egui::RichText::new(status).size(style::TEXT_CAPTION).color(color.color32()),
                )
                .wrap(),
            );
        });
        let rect = ui.min_rect();
        ui.painter().hline(
            rect.x_range(),
            ui.cursor().top() - 0.5,
            egui::Stroke::new(style::STROKE_THIN, theme.border.color32()),
        );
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

    /// The windows of the column in the dialog frame of the mockup: 44
    /// point head with icon and X, body, and Cancelar before the action at
    /// the right.
    fn dialog_ui(&mut self, ctx: &egui::Context) {
        let Some(dialog) = &mut self.dialog else { return };
        let theme = theme::current(ctx);
        let mut close = false;
        let mut confirm = false;
        let (icon, title, width) = match dialog {
            Dialog::NewFolder { .. } => (Icon::Plus, t!("sftp-new-folder-title"), style::DIALOG_S),
            Dialog::Rename { .. } => (Icon::Edit, t!("sftp-rename-title"), style::DIALOG_S),
            Dialog::Delete { .. } => (Icon::Trash, t!("sftp-delete-title"), style::DIALOG_S),
            Dialog::Permissions { .. } => (Icon::Key, t!("sftp-permissions-title"), style::DIALOG_M),
            Dialog::Upload { .. } => (Icon::Upload, t!("sftp-upload-title"), style::DIALOG_M),
        };
        let count = match dialog {
            Dialog::Delete { path, dir: true } => match self.dirs.get(path.as_str()) {
                Some(Listing::Loaded(entries)) => Some(entries.len()),
                _ => None,
            },
            _ => None,
        };
        let modal = components::dialog(ctx, egui::Id::unique("sftp-dialog"), width, |ui| {
            close |= components::dialog_header(ui, icon, &title, None, true);
            components::dialog_body(ui, |ui| match dialog {
                Dialog::NewFolder { parent, name } => {
                    in_folder(ui, parent);
                    confirm |= text_field(ui, name);
                }
                Dialog::Rename { path, name } => {
                    in_folder(ui, path);
                    confirm |= text_field(ui, name);
                }
                Dialog::Delete { path, dir } => {
                    let mut job = egui::text::LayoutJob::default();
                    let plain =
                        egui::TextFormat::simple(style::proportional(style::TEXT_BODY), theme.text.color32());
                    let mono = egui::TextFormat::simple(
                        style::monospace(style::TEXT_BODY),
                        theme.text_strong.color32(),
                    );
                    let (before, after) = match (*dir, count) {
                        (true, Some(count)) => {
                            (t!("sftp-delete-before"), t!("sftp-delete-folder-after", count = count))
                        }
                        (true, None) => (t!("sftp-delete-before"), t!("sftp-delete-folder-after-unknown")),
                        (false, _) => (t!("sftp-delete-before"), t!("sftp-delete-file-after")),
                    };
                    job.append(&before, 0.0, plain.clone());
                    job.append(path, 0.0, mono);
                    job.append(&after, 0.0, plain);
                    job.wrap.max_width = ui.available_width();
                    ui.label(job);
                    components::note(ui, &t!("sftp-delete-no-trash"));
                }
                Dialog::Permissions { path, mode, octal, uid, gid, .. } => {
                    egui::Frame::NONE
                        .fill(theme.panel.color32())
                        .stroke(egui::Stroke::new(style::STROKE_THIN, theme.border.color32()))
                        .corner_radius(style::RADIUS_M)
                        .inner_margin(egui::Margin::symmetric(8, 6))
                        .show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            mono_label(ui, path, theme.text_strong.color32());
                        });
                    permissions_grid(ui, mode, octal);
                    egui::Grid::new("sftp-owner")
                        .num_columns(2)
                        .spacing([style::SPACE_4, style::SPACE_2])
                        .min_col_width(104.0)
                        .show(ui, |ui| {
                            ui.label(t!("sftp-owner"));
                            components::field(
                                ui,
                                egui::TextEdit::singleline(uid).desired_width(style::FIELD_PORT),
                                None,
                            );
                            ui.end_row();
                            ui.label(t!("sftp-group"));
                            components::field(
                                ui,
                                egui::TextEdit::singleline(gid).desired_width(style::FIELD_PORT),
                                None,
                            );
                            ui.end_row();
                        });
                    components::note(ui, &t!("sftp-owner-note"));
                }
                Dialog::Upload { dir, local } => {
                    in_folder(ui, dir);
                    ui.label(t!("sftp-upload-local"));
                    confirm |= text_field(ui, local);
                }
            });
            components::dialog_footer(
                ui,
                |_| {},
                |ui| {
                    close |= ui.add(components::button(t!("sftp-cancel"))).clicked();
                    let action = match dialog {
                        Dialog::Delete { .. } => components::danger(t!("sftp-delete")),
                        Dialog::Upload { .. } => components::primary(t!("sftp-upload-send")),
                        Dialog::NewFolder { .. } => components::primary(t!("sftp-create")),
                        Dialog::Rename { .. } => components::primary(t!("sftp-rename-apply")),
                        Dialog::Permissions { .. } => components::primary(t!("sftp-apply")),
                    };
                    confirm |= ui.add(action).clicked();
                },
            );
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

/// "em `pasta`" over the field of a window of the column.
fn in_folder(ui: &mut egui::Ui, path: &str) {
    let theme = theme::current(ui.ctx());
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = style::SPACE_1;
        ui.label(egui::RichText::new(t!("sftp-in")).color(theme.text_weak.color32()));
        mono_label(ui, path, theme.text_strong.color32());
    });
}

fn mono_label(ui: &mut egui::Ui, text: &str, color: egui::Color32) {
    ui.add(
        egui::Label::new(egui::RichText::new(text).font(style::monospace(style::TEXT_MONO)).color(color))
            .wrap(),
    );
}

/// The grid of read, write and execute for owner, group and others, and
/// the octal value with the `rwxr-xr-x` it gives.
fn permissions_grid(ui: &mut egui::Ui, mode: &mut u32, octal: &mut String) {
    let theme = theme::current(ui.ctx());
    egui::Grid::new("sftp-permissions")
        .num_columns(4)
        .spacing([style::SPACE_4, style::SPACE_2])
        .min_col_width(64.0)
        .show(ui, |ui| {
            ui.label("");
            for title in
                [t!("sftp-permission-read"), t!("sftp-permission-write"), t!("sftp-permission-execute")]
            {
                ui.label(
                    egui::RichText::new(title).size(style::TEXT_CAPTION).color(theme.text_weak.color32()),
                );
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
                        *octal = format!("{:03o}", *mode & 0o777);
                    }
                }
                ui.end_row();
            }
            ui.label(t!("sftp-octal"));
            ui.horizontal(|ui| {
                let field = egui::TextEdit::singleline(octal)
                    .font(style::monospace(style::TEXT_MONO))
                    .desired_width(style::FIELD_TINY);
                if components::field(ui, field, None).changed()
                    && let Ok(parsed) = u32::from_str_radix(octal.trim(), 8)
                    && parsed <= 0o7777
                {
                    *mode = (*mode & !0o7777) | parsed;
                }
                ui.label(
                    egui::RichText::new(mode_string(*mode)).monospace().color(theme.text_weak.color32()),
                );
            });
            ui.end_row();
        });
}

/// `~/Downloads` for a folder under the home folder.
fn home_short(path: &str) -> String {
    let home = directories::UserDirs::new().map(|dirs| dirs.home_dir().display().to_string());
    match home {
        Some(home) if path.starts_with(&home) && !home.is_empty() => format!("~{}", &path[home.len()..]),
        _ => path.to_string(),
    }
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

/// Rows and head of the tree, `.ftree` of the mockup.
const TREE_ROW: f32 = style::TREE_ROW_HEIGHT;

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
    fn the_tree_opens_each_folder_down_to_the_path() {
        assert_eq!(chain("/", "/home/pdv"), vec!["/home".to_string(), "/home/pdv".to_string()]);
        assert_eq!(
            chain("/home", "/home/pdv/logs"),
            vec!["/home/pdv".to_string(), "/home/pdv/logs".to_string()]
        );
        assert!(chain("/home/pdv", "/etc").is_empty());
        assert!(chain("/", "/").is_empty());
    }

    #[test]
    fn folders_come_first_in_any_order() {
        let entry = |name: &str, kind: EntryKind, size: u64| Entry {
            name: name.into(),
            path: format!("/{name}"),
            kind,
            symlink: false,
            size,
            modified: None,
            mode: None,
            uid: None,
            gid: None,
        };
        let entries = [
            entry("b.log", EntryKind::File, 1),
            entry("logs", EntryKind::Dir, 0),
            entry("A.txt", EntryKind::File, 9),
        ];
        let names = |key, ascending| {
            sorted(&entries, key, ascending).iter().map(|e| e.name.clone()).collect::<Vec<_>>()
        };
        assert_eq!(names(Sort::Name, true), ["logs", "A.txt", "b.log"]);
        assert_eq!(names(Sort::Size, false), ["logs", "A.txt", "b.log"]);
        assert_eq!(names(Sort::Size, true), ["logs", "b.log", "A.txt"]);
    }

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
