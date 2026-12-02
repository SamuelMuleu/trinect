//! Why a session lacks a service, and the way to get it: the answer to a
//! click on a struck out SFTP, VNC or SSH of the session header.

use eframe::egui;

use crate::catalog::Services;
use crate::components;
use crate::i18n::t;
use crate::icons::Icon;
use crate::style;
use crate::tabs::TabId;
use crate::theme;

/// The columns in the order of the session header.
const TITLES: [&str; 3] = ["SFTP", "VNC", "SSH"];
const VNC: usize = 1;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Why {
    /// The connection has the screen and it did not open, with the cause.
    Failed(String),
    /// The session was opened with only some services of the connection.
    Partial,
    /// The connection has an SSH login and this service of it is off.
    Unchecked,
    /// The connection has no SSH login, which SFTP and the terminal use.
    NoLogin,
    NoVnc,
}

impl Why {
    /// `session` is what the session has, `connection` what the catalog
    /// connection has; a quick connection has only the session.
    pub fn of(
        column: usize,
        session: Services,
        connection: Option<Services>,
        vnc_failed: Option<&str>,
    ) -> Why {
        let has = |services: Services| [services.sftp, services.vnc, services.ssh][column];
        match (column, vnc_failed) {
            (VNC, Some(reason)) => Why::Failed(reason.to_string()),
            _ if connection.is_some_and(has) => Why::Partial,
            (VNC, _) => Why::NoVnc,
            _ if session.uses_ssh_login() => Why::Unchecked,
            _ => Why::NoLogin,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Asked {
    Nothing,
    Close,
    /// Open the session again in its tab.
    Reconnect,
    Edit,
    /// Add the service: the editor for a catalog connection, the quick
    /// connection dialog otherwise.
    Add,
}

pub struct ServiceHelp {
    pub tab: TabId,
    /// 0 to 2: SFTP, VNC, SSH.
    pub column: usize,
    why: Why,
    /// In the catalog, so it can be edited; a quick connection opens again.
    saved: bool,
}

impl ServiceHelp {
    pub fn new(tab: TabId, column: usize, why: Why, saved: bool) -> Self {
        Self { tab, column, why, saved }
    }

    pub fn show(&self, ctx: &egui::Context) -> Asked {
        let column = TITLES[self.column];
        let title = t!("service-help-title", column = column);
        let mut asked = Asked::Nothing;
        let modal = components::dialog(ctx, egui::Id::unique("service-help"), style::DIALOG_S, |ui| {
            if components::dialog_header(ui, Icon::Info, &title, None, true) {
                asked = Asked::Close;
            }
            components::dialog_body(ui, |ui| {
                let text = match &self.why {
                    Why::Failed(_) => t!("service-help-failed"),
                    Why::Partial => t!("service-help-partial"),
                    Why::Unchecked => t!("service-help-unchecked", column = column),
                    Why::NoLogin => t!("service-help-no-login"),
                    Why::NoVnc => t!("service-help-no-vnc"),
                };
                let color = theme::current(ui.ctx()).text.color32();
                ui.add(egui::Label::new(egui::RichText::new(text).color(color)).wrap());
                if let Why::Failed(reason) = &self.why {
                    components::fingerprint_box(ui, reason);
                    components::note(ui, &t!("service-help-failed-hint"));
                } else if !self.saved && self.why != Why::Partial {
                    components::note(ui, &t!("service-help-quick"));
                }
            });
            components::dialog_footer(
                ui,
                |_| {},
                |ui| {
                    if ui.add(components::button(t!("app-close"))).clicked() {
                        asked = Asked::Close;
                    }
                    let (second, first) = self.actions(column);
                    if let Some((label, action)) = second
                        && ui.add(components::button(label)).clicked()
                    {
                        asked = action;
                    }
                    if ui.add(components::primary(first.0)).clicked() {
                        asked = first.1;
                    }
                },
            );
        });
        if asked == Asked::Nothing && modal.should_close() {
            asked = Asked::Close;
        }
        asked
    }

    /// The secondary button, if any, and the primary one.
    fn actions(&self, column: &str) -> (Option<(String, Asked)>, (String, Asked)) {
        let reconnect = (t!("service-help-reconnect"), Asked::Reconnect);
        let add = match self.why {
            Why::NoLogin => t!("service-help-add-login"),
            _ => t!("service-help-add", column = column),
        };
        match self.why {
            Why::Failed(_) if self.saved => (Some((t!("failure-edit"), Asked::Edit)), reconnect),
            Why::Failed(_) | Why::Partial => (None, reconnect),
            Why::Unchecked | Why::NoLogin | Why::NoVnc => (None, (add, Asked::Add)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SHELL: Services = Services { sftp: true, vnc: false, ssh: true };
    const SCREEN: Services = Services { sftp: false, vnc: true, ssh: false };

    #[test]
    fn says_why_the_service_is_missing() {
        // A machine with VNC alone: SFTP and the terminal lack the login.
        assert_eq!(Why::of(0, SCREEN, Some(SCREEN), None), Why::NoLogin);
        assert_eq!(Why::of(2, SCREEN, None, None), Why::NoLogin);
        // A server without VNC in the connection, or whose VNC did not open.
        assert_eq!(Why::of(1, SHELL, Some(SHELL), None), Why::NoVnc);
        let failed = Why::of(1, SHELL, Some(Services::ALL), Some("connection refused"));
        assert_eq!(failed, Why::Failed("connection refused".into()));
        // "Open only the screen" of a connection that has it all.
        assert_eq!(Why::of(2, SCREEN, Some(Services::ALL), None), Why::Partial);
        // The login is there and SFTP is off.
        let terminal = Services { sftp: false, vnc: false, ssh: true };
        assert_eq!(Why::of(0, terminal, Some(terminal), None), Why::Unchecked);
    }

    #[test]
    fn offers_the_way_to_get_it() {
        let help = |why, saved| ServiceHelp::new(TabId::default(), 0, why, saved);
        let primary = |why, saved| help(why, saved).actions("SFTP").1.1;
        assert_eq!(primary(Why::NoLogin, true), Asked::Add);
        assert_eq!(primary(Why::NoVnc, false), Asked::Add);
        assert_eq!(primary(Why::Partial, true), Asked::Reconnect);
        assert_eq!(primary(Why::Failed("x".into()), true), Asked::Reconnect);
        assert!(help(Why::Failed("x".into()), true).actions("VNC").0.is_some());
        assert!(help(Why::Failed("x".into()), false).actions("VNC").0.is_none());
    }
}
