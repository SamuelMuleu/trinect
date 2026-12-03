//! "Importar do ~/.ssh/config" (`openSshImport` of the mockup): the hosts
//! of the file in a table, one box per entry, and the group they go to.
//! Wildcards and hosts the catalog already has are shown and left out.

use std::collections::HashMap;
use std::path::PathBuf;

use eframe::egui::{self, Align2, CornerRadius, Pos2, Rect, Sense, Stroke, vec2};

use crate::catalog::{self, Catalog, Connection, Services, SshSettings};
use crate::catalog_view::controls::btn;
use crate::components;
use crate::i18n::t;
use crate::icons::Icon;
use crate::import::{self, Protocol, Source};
use crate::style;
use crate::theme;

const SSH_AND_SFTP: Services = Services { sftp: true, vnc: false, ssh: true };
/// `.imp-table`: the box, then Host, HostName, User, Port, IdentityFile
/// and ProxyJump as `20px 1.2fr 1fr .7fr 50px 1.4fr 1.5fr`, 10 apart.
const COLUMNS: [Column; 7] = [
    Column::Fixed(20.0),
    Column::Share(1.2),
    Column::Share(1.0),
    Column::Share(0.7),
    Column::Fixed(50.0),
    Column::Share(1.4),
    Column::Share(1.5),
];
const COLUMN_GAP: f32 = 10.0;
const ROW_HEIGHT: f32 = 18.0;
const ROW_GAP: f32 = 6.0;

#[derive(Clone, Copy)]
enum Column {
    Fixed(f32),
    Share(f32),
}

struct Row {
    alias: String,
    host: String,
    user: String,
    port: Option<u16>,
    key_file: Option<PathBuf>,
    jump: String,
    picked: bool,
    /// Why the entry cannot come in.
    skip: Option<String>,
    /// The catalog connection that already is this host.
    known: Option<String>,
}

pub struct SshImport {
    rows: Vec<Row>,
    group: String,
    /// The file could not be read, or has no host.
    problem: Option<String>,
    focus_group: bool,
}

pub enum SshImportAction {
    Close,
    /// The connections to add, already in their group.
    Import(Vec<Connection>, String),
}

impl SshImport {
    pub fn open(catalog: &Catalog) -> Self {
        let path = Source::SshConfig.default_path();
        let text = std::fs::read(&path).map(|bytes| String::from_utf8_lossy(&bytes).into_owned());
        let (rows, problem) = match text {
            Ok(text) => {
                let rows = rows(&text, catalog);
                let problem =
                    rows.is_empty().then(|| t!("import-nothing", path = path.display().to_string()));
                (rows, problem)
            }
            Err(error) => {
                let error = format!("{}: {error}", path.display());
                (Vec::new(), Some(t!("import-read-failed", error = error)))
            }
        };
        Self { rows, group: t!("ssh-import-group-default"), problem, focus_group: true }
    }

