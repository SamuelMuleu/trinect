use std::sync::{Arc, Mutex};

use tokio::io::{AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt, ReadHalf, WriteHalf};
use tokio::sync::mpsc;

use crate::auth::vnc_auth_response;
use crate::framebuffer::{Framebuffer, Rect};

const SECURITY_NONE: u8 = 1;
const SECURITY_VNC: u8 = 2;

const ENCODING_RAW: i32 = 0;
const ENCODING_COPY_RECT: i32 = 1;
const ENCODING_DESKTOP_SIZE: i32 = -223;

/// 32 bpp, depth 24, little endian, true colour, max 255, shifts 16/8/0.
const PIXEL_FORMAT: [u8; 16] = [32, 24, 0, 1, 0, 255, 0, 255, 0, 255, 16, 8, 0, 0, 0, 0];

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("connection error: {0}")]
    Io(#[from] std::io::Error),
    #[error("not an RFB server (greeting {0:?})")]
    NotRfb(Vec<u8>),
    #[error("server refused the connection: {0}")]
    Refused(String),
    #[error("server offers no supported security type (offered {0:?})")]
    NoSupportedSecurity(Vec<u8>),
    #[error("server requires a password")]
    PasswordRequired,
    #[error("authentication failed: {0}")]
    AuthFailed(String),
    #[error("protocol violation: {0}")]
    Protocol(String),
}

#[derive(Debug, Clone, Default)]
pub struct Config {
    pub password: Option<String>,
    /// Keep other viewers connected instead of asking the server to drop them.
    pub shared: bool,
}

#[derive(Debug, Clone)]
pub enum Input {
    Key {
        keysym: u32,
        down: bool,
    },
    /// `buttons` is the RFB mask: bit 0 left, 1 middle, 2 right, 3/4 wheel.
    Pointer {
        x: u16,
        y: u16,
        buttons: u8,
    },
    CutText(String),
}

#[derive(Debug)]
pub enum Event {
    FramebufferUpdated,
    Bell,
    CutText(String),
    Disconnected(Option<Error>),
}

pub struct Session {
    pub name: String,
    pub framebuffer: Arc<Mutex<Framebuffer>>,
    input: mpsc::UnboundedSender<Vec<u8>>,
}

impl Session {
    /// Queues an input event; silently dropped once the session has ended,
    /// which the caller learns through `Event::Disconnected`.
    pub fn send(&self, input: Input) {
        let _ = self.input.send(encode_input(&input));
    }
}

/// Performs the RFB handshake over `stream` and spawns the session tasks on
/// the current Tokio runtime. `on_event` runs on a runtime thread.
pub async fn connect<S, F>(mut stream: S, config: Config, on_event: F) -> Result<Session, Error>
where
    S: AsyncRead + AsyncWrite + Unpin + Send + 'static,
    F: Fn(Event) + Send + Sync + 'static,
{
    let minor = negotiate_version(&mut stream).await?;
    authenticate(&mut stream, minor, config.password.as_deref()).await?;

    stream.write_u8(u8::from(config.shared)).await?;
    let width = stream.read_u16().await?;
    let height = stream.read_u16().await?;
    let mut server_format = [0u8; 16];
    stream.read_exact(&mut server_format).await?;
    let name = read_string(&mut stream).await?;

    let framebuffer = Arc::new(Mutex::new(Framebuffer::new(width, height)));
    let (reader, writer) = tokio::io::split(stream);
    let (tx, rx) = mpsc::unbounded_channel();

    let mut setup = vec![0u8, 0, 0, 0];
    setup.extend_from_slice(&PIXEL_FORMAT);
    let encodings = [ENCODING_COPY_RECT, ENCODING_RAW, ENCODING_DESKTOP_SIZE];
    setup.extend_from_slice(&[2, 0]);
    setup.extend_from_slice(&(encodings.len() as u16).to_be_bytes());
    for encoding in encodings {
        setup.extend_from_slice(&encoding.to_be_bytes());
    }
    setup.extend_from_slice(&update_request(false, width, height));
    tx.send(setup).expect("receiver is alive until the writer task starts");

    let on_event = Arc::new(on_event);
    tokio::spawn(write_loop(writer, rx));
    tokio::spawn({
        let framebuffer = Arc::clone(&framebuffer);
        let tx = tx.clone();
        let on_event = Arc::clone(&on_event);
        async move {
            let error = read_loop(reader, &framebuffer, &tx, on_event.as_ref()).await.err();
            on_event(Event::Disconnected(error));
        }
    });

    Ok(Session { name, framebuffer, input: tx })
}

