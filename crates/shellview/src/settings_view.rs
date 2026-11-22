//! Preferences screen. Changes apply at once and are saved by the app; the
//! VNC and SSH options take effect on the next connection.

use std::path::PathBuf;

use eframe::egui;
use shellview_ssh::known_hosts;

use crate::prefs::{Language, Preferences, RELEASE_KEYS, Theme};

#[derive(Default)]
pub struct SettingsView {
    known_hosts_text: String,
    keys_dir_text: String,
    host_keys: Option<Result<Vec<known_hosts::Entry>, String>>,
    error: Option<String>,
}

impl SettingsView {
    pub fn new(prefs: &Preferences) -> Self {
        let text =
            |path: &Option<PathBuf>| path.as_ref().map(|path| path.display().to_string()).unwrap_or_default();
        Self {
            known_hosts_text: text(&prefs.known_hosts),
            keys_dir_text: text(&prefs.ssh_keys_dir),
            host_keys: None,
            error: None,
        }
    }

    /// Returns `true` when the user goes back to the catalog.
    pub fn show(&mut self, ui: &mut egui::Ui, prefs: &mut Preferences) -> bool {
        let mut back = false;
        egui::Panel::top("settings-toolbar").show(ui, |ui| {
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                if ui.button("← Voltar").clicked() || ui.input(|input| input.key_pressed(egui::Key::Escape))
                {
                    back = true;
                }
                ui.heading("Configurações");
            });
            ui.add_space(6.0);
        });
        egui::CentralPanel::default().show(ui, |ui| {
            egui::ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
                ui.set_max_width(760.0);
                self.general_ui(ui, prefs);
                self.vnc_ui(ui, prefs);
                self.ssh_ui(ui, prefs);
                self.host_keys_ui(ui, prefs);
            });
        });
        back
    }

    fn general_ui(&mut self, ui: &mut egui::Ui, prefs: &mut Preferences) {
        section(ui, "Geral");
        egui::Grid::new("general").num_columns(2).spacing([16.0, 10.0]).show(ui, |ui| {
            ui.label("Idioma");
            ui.horizontal(|ui| {
                egui::ComboBox::from_id_salt("language").selected_text(prefs.language.label()).show_ui(
                    ui,
                    |ui| {
                        for language in Language::ALL {
                            ui.selectable_value(&mut prefs.language, language, language.label());
                        }
                    },
                );
                ui.weak("a tradução da interface chega numa próxima versão");
            });
            ui.end_row();
            ui.label("Tema");
            ui.horizontal(|ui| {
                for theme in Theme::ALL {
                    if ui.radio_value(&mut prefs.theme, theme, theme.label()).changed() {
                        ui.ctx().set_theme(theme.preference());
                    }
                }
            });
            ui.end_row();
            ui.label("Tecla que solta o teclado");
            let current = prefs.release_key();
            egui::ComboBox::from_id_salt("release-key").selected_text(current.name()).show_ui(ui, |ui| {
                for key in RELEASE_KEYS {
                    if ui.selectable_label(key == current, key.name()).clicked() {
                        prefs.release_key = key.name().to_string();
                    }
                }
            });
            ui.end_row();
        });
    }

    fn vnc_ui(&mut self, ui: &mut egui::Ui, prefs: &mut Preferences) {
        section(ui, "VNC");
        egui::Grid::new("vnc").num_columns(2).spacing([16.0, 10.0]).show(ui, |ui| {
            ui.label("Qualidade JPEG");
            level_ui(ui, &mut prefs.jpeg_quality, "sem perdas", 6, "0 menor, 9 melhor");
            ui.end_row();
            ui.label("Compressão");
            level_ui(ui, &mut prefs.compress_level, "a do servidor", 6, "0 rápida, 9 menor");
            ui.end_row();
            ui.label("Reconexão automática");
            ui.checkbox(&mut prefs.auto_reconnect, "reconectar quando a rede cair");
            ui.end_row();
        });
    }

    fn ssh_ui(&mut self, ui: &mut egui::Ui, prefs: &mut Preferences) {
        section(ui, "SSH");
        let default_known_hosts = known_hosts::default_path().map(|path| path.display().to_string());
        let default_keys = std::env::home_dir().map(|home| home.join(".ssh").display().to_string());
        egui::Grid::new("ssh").num_columns(2).spacing([16.0, 10.0]).show(ui, |ui| {
            ui.label("Arquivo known_hosts");
            let field = ui.add(
                egui::TextEdit::singleline(&mut self.known_hosts_text)
                    .hint_text(default_known_hosts.unwrap_or_default())
                    .desired_width(420.0),
            );
            if field.changed() {
                prefs.known_hosts = path_or_none(&self.known_hosts_text);
                self.host_keys = None;
            }
            ui.end_row();
            ui.label("Pasta das chaves");
            let field = ui.add(
                egui::TextEdit::singleline(&mut self.keys_dir_text)
                    .hint_text(default_keys.unwrap_or_default())
                    .desired_width(420.0),
            );
            if field.changed() {
                prefs.ssh_keys_dir = path_or_none(&self.keys_dir_text);
            }
            ui.end_row();
        });
        ui.weak("Chaves com caminho relativo nas conexões são procuradas na pasta das chaves.");
    }

    fn host_keys_ui(&mut self, ui: &mut egui::Ui, prefs: &Preferences) {
        section(ui, "Chaves de host salvas");
        let Some(path) = prefs.known_hosts_path() else {
            ui.weak("Sem pasta de configuração: defina HOME ou APPDATA.");
            return;
        };
        let entries = self.host_keys.get_or_insert_with(|| {
            known_hosts::list(&path).map_err(|error| format!("{}: {error}", path.display()))
        });
        let entries = match entries {
            Ok(entries) => entries.clone(),
            Err(error) => {
                ui.colored_label(ui.visuals().error_fg_color, error.as_str());
                return;
            }
        };
        if entries.is_empty() {
            ui.weak("Nenhuma chave salva ainda. A primeira conexão SSH a cada host pergunta e grava aqui.");
            return;
        }
        let mut remove = None;
        egui::Grid::new("host-keys").num_columns(4).striped(true).spacing([16.0, 6.0]).show(ui, |ui| {
            ui.strong("Host");
            ui.strong("Algoritmo");
            ui.strong("Impressão digital");
            ui.label("");
            ui.end_row();
            for entry in &entries {
                ui.monospace(&entry.hosts);
                ui.label(&entry.algorithm);
                ui.monospace(&entry.fingerprint);
                if ui.small_button("Remover").on_hover_text("A próxima conexão volta a perguntar").clicked()
                {
                    remove = Some(entry.clone());
                }
                ui.end_row();
            }
        });
        if let Some(entry) = remove {
            self.error = known_hosts::remove(&path, &entry).err().map(|error| error.to_string());
            self.host_keys = None;
        }
        if let Some(error) = &self.error {
            ui.colored_label(ui.visuals().error_fg_color, error);
        }
    }
}

fn section(ui: &mut egui::Ui, title: &str) {
    ui.add_space(14.0);
    ui.label(egui::RichText::new(title).strong().size(16.0));
    ui.separator();
}

/// A 0..=9 level that may be left unset.
fn level_ui(ui: &mut egui::Ui, level: &mut Option<u8>, unset: &str, initial: u8, hint: &str) {
    ui.horizontal(|ui| {
        let mut set = level.is_some();
        if ui.checkbox(&mut set, "").changed() {
            *level = set.then_some(initial);
        }
        match level {
            Some(value) => {
                ui.add(egui::Slider::new(value, 0..=9));
                ui.weak(hint);
            }
            None => {
                ui.weak(unset);
            }
        }
    });
}

fn path_or_none(text: &str) -> Option<PathBuf> {
    let text = text.trim();
    (!text.is_empty()).then(|| PathBuf::from(text))
}
