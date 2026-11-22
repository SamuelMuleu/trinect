mod address;
mod form;
mod grab;
mod keyboard;
mod vnc_view;

use std::sync::{Arc, mpsc};
use std::time::Duration;

use eframe::egui;
use shellview_rfb::{Config, Event, ReconnectPolicy, Session, TlsConfig, Transport};
use shellview_ssh::{HostKeyPrompt, Link, UnknownHostKey};
use tokio::net::TcpStream;
use tokio::runtime::Runtime;
use tokio::sync::oneshot;

use crate::form::{ConnectForm, Target};
use crate::grab::KeyboardGrab;
use crate::vnc_view::{VncView, send_ctrl_alt_del};

const CONNECT_TIMEOUT: Duration = Duration::from_secs(10);
/// The VNC server as the SSH server reaches it.
const TUNNEL_HOST: &str = "localhost";
/// Leaves room for a new SSH login within one RFB reconnect attempt (2 s).
const TUNNEL_OPEN_TIMEOUT: Duration = Duration::from_secs(1);

fn main() -> eframe::Result {
    let runtime = Runtime::new().expect("failed to start the Tokio runtime");
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_title("ShellView").with_inner_size([1280.0, 860.0]),
        ..Default::default()
    };
    let (form, connect_now) = match ConnectForm::from_args(std::env::args().skip(1)) {
        Ok(parsed) => parsed,
        Err(message) => {
            eprintln!("{message}\n{}", form::USAGE);
            std::process::exit(2);
        }
    };
    eframe::run_native(
        "ShellView",
        options,
        Box::new(|cc| {
            let mut app = ShellView::new(runtime, form);
            if connect_now {
                app.start_connect(&cc.egui_ctx);
            }
            Ok(Box::new(app))
        }),
    )
}

/// The SSH connection of a session, kept for the terminal and SFTP.
struct SshLink {
    link: Arc<Link>,
    label: String,
}

enum Message {
    Connected(Session, Option<SshLink>),
    Failed(String),
    HostKey(UnknownHostKey, oneshot::Sender<bool>),
    Session(Event),
}

enum State {
    Form,
    Connecting,
    Connected { session: Session, view: Box<VncView>, ssh: Option<SshLink> },
}

struct ShellView {
    runtime: Runtime,
    state: State,
    form: ConnectForm,
    /// A host key waiting for the user; the SSH handshake waits on the reply.
    host_key_question: Option<(UnknownHostKey, oneshot::Sender<bool>)>,
    status: Option<String>,
    show_sftp: bool,
    show_ssh: bool,
    tx: mpsc::Sender<Message>,
    rx: mpsc::Receiver<Message>,
    /// Created on the first frame, when the window handle exists.
    grab: Option<KeyboardGrab>,
}

impl ShellView {
    fn new(runtime: Runtime, form: ConnectForm) -> Self {
        let (tx, rx) = mpsc::channel();
        Self {
            runtime,
            state: State::Form,
            form,
            host_key_question: None,
            status: None,
            show_sftp: false,
            show_ssh: false,
            tx,
            rx,
            grab: None,
        }
    }

    fn start_connect(&mut self, ctx: &egui::Context) {
        let target = match self.form.target() {
            Ok(target) => target,
            Err(message) => {
                self.status = Some(message);
                return;
            }
        };
        let ssh = target.ssh.as_ref().map(|config| SshLink {
            link: Arc::new(Link::new(config.clone(), self.host_key_prompt(ctx))),
            label: format!("túnel SSH {}@{}", config.user, config.host),
        });
        let tx = self.tx.clone();
        let ctx = ctx.clone();
        self.state = State::Connecting;
        self.status = None;
        self.runtime.spawn(async move {
            let link = ssh.as_ref().map(|ssh| Arc::clone(&ssh.link));
            let events_tx = tx.clone();
            let repaint = ctx.clone();
            let on_event = move |event| {
                let _ = events_tx.send(Message::Session(event));
                repaint.request_repaint();
            };
            let _ = tx.send(match open_vnc(target, link, on_event).await {
                Ok(session) => Message::Connected(session, ssh),
                Err(message) => Message::Failed(message),
            });
            ctx.request_repaint();
        });
    }

