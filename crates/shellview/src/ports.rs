//! The port forwards of a session and the Ports dialog (`portsDialog` of
//! the mockup). Every forward goes through the session's SSH connection,
//! and so through its jump.

use std::sync::{Arc, mpsc};

use eframe::egui;
use shellview_ssh::{Direction, Forwarding, Link};

use crate::catalog::Forward;
use crate::components;
use crate::i18n::t;
use crate::icons::{self, Icon};
use crate::style;
use crate::theme;

enum State {
    Stopped,
    Starting(mpsc::Receiver<Result<Forwarding, String>>),
    /// Dropping the handle stops the listener.
    Active(Forwarding),
    Error(String),
}

pub struct RunningForward {
    pub forward: Forward,
    /// Added in the dialog: lives only in this session.
    adhoc: bool,
    state: State,
}

/// The fields of "Ad hoc, this session only".
struct Draft {
    remote: bool,
    listen: String,
    host: String,
    port: String,
    error: Option<String>,
}

pub struct Ports {
    pub forwards: Vec<RunningForward>,
    link: Arc<Link>,
    runtime: tokio::runtime::Handle,
    pub open: bool,
    draft: Draft,
}

/// What the dialog asks of the app.
pub enum PortsClick {
    Edit,
}

async fn forward_through(link: &Link, forward: &Forward) -> Result<Forwarding, String> {
    let direction = if forward.remote { Direction::Remote } else { Direction::Local };
    let connection = link.connection().await.map_err(|error| error.to_string())?;
    connection
        .forward(direction, forward.listen, &forward.host, forward.port)
        .await
        .map_err(|error| error.to_string())
}

/// `-L 8080 → host:80`, as `fwText` of the mockup.
pub fn forward_text(forward: &Forward) -> String {
    let kind = if forward.remote { "-R" } else { "-L" };
    format!("{kind} {} → {}:{}", forward.listen, forward.host, forward.port)
}

impl Ports {
    /// Starts each forward marked to start on connect.
    pub async fn connect(link: Arc<Link>, forwards: &[Forward]) -> Self {
        let mut running = Vec::new();
        for forward in forwards {
            let state = if forward.auto {
                match forward_through(&link, forward).await {
                    Ok(handle) => State::Active(handle),
                    Err(error) => State::Error(error),
                }
            } else {
                State::Stopped
            };
            running.push(RunningForward { forward: forward.clone(), adhoc: false, state });
        }
        Ports {
            forwards: running,
            link,
            runtime: tokio::runtime::Handle::current(),
            open: false,
            draft: Draft {
                remote: false,
                listen: String::new(),
                host: "127.0.0.1".into(),
                port: String::new(),
                error: None,
            },
        }
    }

    pub fn active(&self) -> usize {
        self.forwards.iter().filter(|running| matches!(running.state, State::Active(_))).count()
    }

    /// The forwards that failed to start on connect, for one notice.
    pub fn errors(&self) -> Vec<String> {
        self.forwards
            .iter()
            .filter_map(|running| match &running.state {
                State::Error(error) => Some(t!(
                    "ports-start-failed",
                    forward = forward_text(&running.forward),
                    error = error.as_str()
                )),
                _ => None,
            })
            .collect()
    }

    fn start(&mut self, index: usize, ctx: &egui::Context) {
        let (tx, rx) = mpsc::channel();
        let link = Arc::clone(&self.link);
        let forward = self.forwards[index].forward.clone();
        let repaint = ctx.clone();
        self.runtime.spawn(async move {
            let _ = tx.send(forward_through(&link, &forward).await);
            repaint.request_repaint();
        });
        self.forwards[index].state = State::Starting(rx);
    }

    fn stop(&mut self, index: usize) {
        if let State::Active(handle) = std::mem::replace(&mut self.forwards[index].state, State::Stopped) {
            // `stop` also releases the server port of a `-R`.
            self.runtime.spawn(handle.stop());
        }
    }

