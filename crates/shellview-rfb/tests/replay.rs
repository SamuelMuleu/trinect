//! Replays byte streams recorded from a real server and checks that every
//! encoding decodes to the same screen.
//!
//! Fixtures come from x11vnc 0.9 on Xvfb 1024x768 showing one xterm, with
//! VNC authentication (password `teste123`), recorded by
//! `cargo run --example probe -- --encoding NAME --record FILE 127.0.0.1:5911 teste123`
//! (`--quality 6` for the JPEG one). The Raw recording is gzipped.
//!
//! The `tigervnc-*` fixtures come from TigerVNC 1.16 Xvnc 800x600 showing
//! one xterm, security None, recorded the same way.

use std::io::Read;

use shellview_rfb::{Config, Cursor, Event, connect};
use tokio::sync::mpsc;

const RAW_GZ: &[u8] = include_bytes!("fixtures/x11vnc-raw.bin.gz");
const HEXTILE: &[u8] = include_bytes!("fixtures/x11vnc-hextile.bin");
const ZRLE: &[u8] = include_bytes!("fixtures/x11vnc-zrle.bin");
const TIGHT: &[u8] = include_bytes!("fixtures/x11vnc-tight.bin");
const TIGHT_JPEG: &[u8] = include_bytes!("fixtures/x11vnc-tight-jpeg.bin");
const TIGER_HEXTILE: &[u8] = include_bytes!("fixtures/tigervnc-hextile.bin");
const TIGER_ZRLE: &[u8] = include_bytes!("fixtures/tigervnc-zrle.bin");
const TIGER_TIGHT: &[u8] = include_bytes!("fixtures/tigervnc-tight.bin");

const HEXTILE_CODE: i32 = 5;
const TIGHT_CODE: i32 = 7;
const ZRLE_CODE: i32 = 16;
const CURSOR_CODE: i32 = -239;
const EXTENDED_DESKTOP_SIZE_CODE: i32 = -308;

struct Replayed {
    rgba: Vec<u8>,
    width: u16,
    height: u16,
    screens: usize,
    cursor: Option<Cursor>,
    rect_counts: Vec<(i32, u64)>,
}

/// Feeds the recording to the client until it runs out, discarding what the
/// client writes. The recording ends mid-message, so the session ends with
/// an I/O error after the last complete one.
async fn replay(recording: &[u8]) -> Replayed {
    let stream = tokio::io::join(std::io::Cursor::new(recording.to_vec()), tokio::io::sink());
    let config = Config { password: Some("teste123".into()), shared: true, ..Config::default() };
    let (tx, mut events) = mpsc::unbounded_channel();
    let session = connect(stream, config, move |event| {
        let _ = tx.send(event);
    })
    .await
    .expect("handshake from the recording");
    while let Some(event) = events.recv().await {
        if let Event::Disconnected(_) = event {
            break;
        }
    }
    let fb = session.framebuffer.lock().unwrap();
    Replayed {
        rgba: fb.rgba().to_vec(),
        width: fb.width(),
        height: fb.height(),
        screens: fb.screens().len(),
        cursor: session.cursor.lock().unwrap().clone(),
        rect_counts: session.rect_counts(),
    }
}

fn raw_recording() -> Vec<u8> {
    let mut bytes = Vec::new();
    flate2::read::GzDecoder::new(RAW_GZ).read_to_end(&mut bytes).unwrap();
    bytes
}

fn count(replayed: &Replayed, code: i32) -> u64 {
    replayed.rect_counts.iter().find(|(c, _)| *c == code).map_or(0, |(_, n)| *n)
}

#[tokio::test]
async fn raw_recording_shows_the_xterm_and_cursor() {
    let raw = replay(&raw_recording()).await;
    assert_eq!((raw.width, raw.height), (1024, 768));
    assert_eq!(raw.screens, 1, "x11vnc answers ExtendedDesktopSize");
    assert_eq!(count(&raw, EXTENDED_DESKTOP_SIZE_CODE), 1);
    assert_eq!(count(&raw, CURSOR_CODE), 1);
    let non_black = raw.rgba.as_chunks::<4>().0.iter().filter(|px| px[..3] != [0, 0, 0]).count();
    assert_eq!(non_black, 482_288);
    let cursor = raw.cursor.expect("x11vnc sends the cursor shape");
    assert_eq!((cursor.width, cursor.height), (18, 18));
    assert!(cursor.rgba.as_chunks::<4>().0.iter().any(|px| px[3] == 0), "mask hides part of the cursor");
    assert!(cursor.rgba.as_chunks::<4>().0.iter().any(|px| px[3] == 0xff));
}

#[tokio::test]
async fn lossless_encodings_match_raw() {
    let raw = replay(&raw_recording()).await;
    for (name, recording, code) in
        [("Hextile", HEXTILE, HEXTILE_CODE), ("ZRLE", ZRLE, ZRLE_CODE), ("Tight", TIGHT, TIGHT_CODE)]
    {
        let decoded = replay(recording).await;
        assert!(count(&decoded, code) > 0, "{name} recording uses {name}");
        assert!(decoded.rgba == raw.rgba, "{name} differs from Raw");
        assert_eq!(decoded.cursor, raw.cursor, "{name} cursor");
    }
}

#[tokio::test]
async fn tight_jpeg_is_close_to_raw() {
    let raw = replay(&raw_recording()).await;
    let jpeg = replay(TIGHT_JPEG).await;
    assert!(count(&jpeg, TIGHT_CODE) > 0);
    assert!(jpeg.rgba != raw.rgba, "quality 6 is lossy, so JPEG rectangles were decoded");
    let squared_error: f64 = jpeg
        .rgba
        .as_chunks::<4>()
        .0
        .iter()
        .zip(raw.rgba.as_chunks::<4>().0)
        .flat_map(|(a, b)| (0..3).map(move |c| (f64::from(a[c]) - f64::from(b[c])).powi(2)))
        .sum();
    let mse = squared_error / (raw.rgba.len() / 4 * 3) as f64;
    let psnr = 10.0 * (255.0f64 * 255.0 / mse).log10();
    assert!(psnr > 30.0, "PSNR {psnr:.1} dB");
}

#[tokio::test]
async fn tigervnc_encodings_agree() {
    let zrle = replay(TIGER_ZRLE).await;
    assert_eq!((zrle.width, zrle.height, zrle.screens), (800, 600, 1));
    assert_eq!(count(&zrle, EXTENDED_DESKTOP_SIZE_CODE), 1);
    assert!(count(&zrle, ZRLE_CODE) > 0);
    // Xvnc sends an empty cursor while the pointer is over the root window.
    assert_eq!(count(&zrle, CURSOR_CODE), 1);
    assert!(zrle.cursor.is_none());
    let non_black = zrle.rgba.as_chunks::<4>().0.iter().filter(|px| px[..3] != [0, 0, 0]).count();
    assert_eq!(non_black, 152_780);
    for (name, recording, code) in
        [("Hextile", TIGER_HEXTILE, HEXTILE_CODE), ("Tight", TIGER_TIGHT, TIGHT_CODE)]
    {
        let decoded = replay(recording).await;
        assert!(count(&decoded, code) > 0, "{name} recording uses {name}");
        assert!(decoded.rgba == zrle.rgba, "{name} differs from ZRLE");
    }
}
