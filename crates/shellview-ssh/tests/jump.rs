//! ProxyJump and port forwarding against two OpenSSH containers: the jump
//! publishes its port here, the target sits on an internal network that only
//! the jump joins. The host may still route to the bridge address, so the
//! target is named by its container name, which only Docker's DNS on the jump
//! resolves. Ignored by default; to run:
//!
//! ```sh
//! docker build -t shellview-sshd crates/shellview-ssh/tests/docker
//! docker network create --internal shellview-f3
//! docker run -d --name shellview-f3-target --network shellview-f3 shellview-sshd
//! docker run -d --name shellview-f3-jump -p 127.0.0.1:2223:22 shellview-sshd
//! docker network connect shellview-f3 shellview-f3-jump
//! cargo test -p shellview-ssh --test jump -- --ignored
//! ```

mod common;

use common::*;
use shellview_ssh::{Config, Connection, Direction, Error};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};

const TARGET: &str = "shellview-f3-target";

fn through_jump(dir: &TempDir) -> Config {
    let jump = Config { key_file: Some(fixture("id_ed25519")), ..config(2223, dir) };
    Config {
        host: TARGET.into(),
        key_file: Some(fixture("id_ed25519")),
        jump: Some(Box::new(jump)),
        ..config(22, dir)
    }
}

#[tokio::test]
#[ignore = "needs the shellview-f3 containers"]
async fn target_is_reached_only_through_the_jump() {
    let dir = TempDir::new("jump-only");
    let direct = Config { jump: None, ..through_jump(&dir) };
    assert!(Connection::open(&direct, accept_all()).await.is_err());

    let connection = Connection::open(&through_jump(&dir), accept_all()).await.unwrap();
    let entries = connection.sftp().await.unwrap().list("/etc").await.unwrap();
    assert!(entries.iter().any(|entry| entry.name == "hostname"));
    let tunnel = connection.tunnel("127.0.0.1", 5900).await.unwrap();
    let session = shellview_rfb::connect(tunnel, shellview_rfb::Config::default(), |_| {}).await.unwrap();
    assert_eq!(session.framebuffer.lock().unwrap().width(), 800);
}

#[tokio::test]
#[ignore = "needs the shellview-f3 containers"]
async fn refused_target_names_the_jump_when_the_jump_fails() {
    let dir = TempDir::new("jump-fails");
    let mut config = through_jump(&dir);
    config.jump.as_mut().unwrap().port = 1;
    let error = Connection::open(&config, accept_all()).await.err().unwrap();
    assert!(matches!(error, Error::Jump { .. }), "{error}");
}

#[tokio::test]
#[ignore = "needs the shellview-f3 containers"]
async fn local_and_remote_forwards_through_the_jump() {
    let dir = TempDir::new("jump-forward");
    let connection = Connection::open(&through_jump(&dir), accept_all()).await.unwrap();

    // -L: a local port leads to the target's own sshd.
    let free = TcpListener::bind("127.0.0.1:0").await.unwrap().local_addr().unwrap().port();
    let local = connection.forward(Direction::Local, free, "127.0.0.1", 22).await.unwrap();
    let mut banner = [0u8; 7];
    TcpStream::connect(("127.0.0.1", free)).await.unwrap().read_exact(&mut banner).await.unwrap();
    assert_eq!(&banner, b"SSH-2.0");
    assert!(matches!(
        connection.forward(Direction::Local, free, "127.0.0.1", 22).await,
        Err(Error::PortInUse(port)) if port == free
    ));
    local.stop().await;
    assert!(TcpStream::connect(("127.0.0.1", free)).await.is_err());

    // -R: the target's port 18081 leads to an echo server here.
    let echo = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let echo_port = echo.local_addr().unwrap().port();
    tokio::spawn(async move {
        let (mut socket, _) = echo.accept().await.unwrap();
        let mut line = [0u8; 4];
        socket.read_exact(&mut line).await.unwrap();
        socket.write_all(&line).await.unwrap();
    });
    let remote = connection.forward(Direction::Remote, 18081, "127.0.0.1", echo_port).await.unwrap();
    let mut seen_from_target = connection.tunnel("127.0.0.1", 18081).await.unwrap();
    seen_from_target.write_all(b"ping").await.unwrap();
    let mut reply = [0u8; 4];
    seen_from_target.read_exact(&mut reply).await.unwrap();
    assert_eq!(&reply, b"ping");
    remote.stop().await;
}