    pub fn show(&mut self, ctx: &egui::Context, catalog: &Catalog) -> Option<SshImportAction> {
        let theme = theme::current(ctx);
        let picked = self.rows.iter().filter(|row| row.picked && row.skip.is_none()).count();
        let mut action = None;
        let modal = components::dialog(ctx, egui::Id::unique("ssh-import"), style::DIALOG_L, |ui| {
            if components::dialog_header(ui, Icon::Import, &t!("ssh-import-title"), None, true) {
                action = Some(SshImportAction::Close);
            }
            let height = (ctx.content_rect().height() * 0.88 - 92.0).max(120.0);
            egui::ScrollArea::vertical().max_height(height).show(ui, |ui| {
                components::dialog_body(ui, |ui| {
                    components::note(ui, &t!("ssh-import-note"));
                    match &self.problem {
                        Some(problem) => {
                            ui.label(egui::RichText::new(problem).color(theme.text.color32()));
                        }
                        None => self.table_ui(ui, &theme),
                    }
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = style::SPACE_3;
                        let (label, _) =
                            ui.allocate_exact_size(vec2(136.0, style::CONTROL_HEIGHT), Sense::hover());
                        ui.painter().text(
                            label.left_center(),
                            Align2::LEFT_CENTER,
                            t!("ssh-import-group"),
                            style::proportional(style::TEXT_BODY),
                            theme.text.color32(),
                        );
                        let field = components::field(
                            ui,
                            egui::TextEdit::singleline(&mut self.group).desired_width(f32::INFINITY),
                            None,
                        );
                        // A modal is laid out unseen first: the focus waits for the drawn frame.
                        if self.focus_group && ui.is_visible() {
                            self.focus_group = false;
                            field.request_focus();
                        }
                        if field.lost_focus()
                            && ui.input(|input| input.key_pressed(egui::Key::Enter))
                            && picked > 0
                        {
                            action = Some(self.import(catalog));
                        }
                    });
                });
            });
            components::dialog_footer(
                ui,
                |_| {},
                |ui| {
                    if ui.add(btn(t!("app-cancel"))).clicked() {
                        action = Some(SshImportAction::Close);
                    }
                    let run = btn(t!("ssh-import-run", count = picked)).primary();
                    if ui.add_enabled(picked > 0, run).clicked() {
                        action = Some(self.import(catalog));
                    }
                },
            );
        });
        // A window with a form does not close by a click outside it, as in the mockup.
        if modal.should_close() && !modal.backdrop_response.clicked() && action.is_none() {
            action = Some(SshImportAction::Close);
        }
        action
    }

    fn table_ui(&mut self, ui: &mut egui::Ui, theme: &theme::AppTheme) {
        egui::Frame::NONE
            .stroke(Stroke::new(style::STROKE_THIN, theme.border.color32()))
            .corner_radius(CornerRadius::same(style::RADIUS_M))
            .inner_margin(egui::Margin::symmetric(style::SPACE_3 as i8, style::SPACE_2 as i8))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.spacing_mut().item_spacing = vec2(0.0, ROW_GAP);
                let cells = cells(ui.available_width());
                let caption = egui::FontId::new(style::TEXT_CAPTION, style::medium());
                let mono = style::monospace(style::TEXT_CAPTION);
                let (head, _) =
                    ui.allocate_exact_size(vec2(ui.available_width(), ROW_HEIGHT), Sense::hover());
                // The names of the options of the file, the same in every language.
                let names = ["Host", "HostName", "User", "Port", "IdentityFile", "ProxyJump"];
                for (name, (left, _)) in names.into_iter().zip(cells.iter().skip(1)) {
                    ui.painter().text(
                        Pos2::new(head.left() + left, head.center().y),
                        Align2::LEFT_CENTER,
                        name,
                        caption.clone(),
                        theme.text_weak.color32(),
                    );
                }
                for row in &mut self.rows {
                    let (line, _) =
                        ui.allocate_exact_size(vec2(ui.available_width(), ROW_HEIGHT), Sense::hover());
                    let cell = |index: usize| {
                        let (left, width) = cells[index];
                        Rect::from_min_size(
                            Pos2::new(line.left() + left, line.top()),
                            vec2(width, line.height()),
                        )
                    };
                    let enabled = row.skip.is_none();
                    let boxed = cell(0);
                    let response =
                        ui.interact(boxed, ui.scope_id().with(("pick", &row.alias)), Sense::click());
                    let label = t!("import-row-check", name = row.alias.as_str());
                    response.widget_info(|| {
                        egui::WidgetInfo::selected(
                            egui::Role::CheckBox,
                            enabled,
                            row.picked && enabled,
                            &label,
                        )
                    });
                    if enabled {
                        crate::catalog_view::checkbox(ui, theme, boxed, row.picked, true);
                        components::focus_ring(ui, &response, style::FOCUS_OFFSET);
                        if response.clicked() {
                            row.picked = !row.picked;
                        }
                    } else {
                        let outline = Rect::from_center_size(boxed.center(), vec2(14.0, 14.0));
                        components::dashed_swatch(ui.painter(), outline, theme.border_strong.color32());
                    }
                    let port = row.port.map(|port| port.to_string()).unwrap_or_default();
                    let key_file = row.key_file.as_ref().map(|path| path.display().to_string());
                    let texts = [
                        (row.alias.as_str(), theme.text_strong),
                        (row.host.as_str(), theme.text),
                        (row.user.as_str(), theme.text),
                        (port.as_str(), theme.text),
                        (key_file.as_deref().unwrap_or_default(), theme.text_weak),
                        (row.jump.as_str(), theme.text_weak),
                    ];
                    for (index, (text, color)) in texts.into_iter().enumerate() {
                        let area = cell(index + 1);
                        let mut job = egui::text::LayoutJob::simple_singleline(
                            text.to_string(),
                            mono.clone(),
                            color.color32(),
                        );
                        job.wrap = egui::text::TextWrapping::truncate_at_width(area.width());
                        let galley = ui.painter().layout_job(job);
                        ui.painter().galley(
                            Pos2::new(area.left(), area.center().y - galley.size().y / 2.0),
                            galley,
                            color.color32(),
                        );
                    }
                    if let Some(why) = &row.skip {
                        // `.skip`: under the entry, from the Host column on.
                        ui.add_space(-style::SPACE_1);
                        let (note, _) =
                            ui.allocate_exact_size(vec2(ui.available_width(), ROW_HEIGHT), Sense::hover());
                        ui.painter().text(
                            Pos2::new(note.left() + cells[1].0, note.center().y),
                            Align2::LEFT_CENTER,
                            why,
                            style::proportional(style::TEXT_CAPTION),
                            theme.warn.color32(),
                        );
                    }
                }
            });
    }

    fn import(&self, catalog: &Catalog) -> SshImportAction {
        let group = catalog::clean_folder(&self.group);
        let picked: Vec<&Row> = self.rows.iter().filter(|row| row.picked && row.skip.is_none()).collect();
        // A jump by alias is the entry coming in with it, or the connection
        // the catalog already has for that host.
        let mut ids: HashMap<&str, String> =
            self.rows.iter().filter_map(|row| Some((row.alias.as_str(), row.known.clone()?))).collect();
        ids.extend(picked.iter().map(|row| (row.alias.as_str(), catalog::new_id())));
        let notes = t!("import-notes", source = t!("ssh-import-source"));
        let connections = picked
            .iter()
            .map(|row| Connection {
                id: ids[row.alias.as_str()].clone(),
                name: row.alias.clone(),
                host: row.host.clone(),
                folder: group.clone(),
                services: SSH_AND_SFTP,
                ssh: SshSettings {
                    port: row.port.unwrap_or(catalog::DEFAULT_SSH_PORT),
                    user: row.user.clone(),
                    key_file: row.key_file.clone(),
                    jump: jump_of(&row.jump, catalog, &ids),
                    forwards: Vec::new(),
                },
                notes: notes.clone(),
                ..Connection::new()
            })
            .collect();
        SshImportAction::Import(connections, group)
    }
}

