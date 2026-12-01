//! What the catalog list shows and the rules behind its gestures: the
//! sidebar filter, column order, the "Connect to …" row of the search,
//! where a drag may drop and the undo of move, rename and delete.

use std::cmp::Ordering;

use crate::catalog::{Catalog, Connection, FOLDER_SEPARATOR, is_within};
use crate::i18n::t;

/// Recent connections listed, newest first.
pub const RECENT_MAX: usize = 8;
/// Undo steps kept; the oldest goes first.
pub const UNDO_MAX: usize = 30;

/// The sidebar item picked.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum Filter {
    #[default]
    All,
    Favorites,
    Recent,
    Ungrouped,
    Group(String),
}

impl Filter {
    pub fn admits(&self, connection: &Connection) -> bool {
        match self {
            Filter::All => true,
            Filter::Favorites => connection.favorite,
            Filter::Recent => connection.last_used.is_some(),
            Filter::Ungrouped => connection.folder.is_empty(),
            Filter::Group(folder) => connection.in_folder(folder),
        }
    }

    /// Recent is one flat list; the others come in sections per group.
    pub fn is_flat(&self) -> bool {
        matches!(self, Filter::Recent)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SortKey {
    Name,
    Host,
    Group,
    State,
    LastUsed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Sort {
    pub key: SortKey,
    pub ascending: bool,
}

impl Sort {
    /// A click on the column header: the same column flips, another starts
    /// ascending, except the last use, which starts with the newest.
    pub fn clicked(current: Option<Sort>, key: SortKey) -> Sort {
        match current {
            Some(sort) if sort.key == key => Sort { key, ascending: !sort.ascending },
            _ => Sort { key, ascending: key != SortKey::LastUsed },
        }
    }
}

/// Text order as people read it: case ignored and "PDV 9" before "PDV 10".
pub fn natural_cmp(a: &str, b: &str) -> Ordering {
    let (mut a, mut b) = (a.chars().peekable(), b.chars().peekable());
    loop {
        match (a.peek().copied(), b.peek().copied()) {
            (None, None) => return Ordering::Equal,
            (None, Some(_)) => return Ordering::Less,
            (Some(_), None) => return Ordering::Greater,
            (Some(x), Some(y)) if x.is_ascii_digit() && y.is_ascii_digit() => {
                let take = |chars: &mut std::iter::Peekable<std::str::Chars>| {
                    let mut digits = String::new();
                    while let Some(digit) = chars.next_if(char::is_ascii_digit) {
                        digits.push(digit);
                    }
                    digits.trim_start_matches('0').to_string()
                };
                let (x, y) = (take(&mut a), take(&mut b));
                let order = x.len().cmp(&y.len()).then_with(|| x.cmp(&y));
                if order != Ordering::Equal {
                    return order;
                }
            }
            (Some(x), Some(y)) => {
                let order = x.to_lowercase().cmp(y.to_lowercase());
                if order != Ordering::Equal {
                    return order;
                }
                a.next();
                b.next();
            }
        }
    }
}

/// The connections shown: those the filter admits and the query finds,
/// in sections per group (groups by name, ungrouped after them and team
/// groups last, as the sidebar) unless the list
/// is flat. Inside a section, `sort` orders, and the name breaks ties.
/// `state` ranks a connection for the State column, lowest first.
pub fn visible<'a>(
    catalog: &'a Catalog,
    filter: &Filter,
    query: &str,
    sort: Option<Sort>,
    state: impl Fn(&Connection) -> u8,
) -> Vec<&'a Connection> {
    let mut found: Vec<&Connection> = catalog
        .connections
        .iter()
        .filter(|connection| filter.admits(connection) && connection.matches(query))
        .collect();
    if filter.is_flat() {
        found.sort_by_key(|connection| std::cmp::Reverse(connection.last_used));
        found.truncate(RECENT_MAX);
    }
    let by_name = |a: &&Connection, b: &&Connection| natural_cmp(&a.name, &b.name);
    let column = |a: &&Connection, b: &&Connection| -> Ordering {
        let Some(sort) = sort else { return Ordering::Equal };
        let order = match sort.key {
            SortKey::Name => by_name(a, b),
            SortKey::Host => natural_cmp(&a.host, &b.host),
            SortKey::Group => natural_cmp(&a.folder, &b.folder),
            SortKey::State => state(a).cmp(&state(b)),
            SortKey::LastUsed => a.last_used.cmp(&b.last_used),
        };
        if sort.ascending { order } else { order.reverse() }
    };
    let flat = filter.is_flat();
    found.sort_by(|a, b| {
        let section = if flat {
            Ordering::Equal
        } else {
            let team = |c: &Connection| crate::team::team_id(&c.folder).is_some();
            team(a)
                .cmp(&team(b))
                .then_with(|| a.folder.is_empty().cmp(&b.folder.is_empty()))
                .then_with(|| natural_cmp(&a.folder, &b.folder))
        };
        let sorted = section.then_with(|| column(a, b));
        if sort.is_some() || !flat { sorted.then_with(|| by_name(a, b)) } else { sorted }
    });
    found
}

/// Where "Connect to …" goes, read from `user@host`, `host` or `host:port`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QuickTarget {
    pub user: String,
    pub host: String,
    pub port: Option<u16>,
}

