//! Async RFB (VNC) client, independent of any GUI toolkit.
//!
//! Implements RFB 3.3, 3.7 and 3.8 as described in RFC 6143.

mod auth;
mod client;
mod framebuffer;
pub mod keysym;

pub use client::{Config, Error, Event, Input, Session, connect};
pub use framebuffer::{Changes, Framebuffer, Rect};
