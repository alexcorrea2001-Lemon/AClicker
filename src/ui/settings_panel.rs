//! Ajustes: tema, idioma, atajos y dónde se guarda la configuración.

use super::theme::{palette, strong};
use super::widgets::{card, keycap, segmented, setting, spread, switch, warning};
use crate::config::{Config, Hotkey, HotkeyError, Key, Language, OnClose, Store, Theme};
use crate::controller::Controller;
use crate::i18n::Texts;
use crate::input::hotkeys::Action;
use crate::system;
use crate::updater::{Status, Updater, Version};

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
        updater: &Updater,
    ) {
        self.capture(ui.ctx(), t, controller, config);

        card(ui, |ui| {
            setting(ui, t.theme, |ui| {
                let options = [
                    (Theme::System, t.system),
                    (Theme::Light, t.light),
                    (Theme::Dark, t.dark),
                ];
                segmented(ui, "tema", &mut config.theme, &options);
            });
            setting(ui, t.language, |ui| {
                let options = [
                    (Language::System, t.system),
                    (Language::Es, "Español"),
                    (Language::En, "English"),
                ];
                segmented(ui, "idioma", &mut config.language, &options);
            });
        });
        card(ui, |ui| self.hotkeys(ui, t, controller, config));
        card(ui, |ui| {
            setting(ui, t.on_close, |ui| {
                let options = [
                    (OnClose::Exit, t.close_exits),
                    (OnClose::Tray, t.close_to_tray),
                ];
                segmented(ui, "cerrar", &mut config.on_close, &options);
            });
        });
        card(ui, |ui| self.storage(ui, t, config, store));
        card(ui, |ui| updates(ui, t, config, updater));
    }

    fn storage(&mut self, ui: &mut egui::Ui, t: &Texts, config: &Config, store: &mut Store) {
        let mut portable = store.portable();
        ui.spacing_mut().item_spacing.y = 0.0;
        spread(ui, title(t.portable), |ui| {
            if switch(ui, &mut portable, t.portable) {
                self.move_failed = store.set_portable(portable, config).is_err();
            }
        });
        if self.move_failed {
            return warning(ui, t.not_saved);
        }
        let place = if store.portable() {
            t.saved_beside
        } else {
            t.saved_in_user
        };
        let place = egui::RichText::new(place)
            .size(13.0)
            .color(palette(ui).muted);
        // La ruta completa no cabe: se ve al pasar el ratón.
        ui.label(place)
            .on_hover_text(store.path().display().to_string());
    }

    fn hotkeys(&mut self, ui: &mut egui::Ui, t: &Texts, controller: &Controller, config: &Config) {
        let (keys, works) = (config.hotkeys, controller.registered());
        for (action, name, hotkey, works) in [
            (Action::Start, t.start, keys.start, works.start),
            (Action::Stop, t.stop, keys.stop, works.stop),
        ] {
            let capturing = self.capturing == Some(action);
            let text = if capturing { t.press_key } else { name };
            spread(ui, title(text), |ui| {
                if capturing {
                    if ui.button(t.cancel).clicked() {
                        self.end_capture(controller);
                    }
                    return;
                }
                if ui.button(t.change).clicked() {
                    self.capturing = Some(action);
                    self.error = None;
                    controller.capture_hotkeys(true);
                }
                let p = palette(ui);
                let key = hotkey.to_string();
                let hidden = ui.painter().with_clip_rect(egui::Rect::NOTHING);
                let size = keycap(&hidden, egui::Pos2::ZERO, &key, p.text, p.text).size();
                let (rect, _) = ui.allocate_exact_size(size, egui::Sense::hover());
                keycap(ui.painter(), rect.left_center(), &key, p.text, p.border);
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

fn title(text: &str) -> egui::RichText {
    egui::RichText::new(text).font(strong(14.0))
}

fn updates(ui: &mut egui::Ui, t: &Texts, config: &mut Config, updater: &Updater) {
    let (status, installed) = (updater.status(), Version::installed());
    let text = match status {
        Status::Unknown | Status::Checking => format!("{} {installed}", t.version),
        Status::UpToDate => format!("{} {installed}, {}", t.version, t.up_to_date),
        Status::Available(found) => format!("{} {found}", t.update_available),
        Status::Failed => t.check_failed.to_owned(),
    };
    spread(ui, title(&text), |ui| match status {
        Status::Available(found) => {
            if ui.button(t.see_update).clicked() {
                system::open_page(&found.page());
            }
        }
        Status::Checking => {
            ui.add_enabled(false, egui::Button::new(t.checking));
        }
        _ => {
            if ui.button(t.check_now).clicked() {
                let ctx = ui.ctx().clone();
                updater.check(move || ctx.request_repaint());
            }
        }
    });
    spread(ui, t.check_at_start, |ui| {
        switch(ui, &mut config.check_updates, t.check_at_start);
    });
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
