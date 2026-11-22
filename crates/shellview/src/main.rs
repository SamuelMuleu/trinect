mod address;
mod keyboard;
mod vnc_view;

use std::sync::mpsc;
use std::time::Duration;

use eframe::egui;
use shellview_rfb::{Config, Event, Session};
use tokio::net::TcpStream;
use tokio::runtime::Runtime;

use crate::address::parse_vnc_address;
use crate::vnc_view::{VncView, send_ctrl_alt_del};

const CONNECT_TIMEOUT: Duration = Duration::from_secs(10);

fn main() -> eframe::Result {
    let runtime = Runtime::new().expect("failed to start the Tokio runtime");
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_title("ShellView").with_inner_size([1280.0, 860.0]),
        ..Default::default()
    };
    // `shellview ADDRESS` fills the form and connects on start, like vncviewer.
    let initial_address = std::env::args().nth(1);
    eframe::run_native(
        "ShellView",
        options,
        Box::new(|cc| {
            let mut app = ShellView::new(runtime);
            if let Some(address) = initial_address {
                app.address = address;
                app.start_connect(&cc.egui_ctx);
            }
            Ok(Box::new(app))
        }),
    )
}

enum Message {
    Connected(Session),
    Failed(String),
    Session(Event),
}

enum State {
    Form,
    Connecting,
    Connected { session: Session, view: VncView },
}

struct ShellView {
    runtime: Runtime,
    state: State,
    address: String,
    password: String,
    status: Option<String>,
    show_sftp: bool,
    show_ssh: bool,
    tx: mpsc::Sender<Message>,
    rx: mpsc::Receiver<Message>,
}

impl ShellView {
    fn new(runtime: Runtime) -> Self {
        let (tx, rx) = mpsc::channel();
        Self {
            runtime,
            state: State::Form,
            address: String::new(),
            password: String::new(),
            status: None,
            show_sftp: false,
            show_ssh: false,
            tx,
            rx,
        }
    }

    fn start_connect(&mut self, ctx: &egui::Context) {
        let (host, port) = match parse_vnc_address(&self.address) {
            Ok(target) => target,
            Err(message) => {
                self.status = Some(message);
                return;
            }
        };
        let config = Config {
            password: (!self.password.is_empty()).then(|| self.password.clone()),
            shared: true,
            ..Config::default()
        };
        let tx = self.tx.clone();
        let ctx = ctx.clone();
        self.state = State::Connecting;
        self.status = None;
        self.runtime.spawn(async move {
            let outcome = async {
                let stream = tokio::time::timeout(CONNECT_TIMEOUT, TcpStream::connect((host.as_str(), port)))
                    .await
                    .map_err(|_| format!("tempo esgotado ao conectar em {host}:{port}"))?
                    .map_err(|error| format!("{host}:{port}: {error}"))?;
                stream.set_nodelay(true).map_err(|error| error.to_string())?;
                let events_tx = tx.clone();
                let repaint = ctx.clone();
                shellview_rfb::connect(stream, config, move |event| {
                    let _ = events_tx.send(Message::Session(event));
                    repaint.request_repaint();
                })
                .await
                .map_err(|error| error.to_string())
            }
            .await;
            let _ = tx.send(match outcome {
                Ok(session) => Message::Connected(session),
                Err(message) => Message::Failed(message),
            });
            ctx.request_repaint();
        });
    }

    fn handle_messages(&mut self, ctx: &egui::Context) {
        while let Ok(message) = self.rx.try_recv() {
            match message {
                Message::Connected(session) => {
                    ctx.send_viewport_cmd(egui::ViewportCommand::Title(format!(
                        "{} - ShellView",
                        session.name
                    )));
                    self.state = State::Connected { session, view: VncView::new() };
                }
                Message::Failed(reason) => {
                    self.state = State::Form;
                    self.status = Some(reason);
                }
                Message::Session(Event::CutText(text)) => ctx.copy_text(text),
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
                Message::Session(
                    Event::FramebufferUpdated
                    | Event::Bell
                    | Event::CursorChanged
                    | Event::Reconnecting { .. }
                    | Event::Reconnected,
                ) => {}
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
                egui::Grid::new("connect-form").num_columns(2).spacing([8.0, 8.0]).show(ui, |ui| {
                    ui.label("Endereço VNC");
                    let address = ui.add(
                        egui::TextEdit::singleline(&mut self.address).hint_text("host, host:1 ou host::5900"),
                    );
                    ui.end_row();
                    ui.label("Senha");
                    let password = ui.add(egui::TextEdit::singleline(&mut self.password).password(true));
                    ui.end_row();
                    let submitted = (address.lost_focus() || password.lost_focus())
                        && ui.input(|input| input.key_pressed(egui::Key::Enter));
                    if submitted && !connecting {
                        self.start_connect(ui.ctx());
                    }
                });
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
}

impl eframe::App for ShellView {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        self.handle_messages(&ctx);

        let State::Connected { session, view } = &mut self.state else {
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
                ui.label(format!("{}  ·  F8 libera o teclado", session.name));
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
                ui.label("Fases 2 e 3 do roadmap.");
            },
        );
        egui::CentralPanel::default().frame(egui::Frame::NONE).show(ui, |ui| view.show(ui, session));

        if disconnect {
            // Dropping the session closes the input channel, which ends the
            // writer task and with it the TCP connection.
            self.state = State::Form;
            ctx.send_viewport_cmd(egui::ViewportCommand::Title("ShellView".into()));
        }
    }
}
