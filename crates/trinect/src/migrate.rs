//! Data kept under the former name of the app, shellview: the config,
//! cache and data folders, the vault service, the built-in terminal
//! themes and the key of the snapshot timestamp. The folders are copied
//! once, before anything reads them; the vault moves one secret at a time,
//! when it is first read (`vault`).

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

pub const LEGACY_NAME: &str = "shellview";
const NAME: &str = "trinect";

/// The vault service the secrets were saved under.
pub const LEGACY_SERVICE: &str = LEGACY_NAME;
/// The PNG text key of snapshots taken before the rename.
pub const LEGACY_TAKEN_KEY: &str = "shellview-taken";

/// The built-in terminal themes saved in `preferences.toml` by their
/// former names.
pub fn terminal_theme(name: &str) -> Option<&'static str> {
    match name {
        "shellview" => Some(crate::theme::TRINECT_TERMINAL),
        "shellview-light" => Some("trinect-light"),
        _ => None,
    }
}

/// One folder copied to its new place.
#[derive(Debug, PartialEq, Eq)]
pub struct Copied {
    pub from: PathBuf,
    pub to: PathBuf,
}

/// One folder that could not be copied; its old place is untouched.
#[derive(Debug)]
pub struct Failed {
    pub from: PathBuf,
    pub to: PathBuf,
    pub error: io::Error,
}

#[derive(Debug, Default)]
pub struct Report {
    pub copied: Vec<Copied>,
    pub failed: Vec<Failed>,
}

impl Report {
    /// Whether the copy into `dir` failed, so that folder holds none of
    /// the old data.
    pub fn failed_into(&self, dir: &Path) -> bool {
        self.failed.iter().any(|failed| failed.to == dir)
    }
}

/// The config, cache and data folders of the user, old and new name. On
/// Windows the config and data folders are the same and come once.
fn folders() -> Vec<(PathBuf, PathBuf)> {
    let Some(dirs) = directories::BaseDirs::new() else { return Vec::new() };
    let mut pairs = Vec::new();
    for base in [dirs.config_dir(), dirs.cache_dir(), dirs.data_dir()] {
        let pair = (base.join(LEGACY_NAME), base.join(NAME));
        if !pairs.contains(&pair) {
            pairs.push(pair);
        }
    }
    pairs
}

/// Copies each old folder whose new one does not exist yet.
pub fn run() -> Report {
    let mut report = Report::default();
    for (from, to) in folders() {
        match copy_folder(&from, &to) {
            Ok(true) => report.copied.push(Copied { from, to }),
            Ok(false) => {}
            Err(error) => report.failed.push(Failed { from, to, error }),
        }
    }
    report
}

/// Copies `old` to `new` when `old` exists and `new` does not. The copy
/// is made beside `new` and renamed into place once complete, so an
/// interrupted copy leaves no `new` and the next start tries again. `old`
/// stays as it is.
pub fn copy_folder(old: &Path, new: &Path) -> io::Result<bool> {
    if new.symlink_metadata().is_ok() || !old.is_dir() {
        return Ok(false);
    }
    let mut partial = new.as_os_str().to_owned();
    partial.push(".partial");
    let partial = PathBuf::from(partial);
    if partial.symlink_metadata().is_ok() {
        fs::remove_dir_all(&partial)?;
    }
    if let Some(parent) = new.parent() {
        fs::create_dir_all(parent)?;
    }
    copy_tree(old, &partial)?;
    fs::rename(&partial, new)?;
    Ok(true)
}

fn copy_tree(from: &Path, to: &Path) -> io::Result<()> {
    fs::create_dir(to)?;
    for entry in fs::read_dir(from)? {
        let entry = entry?;
        let kind = entry.file_type()?;
        let target = to.join(entry.file_name());
        if kind.is_dir() {
            copy_tree(&entry.path(), &target)?;
        } else if kind.is_symlink() {
            copy_link(&entry.path(), &target)?;
        } else {
            fs::copy(entry.path(), &target)?;
        }
    }
    // After the content, in case the folder is read-only.
    fs::set_permissions(to, fs::metadata(from)?.permissions())
}

#[cfg(unix)]
fn copy_link(from: &Path, to: &Path) -> io::Result<()> {
    std::os::unix::fs::symlink(fs::read_link(from)?, to)
}