async fn negotiate_version<S: AsyncRead + AsyncWrite + Unpin>(stream: &mut S) -> Result<u8, Error> {
    let mut greeting = [0u8; 12];
    stream.read_exact(&mut greeting).await?;
    let parsed = std::str::from_utf8(&greeting)
        .ok()
        .and_then(|text| text.strip_prefix("RFB 003."))
        .and_then(|rest| rest.strip_suffix('\n'))
        .and_then(|minor| minor.parse::<u16>().ok());
    let Some(server_minor) = parsed else {
        return Err(Error::NotRfb(greeting.to_vec()));
    };
    // Apple advertises 3.889 and UltraVNC 3.4/3.6; anything between the
    // published versions is answered with the closest lower one.
    let minor: u8 = match server_minor {
        8.. => 8,
        7 => 7,
        _ => 3,
    };
    stream.write_all(format!("RFB 003.00{minor}\n").as_bytes()).await?;
    Ok(minor)
}

async fn authenticate<S: AsyncRead + AsyncWrite + Unpin>(
    stream: &mut S,
    minor: u8,
    password: Option<&str>,
) -> Result<(), Error> {
    let security = if minor == 3 {
        let chosen = stream.read_u32().await?;
        if chosen == 0 {
            return Err(Error::Refused(read_string(stream).await?));
        }
        u8::try_from(chosen).map_err(|_| Error::Protocol(format!("security type {chosen}")))?
    } else {
        let count = stream.read_u8().await?;
        if count == 0 {
            return Err(Error::Refused(read_string(stream).await?));
        }
        let mut offered = vec![0u8; usize::from(count)];
        stream.read_exact(&mut offered).await?;
        let chosen = if offered.contains(&SECURITY_NONE) {
            SECURITY_NONE
        } else if offered.contains(&SECURITY_VNC) {
            SECURITY_VNC
        } else {
            return Err(Error::NoSupportedSecurity(offered));
        };
        stream.write_u8(chosen).await?;
        chosen
    };

    match security {
        SECURITY_NONE => {
            // 3.3 and 3.7 send no SecurityResult for type None.
            if minor == 8 {
                check_security_result(stream, minor).await?;
            }
        }
        SECURITY_VNC => {
            let password = password.ok_or(Error::PasswordRequired)?;
            let mut challenge = [0u8; 16];
            stream.read_exact(&mut challenge).await?;
            stream.write_all(&vnc_auth_response(password, &challenge)).await?;
            check_security_result(stream, minor).await?;
        }
        other => return Err(Error::NoSupportedSecurity(vec![other])),
    }
    Ok(())
}

async fn check_security_result<S: AsyncRead + Unpin>(stream: &mut S, minor: u8) -> Result<(), Error> {
    if stream.read_u32().await? == 0 {
        return Ok(());
    }
    let reason = if minor == 8 { read_string(stream).await? } else { "wrong password".into() };
    Err(Error::AuthFailed(reason))
}

async fn read_string<S: AsyncRead + Unpin>(stream: &mut S) -> Result<String, Error> {
    let length = stream.read_u32().await?;
    // Names and reasons are short; refuse absurd lengths instead of allocating.
    if length > 1 << 20 {
        return Err(Error::Protocol(format!("string of {length} bytes")));
    }
    let mut bytes = vec![0u8; length as usize];
    stream.read_exact(&mut bytes).await?;
    Ok(latin1_to_string(&bytes))
}

fn latin1_to_string(bytes: &[u8]) -> String {
    bytes.iter().map(|&byte| char::from(byte)).collect()
}

fn update_request(incremental: bool, width: u16, height: u16) -> Vec<u8> {
    let mut message = vec![3, u8::from(incremental), 0, 0, 0, 0];
    message.extend_from_slice(&width.to_be_bytes());
    message.extend_from_slice(&height.to_be_bytes());
    message
}

