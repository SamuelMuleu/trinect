//! Start screen: groups on the left (a rail of icons with `Ctrl+B`), one
//! field that searches and connects, and the connections in sections per
//! group as a Grid of their last screens or as a List. Returns what the user asked for; the app does it.

use std::collections::BTreeSet;
use std::time::{SystemTime, UNIX_EPOCH};

use eframe::egui::{
    self, Align2, Color32, CornerRadius, Key, Modifiers, Pos2, Rect, Sense, Stroke, StrokeKind, vec2,
};

use crate::catalog::{Catalog, Connection, FOLDER_SEPARATOR};
use crate::catalog_list::{self, Filter, QuickTarget, Sort, SortKey};
use crate::components;
use crate::i18n::t;
use crate::icons::{self, Icon};
use crate::port_check::{self, CheckState, CheckView};
use crate::shortcuts::{self, Action};
use crate::snapshot::Gallery;
use crate::style;
use crate::theme::{self, AppTheme};

mod grid;

pub enum CatalogAction {
    Open(String),
    OpenMany(Vec<String>),
    QuickConnect(QuickTarget),
    New,
    Edit(String),
    Duplicate(String),
    /// Asks first; undoable.
    Delete(Vec<String>),
    Move(Vec<String>, String),
    MoveGroup(String, String),
    Rename(String, String),
    RenameGroup(String, String),
    NewFolder(String),
    DeleteFolder(String),
    Favorite(Vec<String>, bool),
    GroupColor(String, Option<[u8; 3]>),
    /// "Credenciais padrão do grupo…" of this group.
    GroupCredential(String),
    Undo,
    Import,
    ImportFrom(crate::import::Source),
    Bulk,
    Export,
    Settings,
    /// Tests the ports of every connection.
    CheckAll,
    /// Tests the ports of the connections right in this group.
    CheckGroup(String),
    /// Open the picked connections in the wall.
    Wall(Vec<String>),
    /// "Executar em várias" with the SSH connections of a group.
    Multi(String),
    CancelCheck,
    /// Sync the team catalog with this id now.
    SyncTeam(String),
    /// A drop a team catalog refused, with the reason to show.
    Denied(String),
    /// "Copiar para o meu catálogo" of a team connection.
    CopyToMine(String),
    /// Puts the host on the clipboard and says so.
    CopyHost(String),
}

/// What the State column says of a connection: the state of its open
/// tab, or else the one of the port check. `Closed` is not checked yet.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum RowState {
    #[default]
    Closed,
    Connected,
    Connecting,
    Failed,
    Checking,
    Up,
    SshOnly,
    Down,
}

impl RowState {
    /// Order of the State column: open sessions first, then up, SSH only
    /// and down, as `sortRank` of the mockup.
    pub fn rank(self) -> u8 {
        match self {
            RowState::Connected => 0,
            RowState::Connecting => 1,
            RowState::Failed => 2,
            RowState::Up => 3,
            RowState::SshOnly => 4,
            RowState::Down => 5,
            RowState::Checking | RowState::Closed => 9,
        }
    }

    pub fn is_session(self) -> bool {
        matches!(self, RowState::Connected | RowState::Connecting | RowState::Failed)
    }

    fn of_check(state: Option<CheckState>) -> Self {
        match state {
            Some(CheckState::Up) => RowState::Up,
            Some(CheckState::SshOnly) => RowState::SshOnly,
            Some(CheckState::Down) => RowState::Down,
            None => RowState::Closed,
        }
    }
}

/// The state filter of the toolbar; it reads the last check, so a check
/// in progress changes neither the filter nor the order.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum StateFilter {
    #[default]
    All,
    Up,
    SshOnly,
    Down,
    Unchecked,
}

impl StateFilter {
    const ALL: [StateFilter; 5] =
        [StateFilter::All, StateFilter::Up, StateFilter::SshOnly, StateFilter::Down, StateFilter::Unchecked];

    fn admits(self, state: Option<CheckState>) -> bool {
        match self {
            StateFilter::All => true,
            StateFilter::Up => state == Some(CheckState::Up),
            StateFilter::SshOnly => state == Some(CheckState::SshOnly),
            StateFilter::Down => state == Some(CheckState::Down),
            StateFilter::Unchecked => state.is_none(),
        }
    }

    fn row_state(self) -> RowState {
        match self {
            StateFilter::All => RowState::Closed,
            StateFilter::Up => RowState::Up,
            StateFilter::SshOnly => RowState::SshOnly,
            StateFilter::Down => RowState::Down,
            StateFilter::Unchecked => RowState::Closed,
        }
    }

    fn short(self) -> String {
        match self {
            StateFilter::All => t!("catalog-state-all-short"),
            StateFilter::Up => t!("catalog-state-up-short"),
            StateFilter::SshOnly => t!("catalog-state-ssh-short"),
            StateFilter::Down => t!("catalog-state-down-short"),
            StateFilter::Unchecked => t!("catalog-state-unchecked-short"),
        }
    }
}

/// What is being dragged: connections or a group.
#[derive(Debug, Clone)]
enum Payload {
    Connections(Vec<String>),
    Group(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum Renaming {
    Connection(String),
    Group(String),
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Column {
    Pick,
    Star,
    Name,
    Host,
    Group,
    State,
    Tags,
    Services,
    LastUsed,
}

/// How the catalog shows the connections.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Home {
    #[default]
    Grid,
    List,
}

#[derive(Default)]
pub struct CatalogView {
    pub home: Home,
    /// The port check of this frame, set by the app before `show`.
    pub checks: CheckView,
    pub state_filter: StateFilter,
    /// Where each tile was drawn last frame, in the order the keys walk.
    tile_rects: Vec<(String, Rect)>,
    pub query: String,
    pub filter: Filter,
    sort: Option<Sort>,
    /// The row with the keyboard cursor.
    pub selected: Option<String>,
    /// The rows picked; one click picks one, `Ctrl` and `Shift` add.
    picked: BTreeSet<String>,
    anchor: Option<String>,
    /// The "Connect to …" row has the cursor.
    quick_selected: bool,
    /// The groups sidebar is a rail of icons.
    pub rail: bool,
    renaming: Option<(Renaming, String)>,
    /// Text of the new group being typed, with its parent.
    new_folder: Option<(String, String)>,
    collapsed: BTreeSet<String>,
    /// Groups closed in the sidebar tree, which hides their subgroups.
    tree_closed: BTreeSet<String>,
    /// The groups the tree shows this frame, in order, for the arrow keys.
    tree_visible: Vec<String>,
    /// The group row the arrow keys moved to, focused when drawn.
    tree_focus: Option<String>,
    scroll_to_cursor: bool,
    last_query: String,
    /// The team being synced, set by the app before `show`.
    pub team_syncing: Option<String>,
}

const RAIL: f32 = 44.0;
/// Space between two rows of the list.
const ROW_GAP: f32 = 1.0;
const SECTION_HEIGHT: f32 = 32.0;
/// Size of the "GROUPS" title over the groups.
const SECTION_TITLE: f32 = 11.0;
const SWATCH: f32 = 10.0;
/// `.state-filter` of the mockup, and its width in a compact toolbar.
const STATE_FILTER_WIDTH: f32 = 176.0;
const STATE_FILTER_COMPACT: f32 = 128.0;
/// Each tree level steps in by this, as `.folder-row` of the mockup.
const TREE_STEP: f32 = 16.0;
/// Room of the open and close arrow before a group's color square.
const CHEVRON_SLOT: f32 = 20.0;
/// Space between the parts of a tree row, the `gap` of `.folder-row`.
const TREE_GAP: f32 = 6.0;
/// Space between a column's edge and its text.
const CELL_PADDING: f32 = 4.0;

impl CatalogView {
    /// The group a new connection goes to.
    pub fn current_folder(&self) -> String {
        match &self.filter {
            Filter::Group(folder) => folder.clone(),
            _ => String::new(),
        }
    }

    pub fn shown<'a>(&self, catalog: &'a Catalog) -> Vec<&'a Connection> {
        let mut shown = catalog_list::visible(catalog, &self.filter, &self.query, self.sort, |_| 0);
        shown.retain(|connection| self.state_filter.admits(self.checks.state(&connection.id)));
        shown
    }

    /// Picks only `id`, as after saving or duplicating it.
    pub fn select(&mut self, id: String) {
        self.picked = BTreeSet::from([id.clone()]);
        self.anchor = Some(id.clone());
        self.selected = Some(id);
        self.scroll_to_cursor = true;
    }

    /// Keys that work here, for the right of the status bar.
    pub fn hint(&self, keys: &shortcuts::Shortcuts) -> String {
        if self.quick_selected {
            t!("catalog-hint-quick")
        } else if self.picked.len() > 1 {
            t!("catalog-hint-many")
        } else if !self.query.trim().is_empty() {
            t!("catalog-hint-search")
        } else {
            t!("catalog-hint", edit = keys.text(Action::Edit), search = keys.text(Action::Search))
        }
    }

    /// The left of the status bar when the catalog has something to say
    /// about the selection or the search; `None` leaves the totals.
    pub fn status(&self, catalog: &Catalog) -> Option<String> {
        if self.picked.len() > 1 {
            return Some(t!("catalog-status-picked", count = self.picked.len()));
        }
        if self.picked.len() == 1
            && let Some(connection) = catalog.connections.iter().find(|c| self.picked.contains(&c.id))
        {
            let last = match connection.last_used {
                Some(_) => last_used(connection.last_used),
                None => t!("catalog-last-never"),
            };
            return Some(t!(
                "catalog-status-one",
                name = connection.name.as_str(),
                host = user_host(connection),
                last = last
            ));
        }
        let query = self.query.trim();
        (!query.is_empty()).then(|| {
            t!(
                "catalog-status-found",
                shown = self.shown(catalog).len(),
                total = catalog.connections.len(),
                query = query
            )
        })
    }