#[cfg(not(unix))]
fn copy_link(from: &Path, to: &Path) -> io::Result<()> {
    fs::copy(from, to).map(drop)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scratch(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("trinect-migrate-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    /// A config folder as the app leaves it: catalog, preferences,
    /// known_hosts with a VNC key, and a team clone.
    fn old_config(root: &Path) -> PathBuf {
        let old = root.join(LEGACY_NAME);
        fs::create_dir_all(old.join("teams/infra/repo/.git")).unwrap();
        fs::write(old.join("catalog.toml"), "[[connection]]\nid = \"a1\"\nhost = \"192.0.2.10\"\n").unwrap();
        fs::write(old.join("preferences.toml"), "terminal_theme = \"shellview\"\n").unwrap();
        fs::write(old.join("known_hosts"), "[192.0.2.10]:5900 ssh-rsa AAAAB3Nza\n").unwrap();
        fs::write(old.join("teams/infra/local.toml"), "x = 1\n").unwrap();
        fs::write(old.join("teams/infra/repo/.git/HEAD"), "ref: refs/heads/main\n").unwrap();
        old
    }

    fn files(dir: &Path) -> Vec<(PathBuf, Vec<u8>)> {
        let mut found = Vec::new();
        let mut stack = vec![dir.to_path_buf()];
        while let Some(folder) = stack.pop() {
            for entry in fs::read_dir(folder).unwrap() {
                let path = entry.unwrap().path();
                if path.is_dir() {
                    stack.push(path);
                } else {
                    found.push((path.strip_prefix(dir).unwrap().to_path_buf(), fs::read(&path).unwrap()));
                }
            }
        }
        found.sort();
        found
    }

    #[test]
    fn copies_every_file_and_keeps_the_old_folder() {
        let root = scratch("copy");
        let old = old_config(&root);
        let new = root.join(NAME);
        let before = files(&old);
        assert!(copy_folder(&old, &new).unwrap());
        assert_eq!(files(&new), before);
        assert_eq!(files(&old), before);
        assert!(!root.join("trinect.partial").exists());
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn leaves_an_existing_new_folder_alone() {
        let root = scratch("exists");
        let old = old_config(&root);
        let new = root.join(NAME);
        fs::create_dir(&new).unwrap();
        fs::write(new.join("catalog.toml"), "").unwrap();
        assert!(!copy_folder(&old, &new).unwrap());
        assert_eq!(fs::read(new.join("catalog.toml")).unwrap(), b"");
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn nothing_to_copy_without_the_old_folder() {
        let root = scratch("none");
        assert!(!copy_folder(&root.join(LEGACY_NAME), &root.join(NAME)).unwrap());
        assert!(!root.join(NAME).exists());
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn an_interrupted_copy_is_redone() {
        let root = scratch("partial");
        let old = old_config(&root);
        let partial = root.join("trinect.partial");
        fs::create_dir(&partial).unwrap();
        fs::write(partial.join("catalog.toml"), "half").unwrap();
        let new = root.join(NAME);
        assert!(copy_folder(&old, &new).unwrap());
        assert_eq!(files(&new), files(&old));
        assert!(!partial.exists());
        fs::remove_dir_all(root).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn a_failed_copy_leaves_no_new_folder() {
        use std::os::unix::fs::PermissionsExt;
        let root = scratch("fail");
        let old = old_config(&root);
        let unreadable = old.join("teams/infra/local.toml");
        fs::set_permissions(&unreadable, fs::Permissions::from_mode(0o000)).unwrap();
        // Root reads anything; the test only means something as a user.
        if fs::read(&unreadable).is_err() {
            let new = root.join(NAME);
            assert!(copy_folder(&old, &new).is_err());
            assert!(!new.exists());
        }
        fs::set_permissions(&unreadable, fs::Permissions::from_mode(0o644)).unwrap();
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn former_terminal_themes_map_to_the_new_names() {
        let names: Vec<String> =
            crate::theme::TerminalTheme::builtin().into_iter().map(|theme| theme.name).collect();
        for old in ["shellview", "shellview-light"] {
            let new = terminal_theme(old).unwrap();
            assert!(names.iter().any(|name| name == new), "{new}");
        }
        assert_eq!(terminal_theme("solarized-dark"), None);
    }
}