    /// Picks up the forwards that finished starting.
    pub fn poll(&mut self) {
        for running in &mut self.forwards {
            if let State::Starting(rx) = &running.state {
                match rx.try_recv() {
                    Ok(Ok(handle)) => running.state = State::Active(handle),
                    Ok(Err(error)) => running.state = State::Error(error),
                    Err(mpsc::TryRecvError::Empty) => {}
                    Err(mpsc::TryRecvError::Disconnected) => running.state = State::Stopped,
                }
            }
        }
    }

    fn add_adhoc(&mut self, ctx: &egui::Context) {
        let parse = |text: &str| text.trim().parse::<u16>().ok().filter(|port| *port > 0);
        let draft = &mut self.draft;
        let (Some(listen), Some(port)) = (parse(&draft.listen), parse(&draft.port)) else {
            draft.error = Some(t!("ports-range"));
            return;
        };
        let host = draft.host.trim().to_string();
        if host.is_empty() {
            draft.error = Some(t!("ports-no-host"));
            return;
        }
        draft.error = None;
        draft.listen.clear();
        draft.port.clear();
        let forward = Forward { remote: draft.remote, listen, host, port, auto: false, note: String::new() };
        self.forwards.push(RunningForward { forward, adhoc: true, state: State::Stopped });
        self.start(self.forwards.len() - 1, ctx);
    }