    /// `keyboard` is false while a dialog is open over the screen;
    /// `tab_bar` draws the tabs over the toolbar, right of the groups.
    pub fn show(
        &mut self,
        ui: &mut egui::Ui,
        catalog: &Catalog,
        gallery: &mut Gallery,
        state: &dyn Fn(&str) -> RowState,
        keyboard: bool,
        tab_bar: impl FnOnce(&mut egui::Ui),
    ) -> Option<CatalogAction> {
        let theme = theme::current(ui.ctx());
        let color_of = group_colors(ui, catalog);
        let mut action = None;
        if let Filter::Group(folder) = &self.filter
            && !catalog.folders.contains(folder)
        {
            self.filter = Filter::All;
        }

        let side = egui::Panel::left("catalog-groups")
            .frame(egui::Frame::NONE.fill(theme.panel.color32()).inner_margin(style::SPACE_2 as i8));
        let side = if self.rail {
            side.resizable(false).exact_size(RAIL)
        } else {
            side.resizable(true).default_size(style::FOLDERS_PANEL).size_range(180.0..=360.0)
        };
        side.show(ui, |ui| {
            if self.rail {
                self.rail_ui(ui, catalog, &color_of, &mut action);
            } else {
                self.sidebar_ui(ui, catalog, &color_of, &mut action);
            }
        });

        egui::Panel::top("tab-bar")
            .exact_size(style::TAB_BAR_HEIGHT)
            .resizable(false)
            .frame(egui::Frame::NONE.fill(theme.panel.color32()))
            .show(ui, tab_bar);

        let checks = self.checks.clone();
        let session = state;
        // The session of an open tab wins; without one, the check running
        // now, or else the last result.
        let state = |id: &str| match session(id) {
            open if open.is_session() => open,
            _ if checks.running.contains(id) => RowState::Checking,
            _ => RowState::of_check(checks.state(id)),
        };
        let state_rank = |connection: &Connection| match session(&connection.id) {
            open if open.is_session() => open.rank(),
            _ => RowState::of_check(checks.state(&connection.id)).rank(),
        };
        let mut visible = catalog_list::visible(catalog, &self.filter, &self.query, self.sort, state_rank);
        visible.retain(|connection| self.state_filter.admits(checks.state(&connection.id)));
        let quick = catalog_list::quick_target(&self.query, catalog, visible.len());
        if self.query != self.last_query {
            self.last_query = self.query.clone();
            self.quick_selected = quick.is_some();
        }
        if quick.is_none() {
            self.quick_selected = false;
        }
        self.picked.retain(|id| visible.iter().any(|connection| connection.id == *id));
        if !self.quick_selected
            && !visible.iter().any(|connection| Some(&connection.id) == self.selected.as_ref())
        {
            self.selected = visible.first().map(|connection| connection.id.clone());
        }

        let mut search_id = None;
        egui::Panel::top("catalog-toolbar")
            .frame(egui::Frame::NONE.fill(theme.background.color32()).inner_margin(egui::Margin {
                left: style::SPACE_4 as i8,
                right: style::SPACE_4 as i8,
                top: style::SPACE_3 as i8,
                bottom: style::SPACE_2 as i8,
            }))
            .show(ui, |ui| {
                search_id = Some(self.toolbar_ui(ui, catalog, &mut action));
                ui.add_space(style::SPACE_2);
                ui.horizontal(|ui| {
                    let title = match &self.filter {
                        Filter::All => t!("catalog-all-connections"),
                        Filter::Favorites => t!("catalog-favorites"),
                        Filter::Recent => t!("catalog-recent"),
                        Filter::Ungrouped => t!("catalog-ungrouped"),
                        Filter::Group(folder) => {
                            swatch(ui, color_of(folder));
                            catalog.folder_label(folder)
                        }
                    };
                    ui.label(egui::RichText::new(title).strong().color(theme.text_strong.color32()));
                    let total = catalog.connections.len();
                    let shown = if visible.len() == total {
                        t!("catalog-count", count = total)
                    } else {
                        t!("catalog-shown-of-total", shown = visible.len(), total = total)
                    };
                    ui.label(egui::RichText::new(shown).color(theme.text_weak.color32()));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        check_progress_ui(ui, &theme, &checks, &mut action);
                    });
                });
            });

        if self.picked.len() > 1 {
            egui::Panel::bottom("catalog-batch")
                .frame(
                    egui::Frame::NONE
                        .fill(theme.raised.color32())
                        .stroke(Stroke::new(style::STROKE_THIN, theme.border.color32()))
                        .inner_margin(style::SPACE_2 as i8),
                )
                .show(ui, |ui| self.batch_ui(ui, catalog, &mut action));
        }

        let mut order = Vec::new();
        egui::CentralPanel::default()
            .frame(egui::Frame::NONE.fill(theme.background.color32()).inner_margin(egui::Margin {
                left: style::SPACE_4 as i8,
                right: style::SPACE_4 as i8,
                top: 0,
                bottom: style::SPACE_2 as i8,
            }))
            .show(ui, |ui| {
                if let Some(target) = &quick {
                    self.quick_row_ui(ui, &theme, target, &mut action);
                }
                if visible.is_empty() {
                    self.empty_ui(ui, catalog, quick.is_some(), &mut action);
                    return;
                }
                if self.home == Home::Grid {
                    order =
                        self.grid_ui(ui, catalog, gallery, &theme, &visible, &state, &color_of, &mut action);
                    return;
                }
                let flat = self.filter.is_flat();
                let columns = columns(ui.available_width(), flat);
                self.header_ui(ui, &theme, &columns, &visible);
                egui::ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
                    ui.spacing_mut().item_spacing.y = ROW_GAP;
                    let mut section: Option<&str> = None;
                    for connection in &visible {
                        if !flat && section != Some(connection.folder.as_str()) {
                            section = Some(&connection.folder);
                            let count = visible.iter().filter(|c| c.folder == connection.folder).count();
                            self.section_ui(
                                ui,
                                catalog,
                                &theme,
                                &connection.folder,
                                count,
                                &color_of,
                                &mut action,
                            );
                        }
                        if !flat && self.collapsed.contains(&connection.folder) {
                            continue;
                        }
                        self.row_ui(
                            ui,
                            catalog,
                            &theme,
                            &columns,
                            connection,
                            state(&connection.id),
                            &visible,
                            &mut action,
                        );
                    }
                });
            });

        if keyboard && action.is_none() {
            let walk = if self.home == Home::Grid { &order } else { &visible };
            action = self.keys(ui.ctx(), walk, quick, search_id);
        }
        action
    }

    /// The search field that also connects, then New, Grid and "…".
    fn toolbar_ui(
        &mut self,
        ui: &mut egui::Ui,
        catalog: &Catalog,
        action: &mut Option<CatalogAction>,
    ) -> egui::Id {
        let keys = shortcuts::current(ui.ctx());
        let new_label = t!("catalog-new-connection");
        let compact = ui.available_width() < 520.0;
        let new_width = if compact {
            style::CONTROL_HEIGHT
        } else {
            let galley = ui.painter().layout_no_wrap(
                new_label.clone(),
                style::proportional(style::TEXT_BODY),
                Color32::WHITE,
            );
            galley.size().x + style::ICON_SIZE + style::BUTTON_GAP + 2.0 * style::BUTTON_PADDING
        };
        let view_labels = [t!("catalog-view-grid"), t!("catalog-view-list")];
        let view_width: f32 = view_labels
            .iter()
            .zip([Home::Grid, Home::List])
            .map(|(label, home)| {
                if compact {
                    return style::CONTROL_HEIGHT;
                }
                // The chosen option is in bold, as `components::segmented` draws it.
                let font = if self.home == home {
                    style::strong(style::TEXT_BODY)
                } else {
                    egui::FontId::new(style::TEXT_BODY, style::medium())
                };
                let text = ui.painter().layout_no_wrap(label.clone(), font, Color32::WHITE).size().x;
                text + style::ICON_SIZE + style::BUTTON_GAP + 2.0 * style::BUTTON_PADDING
            })
            .sum();
        let check_label = t!("catalog-check-all");
        let check_width = if compact {
            style::CONTROL_HEIGHT
        } else {
            let font = egui::FontId::new(style::TEXT_BODY, style::medium());
            let text = ui.painter().layout_no_wrap(check_label.clone(), font, Color32::WHITE).size().x;
            text + style::ICON_SIZE + style::BUTTON_GAP + 2.0 * style::BUTTON_PADDING
        };
        let filter_width = if compact { STATE_FILTER_COMPACT } else { STATE_FILTER_WIDTH };
        let buttons = filter_width
            + check_width
            + view_width
            + new_width
            + style::CONTROL_HEIGHT
            // The enabled scope of "Verificar tudo" adds its own gap.
            + 6.0 * style::SPACE_2;
        let has_query = !self.query.is_empty();
        ui.horizontal(|ui| {
            // As the mockup's `.toolbar .search`: grows up to 560 points and
            // leaves the rest of the line to the left of the buttons.
            let width = (ui.available_width() - buttons).clamp(120.0, 560.0);
            let (search, cleared) = components::search_field(
                ui,
                egui::TextEdit::singleline(&mut self.query)
                    .hint_text(t!("catalog-search-hint"))
                    .desired_width(width),
                &keys.text(Action::Search),
                &t!("catalog-clear-search"),
                has_query,
            );
            let search = search.on_hover_text(t!("catalog-search-tooltip"));
            if cleared {
                self.query.clear();
                search.request_focus();
            }
            ui.add_space(style::SPACE_2 + (ui.available_width() - buttons).max(0.0));
            self.state_filter_ui(ui, catalog, filter_width);
            let max = port_check::MAX_PARALLEL;
            let running = self.checks.progress.is_some();
            let check = ui
                .add_enabled_ui(!running, |ui| {
                    if compact {
                        components::icon_button(ui, Icon::Refresh, check_label.clone())
                    } else {
                        ui.add(components::button(check_label.clone()).icon(Icon::Refresh))
                    }
                })
                .inner
                .on_hover_text(t!("catalog-check-all-hint", max = max));
            if check.clicked() {
                *action = Some(CatalogAction::CheckAll);
            }
            // Switching only swaps the body: nothing on this bar moves.
            let homes = [Home::Grid, Home::List];
            let options = [(Some(Icon::Grid), &view_labels[0]), (Some(Icon::List), &view_labels[1])]
                .map(|(icon, label)| (icon, if compact { String::new() } else { label.clone() }));
            let chosen = usize::from(self.home == Home::List);
            if let Some(index) = components::segmented(ui, &options, chosen, &t!("catalog-view")) {
                self.home = homes[index];
            }
            ui.add_space(style::SPACE_2);
            let new = if compact {
                components::primary_icon_button(ui, Icon::Plus, new_label.clone())
            } else {
                ui.add(components::primary(new_label.clone()).icon(Icon::Plus))
                    .on_hover_text(t!("catalog-new-hint", key = keys.text(Action::New)))
            };
            if new.clicked() {
                *action = Some(CatalogAction::New);
            }
            let more = components::icon_button(ui, Icon::More, t!("catalog-more"));
            egui::Popup::menu(&more).show(|ui| {
                if ui.button(t!("catalog-bulk")).clicked() {
                    *action = Some(CatalogAction::Bulk);
                }
                ui.separator();
                if ui.button(t!("catalog-import-other")).clicked() {
                    *action = Some(CatalogAction::ImportFrom(crate::import::Source::Remmina));
                }
                if ui.button(t!("catalog-import-ssh")).clicked() {
                    *action = Some(CatalogAction::ImportFrom(crate::import::Source::SshConfig));
                }
                if ui.button(t!("catalog-import")).clicked() {
                    *action = Some(CatalogAction::Import);
                }
                if ui.button(t!("catalog-export")).clicked() {
                    *action = Some(CatalogAction::Export);
                }
            });
            search.id
        })
        .inner
    }

    /// The groups sidebar beside a session (`sessionSide` of the mockup),
    /// always open. Returns what was asked, whether the rail button hid it
    /// and whether a group was picked, which shows the catalog.
    pub fn session_sidebar(
        &mut self,
        ui: &mut egui::Ui,
        catalog: &Catalog,
    ) -> (Option<CatalogAction>, bool, bool) {
        let theme = theme::current(ui.ctx());
        let color_of = group_colors(ui, catalog);
        let mut action = None;
        let rail = std::mem::replace(&mut self.rail, false);
        let filter = self.filter.clone();
        egui::Panel::left("catalog-groups")
            .resizable(false)
            .exact_size(style::FOLDERS_PANEL)
            .frame(egui::Frame::NONE.fill(theme.panel.color32()).inner_margin(style::SPACE_2 as i8))
            .show(ui, |ui| self.sidebar_ui(ui, catalog, &color_of, &mut action));
        let hide = std::mem::replace(&mut self.rail, rail);
        let picked = self.filter != filter;
        (action, hide, picked)
    }

    fn sidebar_ui(
        &mut self,
        ui: &mut egui::Ui,
        catalog: &Catalog,
        color_of: &dyn Fn(&str) -> Color32,
        action: &mut Option<CatalogAction>,
    ) {
        let theme = theme::current(ui.ctx());
        ui.spacing_mut().item_spacing.y = ROW_GAP;
        ui.horizontal(|ui| {
            ui.label(egui::RichText::new(t!("catalog-wordmark")).font(style::strong(style::TEXT_SECTION)));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if components::icon_button(ui, Icon::Sidebar, t!("catalog-rail-hint")).clicked() {
                    self.rail = true;
                }
            });
        });
        ui.add_space(style::SPACE_2);
        let count = |filter: Filter| catalog.connections.iter().filter(|c| filter.admits(c)).count();
        for (filter, icon, label) in [
            (Filter::All, Icon::All, t!("catalog-all-connections")),
            (Filter::Favorites, Icon::Star, t!("catalog-favorites")),
            (Filter::Recent, Icon::Clock, t!("catalog-recent")),
        ] {
            let shown = count(filter.clone());
            let on =
                self.filter == filter && (filter != Filter::All || self.state_filter == StateFilter::All);
            let response = side_row(ui, &theme, Lead::Icon(icon), &label, Some(shown), on, 0.0);
            if response.clicked() {
                if filter == Filter::All {
                    self.state_filter = StateFilter::All;
                }
                self.filter = filter;
            }
        }
        // The shortcut of the sidebar for the state filter, as "Fora do ar"
        // of the mockup: every connection, only those that did not answer.
        let down =
            catalog.connections.iter().filter(|c| self.checks.state(&c.id) == Some(CheckState::Down)).count();
        let on = self.filter == Filter::All && self.state_filter == StateFilter::Down;
        let label = t!("catalog-state-down");
        if side_row(ui, &theme, Lead::Icon(Icon::Alert), &label, Some(down), on, 0.0).clicked() {
            self.filter = Filter::All;
            self.state_filter = StateFilter::Down;
        }
        ui.add_space(style::SPACE_3);
        ui.horizontal(|ui| {
            ui.add_space(style::SPACE_2);
            ui.label(
                egui::RichText::new(t!("catalog-groups").to_uppercase())
                    .font(style::strong(SECTION_TITLE))
                    .extra_letter_spacing(SECTION_TITLE * 0.04)
                    .color(theme.text_weak.color32()),
            );
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if components::icon_button(ui, Icon::Plus, t!("catalog-new-folder")).clicked() {
                    self.new_folder = Some((String::new(), String::new()));
                }
            });
        });
        egui::ScrollArea::vertical()
            .auto_shrink([false, true])
            .max_height(ui.available_height() - 40.0)
            .show(ui, |ui| {
                self.tree_visible = catalog
                    .folders
                    .iter()
                    .filter(|folder| crate::team::team_id(folder).is_none())
                    .filter(|folder| {
                        !self.tree_closed.iter().any(|closed| {
                            folder
                                .strip_prefix(closed.as_str())
                                .is_some_and(|rest| rest.starts_with(FOLDER_SEPARATOR))
                        })
                    })
                    .cloned()
                    .collect();
                for folder in &self.tree_visible.clone() {
                    self.group_row_ui(ui, catalog, &theme, folder, color_of, action);
                }
                let loose = count(Filter::Ungrouped);
                if loose > 0 {
                    let label = t!("catalog-ungrouped");
                    let current = self.filter == Filter::Ungrouped;
                    let response =
                        side_row(ui, &theme, Lead::NoGroup, &label, Some(loose), current, tree_indent(0.0))
                            .on_hover_text(t!("catalog-ungrouped-hint"));
                    if response.clicked() {
                        self.filter = Filter::Ungrouped;
                    }
                    self.drop_target(ui, &response, catalog, "", action);
                }
                for source in &catalog.teams {
                    self.team_ui(ui, catalog, &theme, source, color_of, action);
                }
                if catalog.folders.is_empty() && loose == 0 && self.new_folder.is_none() {
                    ui.label(
                        egui::RichText::new(t!("catalog-no-groups"))
                            .size(style::TEXT_CAPTION)
                            .color(theme.text_weak.color32()),
                    );
                }
                self.new_folder_ui(ui, action);
            });
        ui.with_layout(egui::Layout::bottom_up(egui::Align::Min), |ui| {
            if ui.add(components::ghost(t!("catalog-settings")).icon(Icon::Settings)).clicked() {
                *action = Some(CatalogAction::Settings);
            }
        });
    }

    /// `teamTree` of the mockup: the head with the last sync and its
    /// button, then the team groups one level in.
    fn team_ui(
        &mut self,
        ui: &mut egui::Ui,
        catalog: &Catalog,
        theme: &AppTheme,
        source: &crate::team::Source,
        color_of: &dyn Fn(&str) -> Color32,
        action: &mut Option<CatalogAction>,
    ) {
        let syncing = self.team_syncing.as_deref() == Some(source.id.as_str());
        ui.add_space(style::SPACE_2);
        let where_from = match source.kind {
            crate::team::Kind::Git => t!("team-kind-git"),
            crate::team::Kind::Folder => t!("team-kind-folder"),
        };
        let head = ui.horizontal(|ui| {
            ui.set_height(style::ROW_HEIGHT);
            ui.spacing_mut().item_spacing.x = TREE_GAP;
            ui.add_space(style::SPACE_2);
            let (rect, _) = ui.allocate_exact_size(vec2(14.0, 14.0), Sense::hover());
            let icon = if source.read_only() { Icon::Lock } else { Icon::Users };
            crate::icons::paint(ui.painter(), rect, icon, theme.text_weak.color32());
            ui.add(
                egui::Label::new(
                    egui::RichText::new(t!("team-head", team = source.name.as_str()))
                        .font(style::strong(style::TEXT_CAPTION))
                        .color(theme.text.color32()),
                )
                .truncate(),
            );
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let button = ui.add_enabled_ui(self.team_syncing.is_none(), |ui| {
                    components::icon_button(
                        ui,
                        Icon::Refresh,
                        t!("team-sync-now", team = source.name.as_str()),
                    )
                });
                if button.inner.clicked() {
                    *action = Some(CatalogAction::SyncTeam(source.id.clone()));
                }
                let when = if syncing { t!("team-syncing-short") } else { clock(source.synced) };
                ui.label(
                    egui::RichText::new(when)
                        .font(style::monospace(style::TEXT_CAPTION))
                        .color(theme.text_weak.color32()),
                )
                .on_hover_text(t!("team-last-sync"));
            });
        });
        head.response.on_hover_text(format!("{where_from}: {}", source.source));
        let root = source.root();
        let groups: Vec<String> = catalog
            .folders
            .iter()
            .filter(|folder| crate::team::team_id(folder) == Some(source.id.as_str()))
            .filter(|folder| {
                !self.tree_closed.iter().any(|closed| {
                    folder
                        .strip_prefix(closed.as_str())
                        .is_some_and(|rest| rest.starts_with(FOLDER_SEPARATOR))
                })
            })
            .cloned()
            .collect();
        debug_assert!(groups.iter().all(|group| group.starts_with(&root)));
        for folder in &groups {
            self.group_row_ui(ui, catalog, theme, folder, color_of, action);
        }
    }

    fn group_row_ui(
        &mut self,
        ui: &mut egui::Ui,
        catalog: &Catalog,
        theme: &AppTheme,
        folder: &str,
        color_of: &dyn Fn(&str) -> Color32,
        action: &mut Option<CatalogAction>,
    ) {
        let depth = folder.matches(FOLDER_SEPARATOR).count() as f32;
        let name = folder.rsplit(FOLDER_SEPARATOR).next().unwrap_or(folder);
        let count = catalog.connections.iter().filter(|connection| connection.in_folder(folder)).count();
        if let Some((Renaming::Group(path), _)) = &self.renaming
            && path == folder
        {
            let path = path.clone();
            let mut finished = None;
            ui.horizontal(|ui| {
                ui.add_space(TREE_STEP * depth + CHEVRON_SLOT);
                let Some((_, text)) = &mut self.renaming else { return };
                let field = components::field(ui, egui::TextEdit::singleline(text), None);
                if ui.input(|input| input.key_pressed(Key::Escape)) {
                    finished = Some(None);
                } else if field.lost_focus() {
                    finished = Some(Some(text.trim().to_string()));
                } else {
                    // After the check: focus asked first would hide that Enter let go of it.
                    field.request_focus();
                }
            });
            if let Some(name) = finished {
                if let Some(name) = name
                    && catalog_list::can_rename_group(catalog, &path, &name)
                {
                    let parent = catalog_list::parent_of(&path);
                    let renamed =
                        if parent.is_empty() { name } else { format!("{parent}{FOLDER_SEPARATOR}{name}") };
                    if renamed != path {
                        *action = Some(CatalogAction::RenameGroup(path, renamed));
                    }
                }
                self.renaming = None;
            }
            return;
        }
        let current = self.filter == Filter::Group(folder.to_string());
        let response = side_row(
            ui,
            theme,
            Lead::Swatch(color_of(folder)),
            name,
            Some(count),
            current,
            tree_indent(depth),
        );
        let prefix = format!("{folder}{FOLDER_SEPARATOR}");
        let has_children = catalog.folders.iter().any(|other| other.starts_with(&prefix));
        let closed = self.tree_closed.contains(folder);
        let slot = Rect::from_min_size(
            response.rect.left_top() + vec2(TREE_STEP * depth, 0.0),
            vec2(CHEVRON_SLOT, response.rect.height()),
        );
        if has_children {
            let chevron = Rect::from_center_size(slot.center(), vec2(12.0, 12.0));
            let icon = if closed { Icon::Right } else { Icon::Down };
            icons::paint(ui.painter(), chevron, icon, theme.text_weak.color32());
        }
        // A click focuses the row, as in the mockup, so the arrows go on from it.
        if self.tree_focus.as_deref() == Some(folder) || response.clicked() {
            self.tree_focus = None;
            response.request_focus();
        }
        if response.has_focus() {
            // The arrows belong to the tree, not to the move by direction of egui.
            let filter =
                egui::EventFilter { horizontal_arrows: true, vertical_arrows: true, ..Default::default() };
            ui.memory_mut(|memory| memory.set_focus_lock_filter(response.id, filter));
            let pressed =
                [Key::ArrowUp, Key::ArrowDown, Key::ArrowLeft, Key::ArrowRight, Key::Home, Key::End]
                    .into_iter()
                    .find(|key| ui.input_mut(|input| input.consume_key(Modifiers::NONE, *key)));
            match pressed.and_then(|key| {
                tree_move(&self.tree_visible, &catalog.folders, &self.tree_closed, folder, key)
            }) {
                Some(TreeMove::Focus(path)) => self.tree_focus = Some(path),
                Some(TreeMove::Open(path)) => {
                    self.tree_closed.remove(&path);
                }
                Some(TreeMove::Close(path)) => {
                    self.tree_closed.insert(path);
                }
                None => {}
            }
        }
        let on_chevron = response.interact_pointer_pos().is_some_and(|pos| slot.contains(pos));
        if response.clicked() && has_children && on_chevron {
            if closed {
                self.tree_closed.remove(folder);
            } else {
                self.tree_closed.insert(folder.to_string());
            }
        } else if response.clicked() {
            self.filter = Filter::Group(folder.to_string());
        }
        if let Some(team) = catalog.team_of(folder) {
            if team.read_only() {
                let lock = Rect::from_center_size(
                    Pos2::new(response.rect.right() - style::SPACE_2 - 22.0, response.rect.center().y),
                    vec2(style::ICON_SIZE_SMALL, style::ICON_SIZE_SMALL),
                );
                icons::paint(ui.painter(), lock, Icon::Lock, theme.text_weak.color32());
            }
            let hint = if team.read_only() { t!("team-group-ro-hint") } else { t!("team-group-rw-hint") };
            let response = response.on_hover_text(hint);
            self.drop_target(ui, &response, catalog, folder, action);
            response.context_menu(|ui| team_group_menu(ui, catalog, team, folder, action));
            return;
        }
        response.dnd_set_drag_payload(Payload::Group(folder.to_string()));
        self.drop_target(ui, &response, catalog, folder, action);
        response.context_menu(|ui| {
            let prefix = format!("{folder}/");
            let ssh = catalog
                .connections
                .iter()
                .any(|c| c.services.ssh && (c.folder == folder || c.folder.starts_with(&prefix)));
            if ui.add_enabled(ssh, egui::Button::new(t!("multi-group-menu"))).clicked() {
                *action = Some(CatalogAction::Multi(folder.to_string()));
            }
            if ui.button(t!("group-credential-menu")).clicked() {
                *action = Some(CatalogAction::GroupCredential(folder.to_string()));
            }
            ui.separator();
            if ui.button(t!("catalog-rename")).clicked() {
                self.renaming = Some((Renaming::Group(folder.to_string()), name.to_string()));
            }
            if ui.button(t!("catalog-new-subfolder")).clicked() {
                self.new_folder = Some((folder.to_string(), String::new()));
            }
            ui.horizontal(|ui| {
                let mut rgb = color_of(folder).to_array();
                let mut color = [rgb[0], rgb[1], rgb[2]];
                if ui.color_edit_button_srgb(&mut color).changed() {
                    *action = Some(CatalogAction::GroupColor(folder.to_string(), Some(color)));
                }
                rgb[..3].copy_from_slice(&color);
                ui.label(t!("catalog-group-color"));
            });
            if catalog.folder_colors.contains_key(folder)
                && ui.button(t!("catalog-group-color-reset")).clicked()
            {
                *action = Some(CatalogAction::GroupColor(folder.to_string(), None));
            }
            ui.separator();
            let delete = ui
                .add_enabled(count == 0, egui::Button::new(t!("catalog-delete-folder")))
                .on_disabled_hover_text(t!("catalog-delete-folder-disabled"));
            if delete.clicked() {
                *action = Some(CatalogAction::DeleteFolder(folder.to_string()));
            }
        });
    }

    fn new_folder_ui(&mut self, ui: &mut egui::Ui, action: &mut Option<CatalogAction>) {
        let Some((parent, name)) = &mut self.new_folder else { return };
        let label = if parent.is_empty() {
            t!("catalog-new-folder")
        } else {
            t!("catalog-new-folder-in", parent = parent.as_str())
        };
        ui.weak(label);
        let field = components::field(ui, egui::TextEdit::singleline(name), None);
        let lost = field.lost_focus();
        if !lost {
            field.request_focus();
        }
        let submitted = lost && ui.input(|input| input.key_pressed(Key::Enter));
        let cancelled = ui.input(|input| input.key_pressed(Key::Escape));
        if submitted && !name.trim().is_empty() {
            let path = if parent.is_empty() {
                name.trim().to_string()
            } else {
                format!("{parent}{FOLDER_SEPARATOR}{}", name.trim())
            };
            *action = Some(CatalogAction::NewFolder(path));
        }
        if submitted || cancelled || lost {
            self.new_folder = None;
        }
    }

    /// The sidebar folded to icons: the four lists, then one dot per
    /// top-level group.
    fn rail_ui(
        &mut self,
        ui: &mut egui::Ui,
        catalog: &Catalog,
        color_of: &dyn Fn(&str) -> Color32,
        action: &mut Option<CatalogAction>,
    ) {
        let theme = theme::current(ui.ctx());
        if components::icon_button(ui, Icon::Sidebar, t!("catalog-rail-open-hint")).clicked() {
            self.rail = false;
        }
        ui.add_space(style::SPACE_2);
        for (filter, icon, label) in [
            (Filter::All, Icon::All, t!("catalog-all-connections")),
            (Filter::Favorites, Icon::Star, t!("catalog-favorites")),
            (Filter::Recent, Icon::Clock, t!("catalog-recent")),
            (Filter::Ungrouped, Icon::Folder, t!("catalog-ungrouped")),
        ] {
            let on =
                self.filter == filter && (filter != Filter::All || self.state_filter == StateFilter::All);
            let response = side_row(ui, &theme, Lead::Icon(icon), "", None, on, 0.0).on_hover_text(label);
            if response.clicked() {
                if filter == Filter::All {
                    self.state_filter = StateFilter::All;
                }
                self.filter = filter;
            }
        }
        let on = self.filter == Filter::All && self.state_filter == StateFilter::Down;
        let response = side_row(ui, &theme, Lead::Icon(Icon::Alert), "", None, on, 0.0)
            .on_hover_text(t!("catalog-state-down"));
        if response.clicked() {
            self.filter = Filter::All;
            self.state_filter = StateFilter::Down;
        }
        ui.separator();
        for folder in catalog.folders.iter().filter(|folder| !folder.contains(FOLDER_SEPARATOR)) {
            let current = self.filter == Filter::Group(folder.clone());
            let response = side_row(ui, &theme, Lead::Swatch(color_of(folder)), "", None, current, 0.0)
                .on_hover_text(folder.as_str());
            if response.clicked() {
                self.filter = Filter::Group(folder.clone());
            }
            self.drop_target(ui, &response, catalog, folder, action);
        }
        ui.with_layout(egui::Layout::bottom_up(egui::Align::Min), |ui| {
            if components::icon_button(ui, Icon::Settings, t!("catalog-settings")).clicked() {
                *action = Some(CatalogAction::Settings);
            }
        });
    }

    /// Outlines `response` when what is dragged may drop on `folder`, and
    /// moves it there on release.
    fn drop_target(
        &mut self,
        ui: &egui::Ui,
        response: &egui::Response,
        catalog: &Catalog,
        folder: &str,
        action: &mut Option<CatalogAction>,
    ) {
        let allowed = |payload: &Payload| match payload {
            Payload::Connections(ids) => catalog_list::can_drop_connections(catalog, ids, folder),
            Payload::Group(path) => catalog_list::can_drop_group(catalog, path, folder),
        };
        if let Some(payload) = response.dnd_hover_payload::<Payload>()
            && allowed(&payload)
        {
            let accent = theme::current(ui.ctx()).accent.color32();
            ui.painter().rect_stroke(
                response.rect,
                CornerRadius::same(style::RADIUS_M),
                Stroke::new(style::STROKE_FOCUS, accent),
                StrokeKind::Inside,
            );
        }
        if let Some(payload) = response.dnd_release_payload::<Payload>()
            && !allowed(&payload)
            && let Some(reason) =
                catalog_list::drop_denied(catalog, matches!(&*payload, Payload::Group(_)), folder)
        {
            *action = Some(CatalogAction::Denied(reason));
        }
        if let Some(payload) = response.dnd_release_payload::<Payload>()
            && allowed(&payload)
        {
            *action = Some(match &*payload {
                Payload::Connections(ids) => CatalogAction::Move(ids.clone(), folder.to_string()),
                Payload::Group(path) => CatalogAction::MoveGroup(path.clone(), folder.to_string()),
            });
        }
    }

    fn quick_row_ui(
        &mut self,
        ui: &mut egui::Ui,
        theme: &AppTheme,
        target: &QuickTarget,
        action: &mut Option<CatalogAction>,
    ) {
        let (rect, response) =
            ui.allocate_exact_size(vec2(ui.available_width(), style::ROW_HEIGHT + 4.0), Sense::click());
        let painter = ui.painter_at(rect);
        let fill = if self.quick_selected {
            theme.selection
        } else if response.hovered() {
            theme.hover
        } else {
            theme.surface
        };
        painter.rect(
            rect.shrink(1.0),
            CornerRadius::same(style::RADIUS_M),
            fill.color32(),
            Stroke::new(style::STROKE_THIN, theme.border.color32()),
            StrokeKind::Inside,
        );
        let y = rect.center().y;
        let icon = Rect::from_center_size(
            Pos2::new(rect.left() + 18.0, y),
            vec2(style::ICON_SIZE, style::ICON_SIZE),
        );
        icons::paint(&painter, icon, Icon::Zap, theme.accent.color32());
        let text = painter.text(
            Pos2::new(icon.right() + style::SPACE_2, y),
            Align2::LEFT_CENTER,
            t!("catalog-connect-to", address = self.query.trim()),
            style::proportional(style::TEXT_BODY),
            theme.text_strong.color32(),
        );
        painter.text(
            Pos2::new(rect.right() - style::SPACE_3, y),
            Align2::RIGHT_CENTER,
            t!("catalog-connect-to-note"),
            style::proportional(style::TEXT_CAPTION),
            theme.text_weak.color32(),
        );
        let _ = text;
        if response.clicked() {
            *action = Some(CatalogAction::QuickConnect(target.clone()));
        }
        ui.add_space(style::SPACE_2);
    }

    fn empty_ui(
        &mut self,
        ui: &mut egui::Ui,
        catalog: &Catalog,
        quick: bool,
        action: &mut Option<CatalogAction>,
    ) {
        let query = self.query.trim().to_string();
        ui.add_space(style::SPACE_EMPTY);
        ui.vertical_centered(|ui| {
            if quick {
                ui.weak(t!("catalog-quick-no-match", query = query.as_str()));
                return;
            }
            if !query.is_empty() {
                ui.label(egui::RichText::new(t!("catalog-nothing-found", query = query.as_str())).strong());
                ui.weak(t!("catalog-nothing-found-hint"));
                ui.add_space(style::SPACE_3);
                if ui.add(components::button(t!("catalog-clear-search"))).clicked() {
                    self.query.clear();
                }
                return;
            }
            ui.label(egui::RichText::new(t!("catalog-empty-title")).strong());
            let text = match &self.filter {
                Filter::Favorites => t!("catalog-empty-favorites"),
                Filter::Recent => t!("catalog-empty-recent"),
                Filter::All if catalog.connections.is_empty() => t!("catalog-empty-first"),
                _ => t!("catalog-empty-group"),
            };
            ui.weak(text);
            ui.add_space(style::SPACE_3);
            if matches!(self.filter, Filter::All | Filter::Group(_) | Filter::Ungrouped) {
                ui.horizontal(|ui| {
                    let width = ui.available_width();
                    ui.add_space((width - 300.0).max(0.0) / 2.0);
                    if ui.add(components::primary(t!("catalog-new-connection")).icon(Icon::Plus)).clicked() {
                        *action = Some(CatalogAction::New);
                    }
                    if ui.add(components::button(t!("catalog-import-ssh")).icon(Icon::Import)).clicked() {
                        *action = Some(CatalogAction::ImportFrom(crate::import::Source::SshConfig));
                    }
                });
            }
        });
    }

    fn header_ui(
        &mut self,
        ui: &mut egui::Ui,
        theme: &AppTheme,
        columns: &[(Column, f32)],
        visible: &[&Connection],
    ) {
        let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), style::ROW_HEIGHT), Sense::hover());
        let mut x = rect.left();
        for &(column, width) in columns {
            let cell = Rect::from_min_size(Pos2::new(x, rect.top()), vec2(width, rect.height()));
            x += width;
            let (label, key) = match column {
                Column::Pick => {
                    let all = visible.iter().all(|connection| self.picked.contains(&connection.id));
                    let response = ui.interact(cell, ui.scope_id().with("pick-all"), Sense::click());
                    let response = response.on_hover_text(t!("catalog-pick-all"));
                    checkbox(ui, theme, cell, all, true);
                    if response.clicked() {
                        self.picked = if all {
                            BTreeSet::new()
                        } else {
                            visible.iter().map(|connection| connection.id.clone()).collect()
                        };
                    }
                    continue;
                }
                Column::Star => continue,
                Column::Name => (t!("catalog-column-name"), Some(SortKey::Name)),
                Column::Host => (t!("catalog-column-host"), Some(SortKey::Host)),
                Column::Group => (t!("catalog-column-group"), Some(SortKey::Group)),
                Column::State => (t!("catalog-column-state"), Some(SortKey::State)),
                Column::Tags => (t!("catalog-column-tags"), None),
                Column::Services => (t!("catalog-column-services"), None),
                Column::LastUsed => (t!("catalog-column-last-used"), Some(SortKey::LastUsed)),
            };
            let on = key.is_some() && self.sort.map(|sort| sort.key) == key;
            let mut text = label.clone();
            if on && let Some(sort) = self.sort {
                text.push_str(if sort.ascending { " ↑" } else { " ↓" });
            }
            let color = if on { theme.text_strong } else { theme.text_weak };
            let (anchor, align) = if column == Column::LastUsed {
                (Pos2::new(cell.right() - CELL_PADDING, cell.center().y), Align2::RIGHT_CENTER)
            } else {
                (Pos2::new(cell.left() + CELL_PADDING, cell.center().y), Align2::LEFT_CENTER)
            };
            let text_rect = ui.painter().with_clip_rect(cell).text(
                anchor,
                align,
                text,
                style::strong(style::TEXT_CAPTION),
                color.color32(),
            );
            if key.is_some() {
                // The sort button around the label: 4 points each side, 24 high.
                let button = Rect::from_center_size(
                    text_rect.center(),
                    vec2(text_rect.width() + 8.0, style::CONTROL_HEIGHT_SMALL),
                )
                .intersect(cell);
                components::high_contrast_outline(ui, theme, button, false);
            }
            if let Some(key) = key {
                let response =
                    ui.interact(cell, ui.scope_id().with(("sort", label.as_str())), Sense::click());
                let response = response.on_hover_text(t!("catalog-sort-by", column = label.as_str()));
                components::focus_ring(ui, &response, -style::STROKE_FOCUS);
                if response.clicked() {
                    self.sort = Some(Sort::clicked(self.sort, key));
                }
            }
        }
        ui.painter().hline(
            rect.x_range(),
            rect.bottom(),
            Stroke::new(style::STROKE_THIN, theme.border.color32()),
        );
    }

    #[allow(clippy::too_many_arguments)]
    /// The "Estado: todos" button and its menu, with the count of each.
    fn state_filter_ui(&mut self, ui: &mut egui::Ui, catalog: &Catalog, width: f32) {
        let theme = theme::current(ui.ctx());
        let (rect, response) = ui.allocate_exact_size(vec2(width, style::CONTROL_HEIGHT), Sense::click());
        let response = response.on_hover_text(t!("catalog-state-filter-hint"));
        let painter = ui.painter();
        let fill = if response.hovered() { theme.hover } else { theme.raised };
        let radius = CornerRadius::same(style::RADIUS_M);
        painter.rect_filled(rect, radius, fill.color32());
        painter.rect_stroke(
            rect,
            radius,
            Stroke::new(style::STROKE_THIN, theme.border.color32()),
            StrokeKind::Inside,
        );
        let y = rect.center().y;
        let lead = Rect::from_min_size(
            Pos2::new(rect.left() + style::BUTTON_PADDING, y - style::ICON_SIZE / 2.0),
            vec2(style::ICON_SIZE, style::ICON_SIZE),
        );
        let text = theme.text_strong.color32();
        if self.state_filter == StateFilter::All {
            icons::paint(painter, lead, Icon::Activity, text);
        } else {
            let dot = Pos2::new(lead.left() + style::STATE_DOT / 2.0, y);
            state_dot(painter, &theme, dot, self.state_filter.row_state());
        }
        let chevron = Rect::from_center_size(
            Pos2::new(rect.right() - style::BUTTON_PADDING - style::ICON_SIZE_SMALL / 2.0, y),
            vec2(style::ICON_SIZE_SMALL, style::ICON_SIZE_SMALL),
        );
        icons::paint(painter, chevron, Icon::Down, text);
        let label = format!("{} {}", t!("catalog-state-filter"), self.state_filter.short());
        let font = egui::FontId::new(style::TEXT_BODY, style::medium());
        let left = lead.right() + style::BUTTON_GAP;
        let galley = elided(painter, label, font, text, chevron.left() - style::BUTTON_GAP - left);
        painter.galley(Pos2::new(left, y - galley.size().y / 2.0), galley, text);
        components::focus_ring(ui, &response, style::FOCUS_OFFSET);
        let checks = &self.checks;
        let mut chosen = None;
        egui::Popup::menu(&response).show(|ui| {
            ui.label(
                egui::RichText::new(t!("catalog-state-show"))
                    .size(style::TEXT_CAPTION)
                    .color(theme.text_weak.color32()),
            );
            for filter in StateFilter::ALL {
                let count = catalog.connections.iter().filter(|c| filter.admits(checks.state(&c.id))).count();
                let name = match filter {
                    StateFilter::All => t!("catalog-state-all"),
                    other => state_text(other.row_state()),
                };
                let icon = if self.state_filter == filter { Icon::Check } else { Icon::Square };
                let item = ui.add(components::ghost(format!("{name}    {count}")).icon(icon));
                if item.clicked() {
                    chosen = Some(filter);
                }
            }
        });
        if let Some(filter) = chosen {
            self.state_filter = filter;
        }
    }

    /// "2 ligadas, 1 fora do ar" and "Verificar estado" at the right of a
    /// named group header; the counts cover the connections right in it.
    #[allow(clippy::too_many_arguments)]
    fn group_check_ui(
        &self,
        ui: &mut egui::Ui,
        catalog: &Catalog,
        theme: &AppTheme,
        rect: Rect,
        min_left: f32,
        folder: &str,
        action: &mut Option<CatalogAction>,
    ) {
        let label = t!("catalog-check-group");
        let galley = ui.painter().layout_no_wrap(
            label.clone(),
            egui::FontId::new(style::TEXT_CAPTION, style::medium()),
            Color32::WHITE,
        );
        let width = galley.size().x + 2.0 * style::SPACE_2;
        let button = Rect::from_min_size(
            Pos2::new(rect.right() - width, rect.center().y - style::CONTROL_HEIGHT_SMALL / 2.0),
            vec2(width, style::CONTROL_HEIGHT_SMALL),
        );
        let running = self.checks.progress.is_some();
        let hint = t!("catalog-check-group-hint", max = port_check::MAX_PARALLEL);
        let clicked = ui
            .put(button, |ui: &mut egui::Ui| {
                ui.add_enabled(!running, components::ghost(label).small()).on_hover_text(hint)
            })
            .clicked();
        if clicked {
            *action = Some(CatalogAction::CheckGroup(folder.to_string()));
        }
        let ids = catalog.connections.iter().filter(|c| c.folder == folder).map(|c| c.id.as_str());
        let summary = self
            .checks
            .summary(ids)
            .into_iter()
            .map(|(state, count)| match state {
                CheckState::Up => t!("catalog-sum-up", count = count),
                CheckState::SshOnly => t!("catalog-sum-ssh", count = count),
                CheckState::Down => t!("catalog-sum-down", count = count),
            })
            .collect::<Vec<_>>()
            .join(", ");
        let right = button.left() - style::SPACE_2;
        if summary.is_empty() || right <= min_left {
            return;
        }
        let painter = ui.painter_at(rect);
        let font = style::proportional(style::TEXT_CAPTION);
        let galley = elided(&painter, summary, font, theme.text_weak.color32(), right - min_left);
        let top = rect.center().y - galley.size().y / 2.0;
        painter.galley(Pos2::new(right - galley.size().x, top), galley, theme.text_weak.color32());
    }

    #[allow(clippy::too_many_arguments)]
    fn section_ui(
        &mut self,
        ui: &mut egui::Ui,
        catalog: &Catalog,
        theme: &AppTheme,
        folder: &str,
        count: usize,
        color_of: &dyn Fn(&str) -> Color32,
        action: &mut Option<CatalogAction>,
    ) {
        ui.add_space(style::SPACE_2);
        let (rect, response) =
            ui.allocate_exact_size(vec2(ui.available_width(), SECTION_HEIGHT), Sense::click());
        ui.add_space(style::SPACE_1);
        let closed = self.collapsed.contains(folder);
        let painter = ui.painter_at(rect);
        if response.hovered() {
            let band = Rect::from_center_size(rect.center(), vec2(rect.width(), style::CONTROL_HEIGHT_SMALL));
            painter.rect_filled(band, CornerRadius::same(style::RADIUS_M), theme.hover.color32());
        }
        painter.hline(
            rect.x_range(),
            rect.bottom() - style::STROKE_THIN / 2.0,
            Stroke::new(style::STROKE_THIN, theme.border.color32()),
        );
        let y = rect.center().y;
        let chevron = Rect::from_center_size(Pos2::new(rect.left() + 10.0, y), vec2(12.0, 12.0));
        icons::paint(
            &painter,
            chevron,
            if closed { Icon::Right } else { Icon::Down },
            theme.text_weak.color32(),
        );
        let dot = Rect::from_center_size(Pos2::new(chevron.right() + 12.0, y), vec2(SWATCH, SWATCH));
        if folder.is_empty() {
            components::dashed_swatch(&painter, dot, theme.border_strong.color32());
        } else {
            painter.rect_filled(dot, CornerRadius::same(style::RADIUS_S), color_of(folder));
        }
        let label = if folder.is_empty() { t!("catalog-ungrouped") } else { catalog.folder_label(folder) };
        let name = painter.text(
            Pos2::new(dot.right() + style::SPACE_2, y),
            Align2::LEFT_CENTER,
            label,
            style::strong(style::TEXT_BODY),
            theme.text_strong.color32(),
        );
        let count_rect = painter.text(
            Pos2::new(name.right() + style::SPACE_2, y),
            Align2::LEFT_CENTER,
            count.to_string(),
            style::monospace(style::TEXT_CAPTION),
            theme.text_weak.color32(),
        );
        if !folder.is_empty() {
            self.group_check_ui(
                ui,
                catalog,
                theme,
                rect,
                count_rect.right() + style::SPACE_6,
                folder,
                action,
            );
        }
        components::focus_ring(ui, &response, -style::STROKE_FOCUS);
        if response.clicked() {
            if closed {
                self.collapsed.remove(folder);
            } else {
                self.collapsed.insert(folder.to_string());
            }
        }
        self.drop_target(ui, &response, catalog, folder, action);
    }

    #[allow(clippy::too_many_arguments)]
    fn row_ui(
        &mut self,
        ui: &mut egui::Ui,
        catalog: &Catalog,
        theme: &AppTheme,
        columns: &[(Column, f32)],
        connection: &Connection,
        state: RowState,
        visible: &[&Connection],
        action: &mut Option<CatalogAction>,
    ) {
        let id = &connection.id;
        let (rect, response) =
            ui.allocate_exact_size(vec2(ui.available_width(), style::ROW_HEIGHT), Sense::click_and_drag());
        let picked = self.picked.contains(id);
        let cursor = !self.quick_selected && self.selected.as_ref() == Some(id);
        if cursor && self.scroll_to_cursor {
            ui.scroll_to_rect(rect, None);
            self.scroll_to_cursor = false;
        }
        let painter = ui.painter_at(rect);
        let fill = if picked {
            theme.selection.color32()
        } else if response.hovered() {
            theme.hover.color32()
        } else {
            Color32::TRANSPARENT
        };
        painter.rect_filled(rect, CornerRadius::same(style::RADIUS_M), fill);
        if cursor && ui.memory(|memory| memory.focused().is_none()) && self.picked.len() > 1 {
            painter.rect_stroke(
                rect,
                CornerRadius::same(style::RADIUS_M),
                Stroke::new(1.0, theme.accent.color32()),
                StrokeKind::Inside,
            );
        }
        components::focus_ring(ui, &response, -style::STROKE_FOCUS);
        let y = rect.center().y;
        let mut x = rect.left();
        let mut star_cell = Rect::NOTHING;
        let mut pick_cell = Rect::NOTHING;
        let text_color = theme.text.color32();
        let weak = theme.text_weak.color32();
        for &(column, width) in columns {
            let cell = Rect::from_min_size(Pos2::new(x, rect.top()), vec2(width, rect.height()));
            x += width;
            let clip = painter.with_clip_rect(cell.shrink2(vec2(0.0, 0.0)).intersect(rect));
            let left = Pos2::new(cell.left() + CELL_PADDING, y);
            match column {
                Column::Pick => {
                    pick_cell = cell;
                    checkbox(
                        ui,
                        theme,
                        cell,
                        picked,
                        picked || response.hovered() || !self.picked.is_empty() && self.picked.len() > 1,
                    );
                }
                Column::Star => {
                    star_cell = cell;
                    let icon = Rect::from_center_size(
                        cell.center(),
                        vec2(style::ICON_SIZE_SMALL, style::ICON_SIZE_SMALL),
                    );
                    let color = if connection.favorite { theme.warn.color32() } else { weak };
                    icons::paint(&painter, icon, Icon::Star, color);
                    let button = Rect::from_center_size(
                        cell.center(),
                        vec2(style::CONTROL_HEIGHT_SMALL, style::CONTROL_HEIGHT_SMALL),
                    );
                    components::high_contrast_outline(ui, theme, button, false);
                }
                Column::Name => {
                    if let Some((Renaming::Connection(renaming), _)) = &self.renaming
                        && renaming == id
                    {
                        continue;
                    }
                    cell_text(
                        &clip,
                        cell,
                        &connection.name,
                        style::strong(style::TEXT_BODY),
                        theme.text_strong.color32(),
                    );
                }
                Column::Host => {
                    let jump = crate::target::Jump::resolve(&connection.ssh.jump, &catalog.connections);
                    let room = cell.width() - 2.0 * CELL_PADDING;
                    let host = elided(
                        &clip,
                        user_host(connection),
                        style::monospace(style::TEXT_CAPTION),
                        text_color,
                        if jump.is_some() { room * 0.6 } else { room },
                    );
                    let left = cell.left() + CELL_PADDING;
                    let host_width = host.size().x;
                    clip.galley(Pos2::new(left, y - host.size().y / 2.0), host, text_color);
                    if let Some(jump) = jump {
                        let x = left + host_width + 6.0;
                        let badge = via_badge(&clip, theme, Pos2::new(x, y), &jump.label, cell.right() - x);
                        if response.hovered()
                            && badge.contains(ui.ctx().pointer_hover_pos().unwrap_or_default())
                        {
                            response.clone().on_hover_text(t!(
                                "catalog-via-hint",
                                label = jump.label.clone(),
                                host = jump.host.clone(),
                                port = jump.port
                            ));
                        }
                    }
                }
                Column::Group => {
                    let label = if connection.folder.is_empty() {
                        t!("catalog-ungrouped")
                    } else {
                        catalog.folder_label(&connection.folder)
                    };
                    cell_text(&clip, cell, label, style::proportional(style::TEXT_CAPTION), text_color);
                }
                Column::State => state_cell(&clip, theme, left, state),
                Column::Tags => {
                    let tags =
                        connection.tags.iter().map(|tag| format!("#{tag}")).collect::<Vec<_>>().join(" ");
                    cell_text(&clip, cell, tags, style::proportional(style::TEXT_CAPTION), weak);
                }
                Column::Services => services_cell(&clip, theme, left, connection),
                Column::LastUsed => {
                    let galley = elided(
                        &clip,
                        last_used(connection.last_used),
                        style::proportional(style::TEXT_CAPTION),
                        weak,
                        cell.width() - 2.0 * CELL_PADDING,
                    );
                    let corner =
                        Pos2::new(cell.right() - CELL_PADDING - galley.size().x, y - galley.size().y / 2.0);
                    clip.galley(corner, galley, weak);
                }
            }
        }
        if let Some((Renaming::Connection(renaming), text)) = &mut self.renaming
            && renaming == id
        {
            let name_cell = column_rect(columns, rect, Column::Name);
            let mut child = ui.new_child(egui::UiBuilder::new().max_rect(name_cell.shrink2(vec2(2.0, 2.0))));
            let field = child.add(egui::TextEdit::singleline(text).desired_width(name_cell.width() - 4.0));
            let lost = field.lost_focus();
            if !lost {
                field.request_focus();
            }
            let escape = child.input(|input| input.key_pressed(Key::Escape));
            if escape {
                self.renaming = None;
            } else if lost {
                let name = text.trim().to_string();
                if !name.is_empty() && name != connection.name {
                    *action = Some(CatalogAction::Rename(id.clone(), name));
                }
                self.renaming = None;
            }
        }

        let services = connection.services;
        if response.hovered()
            && column_rect(columns, rect, Column::Services)
                .contains(ui.ctx().pointer_hover_pos().unwrap_or_default())
        {
            response.clone().on_hover_text(services_text(services));
        }
        self.item_interaction(
            ui, catalog, connection, &response, picked, star_cell, pick_cell, visible, action,
        );
    }

    /// Click, drag and menu of a row or tile, the same in the List and the Grid.
    #[allow(clippy::too_many_arguments)]
    fn item_interaction(
        &mut self,
        ui: &mut egui::Ui,
        catalog: &Catalog,
        connection: &Connection,
        response: &egui::Response,
        picked: bool,
        star_cell: Rect,
        pick_cell: Rect,
        visible: &[&Connection],
        action: &mut Option<CatalogAction>,
    ) {
        let id = &connection.id;
        // A read-only team connection stays where it is, as in the mockup.
        if response.drag_started() && !catalog.read_only(&connection.folder) {
            let ids = if picked { self.picked.iter().cloned().collect() } else { vec![id.clone()] };
            response.dnd_set_drag_payload(Payload::Connections(ids));
        }
        if response.clicked() {
            let pointer = response.interact_pointer_pos().unwrap_or_default();
            let modifiers = ui.input(|input| input.modifiers);
            if star_cell.contains(pointer) {
                *action = Some(CatalogAction::Favorite(vec![id.clone()], !connection.favorite));
            } else if pick_cell.contains(pointer) || modifiers.command {
                if !self.picked.remove(id) {
                    self.picked.insert(id.clone());
                }
                self.anchor = Some(id.clone());
            } else if modifiers.shift {
                self.pick_range(visible, id);
            } else {
                self.picked = BTreeSet::from([id.clone()]);
                self.anchor = Some(id.clone());
            }
            self.selected = Some(id.clone());
            self.quick_selected = false;
        }
        if response.double_clicked()
            && !star_cell.contains(response.interact_pointer_pos().unwrap_or_default())
        {
            *action = Some(CatalogAction::Open(id.clone()));
        }
        if response.secondary_clicked() && !picked {
            self.picked = BTreeSet::from([id.clone()]);
            self.selected = Some(id.clone());
        }
        response.context_menu(|ui| {
            if self.picked.len() > 1 {
                self.batch_menu(ui, catalog);
            } else {
                self.connection_menu(ui, catalog, connection, action);
            }
        });
        if let Some(batch) =
            ui.memory(|memory| memory.data.get_temp::<BatchAction>(egui::Id::unique("catalog-batch-action")))
        {
            ui.memory_mut(|memory| {
                memory.data.remove::<BatchAction>(egui::Id::unique("catalog-batch-action"))
            });
            *action = Some(self.batch_action(batch));
        }
    }

    fn connection_menu(
        &mut self,
        ui: &mut egui::Ui,
        catalog: &Catalog,
        connection: &Connection,
        action: &mut Option<CatalogAction>,
    ) {
        let id = &connection.id;
        if let Some(team) = catalog.team_of(&connection.folder).filter(|team| team.read_only()) {
            read_only_menu(ui, team, connection, action);
            return;
        }
        if ui.add(components::ghost(t!("catalog-open")).icon(Icon::Open)).clicked() {
            *action = Some(CatalogAction::Open(id.clone()));
        }
        if ui.button(t!("catalog-edit")).clicked() {
            *action = Some(CatalogAction::Edit(id.clone()));
        }
        let key = shortcuts::current(ui.ctx()).text(Action::Edit);
        if ui.button(t!("catalog-rename-f2", key = key)).clicked() {
            self.renaming = Some((Renaming::Connection(id.clone()), connection.name.clone()));
        }
        if ui.button(t!("catalog-duplicate")).clicked() {
            *action = Some(CatalogAction::Duplicate(id.clone()));
        }
        let favorite = if connection.favorite { t!("catalog-unfavorite") } else { t!("catalog-favorite") };
        if ui.button(favorite).clicked() {
            *action = Some(CatalogAction::Favorite(vec![id.clone()], !connection.favorite));
        }
        ui.menu_button(t!("catalog-move-to-folder"), |ui| {
            if let Some(folder) = move_menu(ui, catalog, |folder| folder != connection.folder) {
                *action = Some(CatalogAction::Move(vec![id.clone()], folder));
            }
        });
        ui.separator();
        if ui.button(t!("catalog-delete")).clicked() {
            *action = Some(CatalogAction::Delete(vec![id.clone()]));
        }
    }

    /// The menu of a multiple selection; it runs through `BatchAction` so
    /// the batch bar and the context menu share it.
    fn batch_menu(&mut self, ui: &mut egui::Ui, catalog: &Catalog) {
        let count = self.picked.len();
        let mut chosen = None;
        if ui.button(t!("catalog-open-many", count = count)).clicked() {
            chosen = Some(BatchAction::Open);
        }
        if self.picked_have_vnc(catalog) && ui.button(t!("wall-batch")).clicked() {
            chosen = Some(BatchAction::Wall);
        }
        ui.menu_button(t!("catalog-move-to-folder"), |ui| {
            if let Some(folder) = move_menu(ui, catalog, |_| true) {
                chosen = Some(BatchAction::Move(folder));
            }
        });
        if ui.button(t!("catalog-favorite")).clicked() {
            chosen = Some(BatchAction::Favorite(true));
        }
        if ui.button(t!("catalog-unfavorite")).clicked() {
            chosen = Some(BatchAction::Favorite(false));
        }
        ui.separator();
        if ui.button(t!("catalog-delete-many", count = count)).clicked() {
            chosen = Some(BatchAction::Delete);
        }
        if let Some(chosen) = chosen {
            ui.memory_mut(|memory| memory.data.insert_temp(egui::Id::unique("catalog-batch-action"), chosen));
        }
    }

    fn batch_action(&mut self, batch: BatchAction) -> CatalogAction {
        let ids: Vec<String> = self.picked.iter().cloned().collect();
        match batch {
            BatchAction::Open => CatalogAction::OpenMany(ids),
            BatchAction::Wall => CatalogAction::Wall(ids),
            BatchAction::Move(folder) => CatalogAction::Move(ids, folder),
            BatchAction::Favorite(on) => CatalogAction::Favorite(ids, on),
            BatchAction::Delete => CatalogAction::Delete(ids),
        }
    }

    fn batch_ui(&mut self, ui: &mut egui::Ui, catalog: &Catalog, action: &mut Option<CatalogAction>) {
        let count = self.picked.len();
        let mut chosen = None;
        ui.horizontal(|ui| {
            ui.label(egui::RichText::new(t!("catalog-picked", count = count)).strong());
            ui.add_space(style::SPACE_3);
            if ui.add(components::primary(t!("catalog-open-many", count = count)).icon(Icon::Open)).clicked()
            {
                chosen = Some(BatchAction::Open);
            }
            let moved = ui.add(components::button(t!("catalog-move-to-folder")).icon(Icon::Move));
            egui::Popup::menu(&moved).show(|ui| {
                if let Some(folder) = move_menu(ui, catalog, |_| true) {
                    chosen = Some(BatchAction::Move(folder));
                }
            });
            if ui
                .add(components::button(t!("catalog-delete-many", count = count)).icon(Icon::Trash))
                .clicked()
            {
                chosen = Some(BatchAction::Delete);
            }
            if self.picked_have_vnc(catalog)
                && ui
                    .add(components::button(t!("wall-batch")).icon(Icon::Wall))
                    .on_hover_text(t!("wall-batch-hint", max = crate::wall::WALL_MAX))
                    .clicked()
            {
                chosen = Some(BatchAction::Wall);
            }
            let more = components::icon_button(ui, Icon::More, t!("catalog-more"));
            egui::Popup::menu(&more).show(|ui| {
                if ui.button(t!("catalog-favorite")).clicked() {
                    chosen = Some(BatchAction::Favorite(true));
                }
                if ui.button(t!("catalog-unfavorite")).clicked() {
                    chosen = Some(BatchAction::Favorite(false));
                }
            });
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if components::icon_button(ui, Icon::X, t!("catalog-clear-picked")).clicked() {
                    self.clear_picked();
                }
            });
        });
        if let Some(chosen) = chosen {
            *action = Some(self.batch_action(chosen));
        }
    }

    fn picked_have_vnc(&self, catalog: &Catalog) -> bool {
        self.picked.iter().filter_map(|id| catalog.get(id)).any(|connection| connection.services.vnc)
    }

    /// Drops the picked set after a batch action that leaves the catalog.
    pub fn clear_selection(&mut self) {
        self.picked.clear();
        self.selected = None;
    }

    fn clear_picked(&mut self) {
        self.picked = self.selected.iter().cloned().collect();
    }

    fn pick_range(&mut self, visible: &[&Connection], id: &str) {
        let position = |id: &str| visible.iter().position(|connection| connection.id == id);
        let (Some(to), Some(from)) =
            (position(id), self.anchor.as_deref().and_then(position).or(position(id)))
        else {
            return;
        };
        let (start, end) = (from.min(to), from.max(to));
        self.picked = visible[start..=end].iter().map(|connection| connection.id.clone()).collect();
    }

    fn keys(
        &mut self,
        ctx: &egui::Context,
        visible: &[&Connection],
        quick: Option<QuickTarget>,
        search_id: Option<egui::Id>,
    ) -> Option<CatalogAction> {
        let focused = ctx.memory(|memory| memory.focused());
        let in_search = focused.is_some() && focused == search_id;
        // Another text field (rename, new group) has the keys.
        if self.renaming.is_some() || self.new_folder.is_some() {
            return None;
        }
        // Ctrl+N edits no text, so it works from any focused widget.
        let keys = shortcuts::current(ctx);
        if ctx.input_mut(|input| keys.pressed(input, Action::New)) {
            return Some(CatalogAction::New);
        }
        if focused.is_some() && !in_search && ctx.egui_wants_keyboard_input() {
            return None;
        }
        let shift = Modifiers::SHIFT;
        let (find, rail) = ctx.input_mut(|input| {
            (
                input.consume_key(Modifiers::COMMAND, Key::F) || keys.pressed(input, Action::Search),
                keys.pressed(input, Action::Sidebar),
            )
        });
        if find && let Some(id) = search_id {
            ctx.memory_mut(|memory| memory.request_focus(id));
        }
        if rail {
            self.rail = !self.rail;
        }
        let grid = self.home == Home::Grid;
        let (left, right) = ctx.input_mut(|input| {
            if !grid || in_search {
                return (false, false);
            }
            (
                input.consume_key(Modifiers::NONE, Key::ArrowLeft),
                input.consume_key(Modifiers::NONE, Key::ArrowRight),
            )
        });
        // In the search, Home and End move the text cursor.
        let (first, last) = ctx.input_mut(|input| {
            if in_search {
                return (false, false);
            }
            (input.consume_key(Modifiers::NONE, Key::Home), input.consume_key(Modifiers::NONE, Key::End))
        });
        let (enter, up, down, up_extend, down_extend, escape) = ctx.input_mut(|input| {
            (
                input.consume_key(Modifiers::NONE, Key::Enter),
                input.consume_key(Modifiers::NONE, Key::ArrowUp),
                input.consume_key(Modifiers::NONE, Key::ArrowDown),
                input.consume_key(shift, Key::ArrowUp),
                input.consume_key(shift, Key::ArrowDown),
                input.consume_key(Modifiers::NONE, Key::Escape),
            )
        });
        let index = visible.iter().position(|connection| Some(&connection.id) == self.selected.as_ref());
        let step = |index: usize| visible.get(index).map(|connection| connection.id.clone());
        let mut horizontal = None;
        if first || last {
            horizontal = (!visible.is_empty()).then(|| if first { 0 } else { visible.len() - 1 });
        } else if let (false, Some(index)) = (self.quick_selected, index) {
            if right {
                horizontal = Some((index + 1).min(visible.len().saturating_sub(1)));
            } else if left {
                horizontal = Some(index.saturating_sub(1));
            }
        }
        let vertical_grid = |down: bool| {
            let from = self.selected.as_deref()?;
            let id = self.grid_vertical(from, down)?;
            visible.iter().position(|connection| connection.id == id)
        };
        if up || down || up_extend || down_extend || horizontal.is_some() {
            let going_down = down || down_extend;
            let was_quick = self.quick_selected;
            let next = match (self.quick_selected, index) {
                _ if horizontal.is_some() => horizontal,
                // Leaving the search lands on the cursor, as `searchKey` in the mockup.
                (true, _) if down && in_search => None,
                (false, index) if down && in_search => Some(index.unwrap_or(0)),
                (true, _) if down || down_extend => Some(0),
                (true, _) => None,
                (false, Some(index)) if grid && !in_search && vertical_grid(going_down).is_some() => {
                    let _ = index;
                    vertical_grid(going_down)
                }
                (false, Some(_)) if grid && going_down => None,
                (false, Some(_)) if grid && quick.is_some() => {
                    self.quick_selected = true;
                    None
                }
                (false, Some(_)) if grid => None,
                (false, Some(0)) if (up || up_extend) && quick.is_some() => {
                    self.quick_selected = true;
                    None
                }
                (false, Some(index)) if down || down_extend => {
                    Some((index + 1).min(visible.len().saturating_sub(1)))
                }
                (false, Some(0)) if up => None,
                (false, Some(index)) => Some(index.saturating_sub(1)),
                (false, None) => Some(0),
            };
            // Up past the first item goes back to the search, as `moveSel`.
            if up
                && !in_search
                && next.is_none()
                && (was_quick || !self.quick_selected)
                && let Some(id) = search_id
            {
                ctx.memory_mut(|memory| memory.request_focus(id));
            }
            if (down || down_extend) && in_search {
                ctx.memory_mut(|memory| memory.surrender_focus(search_id.unwrap_or(egui::Id::NULL)));
            }
            if let Some(next) = next.and_then(step) {
                self.quick_selected = false;
                self.selected = Some(next.clone());
                if up_extend || down_extend {
                    self.pick_range(visible, &next);
                } else {
                    self.picked = BTreeSet::from([next.clone()]);
                    self.anchor = Some(next);
                }
                self.scroll_to_cursor = true;
            }
        }
        if escape {
            if self.picked.len() > 1 {
                self.clear_picked();
            } else if !self.query.is_empty() {
                self.query.clear();
            } else if in_search {
                ctx.memory_mut(|memory| memory.surrender_focus(search_id.unwrap_or(egui::Id::NULL)));
            }
        }
        if enter {
            if self.quick_selected {
                return quick.map(CatalogAction::QuickConnect);
            }
            if self.picked.len() > 1 {
                return Some(CatalogAction::OpenMany(self.picked.iter().cloned().collect()));
            }
            return self.selected.clone().map(CatalogAction::Open);
        }
        if in_search {
            return None;
        }
        let (all, rename, delete, undo, space) = ctx.input_mut(|input| {
            (
                keys.pressed(input, Action::SelectAll),
                keys.pressed(input, Action::Edit),
                input.consume_key(Modifiers::NONE, Key::Delete),
                keys.pressed(input, Action::Undo),
                input.consume_key(Modifiers::NONE, Key::Space),
            )
        });
        if all {
            self.picked = visible.iter().map(|connection| connection.id.clone()).collect();
        }
        if space
            && let Some(id) = &self.selected
            && !self.picked.remove(id)
        {
            self.picked.insert(id.clone());
        }
        // Renaming in place lives in the List's name column.
        if rename
            && self.home == Home::List
            && let Some(connection) = visible.iter().find(|c| Some(&c.id) == self.selected.as_ref())
        {
            self.renaming = Some((Renaming::Connection(connection.id.clone()), connection.name.clone()));
        }
        if delete && !self.picked.is_empty() {
            return Some(CatalogAction::Delete(self.picked.iter().cloned().collect()));
        }
        if undo {
            return Some(CatalogAction::Undo);
        }
        None
    }
}