    /// Hands the question to the UI thread and waits for the answer; closing
    /// the dialog any other way refuses the key.
    fn host_key_prompt(&self, ctx: &egui::Context) -> HostKeyPrompt {
        let tx = self.tx.clone();
        let ctx = ctx.clone();
        Arc::new(move |question| {
            let (reply, answer) = oneshot::channel();
            let _ = tx.send(Message::HostKey(question, reply));
            ctx.request_repaint();
            Box::pin(async move { answer.await.unwrap_or(false) })
        })
    }

    fn handle_messages(&mut self, ctx: &egui::Context) {
        while let Ok(message) = self.rx.try_recv() {
            match message {
                Message::Connected(session, ssh) => {
                    ctx.send_viewport_cmd(egui::ViewportCommand::Title(format!(
                        "{} - ShellView",
                        session.name
                    )));
                    self.state = State::Connected { session, view: Box::new(VncView::new()), ssh };
                }
                Message::HostKey(question, reply) => self.host_key_question = Some((question, reply)),
                Message::Failed(reason) => {
                    self.state = State::Form;
                    self.status = Some(reason);
                }
                Message::Session(Event::CutText(text)) => {
                    if let State::Connected { view, .. } = &mut self.state {
                        view.remote_clipboard(ctx, text);
                    }
                }
                Message::Session(Event::CursorChanged) => {
                    if let State::Connected { view, .. } = &mut self.state {
                        view.cursor_changed();
                    }
                }
                Message::Session(Event::Reconnecting { attempt, error }) => {
                    if let State::Connected { view, .. } = &mut self.state {
                        view.status =
                            Some(format!("Conexão perdida ({error}). Reconectando, tentativa {attempt}…"));
                    }
                }
                Message::Session(Event::Reconnected) => {
                    if let State::Connected { view, .. } = &mut self.state {
                        view.status = None;
                    }
                }
                Message::Session(Event::Disconnected(error)) => {
                    if matches!(self.state, State::Connected { .. }) {
                        self.state = State::Form;
                        self.status = Some(match error {
                            Some(error) => format!("Conexão encerrada: {error}"),
                            None => "Conexão encerrada pelo servidor".into(),
                        });
                        ctx.send_viewport_cmd(egui::ViewportCommand::Title("ShellView".into()));
                    }
                }
                Message::Session(Event::FramebufferUpdated | Event::Bell) => {}
            }
        }
    }

    fn form_ui(&mut self, ui: &mut egui::Ui) {
        let connecting = matches!(self.state, State::Connecting);
        egui::CentralPanel::default().show(ui, |ui| {
            ui.vertical_centered(|ui| {
                ui.add_space(ui.available_height() * 0.25);
                ui.heading("ShellView");
                ui.add_space(12.0);
                if self.form.ui(ui) && !connecting {
                    self.start_connect(ui.ctx());
                }
                ui.add_space(8.0);
                if connecting {
                    ui.spinner();
                } else if ui.button("Conectar").clicked() {
                    self.start_connect(ui.ctx());
                }
                if let Some(status) = &self.status {
                    ui.colored_label(ui.visuals().error_fg_color, status);
                }
            });
        });
    }

    fn host_key_ui(&mut self, ctx: &egui::Context) {
        let Some((question, _)) = &self.host_key_question else {
            return;
        };
        let mut trust = None;
        let modal = egui::Modal::new(egui::Id::unique("host-key")).show(ctx, |ui| {
            ui.heading("Chave de host desconhecida");
            ui.label(format!(
                "Primeira conexão SSH a {}:{}. Chave {}:",
                question.host, question.port, question.algorithm
            ));
            ui.monospace(&question.fingerprint);
            ui.label("Confira a impressão digital com quem administra o host antes de confiar.");
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                if ui.button("Confiar e conectar").clicked() {
                    trust = Some(true);
                }
                if ui.button("Cancelar").clicked() {
                    trust = Some(false);
                }
            });
        });
        if modal.should_close() && trust.is_none() {
            trust = Some(false);
        }
        if let Some(trust) = trust
            && let Some((_, reply)) = self.host_key_question.take()
        {
            let _ = reply.send(trust);
        }
    }
}