/// Where each column starts and how wide it is in a table `width` wide.
fn cells(width: f32) -> Vec<(f32, f32)> {
    let fixed: f32 =
        COLUMNS.iter().map(|column| if let Column::Fixed(width) = column { *width } else { 0.0 }).sum();
    let shares: f32 =
        COLUMNS.iter().map(|column| if let Column::Share(share) = column { *share } else { 0.0 }).sum();
    let unit = ((width - fixed - COLUMN_GAP * (COLUMNS.len() - 1) as f32) / shares).max(0.0);
    let mut left = 0.0;
    COLUMNS
        .iter()
        .map(|column| {
            let width = match column {
                Column::Fixed(width) => *width,
                Column::Share(share) => share * unit,
            };
            let cell = (left, width);
            left += width + COLUMN_GAP;
            cell
        })
        .collect()
}

/// The hosts of the file with the reason each one stays out, if any
/// (`sshEntryStatus` of the mockup).
fn rows(text: &str, catalog: &Catalog) -> Vec<Row> {
    let jumps = proxy_jumps(text);
    import::parse_ssh_config(text)
        .into_iter()
        .map(|entry| {
            let wildcard = entry.protocol == Protocol::Wildcard;
            let port = entry.port.unwrap_or(catalog::DEFAULT_SSH_PORT);
            let known = catalog
                .connections
                .iter()
                .find(|c| c.name == entry.name)
                .map(|c| c.id.clone())
                .or_else(|| import::duplicate_of(catalog, &entry.host, SSH_AND_SFTP, port, 0));
            let known = known.filter(|_| !wildcard);
            let skip = if wildcard {
                Some(t!("import-why-wildcard"))
            } else {
                known
                    .as_ref()
                    .and_then(|id| catalog.get(id))
                    .map(|same| t!("ssh-import-known", name = same.name.as_str()))
            };
            Row {
                known,
                jump: jumps.get(entry.name.as_str()).cloned().unwrap_or_default(),
                picked: skip.is_none(),
                host: if wildcard { String::new() } else { entry.host },
                alias: entry.name,
                user: entry.user,
                port: entry.port,
                key_file: entry.key_file,
                skip,
            }
        })
        .collect()
}