impl QuickTarget {
    pub fn parse(text: &str) -> Option<QuickTarget> {
        let text = text.trim();
        let (user, rest) = match text.split_once('@') {
            Some((user, rest)) if !user.is_empty() => (user, rest),
            Some(_) => return None,
            None => ("", text),
        };
        let (host, port) = match rest.split_once(':') {
            Some((host, port)) => (host, Some(port.parse::<u16>().ok()?)),
            None => (rest, None),
        };
        let clean = |part: &str| {
            !part.is_empty() && !part.contains(['@', ':']) && !part.contains(char::is_whitespace)
        };
        (clean(host) && (user.is_empty() || clean(user))).then(|| QuickTarget {
            user: user.to_string(),
            host: host.to_string(),
            port,
        })
    }

    /// The address the quick connection form takes: VNC ports go to VNC,
    /// any other to SSH.
    pub fn is_vnc_port(&self) -> bool {
        self.port.is_some_and(|port| (5900..6000).contains(&port))
    }
}

/// The search offers "Connect to …" when the text reads as an address of
/// a host the catalog does not have, and either looks like one (`@`, `:`
/// or `.`) or finds no connection. A name the catalog knows shows only the
/// connections.
pub fn quick_target(query: &str, catalog: &Catalog, shown: usize) -> Option<QuickTarget> {
    let text = query.trim();
    if text.is_empty() || text.contains(char::is_whitespace) || text.starts_with('#') {
        return None;
    }
    let target = QuickTarget::parse(text)?;
    if catalog.connections.iter().any(|connection| connection.host.eq_ignore_ascii_case(&target.host)) {
        return None;
    }
    (text.contains(['@', ':', '.']) || shown == 0).then_some(target)
}

/// Connections may drop on a group when at least one of them is elsewhere.
/// A read-only team group takes nothing, and its connections stay put.
pub fn can_drop_connections(catalog: &Catalog, ids: &[String], target: &str) -> bool {
    !catalog.read_only(target)
        && ids.iter().any(|id| {
            catalog.get(id).is_some_and(|connection| {
                connection.folder != target && !catalog.read_only(&connection.folder)
            })
        })
}

/// Why a drop on `target` is refused, in the words of `dropDenied` of the
/// mockup; `None` where the team does not stand in the way.
pub fn drop_denied(catalog: &Catalog, group: bool, target: &str) -> Option<String> {
    let team = catalog.team_of(target)?;
    if group {
        let key = if team.read_only() {
            t!("team-drop-group-ro", team = team.name.as_str())
        } else {
            t!("team-drop-group", team = team.name.as_str())
        };
        return Some(key);
    }
    team.read_only().then(|| {
        t!(
            "team-drop-ro",
            group = crate::team::inner_folder(target).replace('/', " / "),
            team = team.name.as_str()
        )
    })
}

