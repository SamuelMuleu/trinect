//! A command run on its own channel, apart from any terminal.

use russh::ChannelMsg;

use crate::{Connection, Error};

/// What a command left: its exit status, when the server sent one, and the
/// output and errors as they came.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Exec {
    pub code: Option<u32>,
    pub output: Vec<u8>,
}

impl Connection {
    /// Runs `command` and waits for it to end. With `sudo_password`, the
    /// channel gets a PTY so sudo can ask, and the password is written the
    /// first time a prompt shows; a second prompt means it was refused, and
    /// the channel is closed instead of answering again.
    pub async fn exec(&self, command: &str, sudo_password: Option<&str>) -> Result<Exec, Error> {
        let mut channel = self.handle.channel_open_session().await?;
        if sudo_password.is_some() {
            channel.request_pty(false, "dumb", 200, 24, 0, 0, &[]).await?;
        }
        channel.exec(true, command).await?;
        let mut output = Vec::new();
        let mut code = None;
        let mut asked = 0;
        let mut scanned = 0;
        while let Some(message) = channel.wait().await {
            match message {
                ChannelMsg::Data { data } | ChannelMsg::ExtendedData { data, .. } => {
                    output.extend_from_slice(&data);
                    let Some(password) = sudo_password else { continue };
                    if !asks_password(&output[scanned..]) {
                        continue;
                    }
                    scanned = output.len();
                    asked += 1;
                    if asked > 1 {
                        channel.close().await?;
                        break;
                    }
                    channel.data(format!("{password}\n").as_bytes()).await?;
                }
                ChannelMsg::ExitStatus { exit_status } => code = Some(exit_status),
                ChannelMsg::Failure => return Err(Error::Refused("exec".to_string())),
                _ => {}
            }
        }
        Ok(Exec { code, output })
    }
}

/// The prompt of sudo, in English and in the locales that translate it.
fn asks_password(text: &[u8]) -> bool {
    let text = String::from_utf8_lossy(text).to_lowercase();
    text.contains("[sudo]") || text.trim_end().ends_with("password:")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sees_the_sudo_prompt_in_any_language() {
        assert!(asks_password(b"[sudo] password for lucas: "));
        assert!(asks_password(b"[sudo] senha para lucas: "));
        assert!(asks_password(b"Password:"));
        assert!(!asks_password(b"Filesystem Size Used\n"));
    }
}
