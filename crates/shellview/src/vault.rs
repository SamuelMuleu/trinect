//! Secrets of the catalog connections in the system vault: Secret Service
//! on Linux, Credential Manager on Windows. Calls may block (an unlock
//! prompt, D-Bus), so the app makes them off the UI thread.

use keyring::Entry;

use crate::i18n::t;

const SERVICE: &str = "shellview";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Secret {
    VncPassword,
    SshPassword,
    SshKeyPassphrase,
}

impl Secret {
    pub const ALL: [Secret; 3] = [Secret::VncPassword, Secret::SshPassword, Secret::SshKeyPassphrase];

    fn suffix(self) -> &'static str {
        match self {
            Secret::VncPassword => "vnc",
            Secret::SshPassword => "ssh",
            Secret::SshKeyPassphrase => "ssh-key",
        }
    }
}

/// What to do with one secret when a connection is saved.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Change {
    Keep,
    Set(String),
    Delete,
}

fn entry(connection_id: &str, secret: Secret) -> Result<Entry, String> {
    Entry::new(SERVICE, &format!("{connection_id}/{}", secret.suffix())).map_err(describe)
}

fn describe(error: keyring::Error) -> String {
    t!("vault-error", error = error.to_string())
}

pub fn get(connection_id: &str, secret: Secret) -> Result<Option<String>, String> {
    match entry(connection_id, secret)?.get_password() {
        Ok(password) => Ok(Some(password)),
        Err(keyring::Error::NoEntry) => Ok(None),
        Err(error) => Err(describe(error)),
    }
}

pub fn apply(connection_id: &str, secret: Secret, change: &Change) -> Result<(), String> {
    match change {
        Change::Keep => Ok(()),
        Change::Set(password) => entry(connection_id, secret)?.set_password(password).map_err(describe),
        Change::Delete => match entry(connection_id, secret)?.delete_credential() {
            Ok(()) | Err(keyring::Error::NoEntry) => Ok(()),
            Err(error) => Err(describe(error)),
        },
    }
}

pub fn delete_all(connection_id: &str) -> Result<(), String> {
    Secret::ALL.iter().try_for_each(|secret| apply(connection_id, *secret, &Change::Delete))
}

/// Copies the saved secrets of a duplicated connection.
pub fn copy_all(from_id: &str, to_id: &str) -> Result<(), String> {
    for secret in Secret::ALL {
        if let Some(password) = get(from_id, secret)? {
            apply(to_id, secret, &Change::Set(password))?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Talks to the real vault of the session, so it only runs on demand:
    /// `cargo test -p shellview -- --ignored vault`.
    #[test]
    #[ignore = "writes to the system vault"]
    fn vault_round_trip() {
        let id = format!("teste-{}", crate::catalog::new_id());
        assert_eq!(get(&id, Secret::VncPassword).unwrap(), None);
        apply(&id, Secret::VncPassword, &Change::Set("s3gredo".into())).unwrap();
        copy_all(&id, &format!("{id}-copia")).unwrap();
        assert_eq!(get(&id, Secret::VncPassword).unwrap().as_deref(), Some("s3gredo"));
        assert_eq!(get(&format!("{id}-copia"), Secret::VncPassword).unwrap().as_deref(), Some("s3gredo"));
        apply(&id, Secret::VncPassword, &Change::Keep).unwrap();
        delete_all(&id).unwrap();
        delete_all(&format!("{id}-copia")).unwrap();
        assert_eq!(get(&id, Secret::VncPassword).unwrap(), None);
    }
}
