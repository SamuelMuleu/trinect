//! The connection catalog: folders, tags and services per host, stored as
//! TOML without any secret. Passwords live in the system vault (`vault`).

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};

pub const DEFAULT_VNC_PORT: u16 = 5900;
pub const DEFAULT_SSH_PORT: u16 = 22;
/// Separates the levels of a folder path, as in "Lojas/Loja 117".
pub const FOLDER_SEPARATOR: char = '/';

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Catalog {
    /// Every folder, also the empty ones; folders of connections are added
    /// by `normalize`.
    #[serde(default)]
    pub folders: Vec<String>,
    /// Color picked for a group, as "#rrggbb"; groups without one take a
    /// color of the theme.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub folder_colors: BTreeMap<String, String>,
    /// Default SSH login of a group, which its connections and those of
    /// its subgroups may inherit.
    #[serde(default, rename = "folder_credential", skip_serializing_if = "BTreeMap::is_empty")]
    pub folder_credentials: BTreeMap<String, GroupCredential>,
    #[serde(default, rename = "connection")]
    pub connections: Vec<Connection>,
    /// Saved commands, offered in the terminal and in "run on several".
    #[serde(default, rename = "command", skip_serializing_if = "Vec::is_empty")]
    pub commands: Vec<SavedCommand>,
    /// Team catalogs; their connections are kept apart (`team`) and shown
    /// under groups prefixed with `@<id>/`.
    #[serde(default, rename = "team", skip_serializing_if = "Vec::is_empty")]
    pub teams: Vec<crate::team::Source>,
}

/// A command saved for every connection (`scope` empty) or for a group and
/// its subgroups.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct SavedCommand {
    pub name: String,
    #[serde(rename = "cmd")]
    pub command: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub scope: String,
    /// Written in the prompt without Enter, for the user to check first.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub paste: bool,
    /// Asks before running even without a dangerous word.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub confirm: bool,
}

impl SavedCommand {
    pub fn applies_to(&self, folder: &str) -> bool {
        self.scope.is_empty()
            || folder == self.scope
            || folder.strip_prefix(&self.scope).is_some_and(|rest| rest.starts_with('/'))
    }

    /// Dangerous by its words or marked by the user.
    pub fn needs_confirm(&self) -> bool {
        self.confirm || !crate::multi_run::danger_words(&self.command).is_empty()
    }
}

/// "Credenciais padrão do grupo": the login a connection that inherits
/// gets a copy of. The password, if any, lives in the vault of each
/// connection.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct GroupCredential {
    #[serde(default)]
    pub user: String,
    #[serde(default)]
    pub auth: CredentialAuth,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub key_file: Option<PathBuf>,
    /// As `SshSettings::jump`: a connection id, a typed address or empty.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub jump: String,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum CredentialAuth {
    #[default]
    Password,
    Key,
    Agent,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Connection {
    /// Stable key of the vault entries; never shown.
    pub id: String,
    pub name: String,
    pub host: String,
    /// Empty for the root.
    #[serde(default)]
    pub folder: String,
    #[serde(default)]
    pub tags: Vec<String>,
    #[serde(default)]
    pub services: Services,
    #[serde(default)]
    pub vnc: VncSettings,
    #[serde(default)]
    pub ssh: SshSettings,
    #[serde(default, skip_serializing_if = "is_false")]
    pub favorite: bool,
    /// Unix seconds of the last time it was opened.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_used: Option<u64>,
    /// Free text shown in the editor, as "scale on ttyS1".
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub notes: String,
    /// The SSH login is a copy of the nearest group credential.
    #[serde(default, skip_serializing_if = "is_false")]
    pub inherit: bool,
}

