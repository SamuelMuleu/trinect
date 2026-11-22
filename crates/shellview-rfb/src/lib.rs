//! Async RFB (VNC) client, independent of any GUI toolkit.
//!
//! Implements RFB 3.3, 3.7 and 3.8 as described in RFC 6143.

mod auth;
mod client;
mod encoding;
mod framebuffer;
pub mod keysym;
mod vencrypt;

pub use client::{
    Config, Error, Event, Input, ReconnectPolicy, Session, Transport, connect, connect_with_reconnect,
};
pub use encoding::cursor::Cursor;
pub use encoding::{Encoding, encoding_name};
pub use framebuffer::{Changes, Framebuffer, Rect, Screen};
pub use vencrypt::TlsConfig;