#[derive(Debug, Clone)]
enum BatchAction {
    Open,
    Wall,
    Move(String),
    Favorite(bool),
    Delete,
}

/// `.mh` of a menu: a weak head line, with an icon when given.
fn menu_head(ui: &mut egui::Ui, icon: Option<Icon>, text: &str) {
    let theme = theme::current(ui.ctx());
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = style::SPACE_2;
        ui.add_space(style::SPACE_2);
        if let Some(icon) = icon {
            let (rect, _) =
                ui.allocate_exact_size(vec2(style::ICON_SIZE_SMALL, style::ICON_SIZE_SMALL), Sense::hover());
            icons::paint(ui.painter(), rect, icon, theme.text_weak.color32());
        }
        ui.label(egui::RichText::new(text).size(style::TEXT_CAPTION).color(theme.text_weak.color32()));
    });
}

/// The menu of a read-only team connection (`connMenu` of the mockup):
/// what reads it, and the copy that makes it the user's own.
fn read_only_menu(
    ui: &mut egui::Ui,
    team: &crate::team::Source,
    connection: &Connection,
    action: &mut Option<CatalogAction>,
) {
    let id = &connection.id;
    menu_head(ui, Some(Icon::Lock), &t!("team-menu-head", team = team.name.as_str()));
    if ui.add(components::ghost(t!("catalog-open")).icon(Icon::Open)).clicked() {
        *action = Some(CatalogAction::Open(id.clone()));
    }
    if ui.add(components::ghost(t!("team-copy-host")).icon(Icon::Copy)).clicked() {
        *action = Some(CatalogAction::CopyHost(connection.host.clone()));
    }
    if ui.add(components::ghost(t!("team-view-data")).icon(Icon::Info)).clicked() {
        *action = Some(CatalogAction::Edit(id.clone()));
    }
    let favorite = if connection.favorite { t!("catalog-unfavorite") } else { t!("catalog-favorite") };
    if ui.add(components::ghost(favorite).icon(Icon::Star)).clicked() {
        *action = Some(CatalogAction::Favorite(vec![id.clone()], !connection.favorite));
    }
    ui.separator();
    if ui.add(components::ghost(t!("team-copy-to-mine")).icon(Icon::Copy)).clicked() {
        *action = Some(CatalogAction::CopyToMine(id.clone()));
    }
    components::note(ui, &t!("team-ro-menu-hint"));
}