fn is_false(value: &bool) -> bool {
    !value
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Services {
    pub sftp: bool,
    pub vnc: bool,
    pub ssh: bool,
}

impl Default for Services {
    fn default() -> Self {
        Self { sftp: false, vnc: true, ssh: false }
    }
}

impl Services {
    /// What a connection made in the editor starts with, as the mockup.
    pub const ALL: Services = Services { sftp: true, vnc: true, ssh: true };

    /// SFTP and the terminal share one SSH login.
    pub fn uses_ssh_login(self) -> bool {
        self.sftp || self.ssh
    }

    pub fn any(self) -> bool {
        self.sftp || self.vnc || self.ssh
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VncSettings {
    pub port: u16,
    /// Only applies when the connection has an SSH login.
    pub tunnel: bool,
}

impl Default for VncSettings {
    fn default() -> Self {
        Self { port: DEFAULT_VNC_PORT, tunnel: true }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SshSettings {
    pub port: u16,
    #[serde(default)]
    pub user: String,
    /// Relative paths are taken from the SSH keys folder of the preferences.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub key_file: Option<PathBuf>,
    /// The jump host (ProxyJump): the id of a catalog connection with SSH,
    /// or a typed `user@host:port`. Empty for a direct connection.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub jump: String,
    /// Port forwards of every session of this connection.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub forwards: Vec<Forward>,
}

impl Default for SshSettings {
    fn default() -> Self {
        Self {
            port: DEFAULT_SSH_PORT,
            user: String::new(),
            key_file: None,
            jump: String::new(),
            forwards: Vec::new(),
        }
    }
}

/// One `-L` or `-R` forward kept with the connection.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Forward {
    /// `true` for `-R`: the port listens on the server.
    #[serde(default)]
    pub remote: bool,
    pub listen: u16,
    pub host: String,
    pub port: u16,
    /// Starts when the session connects; otherwise from the Ports dialog.
    #[serde(default)]
    pub auto: bool,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub note: String,
}

impl Connection {
    pub fn new() -> Self {
        Self {
            id: new_id(),
            name: String::new(),
            host: String::new(),
            folder: String::new(),
            tags: Vec::new(),
            services: Services::default(),
            vnc: VncSettings::default(),
            ssh: SshSettings::default(),
            favorite: false,
            last_used: None,
            notes: String::new(),
            inherit: false,
        }
    }

    pub fn tunnels_vnc(&self) -> bool {
        self.services.vnc && self.vnc.tunnel && self.services.uses_ssh_login()
    }

    /// Every word of the query must appear in the name, host, folder or a
    /// tag, ignoring case: "117 301" finds "PDV 301" in "Loja 117"; "#pdv"
    /// looks only at the tags.
    pub fn matches(&self, query: &str) -> bool {
        let haystack =
            format!("{}\n{}\n{}\n{}", self.name, self.host, self.folder, self.tags.join("\n")).to_lowercase();
        query.split_whitespace().all(|word| match word.strip_prefix('#') {
            Some(tag) if !tag.is_empty() => {
                let tag = tag.to_lowercase();
                self.tags.iter().any(|known| known.to_lowercase().contains(&tag))
            }
            _ => haystack.contains(&word.to_lowercase()),
        })
    }

    pub fn in_folder(&self, folder: &str) -> bool {
        is_within(&self.folder, folder)
    }
}

/// The credential of `folder` or of its nearest parent in `credentials`.
pub fn group_credential<'a>(
    credentials: &'a BTreeMap<String, GroupCredential>,
    folder: &str,
) -> Option<(&'a str, &'a GroupCredential)> {
    let mut path = folder;
    while !path.is_empty() {
        if let Some((group, credential)) = credentials.get_key_value(path) {
            return Some((group.as_str(), credential));
        }
        path = path.rsplit_once(FOLDER_SEPARATOR).map_or("", |(parent, _)| parent);
    }
    None
}

impl GroupCredential {
    /// Writes the login into `connection`; a jump to itself is dropped.
    pub fn apply(&self, connection: &mut Connection) {
        connection.ssh.user = self.user.clone();
        connection.ssh.key_file = match self.auth {
            CredentialAuth::Key => self.key_file.clone(),
            CredentialAuth::Password | CredentialAuth::Agent => None,
        };
        connection.ssh.jump = if self.jump == connection.id { String::new() } else { self.jump.clone() };
    }
}

/// `folder` is `parent` or below it; the empty parent holds everything.
pub fn is_within(folder: &str, parent: &str) -> bool {
    parent.is_empty()
        || folder == parent
        || folder.strip_prefix(parent).is_some_and(|rest| rest.starts_with(FOLDER_SEPARATOR))
}

/// Unique enough for one catalog: creation time in nanoseconds plus a
/// process counter, so two connections made in the same instant differ.
pub fn new_id() -> String {
    use std::sync::atomic::{AtomicU32, Ordering};
    static COUNTER: AtomicU32 = AtomicU32::new(0);
    let nanos = SystemTime::now().duration_since(UNIX_EPOCH).map(|time| time.as_nanos()).unwrap_or_default();
    format!("{nanos:x}-{:x}", COUNTER.fetch_add(1, Ordering::Relaxed))
}

/// Trims a folder path typed by the user: no empty levels, no spaces
/// around the separators.
pub fn clean_folder(folder: &str) -> String {
    folder
        .split(FOLDER_SEPARATOR)
        .map(str::trim)
        .filter(|level| !level.is_empty())
        .collect::<Vec<_>>()
        .join(&FOLDER_SEPARATOR.to_string())
}

/// Splits tags typed as "pdv, caixa self" into ["pdv", "caixa self"].
pub fn parse_tags(text: &str) -> Vec<String> {
    let mut tags: Vec<String> = Vec::new();
    for tag in text.split(',').map(str::trim).filter(|tag| !tag.is_empty()) {
        if !tags.iter().any(|known| known == tag) {
            tags.push(tag.to_string());
        }
    }
    tags
}

impl Catalog {
    pub fn from_toml(text: &str) -> Result<Self, String> {
        let mut catalog: Catalog = toml::from_str(text).map_err(|error| error.to_string())?;
        catalog.normalize();
        Ok(catalog)
    }

    pub fn to_toml(&self) -> String {
        toml::to_string_pretty(self).expect("the catalog always serializes")
    }

    /// A missing file is an empty catalog.
    pub fn load(path: &Path) -> Result<Self, String> {
        match std::fs::read_to_string(path) {
            Ok(text) => Self::from_toml(&text).map_err(|error| format!("{}: {error}", path.display())),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(Self::default()),
            Err(error) => Err(format!("{}: {error}", path.display())),
        }
    }

    pub fn save(&self, path: &Path) -> Result<(), String> {
        write_atomically(path, &self.to_toml())
    }

    /// Adds the imported connections; one whose id is already here replaces
    /// it. Returns how many came in.
    pub fn import(&mut self, other: Catalog) -> usize {
        let count = other.connections.len();
        self.folders.extend(other.folders);
        for connection in other.connections {
            match self.connections.iter_mut().find(|current| current.id == connection.id) {
                Some(current) => *current = connection,
                None => self.connections.push(connection),
            }
        }
        self.normalize();
        count
    }

    /// Every folder and its parents listed once, sorted.
    pub fn normalize(&mut self) {
        for connection in &mut self.connections {
            connection.folder = clean_folder(&connection.folder);
        }
        let mut folders: Vec<String> = self
            .folders
            .iter()
            .map(|folder| clean_folder(folder))
            .chain(self.connections.iter().map(|connection| connection.folder.clone()))
            .filter(|folder| !folder.is_empty())
            .collect();
        // `@id` alone is the team head of the sidebar, not a group.
        let parents: Vec<String> = folders
            .iter()
            .flat_map(|folder| {
                folder
                    .match_indices(FOLDER_SEPARATOR)
                    .map(|(index, _)| folder[..index].to_string())
                    .filter(|parent| !parent.starts_with('@') || parent.contains(FOLDER_SEPARATOR))
                    .collect::<Vec<_>>()
            })
            .collect();
        folders.extend(parents);
        folders.sort_by_key(|folder| folder.to_lowercase());
        folders.dedup();
        self.folders = folders;
        self.folder_credentials.retain(|folder, _| self.folders.contains(folder));
        self.sync_inherited();
    }

    /// Sets or, with `None`, removes the credential of `group`; returns
    /// the connections that inherit it now.
    pub fn set_group_credential(&mut self, group: &str, credential: Option<GroupCredential>) -> Vec<String> {
        match credential {
            Some(credential) => self.folder_credentials.insert(group.to_string(), credential),
            None => self.folder_credentials.remove(group),
        };
        self.sync_inherited();
        self.connections
            .iter()
            .filter(|connection| connection.inherit && connection.in_folder(group))
            .map(|connection| connection.id.clone())
            .collect()
    }

    /// Copies each group credential into the connections that inherit it;
    /// one whose groups have none keeps its login and stops inheriting.
    pub fn sync_inherited(&mut self) {
        for connection in &mut self.connections {
            if !connection.inherit {
                continue;
            }
            match group_credential(&self.folder_credentials, &connection.folder) {
                Some((_, credential)) => credential.apply(connection),
                None => connection.inherit = false,
            }
        }
    }

    /// The team a group or connection folder belongs to.
    pub fn team_of(&self, folder: &str) -> Option<&crate::team::Source> {
        let id = crate::team::team_id(folder)?;
        self.teams.iter().find(|team| team.id == id)
    }

    /// `folderLabel` of the mockup: `CD Norte / Caixas`, or for a team
    /// group `Suporte N2 / CD Norte`, with the team name for `@id`.
    pub fn folder_label(&self, folder: &str) -> String {
        match self.team_of(folder) {
            Some(team) => std::iter::once(team.name.as_str())
                .chain(
                    crate::team::inner_folder(folder).split(FOLDER_SEPARATOR).filter(|part| !part.is_empty()),
                )
                .collect::<Vec<_>>()
                .join(" / "),
            None => folder.replace(FOLDER_SEPARATOR, " / "),
        }
    }

    /// A group of a read-only team catalog: nothing in it changes here.
    pub fn read_only(&self, folder: &str) -> bool {
        self.team_of(folder).is_some_and(crate::team::Source::read_only)
    }

    /// The catalog of this person alone, as `catalog.toml` keeps it.
    pub fn personal(&self) -> Catalog {
        let mut personal = self.clone();
        for team in &self.teams {
            crate::team::detach(&mut personal, &team.id);
        }
        personal
    }

    pub fn get(&self, id: &str) -> Option<&Connection> {
        self.connections.iter().find(|connection| connection.id == id)
    }

    /// Inserts or replaces by id.
    pub fn upsert(&mut self, connection: Connection) {
        match self.connections.iter_mut().find(|current| current.id == connection.id) {
            Some(current) => *current = connection,
            None => self.connections.push(connection),
        }
        self.normalize();
    }

    /// Renames or moves a group with its subgroups, connections and colors.
    pub fn rename_folder(&mut self, path: &str, destination: &str) {
        let rename = |folder: &str| -> String {
            match folder.strip_prefix(path) {
                Some(rest) if rest.is_empty() || rest.starts_with(FOLDER_SEPARATOR) => {
                    format!("{destination}{rest}")
                }
                _ => folder.to_string(),
            }
        };
        self.folders = self.folders.iter().map(|folder| rename(folder)).collect();
        for connection in &mut self.connections {
            connection.folder = rename(&connection.folder);
        }
        self.folder_colors = std::mem::take(&mut self.folder_colors)
            .into_iter()
            .map(|(folder, color)| (rename(&folder), color))
            .collect();
        self.folder_credentials = std::mem::take(&mut self.folder_credentials)
            .into_iter()
            .map(|(folder, credential)| (rename(&folder), credential))
            .collect();
        self.normalize();
    }

    pub fn remove(&mut self, id: &str) {
        self.connections.retain(|connection| connection.id != id);
    }

    /// Removes a group and its subgroups. Their connections go to
    /// `destination` (empty for no group), and so does the scope of the
    /// saved commands kept for them. Returns how many connections moved.
    pub fn delete_folder(&mut self, folder: &str, destination: &str) -> usize {
        if folder.is_empty() || is_within(destination, folder) && !destination.is_empty() {
            return 0;
        }
        let mut moved = 0;
        for connection in &mut self.connections {
            if is_within(&connection.folder, folder) {
                connection.folder = destination.to_string();
                moved += 1;
            }
        }
        for command in &mut self.commands {
            if !command.scope.is_empty() && is_within(&command.scope, folder) {
                command.scope = destination.to_string();
            }
        }
        self.folders.retain(|current| !is_within(current, folder));
        self.folder_colors.retain(|current, _| !is_within(current, folder));
        self.folder_credentials.retain(|current, _| !is_within(current, folder));
        self.normalize();
        moved
    }
}

/// Writes through a temporary file in the same folder, so a crash never
/// leaves half a catalog.
pub fn write_atomically(path: &Path, text: &str) -> Result<(), String> {
    let describe = |error: std::io::Error| format!("{}: {error}", path.display());
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(describe)?;
    }
    let temporary = path.with_extension("toml.tmp");
    std::fs::write(&temporary, text).map_err(describe)?;
    std::fs::rename(&temporary, path).map_err(describe)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pdv(name: &str, folder: &str, tags: &[&str]) -> Connection {
        Connection {
            name: name.into(),
            host: "192.0.2.10".into(),
            folder: folder.into(),
            tags: tags.iter().map(|tag| tag.to_string()).collect(),
            services: Services { sftp: true, vnc: true, ssh: true },
            ssh: SshSettings {
                user: "root".into(),
                key_file: Some("id_ed25519".into()),
                ..Default::default()
            },
            ..Connection::new()
        }
    }

    #[test]
    fn toml_round_trip_keeps_everything_and_no_secret() {
        let mut catalog = Catalog {
            folder_credentials: BTreeMap::new(),
            commands: vec![],
            teams: vec![],
            folders: vec!["Vazia".into()],
            folder_colors: BTreeMap::from([("Lojas".into(), "#3b82f6".into())]),
            connections: vec![
                Connection {
                    favorite: true,
                    last_used: Some(1_764_500_000),
                    ..pdv("PDV 301", "Lojas/Loja 117", &["pdv", "self"])
                },
                Connection { name: "Servidor".into(), host: "srv".into(), ..Connection::new() },
            ],
        };
        catalog.normalize();
        let text = catalog.to_toml();
        assert_eq!(Catalog::from_toml(&text).unwrap(), catalog);
        assert_eq!(catalog.folders, ["Lojas", "Lojas/Loja 117", "Vazia"]);
        assert!(!text.to_lowercase().contains("password") && !text.contains("senha"));
        assert!(text.contains("favorite = true") && text.contains("[folder_colors]"));
    }

    #[test]
    fn old_files_without_the_new_fields_still_load() {
        let old = "folders = [\"Lojas\"]\n\n[[connection]]\nid = \"a\"\nname = \"x\"\nhost = \"h\"\nfolder = \"Lojas\"\n";
        let catalog = Catalog::from_toml(old).unwrap();
        assert!(catalog.folder_colors.is_empty());
        assert!(!catalog.connections[0].favorite && catalog.connections[0].last_used.is_none());
        let text = catalog.to_toml();
        assert!(!text.contains("favorite") && !text.contains("last_used") && !text.contains("folder_colors"));
    }

    #[test]
    fn renaming_a_group_carries_subgroups_connections_and_colors() {
        let mut catalog = Catalog {
            folder_credentials: BTreeMap::new(),
            commands: vec![],
            teams: vec![],
            folders: vec!["Lojas/Loja 117".into(), "Lojas 2".into()],
            folder_colors: BTreeMap::from([("Lojas/Loja 117".into(), "#ff0000".into())]),
            connections: vec![pdv("A", "Lojas/Loja 117", &[]), pdv("B", "Lojas 2", &[])],
        };
        catalog.normalize();
        catalog.rename_folder("Lojas", "Filiais/Lojas");
        assert_eq!(catalog.folders, ["Filiais", "Filiais/Lojas", "Filiais/Lojas/Loja 117", "Lojas 2"]);
        assert_eq!(catalog.connections[0].folder, "Filiais/Lojas/Loja 117");
        assert_eq!(catalog.connections[1].folder, "Lojas 2");
        assert!(catalog.folder_colors.contains_key("Filiais/Lojas/Loja 117"));
    }

    #[test]
    fn hash_words_look_only_at_tags() {
        let connection = pdv("PDV 301", "pdv", &["caixa"]);
        assert!(connection.matches("#cai"));
        assert!(!connection.matches("#pdv"));
    }

    #[test]
    fn missing_fields_take_defaults() {
        let catalog = Catalog::from_toml("[[connection]]\nid = \"a\"\nname = \"x\"\nhost = \"h\"\n").unwrap();
        let connection = &catalog.connections[0];
        assert_eq!(connection.services, Services::default());
        assert_eq!((connection.vnc.port, connection.ssh.port), (5900, 22));
        assert!(Catalog::from_toml("connection = 3").is_err());
    }

    #[test]
    fn search_matches_every_word_anywhere() {
        let connection = pdv("PDV 301", "Loja 117", &["caixa"]);
        assert!(connection.matches("117 301"));
        assert!(connection.matches("CAIXA 192.0.2"));
        assert!(connection.matches(""));
        assert!(!connection.matches("117 302"));
    }

    #[test]
    fn folders_hold_their_subfolders() {
        let mut catalog = Catalog {
            folder_credentials: BTreeMap::new(),
            commands: vec![],
            teams: vec![],
            folders: vec![],
            folder_colors: BTreeMap::new(),
            connections: vec![pdv("A", "Lojas/Loja 117", &[]), pdv("B", "Lojas/Loja 2280", &[])],
        };
        catalog.normalize();
        let names = |folder| {
            catalog
                .connections
                .iter()
                .filter(|c| c.in_folder(folder))
                .map(|c| c.name.clone())
                .collect::<Vec<_>>()
        };
        assert_eq!(names("Lojas"), ["A", "B"]);
        assert_eq!(names("Lojas/Loja 117"), ["A"]);
        assert_eq!(names(""), ["A", "B"]);
    }

    #[test]
    fn deleting_a_group_moves_what_is_inside() {
        let mut catalog = Catalog {
            folders: vec!["Lojas/Loja 117/Caixas".into(), "Quiosques".into()],
            connections: vec![
                pdv("A", "Lojas/Loja 117", &[]),
                pdv("B", "Lojas/Loja 117/Caixas", &[]),
                pdv("C", "Lojas/Loja 204", &[]),
            ],
            commands: vec![
                SavedCommand {
                    name: "carga".into(),
                    scope: "Lojas/Loja 117/Caixas".into(),
                    ..Default::default()
                },
                SavedCommand { name: "uptime".into(), ..Default::default() },
            ],
            ..Catalog::default()
        };
        catalog.folder_colors.insert("Lojas/Loja 117".into(), "#55a6e6".into());
        catalog.normalize();
        assert_eq!(catalog.delete_folder("Lojas/Loja 117", "Lojas/Loja 117/Caixas"), 0, "not into itself");
        assert_eq!(catalog.delete_folder("Lojas/Loja 117", "Lojas"), 2);
        let folder = |name: &str| catalog.connections.iter().find(|c| c.name == name).unwrap().folder.clone();
        assert_eq!([folder("A"), folder("B"), folder("C")], ["Lojas", "Lojas", "Lojas/Loja 204"]);
        assert_eq!(catalog.folders, ["Lojas", "Lojas/Loja 204", "Quiosques"]);
        assert!(catalog.folder_colors.is_empty());
        assert_eq!(catalog.commands[0].scope, "Lojas");
        assert_eq!(catalog.commands[1].scope, "");
        assert_eq!(catalog.delete_folder("Quiosques", ""), 0);
        assert_eq!(catalog.delete_folder("Lojas", ""), 3);
        assert!(catalog.folders.is_empty());
        assert!(catalog.connections.iter().all(|c| c.folder.is_empty()));
    }

    #[test]
    fn import_replaces_by_id_and_adds_the_rest() {
        let first = pdv("PDV 301", "Loja 117", &[]);
        let mut catalog = Catalog {
            folder_credentials: BTreeMap::new(),
            commands: vec![],
            teams: vec![],
            folders: vec![],
            folder_colors: BTreeMap::new(),
            connections: vec![first.clone()],
        };
        let renamed = Connection { name: "PDV 301 novo".into(), ..first };
        let other = Catalog {
            folder_credentials: BTreeMap::new(),
            commands: vec![],
            teams: vec![],
            folders: vec![],
            folder_colors: BTreeMap::new(),
            connections: vec![renamed, pdv("PDV 302", "Loja 117", &[])],
        };
        assert_eq!(catalog.import(other), 2);
        let names: Vec<_> = catalog.connections.iter().map(|c| c.name.as_str()).collect();
        assert_eq!(names, ["PDV 301 novo", "PDV 302"]);
    }

    #[test]
    fn typed_folders_and_tags_are_cleaned() {
        assert_eq!(clean_folder(" Lojas / /Loja 117/ "), "Lojas/Loja 117");
        assert_eq!(parse_tags("pdv, caixa self,,pdv"), ["pdv", "caixa self"]);
        assert!(pdv("A", "", &[]).tunnels_vnc());
    }

    #[test]
    fn save_and_load_through_a_file() {
        let dir = std::env::temp_dir().join(format!("shellview-catalog-{}", std::process::id()));
        let path = dir.join("catalog.toml");
        assert_eq!(Catalog::load(&path).unwrap(), Catalog::default());
        let mut catalog = Catalog {
            folder_credentials: BTreeMap::new(),
            commands: vec![],
            teams: vec![],
            folders: vec![],
            folder_colors: BTreeMap::new(),
            connections: vec![pdv("PDV 301", "Loja 117", &[])],
        };
        catalog.normalize();
        catalog.save(&path).unwrap();
        assert_eq!(Catalog::load(&path).unwrap(), catalog);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn group_credentials_reach_the_connections_that_inherit() {
        let mut catalog = Catalog {
            connections: vec![pdv("PDV 301", "Lojas/Loja 117", &[]), pdv("PDV 302", "Lojas/Loja 117", &[])],
            ..Catalog::default()
        };
        catalog.connections[0].inherit = true;
        catalog.connections[1].ssh.user = "own".into();
        catalog.normalize();
        assert!(!catalog.connections[0].inherit, "no group has a credential yet");

        let credential = GroupCredential {
            user: "pdv".into(),
            auth: CredentialAuth::Key,
            key_file: Some("~/.ssh/loja117".into()),
            jump: catalog.connections[0].id.clone(),
        };
        catalog.folder_credentials.insert("Lojas".into(), credential.clone());
        catalog.connections[0].inherit = true;
        catalog.normalize();
        let (group, found) = group_credential(&catalog.folder_credentials, "Lojas/Loja 117").unwrap();
        assert_eq!((group, found), ("Lojas", &credential));
        let inherited = &catalog.connections[0].ssh;
        assert_eq!(
            (inherited.user.as_str(), inherited.key_file.as_deref()),
            ("pdv", Some(Path::new("~/.ssh/loja117")))
        );
        assert!(inherited.jump.is_empty(), "a connection is never its own jump");
        assert_eq!(catalog.connections[1].ssh.user, "own", "without inherit the login stays");

        let text = catalog.to_toml();
        assert_eq!(Catalog::from_toml(&text).unwrap(), catalog);
        catalog.rename_folder("Lojas", "Filiais");
        assert!(group_credential(&catalog.folder_credentials, "Filiais/Loja 117").is_some());
        assert!(catalog.set_group_credential("Filiais", None).is_empty());
        assert!(!catalog.connections[0].inherit, "removing the credential ends the inheritance");
        catalog.set_group_credential("Filiais", Some(credential));
        catalog.connections.clear();
        catalog.delete_folder("Filiais", "");
        assert!(catalog.folder_credentials.is_empty());
    }

    #[test]
    fn saved_commands_round_trip_and_follow_their_group() {
        let text = "[[command]]\nname = \"Disco\"\ncmd = \"df -h\"\n\n[[command]]\nname = \"Caixa\"\ncmd = \"systemctl restart caixa\"\nscope = \"Lojas\"\nconfirm = true\n";
        let catalog: Catalog = toml::from_str(text).unwrap();
        assert_eq!(catalog.commands.len(), 2);
        assert_eq!(toml::from_str::<Catalog>(&toml::to_string(&catalog).unwrap()).unwrap(), catalog);
        let (all, stores) = (&catalog.commands[0], &catalog.commands[1]);
        assert!(all.applies_to("Servidores") && all.applies_to(""));
        assert!(stores.applies_to("Lojas") && stores.applies_to("Lojas/Loja 117"));
        assert!(!stores.applies_to("Lojas2") && !stores.applies_to(""));
        assert!(!all.needs_confirm() && stores.needs_confirm());
    }
}
