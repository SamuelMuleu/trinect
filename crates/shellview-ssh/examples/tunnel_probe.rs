//! Opens a VNC session through an SSH tunnel and prints what the server
//! reports, without a window.
//!
//! ```sh
//! cargo run -p shellview-ssh --example tunnel_probe -- USER@HOST[:SSH_PORT] [VNC_PORT] [KEY_FILE]
//! ```
//!
//! The SSH and VNC passwords, when needed, are read from the files named by
//! `SHELLVIEW_SSH_PASSWORD_FILE` and `SHELLVIEW_VNC_PASSWORD_FILE`, so they
//! stay out of the shell history and the process list. Unknown host keys
//! are asked on the terminal and recorded in ShellView's own `known_hosts`.

use std::io::Write;
use std::path::PathBuf;
use std::sync::Arc;

use shellview_ssh::{Config, Connection, HostKeyPrompt};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = std::env::args().skip(1);
    let usage = "uso: tunnel_probe USER@HOST[:SSH_PORT] [VNC_PORT] [KEY_FILE]";
    let login = args.next().ok_or(usage)?;
    let (user, address) = login.split_once('@').ok_or(usage)?;
    let (host, ssh_port) = match address.rsplit_once(':') {
        Some((host, port)) => (host, port.parse()?),
        None => (address, 22),
    };
    let vnc_port: u16 = args.next().map_or(Ok(5900), |port| port.parse())?;
    let password = password_from("SHELLVIEW_SSH_PASSWORD_FILE")?;
    let config = Config {
        port: ssh_port,
        password,
        key_file: args.next().map(PathBuf::from),
        ..Config::new(host, user)?
    };

    let prompt: HostKeyPrompt = Arc::new(|question| {
        Box::pin(async move {
            print!(
                "Chave de host desconhecida para {}:{}: {} {}\nConfiar? [s/N] ",
                question.host, question.port, question.algorithm, question.fingerprint
            );
            std::io::stdout().flush().unwrap();
            let mut answer = String::new();
            std::io::stdin().read_line(&mut answer).unwrap();
            answer.trim().eq_ignore_ascii_case("s")
        })
    });
    let connection = Connection::open(&config, prompt).await?;
    println!("SSH autenticado como {user}");
    let tunnel = connection.tunnel("localhost", vnc_port).await?;
    let vnc_config = shellview_rfb::Config {
        password: password_from("SHELLVIEW_VNC_PASSWORD_FILE")?,
        ..Default::default()
    };
    let session = shellview_rfb::connect(tunnel, vnc_config, |_| {}).await?;
    let (width, height) = {
        let framebuffer = session.framebuffer.lock().unwrap();
        (framebuffer.width(), framebuffer.height())
    };
    println!("VNC pelo túnel: \"{}\", {width}x{height}, segurança {}", session.name, session.security);
    Ok(())
}

fn password_from(variable: &str) -> std::io::Result<Option<String>> {
    match std::env::var_os(variable) {
        Some(path) => Ok(Some(std::fs::read_to_string(path)?.trim_end_matches(['\r', '\n']).to_string())),
        None => Ok(None),
    }
}