/// `teamFolderMenu` of the mockup: what reads the group, the sync of its
/// team and the permission; renaming, moving and deleting stay out.
fn team_group_menu(
    ui: &mut egui::Ui,
    catalog: &Catalog,
    team: &crate::team::Source,
    folder: &str,
    action: &mut Option<CatalogAction>,
) {
    let inside: Vec<&Connection> = catalog.connections.iter().filter(|c| c.in_folder(folder)).collect();
    let direct = catalog.connections.iter().any(|c| c.folder == folder);
    menu_head(ui, None, &catalog.folder_label(folder));
    let open_all = components::ghost(t!("team-open-all", count = inside.len())).icon(Icon::Open);
    if ui.add_enabled(!inside.is_empty(), open_all).clicked() {
        *action = Some(CatalogAction::OpenMany(inside.iter().map(|c| c.id.clone()).collect()));
    }
    let check = components::ghost(t!("team-check-group")).icon(Icon::Refresh);
    if ui.add_enabled(direct, check).clicked() {
        *action = Some(CatalogAction::CheckGroup(folder.to_string()));
    }
    let multi = components::ghost(t!("multi-group-menu")).icon(Icon::Many);
    if ui.add_enabled(inside.iter().any(|c| c.services.ssh), multi).clicked() {
        *action = Some(CatalogAction::Multi(folder.to_string()));
    }
    let wall = components::ghost(t!("team-wall-group")).icon(Icon::Wall);
    if ui.add_enabled(inside.iter().any(|c| c.services.vnc), wall).clicked() {
        let ids = inside.iter().filter(|c| c.services.vnc).map(|c| c.id.clone()).collect();
        *action = Some(CatalogAction::Wall(ids));
    }
    ui.separator();
    let sync = components::ghost(t!("team-sync-now", team = team.name.as_str())).icon(Icon::Refresh);
    if ui.add(sync).clicked() {
        *action = Some(CatalogAction::SyncTeam(team.id.clone()));
    }
    let (text, hint) = if team.read_only() {
        (t!("team-ro-short"), t!("team-ro-group-hint"))
    } else {
        (t!("team-rw-short"), t!("team-rw-group-hint"))
    };
    ui.label(egui::RichText::new(text).size(style::TEXT_CAPTION).weak()).on_hover_text(hint);
}

