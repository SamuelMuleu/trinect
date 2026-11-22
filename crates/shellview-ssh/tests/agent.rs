//! Authentication through a real `ssh-agent`. A separate test binary,
//! because it sets `SSH_AUTH_SOCK` for the whole process.

#![cfg(unix)]

mod common;

use std::process::{Child, Command, Stdio};
use std::time::Duration;

use common::*;
use shellview_ssh::{Config, Connection, Error};

struct Agent(Child);

impl Drop for Agent {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

#[tokio::test]
async fn agent_keys_then_password() {
    let dir = TempDir::new("agent");
    let socket = dir.0.join("agent.sock");
    let agent = Command::new("ssh-agent").arg("-D").arg("-a").arg(&socket).stdout(Stdio::null()).spawn();
    let _agent = Agent(agent.expect("ssh-agent"));
    for _ in 0..100 {
        if socket.exists() {
            break;
        }
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    // SAFETY: this test binary has a single test and sets the variable
    // before any other thread reads the environment.
    unsafe { std::env::set_var("SSH_AUTH_SOCK", &socket) };

    let port = start_server("host_a", ALL_METHODS).await;
    let config = Config { use_agent: true, ..config(port, &dir) };

    // An empty agent is not an error by itself: the next method is tried.
    let error = Connection::open(&config, accept_all()).await.err().unwrap();
    let Error::AuthFailed { tried, .. } = &error else { panic!("{error}") };
    assert_eq!(tried, &["agent sem chave aceita"]);
    let with_password = Config { password: Some(PASSWORD.into()), ..config.clone() };
    Connection::open(&with_password, accept_all()).await.unwrap();

    // ssh-add refuses keys readable by others.
    for name in ["id_rsa", "id_ed25519"] {
        let key = dir.0.join(name);
        std::fs::copy(fixture(name), &key).unwrap();
        std::fs::set_permissions(&key, std::os::unix::fs::PermissionsExt::from_mode(0o600)).unwrap();
        let added =
            Command::new("ssh-add").arg("-q").arg(&key).env("SSH_AUTH_SOCK", &socket).status().unwrap();
        assert!(added.success(), "ssh-add {name}");
    }
    Connection::open(&config, accept_all()).await.unwrap();
}
