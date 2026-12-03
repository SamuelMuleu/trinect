//! Which services a host answers: one TCP connection to its SSH port and
//! one to its VNC port, off the UI thread. The forms use it to suggest
//! the services of a machine instead of asking the user to know them.

use std::net::{TcpStream, ToSocketAddrs};
use std::sync::mpsc;
use std::time::Duration;

use eframe::egui;

/// A closed port refuses at once; a filtered one takes the whole wait.
const TIMEOUT: Duration = Duration::from_secs(2);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Found {
    pub ssh: bool,
    pub vnc: bool,
}

pub struct Detect {
    host: String,
    ports: (u16, u16),
    result: mpsc::Receiver<Found>,
    found: Option<Found>,
}

impl Detect {
    pub fn start(ctx: &egui::Context, host: &str, ssh_port: u16, vnc_port: u16) -> Self {
        let (sender, result) = mpsc::channel();
        let (target, ctx) = (host.to_string(), ctx.clone());
        std::thread::spawn(move || {
            let found = std::thread::scope(|scope| {
                let ssh = scope.spawn(|| answers(&target, ssh_port));
                let vnc = scope.spawn(|| answers(&target, vnc_port));
                Found { ssh: ssh.join().unwrap_or(false), vnc: vnc.join().unwrap_or(false) }
            });
            let _ = sender.send(found);
            ctx.request_repaint();
        });
        Self { host: host.to_string(), ports: (ssh_port, vnc_port), result, found: None }
    }

    /// Whether this is the answer for `host` and these ports.
    pub fn is_for(&self, host: &str, ssh_port: u16, vnc_port: u16) -> bool {
        self.host == host && self.ports == (ssh_port, vnc_port)
    }

    pub fn ports(&self) -> (u16, u16) {
        self.ports
    }

    /// The answer once it arrives; `None` while the ports are tested.
    pub fn found(&mut self) -> Option<Found> {
        if self.found.is_none() {
            self.found = self.result.try_recv().ok();
        }
        self.found
    }

    /// The answer the frame it arrives, to apply the suggestion once.
    pub fn arrived(&mut self) -> Option<Found> {
        if self.found.is_some() {
            return None;
        }
        self.found()
    }
}

fn answers(host: &str, port: u16) -> bool {
    let Ok(mut addresses) = (host, port).to_socket_addrs() else { return false };
    addresses.any(|address| TcpStream::connect_timeout(&address, TIMEOUT).is_ok())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_an_open_port_and_a_closed_one() {
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let open = listener.local_addr().unwrap().port();
        let closed = {
            let gone = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
            gone.local_addr().unwrap().port()
        };
        let mut detect = Detect::start(&egui::Context::default(), "127.0.0.1", open, closed);
        assert!(detect.is_for("127.0.0.1", open, closed));
        let found = loop {
            if let Some(found) = detect.arrived() {
                break found;
            }
            std::thread::sleep(Duration::from_millis(10));
        };
        assert_eq!(found, Found { ssh: true, vnc: false });
        assert_eq!(detect.arrived(), None);
        assert_eq!(detect.found(), Some(found));
    }
}