/// The groups a selection can move to, with "No group" first.
fn move_menu(ui: &mut egui::Ui, catalog: &Catalog, enabled: impl Fn(&str) -> bool) -> Option<String> {
    let mut chosen = None;
    for folder in std::iter::once("").chain(catalog.folders.iter().map(String::as_str)) {
        let label = if folder.is_empty() { t!("catalog-ungrouped") } else { catalog.folder_label(folder) };
        if ui.add_enabled(enabled(folder), egui::Button::new(label)).clicked() {
            chosen = Some(folder.to_string());
        }
    }
    chosen
}

/// Column widths: Name and Host share what is left; Tags leaves below
/// 900 points, Last use below 640.
fn columns(width: f32, flat: bool) -> Vec<(Column, f32)> {
    let state = if width < 560.0 { 96.0 } else { 128.0 };
    let mut fixed =
        vec![(Column::Pick, 24.0), (Column::Star, 24.0), (Column::State, state), (Column::Services, 72.0)];
    if width >= 640.0 {
        fixed.push((Column::LastUsed, 92.0));
    }
    let mut shares = vec![(Column::Name, 1.2), (Column::Host, 1.6)];
    if flat {
        shares.push((Column::Group, 1.0));
    }
    if width >= 900.0 {
        shares.push((Column::Tags, 0.7));
    }
    let rest = (width - fixed.iter().map(|(_, width)| width).sum::<f32>()).max(160.0);
    let total: f32 = shares.iter().map(|(_, share)| share).sum();
    let share = |column: Column| shares.iter().find(|(c, _)| *c == column).map(|(_, s)| rest * s / total);
    let fixed_of = |column: Column| fixed.iter().find(|(c, _)| *c == column).map(|(_, w)| *w);
    [
        Column::Pick,
        Column::Star,
        Column::Name,
        Column::Host,
        Column::Group,
        Column::State,
        Column::Tags,
        Column::Services,
        Column::LastUsed,
    ]
    .into_iter()
    .filter_map(|column| share(column).or(fixed_of(column)).map(|width| (column, width)))
    .collect()
}

