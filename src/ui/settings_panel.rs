//! Ajustes: tema, idioma, atajos y dónde se guarda la configuración.

use super::widgets::{choices, row, warning};
use crate::config::{Config, Hotkey, HotkeyError, Key, Language, Store, Theme};
use crate::controller::Controller;
use crate::i18n::Texts;
use crate::input::hotkeys::Action;

#[derive(Default)]
pub struct SettingsPanel {
    /// Atajo que se está eligiendo. Mientras tanto, los atajos globales no actúan.
    capturing: Option<Action>,
    error: Option<&'static str>,
    move_failed: bool,
}

impl SettingsPanel {
    /// Devuelve verdadero si se ha pulsado Volver.
    pub fn show(
        &mut self,
        ui: &mut egui::Ui,
        t: &Texts,
        controller: &Controller,
        config: &mut Config,
        store: &mut Store,
    ) -> bool {
        self.capture(ui.ctx(), t, controller, config);

        let mut back = false;
        ui.horizontal(|ui| {
            ui.heading(t.settings);
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                back = ui.button(t.back).clicked();
            });
        });
        ui.separator();

        row(ui, t.theme, |ui| {
            choices(
                ui,
                &mut config.theme,
                &[
                    (Theme::System, t.system),
                    (Theme::Light, t.light),
                    (Theme::Dark, t.dark),
                ],
            );
        });
        row(ui, t.language, |ui| {
            choices(
                ui,
                &mut config.language,
                &[
                    (Language::System, t.system),
                    (Language::Es, "Español"),
                    (Language::En, "English"),
                ],
            );
        });
        ui.separator();

        ui.label(egui::RichText::new(t.hotkeys).strong());
        let registered = controller.registered();
        egui::Grid::new("atajos")
            .num_columns(3)
            .spacing([16.0, 8.0])
            .show(ui, |ui| {
                for (action, name, hotkey, works) in [
                    (
                        Action::Toggle,
                        t.toggle_hotkey,
                        config.hotkeys.toggle,
                        registered.toggle,
                    ),
                    (
                        Action::Emergency,
                        t.emergency_hotkey,
                        config.hotkeys.emergency,
                        registered.emergency,
                    ),
                ] {
                    ui.label(name);
                    if self.capturing == Some(action) {
                        ui.label(t.press_key);
                        if ui.button(t.cancel).clicked() {
                            self.end_capture(controller);
                        }
                    } else {
                        ui.label(egui::RichText::new(hotkey.to_string()).strong());
                        if ui.button(t.change).clicked() {
                            self.capturing = Some(action);
                            self.error = None;
                            controller.capture_hotkeys(true);
                        }
                    }
                    ui.end_row();
                    if !works && self.capturing.is_none() {
                        ui.label("");
                        warning(ui, t.hotkey_in_use);
                        ui.end_row();
                    }
                }
            });
        if let Some(error) = self.error {
            warning(ui, error);
        }
        ui.separator();

        ui.label(egui::RichText::new(t.config_file).strong());
        let mut portable = store.portable();
        if ui.checkbox(&mut portable, t.portable).changed() {
            self.move_failed = store.set_portable(portable, config).is_err();
        }
        if self.move_failed {
            warning(ui, t.not_saved);
        }
        ui.label(egui::RichText::new(store.path().display().to_string()).small());
        ui.add_space(4.0);
        ui.label(
            egui::RichText::new(concat!(
                "AClicker ",
                env!("CARGO_PKG_VERSION"),
                " · GPL-3.0"
            ))
            .small(),
        );

        if back && self.capturing.is_some() {
            self.end_capture(controller);
        }
        back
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
                    Action::Toggle => hotkeys.toggle = hotkey,
                    Action::Emergency => hotkeys.emergency = hotkey,
                }
                if hotkeys.toggle == hotkeys.emergency {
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
