//! A session tab that did not open or lost its connection for good: the
//! tab stays, with the cause and the ways out, instead of closing.

use crate::i18n::t;

/// How the session ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stage {
    /// Never opened: login, host key, timeout or the vault.
    Open,
    /// Opened and then lost, with the tries over or stopped.
    Lost,
}

pub struct Failure {
    pub stage: Stage,
    /// The message of the SSH or VNC library, shown as it came.
    pub reason: String,
    /// Local time of the failure, `HH:MM:SS`.
    pub at: String,
    /// The SSH port did not answer and the connection has a screen: the
    /// machine may offer VNC alone, and the tab offers to open just that.
    pub screen_only: bool,
}

impl Failure {
    pub fn new(stage: Stage, reason: String) -> Self {
        Self { stage, reason, at: clock(), screen_only: false }
    }

    /// The text of "Copy details": what failed, the message and when.
    pub fn details(&self, name: &str) -> String {
        format!("{}\n{}\n{}", self.title(name), self.reason, t!("failure-at", time = self.at.as_str()))
    }

    pub fn title(&self, name: &str) -> String {
        match self.stage {
            Stage::Open => t!("failure-open-title", name = name),
            Stage::Lost => t!("failure-lost-title", name = name),
        }
    }
}

/// The Fluent selector of `failure-guidance` for a library message.
pub fn cause(reason: &str) -> &'static str {
    let reason = reason.to_lowercase();
    let has = |words: &[&str]| words.iter().any(|word| reason.contains(word));
    // A refused login also says "refused": the login is looked for first.
    if has(&["timed", "timeout", "esgotado"]) {
        "timeout"
    } else if has(&["auth", "autentica", "password", "senha", "denied", "key"]) {
        "auth"
    } else if has(&["refused", "recusad"]) {
        "refused"
    } else if has(&["resolve", "lookup", "nodename", "dns"]) {
        "address"
    } else {
        "other"
    }
}

/// The state word of a session tab, as the Fluent selector of
/// `status-session`. `vnc` is `(gave_up, reconnecting)` when the session
/// shows a screen; an SSH-only session is lost when its connection closed.
pub fn session_state(failed: bool, vnc: Option<(bool, bool)>, ssh_closed: bool) -> &'static str {
    match (failed, vnc) {
        (true, _) => "failed",
        (false, Some((true, _))) => "lost",
        (false, Some((false, true))) => "reconnecting",
        (false, Some(_)) => "connected",
        (false, None) if ssh_closed => "lost",
        (false, None) => "connected",
    }
}

fn clock() -> String {
    chrono::Local::now().format("%H:%M:%S").to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cause_reads_the_library_message() {
        assert_eq!(cause("ssh: connect to 10.0.0.1 port 22: Connection timed out"), "timeout");
        assert_eq!(cause("Connection refused (os error 111)"), "refused");
        assert_eq!(cause("authentication failed: publickey"), "auth");
        let refused_login = "SSH pdv: autenticação recusada para pdv; tentado: senha recusada";
        assert_eq!(cause(refused_login), "auth");
        assert_eq!(cause("authentication refused for root"), "auth");
        assert_eq!(cause("failed to lookup address information"), "address");
        assert_eq!(cause("protocol error"), "other");
    }

    #[test]
    fn a_failed_tab_wins_over_the_connection_state() {
        assert_eq!(session_state(true, Some((false, false)), false), "failed");
        assert_eq!(session_state(true, None, false), "failed");
    }

    #[test]
    fn a_vnc_session_follows_its_reconnect_loop() {
        assert_eq!(session_state(false, Some((false, false)), true), "connected");
        assert_eq!(session_state(false, Some((false, true)), false), "reconnecting");
        assert_eq!(session_state(false, Some((true, true)), false), "lost");
    }

    #[test]
    fn an_ssh_only_session_is_lost_when_its_connection_closed() {
        assert_eq!(session_state(false, None, false), "connected");
        assert_eq!(session_state(false, None, true), "lost");
    }
}