fn column_rect(columns: &[(Column, f32)], row: Rect, column: Column) -> Rect {
    let mut x = row.left();
    for &(current, width) in columns {
        if current == column {
            return Rect::from_min_size(Pos2::new(x, row.top()), vec2(width, row.height()));
        }
        x += width;
    }
    Rect::NOTHING
}

fn checkbox(ui: &egui::Ui, theme: &AppTheme, cell: Rect, on: bool, shown: bool) {
    if !shown {
        return;
    }
    let rect = Rect::from_center_size(cell.center(), vec2(14.0, 14.0));
    let painter = ui.painter();
    if on {
        painter.rect_filled(rect, CornerRadius::same(style::RADIUS_S), theme.accent_fill.color32());
        icons::paint(painter, rect.shrink(1.0), Icon::Check, theme.on_accent.color32());
    } else {
        painter.rect_stroke(
            rect,
            CornerRadius::same(style::RADIUS_S),
            Stroke::new(style::STROKE_THIN, theme.border_strong.color32()),
            StrokeKind::Inside,
        );
    }
}

/// Paints one line of a column, cut with an ellipsis where the cell ends.
/// "via X" after the host: the `route` icon and the jump, weak, as `.via`.
fn via_badge(painter: &egui::Painter, theme: &AppTheme, left_center: Pos2, label: &str, room: f32) -> Rect {
    let color = theme.text_weak.color32();
    let icon = Rect::from_min_size(left_center - vec2(0.0, 6.0), vec2(12.0, 12.0));
    icons::paint(painter, icon, Icon::Route, color);
    let text =
        elided(painter, format!("via {label}"), style::proportional(style::TEXT_CAPTION), color, room - 15.0);
    let corner = Pos2::new(icon.right() + 3.0, left_center.y - text.size().y / 2.0);
    let rect = Rect::from_min_size(corner, text.size()).union(icon);
    painter.galley(corner, text, color);
    rect
}

