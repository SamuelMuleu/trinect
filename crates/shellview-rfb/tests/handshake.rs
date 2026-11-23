//! Drives the client against a scripted in-memory RFB server.

use std::time::Duration;

use shellview_rfb::{Changes, Config, Error, Event, Input, Rect, connect};
use tokio::io::{AsyncReadExt, AsyncWriteExt, DuplexStream, duplex};
use tokio::sync::mpsc;

async fn server_init(server: &mut DuplexStream, width: u16, height: u16, name: &str) {
    let mut init = Vec::new();
    init.extend_from_slice(&width.to_be_bytes());
    init.extend_from_slice(&height.to_be_bytes());
    init.extend_from_slice(&[32, 24, 0, 1, 0, 255, 0, 255, 0, 255, 16, 8, 0, 0, 0, 0]);
    init.extend_from_slice(&(name.len() as u32).to_be_bytes());
    init.extend_from_slice(name.as_bytes());
    server.write_all(&init).await.unwrap();
}

async fn read_n(server: &mut DuplexStream, n: usize) -> Vec<u8> {
    let mut buf = vec![0u8; n];
    server.read_exact(&mut buf).await.unwrap();
    buf
}

#[tokio::test]
async fn rfb38_none_security_receives_raw_and_copyrect() {
    let (client_io, mut server) = duplex(1 << 16);
    let (events_tx, mut events) = mpsc::unbounded_channel();

    let server_task = tokio::spawn(async move {
        server.write_all(b"RFB 003.008\n").await.unwrap();
        assert_eq!(read_n(&mut server, 12).await, b"RFB 003.008\n");
        server.write_all(&[2, 2, 1]).await.unwrap();
        assert_eq!(read_n(&mut server, 1).await, [1]);
        server.write_all(&0u32.to_be_bytes()).await.unwrap();
        assert_eq!(read_n(&mut server, 1).await, [1], "shared flag");
        server_init(&mut server, 2, 2, "pdv-test").await;

        // SetPixelFormat (20), SetEncodings header (4) and its list.
        let setup = read_n(&mut server, 24).await;
        assert_eq!(setup[0], 0);
        assert_eq!(setup[20], 2);
        let encodings =
            read_n(&mut server, usize::from(u16::from_be_bytes([setup[22], setup[23]])) * 4).await;
        assert!(encodings.chunks(4).any(|code| code == 0i32.to_be_bytes()), "Raw is offered");
        assert_eq!(read_n(&mut server, 10).await, [3, 0, 0, 0, 0, 0, 0, 2, 0, 2]);

        let mut update = vec![0u8, 0, 0, 2];
        // Raw 1x2 at (0,0): blue pixel then green pixel, wire order B,G,R,X.
        update.extend_from_slice(&[0, 0, 0, 0, 0, 1, 0, 2, 0, 0, 0, 0]);
        update.extend_from_slice(&[0xff, 0, 0, 0, 0, 0xff, 0, 0]);
        // CopyRect 1x2 at (1,0) from (0,0).
        update.extend_from_slice(&[0, 1, 0, 0, 0, 1, 0, 2, 0, 0, 0, 1, 0, 0, 0, 0]);
        server.write_all(&update).await.unwrap();

        let incremental = read_n(&mut server, 10).await;
        assert_eq!(incremental[..2], [3, 1]);
        let pointer = read_n(&mut server, 6).await;
        assert_eq!(pointer, [5, 1, 0, 1, 0, 1]);
    });

    let session = connect(client_io, Config { shared: true, ..Config::default() }, move |event| {
        let _ = events_tx.send(event);
    })
    .await
    .unwrap();
    assert_eq!(session.name, "pdv-test");

    let event = tokio::time::timeout(Duration::from_secs(2), events.recv()).await.unwrap();
    assert!(matches!(event, Some(Event::FramebufferUpdated)));
    {
        let mut fb = session.framebuffer.lock().unwrap();
        assert_eq!(fb.take_changes(), Changes::Full);
        let expected = [0, 0, 0xff, 0xff, 0, 0, 0xff, 0xff, 0, 0xff, 0, 0xff, 0, 0xff, 0, 0xff];
        assert_eq!(fb.region_rgba(Rect { x: 0, y: 0, width: 2, height: 2 }), expected);
    }
    session.send(Input::Pointer { x: 1, y: 1, buttons: 1 });
    server_task.await.unwrap();
}

