//! What a session opens: built from a catalog connection and its vault
//! secrets, or from the quick connection form.

use crate::catalog::{Connection, Services};
use crate::prefs::Preferences;
use crate::vault::Secret;

pub struct Target {
    pub name: String,
    pub host: String,
    pub services: Services,
    pub vnc_port: u16,
    pub vnc_password: Option<String>,
    /// The SSH login, when SFTP, the terminal or the tunnel need it.
    pub ssh: Option<shellview_ssh::Config>,
    pub tunnel: bool,
}

/// The saved secrets of one connection.
#[derive(Default)]
pub struct Secrets {
    pub vnc_password: Option<String>,
    pub ssh_password: Option<String>,
    pub ssh_key_passphrase: Option<String>,
}

impl Secrets {
    /// Reads them from the vault; a vault that cannot be reached gives no
    /// secrets and the reason, so the connection is still tried.
    pub fn load(connection_id: &str) -> (Self, Option<String>) {
        let mut error = None;
        let mut get = |secret| {
            crate::vault::get(connection_id, secret).unwrap_or_else(|reason| {
                error.get_or_insert(reason);
                None
            })
        };
        let secrets = Self {
            vnc_password: get(Secret::VncPassword),
            ssh_password: get(Secret::SshPassword),
            ssh_key_passphrase: get(Secret::SshKeyPassphrase),
        };
        (secrets, error)
    }
}

impl Target {
    pub fn from_connection(
        connection: &Connection,
        prefs: &Preferences,
        secrets: Secrets,
    ) -> Result<Self, String> {
        let needs_ssh = connection.services.uses_ssh_login();
        let ssh = if needs_ssh {
            let base = shellview_ssh::Config::new(&connection.host, &connection.ssh.user)
                .map_err(|error| error.to_string())?;
            Some(shellview_ssh::Config {
                port: connection.ssh.port,
                password: secrets.ssh_password,
                key_file: connection.ssh.key_file.as_deref().map(|key| prefs.resolve_key(key)),
                key_passphrase: secrets.ssh_key_passphrase,
                ..base
            })
        } else {
            None
        };
        let mut target = Self {
            name: connection.name.clone(),
            host: connection.host.clone(),
            services: connection.services,
            vnc_port: connection.vnc.port,
            vnc_password: secrets.vnc_password,
            ssh,
            tunnel: connection.tunnels_vnc(),
        };
        target.apply(prefs);
        Ok(target)
    }

    /// Settings that come from the preferences, not from the connection.
    pub fn apply(&mut self, prefs: &Preferences) {
        if let Some(ssh) = &mut self.ssh
            && let Some(path) = prefs.known_hosts_path()
        {
            ssh.known_hosts = path;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::catalog::SshSettings;

    #[test]
    fn connection_becomes_a_target() {
        let connection = Connection {
            name: "PDV 301".into(),
            host: "192.0.2.10".into(),
            services: Services { sftp: false, vnc: true, ssh: true },
            ssh: SshSettings { user: "root".into(), port: 2222, key_file: Some("id_ed25519".into()) },
            ..Connection::new()
        };
        let prefs = Preferences {
            known_hosts: Some("/tmp/kh".into()),
            ssh_keys_dir: Some("/chaves".into()),
            ..Preferences::default()
        };
        let secrets = Secrets { vnc_password: Some("v".into()), ..Secrets::default() };
        let target = Target::from_connection(&connection, &prefs, secrets).unwrap();
        assert!(target.tunnel);
        assert_eq!(target.vnc_password.as_deref(), Some("v"));
        let ssh = target.ssh.unwrap();
        assert_eq!((ssh.port, ssh.user.as_str()), (2222, "root"));
        assert_eq!(ssh.known_hosts, std::path::Path::new("/tmp/kh"));
        assert_eq!(ssh.key_file.unwrap(), std::path::Path::new("/chaves/id_ed25519"));

        let vnc_only = Connection { services: Services::default(), ..connection };
        let target = Target::from_connection(&vnc_only, &prefs, Secrets::default()).unwrap();
        assert!(!target.tunnel && target.ssh.is_none());
    }
}