fn cell_text(
    painter: &egui::Painter,
    cell: Rect,
    text: impl Into<String>,
    font: egui::FontId,
    color: Color32,
) {
    let galley = elided(painter, text.into(), font, color, cell.width() - 2.0 * CELL_PADDING);
    let top = cell.center().y - galley.size().y / 2.0;
    painter.galley(Pos2::new(cell.left() + CELL_PADDING, top), galley, color);
}

fn elided(
    painter: &egui::Painter,
    text: String,
    font: egui::FontId,
    color: Color32,
    width: f32,
) -> std::sync::Arc<egui::Galley> {
    let mut job = egui::text::LayoutJob::simple_singleline(text, font, color);
    job.wrap = egui::text::TextWrapping::truncate_at_width(width.max(0.0));
    painter.layout_job(job)
}

fn state_cell(painter: &egui::Painter, theme: &AppTheme, left: Pos2, state: RowState) {
    let center = Pos2::new(left.x + style::STATE_DOT / 2.0, left.y);
    state_dot(painter, theme, center, state);
    painter.text(
        Pos2::new(left.x + style::STATE_DOT + 6.0, left.y),
        Align2::LEFT_CENTER,
        state_text(state),
        style::proportional(style::TEXT_CAPTION),
        theme.text.color32(),
    );
}

/// `.dot` of the mockup: filled in the color of the state, an outline in
/// `border_strong` when not checked, the alert sign for a failed tab.
fn state_dot(painter: &egui::Painter, theme: &AppTheme, center: Pos2, state: RowState) {
    let color = match state {
        RowState::Closed => {
            let stroke = Stroke::new(style::STROKE_THIN, theme.border_strong.color32());
            painter.circle_stroke(center, style::STATE_DOT / 2.0 - style::STROKE_THIN / 2.0, stroke);
            return;
        }
        RowState::Connected | RowState::Up => theme.ok,
        RowState::Connecting | RowState::Checking | RowState::SshOnly => theme.warn,
        RowState::Failed => {
            let rect = Rect::from_center_size(center, vec2(12.0, 12.0));
            icons::paint(painter, rect, Icon::Alert, theme.danger.color32());
            return;
        }
        RowState::Down => theme.danger,
    };
    painter.circle_filled(center, style::STATE_DOT / 2.0, color.color32());
}

fn state_text(state: RowState) -> String {
    match state {
        RowState::Connected => t!("catalog-state-connected"),
        RowState::Connecting => t!("catalog-state-connecting"),
        RowState::Failed => t!("catalog-state-failed"),
        RowState::Checking => t!("catalog-state-checking"),
        RowState::Up => t!("catalog-state-up"),
        RowState::SshOnly => t!("catalog-state-ssh-only"),
        RowState::Down => t!("catalog-state-down"),
        RowState::Closed => t!("catalog-state-unchecked"),
    }
}

/// Right of the line under the toolbar, as `#check-prog` of the mockup:
/// the round in progress with Cancel, or the time of the last one.
fn check_progress_ui(
    ui: &mut egui::Ui,
    theme: &AppTheme,
    checks: &CheckView,
    action: &mut Option<CatalogAction>,
) {
    let weak =
        |text: String| egui::RichText::new(text).size(style::TEXT_CAPTION).color(theme.text_weak.color32());
    if let Some((done, total)) = checks.progress {
        if ui.add(components::ghost(t!("catalog-check-cancel")).small()).clicked() {
            *action = Some(CatalogAction::CancelCheck);
        }
        ui.label(weak(t!(
            "catalog-check-progress",
            done = done,
            total = total,
            max = port_check::MAX_PARALLEL
        )));
        let (rect, _) = ui.allocate_exact_size(vec2(style::STATE_DOT, style::STATE_DOT), Sense::hover());
        state_dot(ui.painter(), theme, rect.center(), RowState::Checking);
    } else if let Some(at) = checks.last_at {
        let time = chrono::TimeZone::timestamp_opt(&chrono::Local, at as i64, 0)
            .single()
            .map(|time| time.format("%H:%M").to_string())
            .unwrap_or_default();
        let minutes = port_check::EVERY.as_secs() / 60;
        ui.label(weak(t!("catalog-checked-at", time = time, minutes = minutes)));
    }
}

/// Three bars, SFTP, VNC and SSH: full when the connection has it.
fn services_cell(painter: &egui::Painter, theme: &AppTheme, left: Pos2, connection: &Connection) {
    let services = connection.services;
    for (index, on) in [services.sftp, services.vnc, services.ssh].into_iter().enumerate() {
        let rect =
            Rect::from_min_size(Pos2::new(left.x + index as f32 * 12.0, left.y - 6.0), vec2(8.0, 12.0));
        if on {
            painter.rect_filled(rect, CornerRadius::same(style::RADIUS_S), theme.text.color32());
        } else {
            painter.rect_stroke(
                rect,
                CornerRadius::same(style::RADIUS_S),
                Stroke::new(style::STROKE_THIN, theme.border_strong.color32()),
                StrokeKind::Inside,
            );
        }
    }
}

fn services_text(services: crate::catalog::Services) -> String {
    let name = |on: bool, label: &str| {
        if on { label.to_string() } else { t!("catalog-service-off", service = label) }
    };
    [name(services.sftp, "SFTP"), name(services.vnc, "VNC"), name(services.ssh, "SSH")].join(" · ")
}

/// `user@host` as the mockup's Host column, the SSH user when SSH is on.
fn user_host(connection: &Connection) -> String {
    if connection.services.ssh && !connection.ssh.user.is_empty() {
        format!("{}@{}", connection.ssh.user, connection.host)
    } else {
        connection.host.clone()
    }
}

fn last_used(last: Option<u64>) -> String {
    let Some(last) = last else { return "—".into() };
    let now = SystemTime::now().duration_since(UNIX_EPOCH).map(|time| time.as_secs()).unwrap_or(last);
    let minutes = now.saturating_sub(last) / 60;
    match minutes {
        0 => t!("catalog-last-now"),
        1..60 => t!("catalog-last-minutes", count = minutes),
        60..1440 => t!("catalog-last-hours", count = minutes / 60),
        _ => t!("catalog-last-days", count = minutes / 1440),
    }
}

fn swatch(ui: &mut egui::Ui, color: Color32) {
    let (rect, _) = ui.allocate_exact_size(vec2(SWATCH, SWATCH), Sense::hover());
    ui.painter().rect_filled(rect, CornerRadius::same(style::RADIUS_S), color);
}

enum Lead {
    Icon(Icon),
    Swatch(Color32),
    /// The dashed square of "no group".
    NoGroup,
}

/// The `side_row` indent that puts a group's color square after the arrow
/// slot of its tree level, `depth` levels in.
/// What an arrow key does on a group row of the sidebar tree, as the
/// tree of the mockup: up and down walk the shown rows, Home and End jump
/// to the ends, right opens a closed group, left closes an open one or
/// goes to the parent.
#[derive(Debug, PartialEq, Eq)]
enum TreeMove {
    Focus(String),
    Open(String),
    Close(String),
}

fn tree_move(
    visible: &[String],
    folders: &[String],
    closed: &BTreeSet<String>,
    current: &str,
    key: Key,
) -> Option<TreeMove> {
    let index = visible.iter().position(|folder| folder == current)?;
    let prefix = format!("{current}{FOLDER_SEPARATOR}");
    let has_children = folders.iter().any(|folder| folder.starts_with(&prefix));
    let is_closed = closed.contains(current);
    let focus = |folder: Option<&String>| folder.map(|folder| TreeMove::Focus(folder.clone()));
    match key {
        Key::ArrowDown => focus(visible.get(index + 1)),
        Key::ArrowUp => focus(index.checked_sub(1).and_then(|index| visible.get(index))),
        Key::Home => focus(visible.first()),
        Key::End => focus(visible.last()),
        Key::ArrowRight if has_children && is_closed => Some(TreeMove::Open(current.to_string())),
        Key::ArrowLeft if has_children && !is_closed => Some(TreeMove::Close(current.to_string())),
        Key::ArrowLeft => {
            current.rsplit_once(FOLDER_SEPARATOR).map(|(parent, _)| TreeMove::Focus(parent.to_string()))
        }
        _ => None,
    }
}