/// A group never drops on itself, on one of its subgroups, on the parent it
/// is already in, or where a group of the same name exists. Groups never
/// cross into or out of a team catalog.
pub fn can_drop_group(catalog: &Catalog, path: &str, target: &str) -> bool {
    if is_within(target, path) && !path.is_empty() || target == parent_of(path) {
        return false;
    }
    if catalog.team_of(path).is_some() || catalog.team_of(target).is_some() {
        return false;
    }
    !catalog.folders.iter().any(|folder| *folder == moved_path(path, target))
}

/// Where `path` lands when dropped on `target` (empty is the top).
pub fn moved_path(path: &str, target: &str) -> String {
    let base = path.rsplit(FOLDER_SEPARATOR).next().unwrap_or(path);
    if target.is_empty() { base.to_string() } else { format!("{target}{FOLDER_SEPARATOR}{base}") }
}

pub fn parent_of(path: &str) -> &str {
    path.rsplit_once(FOLDER_SEPARATOR).map_or("", |(parent, _)| parent)
}

/// A rename is refused when empty, with a separator, or when a sibling
/// already has the name.
pub fn can_rename_group(catalog: &Catalog, path: &str, name: &str) -> bool {
    let name = name.trim();
    if name.is_empty() || name.contains(FOLDER_SEPARATOR) {
        return false;
    }
    let parent = parent_of(path);
    let renamed =
        if parent.is_empty() { name.to_string() } else { format!("{parent}{FOLDER_SEPARATOR}{name}") };
    renamed == path || !catalog.folders.contains(&renamed)
}

/// One undoable change: the catalog as it was before, and the connections
/// it deleted, whose vault entries wait until the step can no longer be
/// undone.
#[derive(Debug, Clone)]
pub struct UndoStep {
    pub before: Catalog,
    pub deleted: Vec<String>,
}

#[derive(Debug, Default)]
pub struct UndoStack {
    steps: Vec<UndoStep>,
}

impl UndoStack {
    /// Keeps `before`; returns the ids of a step dropped for being too old,
    /// whose vault entries can go now.
    pub fn remember(&mut self, before: Catalog, deleted: Vec<String>) -> Vec<String> {
        self.steps.push(UndoStep { before, deleted });
        if self.steps.len() > UNDO_MAX { self.steps.remove(0).deleted } else { Vec::new() }
    }

    pub fn undo(&mut self) -> Option<UndoStep> {
        self.steps.pop()
    }

    /// Every connection deleted and still undoable, for the vault on exit.
    pub fn pending_deletes(&mut self) -> Vec<String> {
        self.steps.drain(..).flat_map(|step| step.deleted).collect()
    }
}

/// Color of a group: its own, else its nearest parent's, else one of the
/// six theme colors picked from the top-level name.
pub fn group_color(catalog: &Catalog, folder: &str, palette: &[[u8; 3]; 6]) -> [u8; 3] {
    let mut current = folder;
    loop {
        if let Some(color) = catalog.folder_colors.get(current).and_then(|hex| parse_hex(hex)) {
            return color;
        }
        if current.is_empty() || !current.contains(FOLDER_SEPARATOR) {
            break;
        }
        current = parent_of(current);
    }
    let top = folder.split(FOLDER_SEPARATOR).next().unwrap_or_default();
    let index = top.bytes().fold(0u32, |hash, byte| hash.wrapping_mul(31).wrapping_add(u32::from(byte)));
    palette[index as usize % palette.len()]
}