/// `ProxyJump` of each `Host`; the first value wins, as in ssh.
fn proxy_jumps(text: &str) -> HashMap<String, String> {
    let mut jumps = HashMap::new();
    let mut current: Vec<String> = Vec::new();
    for line in text.lines().map(str::trim) {
        let Some((key, value)) = line.split_once(|c: char| c.is_whitespace() || c == '=') else { continue };
        let value = value.trim_start_matches([' ', '\t', '=']).trim().trim_matches('"');
        match key.to_ascii_lowercase().as_str() {
            "host" => current = value.split_whitespace().map(str::to_string).collect(),
            "match" => current.clear(),
            "proxyjump" if !value.eq_ignore_ascii_case("none") => {
                for alias in &current {
                    jumps.entry(alias.clone()).or_insert_with(|| value.to_string());
                }
            }
            _ => {}
        }
    }
    jumps
}

/// The jump as the catalog keeps it: the id of the connection with that
/// name, of the entry coming in with it, or the address as typed.
fn jump_of(jump: &str, catalog: &Catalog, coming: &HashMap<&str, String>) -> String {
    if jump.is_empty() {
        return String::new();
    }
    catalog
        .connections
        .iter()
        .find(|c| c.name == jump && c.services.uses_ssh_login())
        .map(|c| c.id.clone())
        .or_else(|| coming.get(jump).cloned())
        .unwrap_or_else(|| jump.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    const CONFIG: &str = "Host *\n  ServerAliveInterval 30\n\nHost bastiao-filial117\n  HostName 192.0.2.5\n  User suporte\n  Port 2222\n  IdentityFile ~/.ssh/id_ed25519\n\nHost web305\n  HostName 192.0.2.35\n  User ops\n  ProxyJump bastiao-filial117\n\nHost relatorios\n  HostName 198.51.100.60\n  ProxyJump admin@198.51.100.1:2200\n";

    fn catalog() -> Catalog {
        let mut bastion =
            Connection { name: "Bastião filial 117".into(), host: "192.0.2.5".into(), ..Connection::new() };
        bastion.services = SSH_AND_SFTP;
        bastion.ssh.port = 2222;
        Catalog { connections: vec![bastion], ..Catalog::default() }
    }

    #[test]
    fn wildcards_and_known_hosts_stay_out() {
        let catalog = catalog();
        let rows = rows(CONFIG, &catalog);
        let state: Vec<(&str, bool, bool)> =
            rows.iter().map(|row| (row.alias.as_str(), row.picked, row.skip.is_some())).collect();
        assert_eq!(
            state,
            [
                ("*", false, true),
                ("bastiao-filial117", false, true),
                ("web305", true, false),
                ("relatorios", true, false)
            ]
        );
        assert_eq!(rows[2].jump, "bastiao-filial117");
        assert_eq!(rows[3].jump, "admin@198.51.100.1:2200");
        let window = SshImport { rows, group: String::new(), problem: None, focus_group: false };
        let SshImportAction::Import(connections, _) = window.import(&catalog) else {
            panic!("the window imports");
        };
        assert_eq!(connections[0].ssh.jump, catalog.connections[0].id, "the jump the catalog already has");
    }

    #[test]
    fn imported_hosts_keep_their_login_and_jump() {
        let catalog = Catalog::default();
        let window = SshImport {
            rows: rows(CONFIG, &catalog),
            group: " Importadas do SSH/ ".into(),
            problem: None,
            focus_group: false,
        };
        let SshImportAction::Import(connections, group) = window.import(&catalog) else {
            panic!("the window imports");
        };
        assert_eq!(group, "Importadas do SSH");
        let names: Vec<&str> = connections.iter().map(|c| c.name.as_str()).collect();
        assert_eq!(names, ["bastiao-filial117", "web305", "relatorios"]);
        let bastion = &connections[0];
        assert_eq!(
            (bastion.host.as_str(), bastion.ssh.port, bastion.ssh.user.as_str()),
            ("192.0.2.5", 2222, "suporte")
        );
        assert_eq!(bastion.services, SSH_AND_SFTP);
        assert_eq!(connections[1].ssh.jump, bastion.id, "the jump coming in with it");
        assert_eq!(connections[2].ssh.jump, "admin@198.51.100.1:2200");
        assert!(connections.iter().all(|c| c.folder == "Importadas do SSH"));
    }

    #[test]
    fn columns_fill_the_table() {
        let cells = cells(688.0);
        assert_eq!(cells[0], (0.0, 20.0));
        let (left, width) = cells[6];
        assert!((left + width - 688.0).abs() < 0.01);
    }
}
