//! Connects to a VNC server, waits for the first full screen and prints its
//! size and pixel statistics. Usage: `probe HOST:PORT [PASSWORD]`.

use std::time::Duration;

use shellview_rfb::{Config, Event, connect};
use tokio::net::TcpStream;
use tokio::sync::mpsc;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = std::env::args().skip(1);
    let target = args.next().ok_or("usage: probe HOST:PORT [PASSWORD]")?;
    let config = Config { password: args.next(), shared: true };

    let stream = TcpStream::connect(&target).await?;
    let (tx, mut events) = mpsc::unbounded_channel();
    let session = connect(stream, config, move |event| {
        let _ = tx.send(event);
    })
    .await?;

    match tokio::time::timeout(Duration::from_secs(5), events.recv()).await? {
        Some(Event::FramebufferUpdated) => {}
        other => return Err(format!("expected a framebuffer update, got {other:?}").into()),
    }
    let fb = session.framebuffer.lock().expect("framebuffer lock poisoned");
    let pixels = fb.rgba().chunks_exact(4);
    let non_black = pixels.filter(|px| px[..3] != [0, 0, 0]).count();
    println!("name={} size={}x{} non_black_pixels={non_black}", session.name, fb.width(), fb.height());
    Ok(())
}
