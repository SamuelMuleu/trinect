//! Against real OpenSSH in Docker, with x11vnc reachable only inside the
//! container. Ignored by default; to run:
//!
//! ```sh
//! docker build -t shellview-sshd crates/shellview-ssh/tests/docker
//! docker run -d --name shellview-sshd -p 127.0.0.1:2222:22 shellview-sshd
//! cargo test -p shellview-ssh --test openssh -- --ignored
//! ```

mod common;

use common::*;
use shellview_ssh::{Config, Connection};

fn sshd_config(dir: &TempDir) -> Config {
    let port = std::env::var("SHELLVIEW_SSHD_PORT").map_or(2222, |port| port.parse().unwrap());
    Config { password: None, ..config(port, dir) }
}

#[tokio::test]
#[ignore = "needs the shellview-sshd container"]
async fn openssh_password_and_keys() {
    let dir = TempDir::new("openssh");
    let password = Config { password: Some(PASSWORD.into()), ..sshd_config(&dir) };
    Connection::open(&password, accept_all()).await.unwrap();
    for (name, passphrase) in [
        ("id_ed25519", None),
        ("id_ed25519_pass", Some(PASSPHRASE)),
        ("id_rsa", None),
        ("id_rsa_pem", None),
        ("id_ecdsa_pass", Some(PASSPHRASE)),
    ] {
        let config = Config {
            key_file: Some(fixture(name)),
            key_passphrase: passphrase.map(String::from),
            ..sshd_config(&dir)
        };
        if let Err(error) = Connection::open(&config, accept_all()).await {
            panic!("{name}: {error}");
        }
    }
}

#[tokio::test]
#[ignore = "needs the shellview-sshd container"]
async fn openssh_vnc_through_tunnel() {
    let dir = TempDir::new("openssh-vnc");
    let config = Config { key_file: Some(fixture("id_ed25519")), ..sshd_config(&dir) };
    let connection = Connection::open(&config, accept_all()).await.unwrap();
    let tunnel = connection.tunnel("127.0.0.1", 5900).await.unwrap();
    let session = shellview_rfb::connect(tunnel, shellview_rfb::Config::default(), |_| {}).await.unwrap();
    let framebuffer = session.framebuffer.lock().unwrap();
    assert_eq!((framebuffer.width(), framebuffer.height()), (800, 600));
}