pub fn parse_hex(text: &str) -> Option<[u8; 3]> {
    let digits = text.strip_prefix('#')?;
    if digits.len() != 6 {
        return None;
    }
    let byte = |at: usize| u8::from_str_radix(digits.get(at..at + 2)?, 16).ok();
    Some([byte(0)?, byte(2)?, byte(4)?])
}

pub fn to_hex([r, g, b]: [u8; 3]) -> String {
    format!("#{r:02x}{g:02x}{b:02x}")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn connection(name: &str, host: &str, folder: &str) -> Connection {
        Connection { name: name.into(), host: host.into(), folder: folder.into(), ..Connection::new() }
    }

    fn catalog() -> Catalog {
        let mut catalog = Catalog {
            connections: vec![
                Connection { last_used: Some(30), ..connection("PDV 10", "10.0.0.10", "Lojas/Loja 117") },
                Connection {
                    favorite: true,
                    last_used: Some(50),
                    ..connection("PDV 9", "10.0.0.9", "Lojas/Loja 117")
                },
                connection("Servidor", "srv.local", ""),
                Connection { last_used: Some(40), ..connection("Balança", "10.0.1.2", "Lojas/Loja 2280") },
            ],
            ..Catalog::default()
        };
        catalog.normalize();
        catalog
    }

    fn names(list: &[&Connection]) -> Vec<String> {
        list.iter().map(|connection| connection.name.clone()).collect()
    }

    #[test]
    fn sections_by_group_then_natural_name_order() {
        let catalog = catalog();
        let list = visible(&catalog, &Filter::All, "", None, |_| 0);
        assert_eq!(names(&list), ["PDV 9", "PDV 10", "Balança", "Servidor"]);
    }

    #[test]
    fn column_sort_runs_inside_each_section_and_flips() {
        let catalog = catalog();
        let sort = Sort::clicked(None, SortKey::Name);
        assert!(sort.ascending);
        let descending = Sort::clicked(Some(sort), SortKey::Name);
        let list = visible(&catalog, &Filter::All, "", Some(descending), |_| 0);
        assert_eq!(names(&list), ["PDV 10", "PDV 9", "Balança", "Servidor"]);
        let last = Sort::clicked(Some(sort), SortKey::LastUsed);
        assert!(!last.ascending);
        let state = |connection: &Connection| u8::from(connection.name != "PDV 10");
        let list =
            visible(&catalog, &Filter::All, "", Some(Sort { key: SortKey::State, ascending: true }), state);
        assert_eq!(names(&list)[..2], ["PDV 10", "PDV 9"]);
    }

    #[test]
    fn filters_by_group_favorites_recent_and_ungrouped() {
        let catalog = catalog();
        let shown = |filter: Filter, query: &str| names(&visible(&catalog, &filter, query, None, |_| 0));
        assert_eq!(shown(Filter::Group("Lojas".into()), ""), ["PDV 9", "PDV 10", "Balança"]);
        assert_eq!(shown(Filter::Group("Lojas/Loja 117".into()), "10"), ["PDV 9", "PDV 10"]);
        assert_eq!(shown(Filter::Group("Lojas/Loja 117".into()), "pdv 9"), ["PDV 9"]);
        assert_eq!(shown(Filter::Favorites, ""), ["PDV 9"]);
        assert_eq!(shown(Filter::Recent, ""), ["PDV 9", "Balança", "PDV 10"]);
        assert_eq!(shown(Filter::Ungrouped, ""), ["Servidor"]);
    }

    #[test]
    fn natural_order_reads_numbers_as_numbers() {
        assert_eq!(natural_cmp("PDV 9", "pdv 10"), Ordering::Less);
        assert_eq!(natural_cmp("Loja 117", "Loja 0117"), Ordering::Equal);
        assert_eq!(natural_cmp("a", "B"), Ordering::Less);
    }

    #[test]
    fn connect_to_row_follows_the_rule() {
        let catalog = catalog();
        let target = |query: &str, shown: usize| quick_target(query, &catalog, shown);
        assert_eq!(
            target("pdv@10.9.9.9:2222", 0),
            Some(QuickTarget { user: "pdv".into(), host: "10.9.9.9".into(), port: Some(2222) })
        );
        assert!(target("novo.host", 3).is_some());
        assert!(target("caixa1", 0).is_some());
        assert!(target("caixa1", 2).is_none(), "a loose name that finds connections shows only them");
        assert!(target("srv.local", 1).is_none(), "a host in the catalog shows only the connection");
        assert!(target("root@SRV.LOCAL", 0).is_none());
        assert!(target("loja 117", 0).is_none());
        assert!(target("#pdv", 0).is_none());
        assert!(target("host:porta", 0).is_none());
        assert!(target("@host", 0).is_none());
        assert!(QuickTarget::parse("h:5901").unwrap().is_vnc_port());
        assert!(!QuickTarget::parse("h:22").unwrap().is_vnc_port());
    }

    #[test]
    fn team_sections_come_last_with_the_team_name() {
        let mut catalog = catalog();
        catalog.teams = vec![crate::team::Source {
            id: "n2".into(),
            name: "Suporte N2".into(),
            kind: crate::team::Kind::Folder,
            source: String::new(),
            mode: crate::team::Mode::Ro,
            synced: None,
        }];
        let team = Catalog {
            connections: vec![connection("Coletor", "198.51.100.111", "CD Norte/Docas")],
            ..Catalog::default()
        };
        crate::team::attach(&mut catalog, "n2", &team);
        assert_eq!(catalog.folder_label("@n2/CD Norte/Docas"), "Suporte N2 / CD Norte / Docas");
        assert_eq!(catalog.folder_label("Lojas/Caixas"), "Lojas / Caixas");
        let shown = visible(&catalog, &Filter::All, "", None, |_| 0);
        assert_eq!(shown.last().map(|c| c.folder.as_str()), Some("@n2/CD Norte/Docas"));
        assert!(shown.iter().rev().skip(1).all(|c| crate::team::team_id(&c.folder).is_none()));
    }

    #[test]
    fn read_only_team_groups_refuse_drops() {
        let mut catalog = catalog();
        catalog.teams = ["n2", "infra"]
            .map(|id| crate::team::Source {
                id: id.into(),
                name: id.to_uppercase(),
                kind: crate::team::Kind::Folder,
                source: String::new(),
                mode: if id == "n2" { crate::team::Mode::Ro } else { crate::team::Mode::Rw },
                synced: None,
            })
            .to_vec();
        let team = |folder: &str| Catalog {
            connections: vec![connection("Coletor", "198.51.100.111", folder)],
            ..Catalog::default()
        };
        crate::team::attach(&mut catalog, "n2", &team("CD Norte"));
        crate::team::attach(&mut catalog, "infra", &team("Rede"));
        let mine = catalog.connections[0].id.clone();
        let id_in =
            |folder: &str| catalog.connections.iter().find(|c| c.folder == folder).unwrap().id.clone();
        let (ro, rw) = (id_in("@n2/CD Norte"), id_in("@infra/Rede"));
        assert!(!can_drop_connections(&catalog, std::slice::from_ref(&mine), "@n2/CD Norte"));
        assert!(!can_drop_connections(&catalog, std::slice::from_ref(&ro), "Lojas"), "read-only stays put");
        assert!(can_drop_connections(&catalog, std::slice::from_ref(&mine), "@infra/Rede"));
        assert!(can_drop_connections(&catalog, std::slice::from_ref(&rw), "Lojas"));
        assert!(!can_drop_group(&catalog, "Lojas", "@infra/Rede"));
        assert!(!can_drop_group(&catalog, "@n2/CD Norte", ""));
        assert!(drop_denied(&catalog, false, "@n2/CD Norte").is_some_and(|why| why.contains("CD Norte")));
        assert!(drop_denied(&catalog, false, "@infra/Rede").is_none());
        assert!(drop_denied(&catalog, true, "@infra/Rede").is_some());
        assert!(drop_denied(&catalog, false, "Lojas").is_none());
    }

    #[test]
    fn drop_rules() {
        let mut catalog = catalog();
        catalog.folders.push("Loja 117".into());
        catalog.normalize();
        assert!(!can_drop_group(&catalog, "Lojas", "Lojas"), "on itself");
        assert!(!can_drop_group(&catalog, "Lojas", "Lojas/Loja 117"), "on a subgroup");
        assert!(!can_drop_group(&catalog, "Lojas/Loja 117", "Lojas"), "on its own parent");
        assert!(!can_drop_group(&catalog, "Lojas/Loja 117", ""), "over a group of the same name");
        assert!(can_drop_group(&catalog, "Lojas/Loja 2280", ""));
        assert!(can_drop_group(&catalog, "Loja 117", "Lojas/Loja 2280"));
        assert_eq!(moved_path("Lojas/Loja 2280", ""), "Loja 2280");
        let ids = |names: &[&str]| -> Vec<String> {
            names
                .iter()
                .map(|name| catalog.connections.iter().find(|c| c.name == *name).unwrap().id.clone())
                .collect()
        };
        assert!(!can_drop_connections(&catalog, &ids(&["PDV 9", "PDV 10"]), "Lojas/Loja 117"));
        assert!(can_drop_connections(&catalog, &ids(&["PDV 9", "Servidor"]), "Lojas/Loja 117"));
        assert!(can_rename_group(&catalog, "Lojas/Loja 117", "Loja 118"));
        assert!(!can_rename_group(&catalog, "Lojas/Loja 117", "Loja 2280"));
        assert!(!can_rename_group(&catalog, "Lojas/Loja 117", "a/b"));
        assert!(can_rename_group(&catalog, "Lojas/Loja 117", "Loja 117"));
    }

    #[test]
    fn undo_restores_in_reverse_order_and_keeps_deleted_ids() {
        let mut catalog = catalog();
        let mut stack = UndoStack::default();
        let original = catalog.clone();
        stack.remember(catalog.clone(), Vec::new());
        catalog.rename_folder("Lojas", "Filiais");
        let id = catalog.connections[2].id.clone();
        stack.remember(catalog.clone(), vec![id.clone()]);
        catalog.remove(&id);
        let step = stack.undo().unwrap();
        assert_eq!(step.deleted, [id]);
        catalog = step.before;
        assert_eq!(catalog.connections.len(), 4);
        catalog = stack.undo().unwrap().before;
        assert_eq!(catalog, original);
        assert!(stack.undo().is_none());
        for step in 0..=UNDO_MAX {
            let dropped = stack.remember(catalog.clone(), vec![step.to_string()]);
            assert_eq!(dropped, if step == UNDO_MAX { vec!["0".to_string()] } else { vec![] });
        }
        assert_eq!(stack.pending_deletes().len(), UNDO_MAX);
    }

    #[test]
    fn group_colors_inherit_and_fall_back_to_the_theme() {
        let mut catalog = catalog();
        let palette = [[1, 1, 1], [2, 2, 2], [3, 3, 3], [4, 4, 4], [5, 5, 5], [6, 6, 6]];
        let fallback = group_color(&catalog, "Lojas/Loja 117", &palette);
        assert_eq!(fallback, group_color(&catalog, "Lojas", &palette));
        catalog.folder_colors.insert("Lojas".into(), to_hex([0x3b, 0x82, 0xf6]));
        assert_eq!(group_color(&catalog, "Lojas/Loja 117", &palette), [0x3b, 0x82, 0xf6]);
        assert_eq!(parse_hex("#3B82F6"), Some([0x3b, 0x82, 0xf6]));
        assert_eq!(parse_hex("3b82f6"), None);
    }
}
