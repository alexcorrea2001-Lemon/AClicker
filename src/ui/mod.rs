//! Ventana de AClicker.
//!
//! Es el único módulo que conoce la biblioteca de dibujo. Para cambiarla basta con adaptar [`run`].

mod main_window;
mod settings_panel;
mod widgets;

use std::sync::Arc;
use std::time::{Duration, Instant};

use egui_software_backend::{SoftwareBackend, SoftwareBackendAppConfiguration};

use crate::config::{Config, Loaded, Store, Theme};
use crate::controller::Controller;
use crate::i18n::{self, Texts};
use crate::system;

const SIZE: egui::Vec2 = egui::vec2(440.0, 452.0);
const MIN_SIZE: egui::Vec2 = egui::vec2(380.0, 300.0);
/// Se guarda cuando pasa este tiempo sin cambios, no a cada tecla.
const SAVE_DELAY: Duration = Duration::from_secs(1);
/// Con los clics en marcha, los contadores se actualizan cinco veces por segundo.
const REFRESH: Duration = Duration::from_millis(200);

/// Abre la ventana y vuelve al cerrarla.
pub fn run(loaded: Loaded) -> Result<(), String> {
    let icon = egui::IconData {
        rgba: include_bytes!("../../assets/icon/window-48.rgba").to_vec(),
        width: 48,
        height: 48,
    };
    let viewport = egui::ViewportBuilder::default()
        .with_title(system::TITLE)
        .with_inner_size(SIZE)
        .with_min_inner_size(MIN_SIZE)
        .with_maximize_button(false)
        .with_icon(icon);
    let mut settings = SoftwareBackendAppConfiguration::new();
    settings.viewport_builder = viewport;

    egui_software_backend::run_app_with_software_backend(settings, move |ctx| {
        App::new(&ctx, loaded.config, loaded.store.clone(), loaded.damaged)
    })
    .map_err(|e| e.to_string())
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum View {
    Main,
    Settings,
}

struct App {
    controller: Arc<Controller>,
    store: Store,
    config: Config,
    unsaved_since: Option<Instant>,
    save_failed: bool,
    damaged: bool,
    system_is_spanish: bool,
    applied_theme: Option<Theme>,
    view: View,
    main: main_window::MainWindow,
    settings: settings_panel::SettingsPanel,
}

impl App {
    fn new(ctx: &egui::Context, config: Config, store: Store, damaged: bool) -> Self {
        widgets::style(ctx);
        let repaint = ctx.clone();
        Self {
            controller: Controller::new(config, move || repaint.request_repaint()),
            store,
            config,
            unsaved_since: None,
            save_failed: false,
            damaged,
            system_is_spanish: system::system_is_spanish(),
            applied_theme: None,
            view: View::Main,
            main: Default::default(),
            settings: Default::default(),
        }
    }

    fn texts(&self) -> &'static Texts {
        i18n::texts(self.config.language, self.system_is_spanish)
    }

    fn apply_theme(&mut self, ctx: &egui::Context) {
        if self.applied_theme == Some(self.config.theme) {
            return;
        }
        self.applied_theme = Some(self.config.theme);
        let (theme, title_bar) = match self.config.theme {
            Theme::System => (
                egui::ThemePreference::System,
                egui::SystemTheme::SystemDefault,
            ),
            Theme::Light => (egui::ThemePreference::Light, egui::SystemTheme::Light),
            Theme::Dark => (egui::ThemePreference::Dark, egui::SystemTheme::Dark),
        };
        ctx.set_theme(theme);
        ctx.send_viewport_cmd(egui::ViewportCommand::SetTheme(title_bar));
    }

    fn save(&mut self) {
        self.unsaved_since = None;
        self.save_failed = self.store.save(&self.config).is_err();
    }

    fn notices(&mut self, ui: &mut egui::Ui, t: &Texts) {
        for (show, text) in [
            (&mut self.damaged, t.damaged),
            (&mut self.save_failed, t.not_saved),
        ] {
            if *show {
                widgets::warning(ui, text);
                if ui.button(t.accept).clicked() {
                    *show = false;
                }
                ui.separator();
            }
        }
    }
}

impl egui_software_backend::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _: &mut SoftwareBackend) {
        let ctx = ui.ctx().clone();
        self.apply_theme(&ctx);
        let t = self.texts();
        let before = self.config;

        egui::Frame::central_panel(ui.style())
            .inner_margin(egui::Margin::symmetric(16, 12))
            .show(ui, |ui| {
                egui::ScrollArea::vertical()
                    .auto_shrink(false)
                    .show(ui, |ui| {
                        self.notices(ui, t);
                        match self.view {
                            View::Main => {
                                if self.main.show(ui, t, &self.controller, &mut self.config) {
                                    self.view = View::Settings;
                                }
                            }
                            View::Settings => {
                                if self.settings.show(
                                    ui,
                                    t,
                                    &self.controller,
                                    &mut self.config,
                                    &mut self.store,
                                ) {
                                    self.view = View::Main;
                                }
                            }
                        }
                    });
            });

        if self.config != before {
            self.controller.set_config(self.config);
            self.unsaved_since = Some(Instant::now());
        }
        if let Some(since) = self.unsaved_since {
            match SAVE_DELAY.checked_sub(since.elapsed()) {
                Some(left) if !left.is_zero() => ctx.request_repaint_after(left),
                _ => self.save(),
            }
        }
        if self.controller.stats().running {
            ctx.request_repaint_after(REFRESH);
        }
    }

    fn on_exit(&mut self, _: &egui::Context) {
        self.controller.stop();
        if self.unsaved_since.is_some() {
            self.save();
        }
    }
}