impl eframe::App for ShellView {
    fn ui(&mut self, ui: &mut egui::Ui, frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        self.handle_messages(&ctx);
        self.host_key_ui(&ctx);
        let grab = self.grab.get_or_insert_with(|| KeyboardGrab::new(frame, &ctx));

        let State::Connected { session, view, ssh } = &mut self.state else {
            self.form_ui(ui);
            return;
        };

        let mut disconnect = false;
        egui::Panel::top("toolbar").show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.toggle_value(&mut self.show_sftp, "SFTP");
                ui.toggle_value(&mut view.actual_size, "1:1");
                if ui.button("Ctrl+Alt+Del").clicked() {
                    send_ctrl_alt_del(session);
                }
                ui.toggle_value(&mut self.show_ssh, "SSH");
                ui.separator();
                let capture =
                    if grab.available() { "captura total" } else { "sem captura de atalhos do sistema" };
                let via = ssh.as_ref().map(|ssh| format!("  ·  {}", ssh.label)).unwrap_or_default();
                ui.label(format!(
                    "{}  ·  {}{via}  ·  {capture}, F8 libera o teclado",
                    session.name, session.security
                ));
                if ui.button("Desconectar").clicked() {
                    disconnect = true;
                }
            });
        });
        egui::Panel::left("sftp").resizable(true).default_size(240.0).show_collapsible(
            ui,
            &mut self.show_sftp,
            |ui| {
                ui.heading("SFTP");
                ui.label("Fase 4 do roadmap.");
            },
        );
        egui::Panel::right("ssh").resizable(true).default_size(420.0).show_collapsible(
            ui,
            &mut self.show_ssh,
            |ui| {
                ui.heading("SSH");
                ui.label("Fase 3 do roadmap.");
            },
        );
        egui::CentralPanel::default().frame(egui::Frame::NONE).show(ui, |ui| view.show(ui, session, grab));

        if disconnect {
            grab.set_active(false);
            // Dropping the session closes the input channel, which ends the
            // writer task and with it the TCP connection or the tunnel; the
            // SSH connection closes with the last reference to its link.
            self.state = State::Form;
            ctx.send_viewport_cmd(egui::ViewportCommand::Title("ShellView".into()));
        }
    }
}

/// Opens the RFB session, through the SSH tunnel when there is a link.
async fn open_vnc(
    target: Target,
    link: Option<Arc<Link>>,
    on_event: impl Fn(Event) + Send + Sync + 'static,
) -> Result<Session, String> {
    let Target { host, vnc_port, vnc_password, .. } = target;
    if let Some(link) = &link {
        // Outside the timeout below: it may wait for the user to accept the
        // host key.
        link.connection().await.map_err(|error| format!("SSH {host}: {error}"))?;
    }
    let config = Config {
        password: vnc_password,
        shared: true,
        tls: TlsConfig { server_name: Some(host.clone()), ca_pem: None },
        ..Config::default()
    };
    let target = match link {
        Some(_) => format!("{TUNNEL_HOST}:{vnc_port} pelo túnel SSH de {host}"),
        None => format!("{host}:{vnc_port}"),
    };
    let dial = move || {
        let host = host.clone();
        let link = link.clone();
        async move {
            let stream: Box<dyn Transport> = match link {
                Some(link) => Box::new(
                    link.tunnel(TUNNEL_HOST, vnc_port, TUNNEL_OPEN_TIMEOUT)
                        .await
                        .map_err(std::io::Error::other)?,
                ),
                None => {
                    let stream = TcpStream::connect((host.as_str(), vnc_port)).await?;
                    stream.set_nodelay(true)?;
                    Box::new(stream)
                }
            };
            Ok(stream)
        }
    };
    let connecting =
        shellview_rfb::connect_with_reconnect(dial, config, ReconnectPolicy::default(), on_event);
    match tokio::time::timeout(CONNECT_TIMEOUT, connecting).await {
        Ok(result) => result.map_err(|error| format!("{target}: {error}")),
        Err(_) => Err(format!("tempo esgotado ao conectar em {target}")),
    }
}
