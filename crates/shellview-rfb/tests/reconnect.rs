//! Reconnection through a TCP proxy that simulates the network going down
//! and coming back: established connections stop delivering data, as on a
//! dead link, and new connections are refused until the network returns.

use std::net::SocketAddr;
use std::time::{Duration, Instant};

use shellview_rfb::{Config, Event, ReconnectPolicy, connect_with_reconnect};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::{mpsc, watch};

/// Minimal RFB 3.8 server, security None, 4x4 screen. Answers every
/// non-incremental update request with one Raw pixel.
async fn serve_rfb(mut stream: TcpStream) -> std::io::Result<()> {
    stream.write_all(b"RFB 003.008\n").await?;
    let mut version = [0u8; 12];
    stream.read_exact(&mut version).await?;
    stream.write_all(&[1, 1]).await?;
    stream.read_u8().await?;
    stream.write_all(&0u32.to_be_bytes()).await?;
    stream.read_u8().await?;
    let mut init = vec![0, 4, 0, 4, 32, 24, 0, 1, 0, 255, 0, 255, 0, 255, 16, 8, 0, 0, 0, 0];
    init.extend_from_slice(&4u32.to_be_bytes());
    init.extend_from_slice(b"fake");
    stream.write_all(&init).await?;
    loop {
        match stream.read_u8().await? {
            0 => drop(stream.read_exact(&mut [0u8; 19]).await?),
            2 => {
                stream.read_u8().await?;
                let count = stream.read_u16().await?;
                stream.read_exact(&mut vec![0u8; usize::from(count) * 4]).await?;
            }
            3 => {
                let mut request = [0u8; 9];
                stream.read_exact(&mut request).await?;
                if request[0] == 0 {
                    let mut update = vec![0, 0, 0, 1, 0, 0, 0, 0, 0, 1, 0, 1, 0, 0, 0, 0];
                    update.extend_from_slice(&[0x10, 0x20, 0x30, 0]);
                    stream.write_all(&update).await?;
                }
            }
            4 => drop(stream.read_exact(&mut [0u8; 7]).await?),
            5 => drop(stream.read_exact(&mut [0u8; 5]).await?),
            other => panic!("unexpected client message {other}"),
        }
    }
}

/// Waits for the network to reach `state`; false once the test ended.
async fn until(up: &mut watch::Receiver<bool>, state: bool) -> bool {
    up.wait_for(|up| *up == state).await.is_ok()
}

/// Copies bytes, holding them while the network is down.
async fn pump(
    mut from: tokio::net::tcp::OwnedReadHalf,
    mut to: tokio::net::tcp::OwnedWriteHalf,
    up: watch::Receiver<bool>,
) {
    let mut up = up;
    let mut buffer = vec![0u8; 16 * 1024];
    loop {
        let Ok(read) = from.read(&mut buffer).await else { return };
        if read == 0 || !until(&mut up, true).await || to.write_all(&buffer[..read]).await.is_err() {
            return;
        }
    }
}

/// Listens on `address` while the network is up; refuses connections while
/// it is down by closing the listener.
async fn proxy(address: SocketAddr, backend: SocketAddr, mut up: watch::Receiver<bool>) {
    loop {
        until(&mut up, true).await;
        let listener = TcpListener::bind(address).await.unwrap();
        let pumps_up = up.clone();
        loop {
            tokio::select! {
                accepted = listener.accept() => {
                    let (client, _) = accepted.unwrap();
                    let server = TcpStream::connect(backend).await.unwrap();
                    let (client_read, client_write) = client.into_split();
                    let (server_read, server_write) = server.into_split();
                    tokio::spawn(pump(client_read, server_write, pumps_up.clone()));
                    tokio::spawn(pump(server_read, client_write, pumps_up.clone()));
                }
                _ = until(&mut up, false) => break,
            }
        }
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn reconnects_within_two_seconds_after_the_network_returns() {
    let backend = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let backend_address = backend.local_addr().unwrap();
    tokio::spawn(async move {
        loop {
            let (stream, _) = backend.accept().await.unwrap();
            tokio::spawn(serve_rfb(stream));
        }
    });
    let proxy_address = TcpListener::bind("127.0.0.1:0").await.unwrap().local_addr().unwrap();
    let (up_tx, up_rx) = watch::channel(true);
    tokio::spawn(proxy(proxy_address, backend_address, up_rx));
    tokio::time::sleep(Duration::from_millis(50)).await;

    let policy = ReconnectPolicy { dead_after: Duration::from_millis(900), ..ReconnectPolicy::default() };
    let (tx, mut events) = mpsc::unbounded_channel();
    let session = connect_with_reconnect(
        move || TcpStream::connect(proxy_address),
        Config::default(),
        policy,
        move |event| {
            let _ = tx.send(event);
        },
    )
    .await
    .unwrap();

    let wait_for = async |events: &mut mpsc::UnboundedReceiver<Event>, wanted: fn(&Event) -> bool| {
        tokio::time::timeout(Duration::from_secs(5), async {
            loop {
                let event = events.recv().await.expect("session alive");
                if wanted(&event) {
                    return event;
                }
            }
        })
        .await
        .expect("event in time")
    };

    wait_for(&mut events, |event| matches!(event, Event::FramebufferUpdated)).await;
    up_tx.send(false).unwrap();
    let dropped = Instant::now();
    let first = wait_for(&mut events, |event| matches!(event, Event::Reconnecting { .. })).await;
    let detected = dropped.elapsed();
    assert!(detected < Duration::from_millis(1500), "dead link noticed after {detected:?}");
    assert!(matches!(first, Event::Reconnecting { attempt: 1, .. }));

    // A short drop: several attempts fail, and the backoff is still under 2 s.
    tokio::time::sleep(Duration::from_millis(1500)).await;
    while events.try_recv().is_ok() {}
    up_tx.send(true).unwrap();
    let restored = Instant::now();
    wait_for(&mut events, |event| matches!(event, Event::Reconnected)).await;
    let elapsed = restored.elapsed();
    assert!(elapsed < Duration::from_secs(2), "reconnected {elapsed:?} after the network returned");
    wait_for(&mut events, |event| matches!(event, Event::FramebufferUpdated)).await;
    assert_eq!(
        session.framebuffer.lock().unwrap().region_rgba(shellview_rfb::Rect {
            x: 0,
            y: 0,
            width: 1,
            height: 1
        }),
        [0x30, 0x20, 0x10, 0xff]
    );
    println!("detected after {detected:?}, reconnected {elapsed:?} after the network returned");
}
