//! Ajustes: tema, idioma, atajos y dónde se guarda la configuración.

use super::theme::{palette, strong};
use super::widgets::{detail, row, segmented, switch, warning};
use crate::config::{Config, Hotkey, HotkeyError, Key, Language, OnClose, Store, Theme};
use crate::controller::Controller;
use crate::i18n::Texts;
use crate::input::hotkeys::Action;

const GAP: f32 = 14.0;

#[derive(Default)]
pub struct SettingsPanel {
    /// Atajo que se está eligiendo. Mientras tanto, los atajos globales no actúan.
    capturing: Option<Action>,
    error: Option<&'static str>,
    move_failed: bool,
}

impl SettingsPanel {
    pub fn show(
        &mut self,
        ui: &mut egui::Ui,
        t: &Texts,
        controller: &Controller,
        config: &mut Config,
        store: &mut Store,
    ) {
        self.capture(ui.ctx(), t, controller, config);

        row(ui, t.theme, |ui| {
            let options = [
                (Theme::System, t.system),
                (Theme::Light, t.light),
                (Theme::Dark, t.dark),
            ];
            segmented(ui, "tema", &mut config.theme, &options);
        });
        ui.add_space(GAP);
        row(ui, t.language, |ui| {
            let options = [
                (Language::System, t.system),
                (Language::Es, "Español"),
                (Language::En, "English"),
            ];
            segmented(ui, "idioma", &mut config.language, &options);
        });
        ui.add_space(GAP);
        row(ui, t.hotkeys, |ui| self.hotkeys(ui, t, controller, config));
        ui.add_space(GAP);
        row(ui, t.on_close, |ui| {
            let options = [
                (OnClose::Exit, t.close_exits),
                (OnClose::Tray, t.close_to_tray),
            ];
            segmented(ui, "cerrar", &mut config.on_close, &options);
        });
        ui.add_space(GAP);
        row(ui, t.config_file, |ui| {
            let mut portable = store.portable();
            detail(ui, |ui| {
                ui.label(t.portable);
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if switch(ui, &mut portable, t.portable) {
                        self.move_failed = store.set_portable(portable, config).is_err();
                    }
                });
            });
            if self.move_failed {
                warning(ui, t.not_saved);
            }
            let version = concat!("AClicker ", env!("CARGO_PKG_VERSION"), ", GPL-3.0");
            let muted = palette(ui).muted;
            for text in [store.path().display().to_string(), version.to_owned()] {
                let text = egui::RichText::new(text).small().color(muted);
                ui.add(egui::Label::new(text).truncate());
            }
        });
    }

    fn hotkeys(&mut self, ui: &mut egui::Ui, t: &Texts, controller: &Controller, config: &Config) {
        let (keys, works) = (config.hotkeys, controller.registered());
        for (action, name, hotkey, works) in [
            (Action::Start, t.start, keys.start, works.start),
            (Action::Stop, t.stop, keys.stop, works.stop),
        ] {
            let capturing = self.capturing == Some(action);
            detail(ui, |ui| {
                ui.label(if capturing { t.press_key } else { name });
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if capturing {
                        if ui.button(t.cancel).clicked() {
                            self.end_capture(controller);
                        }
                    } else {
                        if ui.button(t.change).clicked() {
                            self.capturing = Some(action);
                            self.error = None;
                            controller.capture_hotkeys(true);
                        }
                        ui.label(egui::RichText::new(hotkey.to_string()).font(strong(14.0)));
                    }
                });
            });
            if !works && self.capturing.is_none() {
                warning(ui, t.hotkey_in_use);
            }
        }
        if let Some(error) = self.error {
            warning(ui, error);
        }
    }

    /// Al salir de Ajustes no puede quedar un atajo a medio elegir.
    pub fn leave(&mut self, controller: &Controller) {
        if self.capturing.is_some() {
            self.end_capture(controller);
        }
        self.error = None;
        self.move_failed = false;
    }

    fn end_capture(&mut self, controller: &Controller) {
        self.capturing = None;
        self.error = None;
        controller.capture_hotkeys(false);
    }

    fn capture(
        &mut self,
        ctx: &egui::Context,
        t: &Texts,
        controller: &Controller,
        config: &mut Config,
    ) {
        let Some(action) = self.capturing else { return };
        // Al cambiar de ventana se cancela, para no dejar los atajos sin efecto.
        if !ctx.input(|i| i.focused) {
            self.end_capture(controller);
            return;
        }
        let pressed = ctx.input(|i| {
            i.events.iter().find_map(|event| match event {
                egui::Event::Key {
                    key,
                    pressed: true,
                    repeat: false,
                    modifiers,
                    ..
                } => Some((*key, *modifiers)),
                _ => None,
            })
        });
        let Some((key, modifiers)) = pressed else {
            return;
        };
        if key == egui::Key::Escape {
            self.end_capture(controller);
            return;
        }
        match to_hotkey(key, modifiers) {
            Err(error) => self.error = Some(t.hotkey_error(error)),
            Ok(hotkey) => {
                let mut hotkeys = config.hotkeys;
                match action {
                    Action::Start => hotkeys.start = hotkey,
                    Action::Stop => hotkeys.stop = hotkey,
                }
                if hotkeys.start == hotkeys.stop {
                    self.error = Some(t.same_hotkey);
                    return;
                }
                config.hotkeys = hotkeys;
                controller.set_config(*config);
                self.end_capture(controller);
            }
        }
    }
}

fn to_hotkey(key: egui::Key, modifiers: egui::Modifiers) -> Result<Hotkey, HotkeyError> {
    // egui llama a las teclas «F6», «A» o «0».
    let name = key.name();
    let mut chars = name.chars();
    let key = match (chars.next(), chars.as_str()) {
        (Some(c), "") => Key::Char(c),
        (Some('F'), n) => Key::F(n.parse().map_err(|_| HotkeyError::Unknown)?),
        _ => return Err(HotkeyError::Unknown),
    };
    Hotkey::new(modifiers.ctrl, modifiers.alt, modifiers.shift, key)
}