    /// The dialog: `name` and `host` of the connection, `server` the name
    /// a `-R` listens on, `jump` the label of its jump, `editable` whether
    /// the connection is in the catalog.
    pub fn dialog(
        &mut self,
        ctx: &egui::Context,
        name: &str,
        server: &str,
        jump: Option<&str>,
        editable: bool,
    ) -> Option<PortsClick> {
        if !self.open {
            return None;
        }
        self.poll();
        let theme = theme::current(ctx);
        let mut click = None;
        let mut close = false;
        let mut action: Option<(usize, bool)> = None;
        let mut remove = None;
        let mut add = false;
        let response = components::dialog(ctx, egui::Id::unique("ports-dialog"), 640.0, |ui| {
            close = components::dialog_header(ui, Icon::Plug, &t!("ports-title", name = name), None, true);
            components::dialog_body(ui, |ui| {
                let route = match jump {
                    Some(jump) => t!("ports-route-jump", host = server, jump = jump),
                    None => t!("ports-route", host = server),
                };
                components::note(ui, &route);
                if self.forwards.is_empty() {
                    components::note(ui, &t!("ports-empty"));
                }
                for (index, running) in self.forwards.iter().enumerate() {
                    let forward = &running.forward;
                    let (color, label) = match &running.state {
                        State::Active(_) => (theme.ok, t!("ports-active")),
                        State::Starting(_) => (theme.warn, t!("ports-starting")),
                        State::Stopped => (theme.text_weak, t!("ports-stopped")),
                        State::Error(error) => (theme.danger, error.clone()),
                    };
                    let tip = if forward.remote {
                        t!(
                            "ports-tip-remote",
                            listen = forward.listen,
                            host = forward.host.as_str(),
                            port = forward.port,
                            name = name
                        )
                    } else {
                        t!(
                            "ports-tip-local",
                            listen = forward.listen,
                            host = forward.host.as_str(),
                            port = forward.port,
                            name = name
                        )
                    };
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = style::SPACE_2;
                        let (dot, _) = ui.allocate_exact_size(egui::vec2(8.0, 8.0), egui::Sense::hover());
                        ui.painter().circle_filled(dot.center(), 4.0, color.color32());
                        ui.allocate_ui_with_layout(
                            egui::vec2(96.0, 18.0),
                            egui::Layout::left_to_right(egui::Align::Center),
                            |ui| {
                                ui.set_min_width(96.0);
                                ui.add(
                                    egui::Label::new(egui::RichText::new(label).size(style::TEXT_CAPTION))
                                        .truncate(),
                                )
                            },
                        );
                        let kind = if forward.remote { "-R" } else { "-L" };
                        ui.label(egui::RichText::new(kind).monospace().size(style::TEXT_CAPTION).weak());
                        let from = if forward.remote { server.to_string() } else { "localhost".into() };
                        ui.label(
                            egui::RichText::new(format!(
                                "{from}:{} → {}:{}",
                                forward.listen, forward.host, forward.port
                            ))
                            .monospace()
                            .color(theme.text_strong.color32()),
                        )
                        .on_hover_text(&tip);
                        if !forward.note.is_empty() {
                            ui.label(egui::RichText::new(&forward.note).weak());
                        }
                        if running.adhoc {
                            ui.label(egui::RichText::new(t!("ports-adhoc-mark")).weak());
                        }
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if running.adhoc
                                && components::icon_button(
                                    ui,
                                    Icon::Trash,
                                    t!("ports-remove", forward = forward_text(forward)),
                                )
                                .clicked()
                            {
                                remove = Some(index);
                            }
                            match running.state {
                                State::Active(_) => {
                                    if ui.add(components::button(t!("ports-stop")).small()).clicked() {
                                        action = Some((index, false));
                                    }
                                }
                                State::Starting(_) => {}
                                _ => {
                                    if ui.add(components::button(t!("ports-start")).small()).clicked() {
                                        action = Some((index, true));
                                    }
                                }
                            }
                            let side = if forward.remote { t!("ports-remote") } else { t!("ports-local") };
                            ui.label(egui::RichText::new(side).weak());
                        });
                    });
                }
                ui.add_space(style::SPACE_1);
                ui.horizontal(|ui| {
                    let (rect, _) = ui.allocate_exact_size(egui::vec2(14.0, 14.0), egui::Sense::hover());
                    icons::paint(ui.painter(), rect, Icon::Plus, theme.text_weak.color32());
                    ui.label(egui::RichText::new(t!("ports-adhoc")).size(style::TEXT_CAPTION).weak());
                });
                let draft = &mut self.draft;
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = style::SPACE_1;
                    let kind = if draft.remote { t!("ports-kind-remote") } else { t!("ports-kind-local") };
                    egui::ComboBox::from_id_salt("ports-kind").selected_text(kind).width(112.0).show_ui(
                        ui,
                        |ui| {
                            ui.selectable_value(&mut draft.remote, false, t!("ports-kind-local"));
                            ui.selectable_value(&mut draft.remote, true, t!("ports-kind-remote"));
                        },
                    );
                    let mono = egui::TextStyle::Monospace;
                    components::field(
                        ui,
                        egui::TextEdit::singleline(&mut draft.listen)
                            .hint_text(t!("ports-port"))
                            .font(mono.clone())
                            .desired_width(64.0),
                        None,
                    );
                    ui.label(egui::RichText::new("→").weak());
                    components::field(
                        ui,
                        egui::TextEdit::singleline(&mut draft.host).font(mono.clone()).desired_width(180.0),
                        None,
                    );
                    ui.label(egui::RichText::new(":").weak());
                    components::field(
                        ui,
                        egui::TextEdit::singleline(&mut draft.port)
                            .hint_text(t!("ports-port"))
                            .font(mono)
                            .desired_width(64.0),
                        None,
                    );
                    add = ui.add(components::primary(t!("ports-start"))).clicked();
                });
                if let Some(error) = &draft.error {
                    ui.label(
                        egui::RichText::new(error).size(style::TEXT_CAPTION).color(theme.danger.color32()),
                    );
                }
                if editable {
                    ui.horizontal(|ui| {
                        components::note(ui, &t!("ports-fixed"));
                        if ui.add(components::ghost(t!("ports-edit")).icon(Icon::Edit).small()).clicked() {
                            click = Some(PortsClick::Edit);
                        }
                    });
                }
            });
        });
        if let Some((index, start)) = action {
            if start {
                self.start(index, ctx);
            } else {
                self.stop(index);
            }
        }
        if let Some(index) = remove {
            self.stop(index);
            self.forwards.remove(index);
        }
        if add {
            self.add_adhoc(ctx);
        }
        if close || response.should_close() || click.is_some() {
            self.open = false;
        }
        click
    }
}