fn tree_indent(depth: f32) -> f32 {
    TREE_STEP * depth + CHEVRON_SLOT + TREE_GAP + SWATCH / 2.0 - style::SPACE_2 - style::ICON_SIZE / 2.0
}

/// A sidebar row: icon or color square, name and count, `indent` from the
/// left. An empty `text` draws only the lead, centered, for the rail.
/// `hm` of the mockup: the hour of a sync, or a dash before the first.
pub fn clock(at: Option<u64>) -> String {
    at.and_then(|at| chrono::DateTime::from_timestamp(at as i64, 0))
        .map(|at| at.with_timezone(&chrono::Local).format("%H:%M").to_string())
        .unwrap_or_else(|| "—".to_string())
}

fn side_row(
    ui: &mut egui::Ui,
    theme: &AppTheme,
    lead: Lead,
    text: &str,
    count: Option<usize>,
    current: bool,
    indent: f32,
) -> egui::Response {
    let (rect, response) =
        ui.allocate_exact_size(vec2(ui.available_width(), style::ROW_HEIGHT), Sense::click_and_drag());
    let fill = if current {
        theme.selection.color32()
    } else if response.hovered() {
        theme.hover.color32()
    } else {
        Color32::TRANSPARENT
    };
    let painter = ui.painter_at(rect);
    painter.rect_filled(rect, CornerRadius::same(style::RADIUS_M), fill);
    if theme.is_high_contrast() {
        let stroke = if current {
            Stroke::new(style::STROKE_FOCUS, theme.accent.color32())
        } else {
            Stroke::new(style::STROKE_THIN, theme.border.color32())
        };
        painter.rect_stroke(rect, CornerRadius::same(style::RADIUS_M), stroke, StrokeKind::Inside);
    }
    let y = rect.center().y;
    let lead_x = if text.is_empty() {
        rect.center().x
    } else {
        rect.left() + style::SPACE_2 + indent + style::ICON_SIZE / 2.0
    };
    let color = if current { theme.text_strong } else { theme.text };
    let text_x = match lead {
        Lead::Icon(_) => lead_x + style::ICON_SIZE / 2.0 + style::SPACE_2,
        Lead::Swatch(_) | Lead::NoGroup => lead_x + SWATCH / 2.0 + TREE_GAP,
    };
    match lead {
        Lead::Icon(icon) => {
            let area = Rect::from_center_size(Pos2::new(lead_x, y), vec2(style::ICON_SIZE, style::ICON_SIZE));
            icons::paint(&painter, area, icon, color.color32());
        }
        Lead::Swatch(swatch) => {
            let area = Rect::from_center_size(Pos2::new(lead_x, y), vec2(SWATCH, SWATCH));
            painter.rect_filled(area, CornerRadius::same(style::RADIUS_S), swatch);
        }
        Lead::NoGroup => {
            let area = Rect::from_center_size(Pos2::new(lead_x, y), vec2(SWATCH, SWATCH));
            components::dashed_swatch(&painter, area, theme.border_strong.color32());
        }
    }
    if !text.is_empty() {
        let font =
            if current { style::strong(style::TEXT_BODY) } else { style::proportional(style::TEXT_BODY) };
        let count_width = 32.0;
        let clip = painter
            .with_clip_rect(Rect::from_x_y_ranges(rect.left()..=rect.right() - count_width, rect.y_range()));
        clip.text(Pos2::new(text_x, y), Align2::LEFT_CENTER, text, font, color.color32());
        if let Some(count) = count {
            painter.text(
                Pos2::new(rect.right() - style::SPACE_2, y),
                Align2::RIGHT_CENTER,
                count.to_string(),
                style::proportional(style::TEXT_CAPTION),
                theme.text_weak.color32(),
            );
        }
    }
    let label = text.to_string();
    response.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, current, &label));
    components::focus_ring(ui, &response, -style::STROKE_FOCUS);
    response
}

/// The color of each group, from the theme's group palette.
fn group_colors<'a>(ui: &egui::Ui, catalog: &'a Catalog) -> impl Fn(&str) -> Color32 + 'a {
    let palette = theme::current(ui.ctx()).groups.map(|hex| {
        let color = hex.color32();
        [color.r(), color.g(), color.b()]
    });
    move |folder: &str| {
        let [r, g, b] = catalog_list::group_color(catalog, folder, &palette);
        Color32::from_rgb(r, g, b)
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn arrow_keys_walk_and_fold_the_sidebar_tree() {
        use super::{Key, TreeMove, tree_move};
        let folders: Vec<String> = ["Lojas", "Lojas/117", "Lojas/118", "Servidores"].map(String::from).into();
        let open = std::collections::BTreeSet::new();
        let walk = |current, key| tree_move(&folders, &folders, &open, current, key);
        assert_eq!(walk("Lojas", Key::ArrowDown), Some(TreeMove::Focus("Lojas/117".into())));
        assert_eq!(walk("Lojas", Key::ArrowUp), None);
        assert_eq!(walk("Lojas/118", Key::End), Some(TreeMove::Focus("Servidores".into())));
        assert_eq!(walk("Servidores", Key::Home), Some(TreeMove::Focus("Lojas".into())));
        assert_eq!(walk("Lojas", Key::ArrowLeft), Some(TreeMove::Close("Lojas".into())));
        assert_eq!(walk("Lojas", Key::ArrowRight), None);
        assert_eq!(walk("Lojas/118", Key::ArrowLeft), Some(TreeMove::Focus("Lojas".into())));
        assert_eq!(walk("Servidores", Key::ArrowLeft), None);
        let closed = std::collections::BTreeSet::from(["Lojas".to_string()]);
        let shown: Vec<String> = ["Lojas", "Servidores"].map(String::from).into();
        assert_eq!(
            tree_move(&shown, &folders, &closed, "Lojas", Key::ArrowRight),
            Some(TreeMove::Open("Lojas".into()))
        );
        assert_eq!(
            tree_move(&shown, &folders, &closed, "Lojas", Key::ArrowDown),
            Some(TreeMove::Focus("Servidores".into()))
        );
    }

    use super::*;

    #[test]
    fn cut_text_ends_in_an_ellipsis() {
        let ctx = egui::Context::default();
        let mut texts = Vec::new();
        let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
            let font = style::proportional(style::TEXT_CAPTION);
            for width in [40.0, 1000.0] {
                let galley = elided(
                    ui.painter(),
                    "caixa-301.loja-12.interno".into(),
                    font.clone(),
                    Color32::WHITE,
                    width,
                );
                let last = galley.rows.last().and_then(|row| row.glyphs.last()).map(|glyph| glyph.chr);
                texts.push((galley.elided, last, galley.size().x <= width));
            }
        });
        output.textures_delta.clear();
        assert_eq!(texts, [(true, Some('…'), true), (false, Some('o'), true)]);
    }

    #[test]
    fn host_column_shows_the_ssh_user() {
        let mut connection = Connection { host: "192.0.2.31".into(), ..Connection::new() };
        connection.ssh.user = "pdv".into();
        assert_eq!(user_host(&connection), "192.0.2.31", "VNC only has no SSH user");
        connection.services.ssh = true;
        assert_eq!(user_host(&connection), "pdv@192.0.2.31");
        connection.ssh.user.clear();
        assert_eq!(user_host(&connection), "192.0.2.31");
    }

    /// Enter in the rename field renames: asking for focus before reading
    /// `lost_focus` used to hide that Enter had let go of it.
    #[test]
    fn enter_finishes_renaming() {
        let ctx = egui::Context::default();
        let connection =
            Connection { name: "PDV 302".into(), host: "192.0.2.32".into(), ..Connection::new() };
        let id = connection.id.clone();
        let catalog = Catalog { connections: vec![connection], ..Catalog::default() };
        let mut view = CatalogView {
            renaming: Some((Renaming::Connection(id.clone()), "PDV 302".into())),
            home: Home::List,
            ..CatalogView::default()
        };
        let key = |key| egui::Event::Key {
            key,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Modifiers::NONE,
        };
        let frames = [vec![], vec![egui::Event::Text(" b".into())], vec![key(Key::Enter)], vec![]];
        let mut actions = Vec::new();
        for events in frames {
            let input = egui::RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(1440.0, 900.0))),
                events,
                ..Default::default()
            };
            let mut output = ctx.run_ui(input, |ui| {
                actions.push(view.show(
                    ui,
                    &catalog,
                    &mut Gallery::new(None),
                    &|_| RowState::Closed,
                    true,
                    |_| {},
                ));
            });
            output.textures_delta.clear();
        }
        let renamed = actions.into_iter().flatten().find_map(|action| match action {
            CatalogAction::Rename(renamed, name) => Some((renamed, name)),
            _ => None,
        });
        assert_eq!(renamed, Some((id, "PDV 302 b".into())));
        assert!(view.renaming.is_none());
    }

    #[test]
    fn grid_never_connects_and_walks_with_the_arrows() {
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        listener.set_nonblocking(true).unwrap();
        let port = listener.local_addr().unwrap().port();
        let connections: Vec<Connection> = (0..3)
            .map(|index| {
                let mut connection = Connection {
                    name: format!("PDV {index}"),
                    host: "127.0.0.1".into(),
                    ..Connection::new()
                };
                connection.vnc.port = port;
                connection.ssh.port = port;
                connection.services = crate::catalog::Services { sftp: true, vnc: index < 2, ssh: true };
                connection
            })
            .collect();
        let ids: Vec<String> = connections.iter().map(|connection| connection.id.clone()).collect();
        let catalog = Catalog { connections, ..Catalog::default() };
        let mut view = CatalogView::default();
        assert_eq!(view.home, Home::Grid);
        let ctx = egui::Context::default();
        let key = |key| egui::Event::Key {
            key,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Modifiers::NONE,
        };
        let frames = [vec![], vec![key(Key::ArrowRight)], vec![], vec![key(Key::ArrowDown)], vec![]];
        let mut cursors = Vec::new();
        for events in frames {
            let input = egui::RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(1440.0, 900.0))),
                events,
                ..Default::default()
            };
            let mut output = ctx.run_ui(input, |ui| {
                let action =
                    view.show(ui, &catalog, &mut Gallery::new(None), &|_| RowState::Closed, true, |_| {});
                assert!(action.is_none());
            });
            output.textures_delta.clear();
            cursors.push(view.selected.clone());
        }
        // Right goes to the second tile with a screen; Down from the first
        // row reaches the tile without a screen below it.
        assert_eq!(cursors[1].as_ref(), Some(&ids[1]));
        assert_eq!(cursors[3].as_ref(), Some(&ids[2]));
        std::thread::sleep(std::time::Duration::from_millis(50));
        let accepted = listener.accept();
        assert!(
            matches!(&accepted, Err(error) if error.kind() == std::io::ErrorKind::WouldBlock),
            "{accepted:?}"
        );
    }

    #[test]
    fn home_end_and_up_to_the_search() {
        let connections: Vec<Connection> = ["PDV 301", "PDV 302", "PDV 303"]
            .into_iter()
            .map(|name| Connection { name: name.into(), host: "192.0.2.31".into(), ..Connection::new() })
            .collect();
        let ids: Vec<String> = connections.iter().map(|connection| connection.id.clone()).collect();
        let catalog = Catalog { connections, ..Catalog::default() };
        for home in [Home::Grid, Home::List] {
            let ctx = egui::Context::default();
            let mut view = CatalogView { home, ..CatalogView::default() };
            let key = |key| egui::Event::Key {
                key,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: Modifiers::NONE,
            };
            let frames = [
                vec![],
                vec![key(Key::End)],
                vec![],
                vec![key(Key::Home)],
                vec![],
                vec![key(Key::ArrowUp)],
                vec![],
            ];
            let mut cursors = Vec::new();
            for events in frames {
                let input = egui::RawInput {
                    screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(1440.0, 900.0))),
                    events,
                    ..Default::default()
                };
                let mut output = ctx.run_ui(input, |ui| {
                    view.show(ui, &catalog, &mut Gallery::new(None), &|_| RowState::Closed, true, |_| {});
                });
                output.textures_delta.clear();
                cursors.push(view.selected.clone());
            }
            assert_eq!(cursors[1].as_ref(), Some(&ids[2]), "{home:?}");
            assert_eq!(cursors[3].as_ref(), Some(&ids[0]), "{home:?}");
            assert_eq!(cursors[5].as_ref(), Some(&ids[0]), "{home:?}");
            assert!(
                ctx.memory(|memory| memory.focused().is_some()),
                "{home:?}: Up on the first item focuses the search"
            );
        }
    }

    #[test]
    fn down_from_search_keeps_the_cursor() {
        let ctx = egui::Context::default();
        let connections: Vec<Connection> = ["PDV 301", "PDV 302"]
            .into_iter()
            .map(|name| Connection { name: name.into(), host: "192.0.2.31".into(), ..Connection::new() })
            .collect();
        let first = connections[0].id.clone();
        let catalog = Catalog { connections, ..Catalog::default() };
        let mut view = CatalogView::default();
        let key = |key, modifiers| egui::Event::Key {
            key,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers,
        };
        let frames = [
            vec![],
            vec![key(Key::K, Modifiers::COMMAND)],
            vec![],
            vec![key(Key::ArrowDown, Modifiers::NONE)],
            vec![],
        ];
        for events in frames {
            let input = egui::RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(1440.0, 900.0))),
                events,
                ..Default::default()
            };
            let mut output = ctx.run_ui(input, |ui| {
                view.show(ui, &catalog, &mut Gallery::new(None), &|_| RowState::Closed, true, |_| {});
            });
            output.textures_delta.clear();
        }
        assert_eq!(view.selected, Some(first));
    }
}