fn encode_input(input: &Input) -> Vec<u8> {
    match input {
        Input::Key { keysym, down } => {
            let mut message = vec![4, u8::from(*down), 0, 0];
            message.extend_from_slice(&keysym.to_be_bytes());
            message
        }
        Input::Pointer { x, y, buttons } => {
            let mut message = vec![5, *buttons];
            message.extend_from_slice(&x.to_be_bytes());
            message.extend_from_slice(&y.to_be_bytes());
            message
        }
        Input::CutText(text) => {
            // RFB clipboard is Latin-1; characters outside it become '?'.
            let bytes: Vec<u8> = text.chars().map(|c| u8::try_from(u32::from(c)).unwrap_or(b'?')).collect();
            let mut message = vec![6, 0, 0, 0];
            message.extend_from_slice(&(bytes.len() as u32).to_be_bytes());
            message.extend_from_slice(&bytes);
            message
        }
    }
}

async fn write_loop<S: AsyncWrite>(mut writer: WriteHalf<S>, mut rx: mpsc::UnboundedReceiver<Vec<u8>>) {
    while let Some(message) = rx.recv().await {
        if writer.write_all(&message).await.is_err() {
            break;
        }
    }
}

async fn read_loop<S: AsyncRead>(
    mut reader: ReadHalf<S>,
    framebuffer: &Mutex<Framebuffer>,
    tx: &mpsc::UnboundedSender<Vec<u8>>,
    on_event: &(dyn Fn(Event) + Send + Sync),
) -> Result<(), Error> {
    loop {
        match reader.read_u8().await? {
            0 => {
                read_framebuffer_update(&mut reader, framebuffer).await?;
                on_event(Event::FramebufferUpdated);
                let (width, height) = {
                    let fb = framebuffer.lock().expect("framebuffer lock poisoned");
                    (fb.width(), fb.height())
                };
                if tx.send(update_request(true, width, height)).is_err() {
                    return Ok(());
                }
            }
            1 => {
                let mut header = [0u8; 5];
                reader.read_exact(&mut header).await?;
                let count = u16::from_be_bytes([header[3], header[4]]);
                let mut entries = vec![0u8; usize::from(count) * 6];
                reader.read_exact(&mut entries).await?;
            }
            2 => on_event(Event::Bell),
            3 => {
                let mut padding = [0u8; 3];
                reader.read_exact(&mut padding).await?;
                on_event(Event::CutText(read_string(&mut reader).await?));
            }
            other => return Err(Error::Protocol(format!("unknown server message {other}"))),
        }
    }
}

async fn read_framebuffer_update<R: AsyncRead + Unpin>(
    reader: &mut R,
    framebuffer: &Mutex<Framebuffer>,
) -> Result<(), Error> {
    let _padding = reader.read_u8().await?;
    let rect_count = reader.read_u16().await?;
    for _ in 0..rect_count {
        let rect = Rect {
            x: reader.read_u16().await?,
            y: reader.read_u16().await?,
            width: reader.read_u16().await?,
            height: reader.read_u16().await?,
        };
        let encoding = reader.read_i32().await?;
        match encoding {
            ENCODING_RAW => {
                let mut pixels = vec![0u8; usize::from(rect.width) * usize::from(rect.height) * 4];
                reader.read_exact(&mut pixels).await?;
                let mut fb = framebuffer.lock().expect("framebuffer lock poisoned");
                ensure_inside(&fb, rect)?;
                fb.put_bgrx(rect, &pixels);
            }
            ENCODING_COPY_RECT => {
                let src_x = reader.read_u16().await?;
                let src_y = reader.read_u16().await?;
                let mut fb = framebuffer.lock().expect("framebuffer lock poisoned");
                ensure_inside(&fb, rect)?;
                ensure_inside(&fb, Rect { x: src_x, y: src_y, ..rect })?;
                fb.copy_rect(rect, src_x, src_y);
            }
            ENCODING_DESKTOP_SIZE => {
                framebuffer.lock().expect("framebuffer lock poisoned").resize(rect.width, rect.height);
            }
            other => return Err(Error::Protocol(format!("unrequested encoding {other}"))),
        }
    }
    Ok(())
}

fn ensure_inside(fb: &Framebuffer, rect: Rect) -> Result<(), Error> {
    if fb.contains(rect) {
        Ok(())
    } else {
        Err(Error::Protocol(format!("rectangle {rect:?} outside {}x{} framebuffer", fb.width(), fb.height())))
    }
}