#[tokio::test]
async fn rfb37_vnc_auth_failure_is_reported() {
    let (client_io, mut server) = duplex(4096);
    let server_task = tokio::spawn(async move {
        server.write_all(b"RFB 003.007\n").await.unwrap();
        assert_eq!(read_n(&mut server, 12).await, b"RFB 003.007\n");
        server.write_all(&[1, 2]).await.unwrap();
        assert_eq!(read_n(&mut server, 1).await, [2]);
        server.write_all(&[0u8; 16]).await.unwrap();
        read_n(&mut server, 16).await;
        server.write_all(&1u32.to_be_bytes()).await.unwrap();
    });

    let config = Config { password: Some("wrong".into()), ..Config::default() };
    let result = connect(client_io, config, |_| {}).await;
    assert!(matches!(result, Err(Error::AuthFailed(_))));
    server_task.await.unwrap();
}

#[tokio::test]
async fn rfb33_server_without_password_configured_needs_none() {
    let (client_io, mut server) = duplex(4096);
    tokio::spawn(async move {
        server.write_all(b"RFB 003.003\n").await.unwrap();
        read_n(&mut server, 12).await;
        server.write_all(&2u32.to_be_bytes()).await.unwrap();
    });
    let result = connect(client_io, Config::default(), |_| {}).await;
    assert!(matches!(result, Err(Error::PasswordRequired)));
}

/// A server that answers every request at once still gets at most one
/// request per `update_interval`.
#[tokio::test]
async fn update_interval_paces_requests() {
    let (client_io, mut server) = duplex(1 << 16);
    let (times_tx, mut times) = mpsc::unbounded_channel();
    tokio::spawn(async move {
        server.write_all(b"RFB 003.008\n").await.unwrap();
        read_n(&mut server, 12).await;
        server.write_all(&[1, 1]).await.unwrap();
        read_n(&mut server, 1).await;
        server.write_all(&0u32.to_be_bytes()).await.unwrap();
        read_n(&mut server, 1).await;
        server_init(&mut server, 2, 2, "pacing").await;
        let setup = read_n(&mut server, 24).await;
        read_n(&mut server, usize::from(u16::from_be_bytes([setup[22], setup[23]])) * 4).await;
        loop {
            let mut request = [0u8; 10];
            if server.read_exact(&mut request).await.is_err() {
                return;
            }
            assert_eq!(request[0], 3);
            // Whole-screen requests only; the watchdog's probes are 1x1.
            if request[6..] == [0, 2, 0, 2] {
                let _ = times_tx.send(tokio::time::Instant::now());
            }
            // An empty update answers it at once.
            server.write_all(&[0, 0, 0, 0]).await.unwrap();
        }
    });

    let interval = Duration::from_millis(250);
    let config = Config { update_interval: Some(interval), ..Config::default() };
    let session = connect(client_io, config, |_| {}).await.unwrap();
    tokio::time::sleep(Duration::from_millis(1150)).await;
    drop(session);

    let mut stamps = Vec::new();
    while let Ok(stamp) = times.try_recv() {
        stamps.push(stamp);
    }
    // The first request goes with the setup; four more fit in 1.15 s.
    assert!((4..=5).contains(&stamps.len()), "{} requests", stamps.len());
    for pair in stamps[1..].windows(2) {
        let gap = pair[1] - pair[0];
        assert!(gap >= interval - Duration::from_millis(5), "gap {gap:?}");
    }
}
