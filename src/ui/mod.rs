//! Ventana de AClicker.
//!
//! Es el único módulo que conoce la biblioteca de dibujo. Para cambiarla basta con adaptar [`run`].

mod click_form;
mod dial;
mod run_panel;
mod settings_panel;
mod theme;
mod widgets;

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicIsize, Ordering::SeqCst};
use std::time::{Duration, Instant};

use self::run_panel::Scene;
use self::widgets::Glyph;
use egui_software_backend::{SoftwareBackend, SoftwareBackendAppConfiguration};

use crate::clicker::engine::End;
use crate::config::{Config, Hotkey, Loaded, OnClose, Store, Theme};
use crate::controller::Controller;
use crate::i18n::{self, Texts};
use crate::system;
use crate::system::tray::{self, Command, Menu, Tray};
use crate::updater::{Status, Updater};

const SIZE: egui::Vec2 = egui::vec2(708.0, 492.0);
const MARGIN: f32 = 20.0;
const GAP: f32 = 8.0;
/// Alto de los avisos, al pie de la pestaña principal.
const FOOTER: f32 = 46.0;
/// Tiempo entre fotogramas mientras algo se mueve.
const FRAME: Duration = Duration::from_micros(16_600);
/// Se guarda cuando pasa este tiempo sin cambios, no a cada tecla.
const SAVE_DELAY: Duration = Duration::from_secs(1);
/// Sin animaciones, los contadores se actualizan cinco veces por segundo.
const REFRESH: Duration = Duration::from_millis(200);

/// Abre la ventana y vuelve al cerrarla.
pub fn run(loaded: Loaded) -> Result<(), String> {
    let icon = egui::IconData {
        rgba: include_bytes!("../../assets/icon/window-48.rgba").to_vec(),
        width: 48,
        height: 48,
    };
    let mut viewport = egui::ViewportBuilder::default()
        .with_title(system::TITLE)
        .with_inner_size(SIZE)
        .with_resizable(false)
        .with_maximize_button(false)
        .with_icon(icon);
    if loaded.config.pocket {
        viewport = viewport
            .with_inner_size(run_panel::POCKET)
            .with_decorations(false)
            .with_always_on_top();
    }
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
    run: run_panel::RunPanel,
    form: click_form::ClickForm,
    settings: settings_panel::SettingsPanel,
    updater: Updater,
    /// Dónde poner la ventana cuando ya tenga su tamaño nuevo.
    move_to: Option<(i32, i32)>,
    /// Dónde estaba la ventana completa antes del modo bolsillo.
    full_at: Option<(i32, i32)>,
    /// Si la ventana tiene ahora las esquinas del modo bolsillo.
    rounded: bool,
    tray: Option<Tray>,
    /// Icono al que avisar de los cambios de estado; 0 si no lo hay.
    tray_id: Arc<AtomicIsize>,
    /// Se ha elegido Salir en la bandeja.
    quitting: Arc<AtomicBool>,
}

impl App {
    fn new(ctx: &egui::Context, config: Config, store: Store, damaged: bool) -> Self {
        theme::apply(ctx);
        let repaint = ctx.clone();
        let tray_id = Arc::new(AtomicIsize::new(0));
        let icon = tray_id.clone();
        let updater = Updater::default();
        if config.check_updates {
            let repaint = ctx.clone();
            updater.check(move || repaint.request_repaint());
        }
        Self {
            controller: Controller::new(config, move || {
                repaint.request_repaint();
                tray::refresh(&icon);
            }),
            store,
            config,
            unsaved_since: None,
            save_failed: false,
            damaged,
            system_is_spanish: system::system_is_spanish(),
            applied_theme: None,
            view: View::Main,
            run: run_panel::RunPanel::new(system::animations_enabled()),
            form: Default::default(),
            settings: Default::default(),
            updater,
            move_to: config.pocket_at.filter(|_| config.pocket),
            full_at: None,
            rounded: false,
            tray: None,
            tray_id,
            quitting: Arc::default(),
        }
    }

    /// Pone o quita el icono de la bandeja según los ajustes.
    fn apply_tray(&mut self) {
        let wanted = self.config.on_close == OnClose::Tray;
        if wanted == self.tray.is_some() {
            return;
        }
        self.tray_id.store(0, SeqCst);
        if !wanted {
            self.tray = None;
            return;
        }
        let (state, actions) = (self.controller.clone(), self.controller.clone());
        let (spanish, quitting) = (self.system_is_spanish, self.quitting.clone());
        let tray = Tray::new(
            move || tray_menu(&state, spanish),
            move |command| match command {
                Command::Open => system::show_window(),
                Command::Start => {
                    // Si algo lo impide, la ventana explica qué es.
                    if actions.start().is_err() {
                        system::show_window();
                    }
                }
                Command::Stop => actions.stop(),
                Command::Quit => {
                    actions.stop();
                    quitting.store(true, SeqCst);
                    system::close_window();
                }
            },
        );
        self.tray_id.store(tray.id(), SeqCst);
        self.tray = Some(tray);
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

    /// Cambia entre la ventana completa y la pequeña. El botón se queda en el mismo punto de la pantalla,
    /// salvo que se recuerde otro sitio.
    fn set_pocket(&mut self, ctx: &egui::Context, on: bool) {
        self.settings.leave(&self.controller);
        let shift = (run_panel::CENTER - run_panel::POCKET_CENTER) * ctx.pixels_per_point();
        let beside = |sign: f32| {
            let (x, y) = system::content_corner()?;
            Some((x + (shift.x * sign) as i32, y + (shift.y * sign) as i32))
        };
        self.move_to = if on {
            self.full_at = system::window_corner();
            self.config.pocket_at.or_else(|| beside(1.0))
        } else {
            self.full_at.or_else(|| beside(-1.0))
        };
        self.config.pocket = on;
        let (size, level) = if on {
            (run_panel::POCKET, egui::WindowLevel::AlwaysOnTop)
        } else {
            (SIZE, egui::WindowLevel::Normal)
        };
        ctx.send_viewport_cmd(egui::ViewportCommand::Decorations(!on));
        ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(size));
        ctx.send_viewport_cmd(egui::ViewportCommand::WindowLevel(level));
        ctx.request_repaint();
    }

    fn pocket(&mut self, ui: &mut egui::Ui, t: &Texts) {
        let window = ui.max_rect();
        // Se arrastra desde cualquier punto; un clic sin mover sigue siendo para el botón.
        let handle = ui.interact(window, ui.id().with("mover"), egui::Sense::drag());
        let moved = ui.input(|i| i.pointer.is_decidedly_dragging());
        if handle.dragged_by(egui::PointerButton::Primary) && moved {
            ui.ctx().send_viewport_cmd(egui::ViewportCommand::StartDrag);
        }
        let scene = Scene {
            t,
            controller: &self.controller,
            config: &self.config,
            picking: None,
        };
        self.run.show_pocket(ui, window, &scene);
        let edge = egui::vec2(16.0, 16.0);
        if widgets::glyph_button(ui, window.min + edge, Glyph::Close, t.close) {
            system::close_window();
        }
        let corner = window.right_top() + egui::vec2(-edge.x, edge.y);
        if widgets::glyph_button(ui, corner, Glyph::Expand, t.leave_pocket) {
            let ctx = ui.ctx().clone();
            self.set_pocket(&ctx, false);
        }
    }

    fn right_panel(&mut self, ui: &mut egui::Ui, t: &Texts, editable: bool, picking: bool) {
        let content = ui.max_rect().shrink2(egui::vec2(MARGIN, 12.0));
        let (top, body) = content.split_top_bottom_at_y(content.top() + 42.0);
        ui.scope_builder(egui::UiBuilder::new().max_rect(top), |ui| {
            let before = self.view;
            let options = [(View::Main, t.clicks_tab), (View::Settings, t.settings)];
            widgets::tabs(ui, &mut self.view, &options);
            if self.view != before {
                self.settings.leave(&self.controller);
            }
            let row = egui::Rect::from_min_size(top.min, egui::vec2(top.width(), 30.0));
            let end = egui::Layout::right_to_left(egui::Align::Center);
            ui.scope_builder(egui::UiBuilder::new().max_rect(row).layout(end), |ui| {
                let button = egui::Button::new(t.pocket);
                if ui.add_enabled(!picking, button).clicked() {
                    let ctx = ui.ctx().clone();
                    self.set_pocket(&ctx, true);
                }
            });
        });
        ui.spacing_mut().item_spacing.y = GAP;
        if self.view == View::Settings {
            ui.scope_builder(egui::UiBuilder::new().max_rect(body), |ui| {
                let (config, store) = (&mut self.config, &mut self.store);
                // Si hay varios avisos a la vez, lo que no quepa se alcanza desplazando.
                egui::ScrollArea::vertical().show(ui, |ui| {
                    ui.add_enabled_ui(editable, |ui| {
                        let (settings, updater) = (&mut self.settings, &self.updater);
                        settings.show(ui, t, &self.controller, config, store, updater);
                    });
                });
            });
            return;
        }
        let (form, footer) = body.split_top_bottom_at_y(body.bottom() - FOOTER);
        ui.scope_builder(egui::UiBuilder::new().max_rect(form), |ui| {
            ui.add_enabled_ui(editable, |ui| self.form.show(ui, t, &mut self.config));
        });
        ui.scope_builder(egui::UiBuilder::new().max_rect(footer), |ui| {
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                self.footer(ui, t, editable);
            });
        });
    }

    fn full(&mut self, ui: &mut egui::Ui, t: &Texts) {
        let picking = self.form.picking(ui.ctx(), &mut self.config);
        let editable = !self.controller.stats().running && picking.is_none();
        let window = ui.max_rect();
        let (left, right) = window.split_left_right_at_x(window.left() + run_panel::WIDTH);
        let background = theme::palette(ui).background;
        ui.painter().rect_filled(right, 0.0, background);
        let scene = Scene {
            t,
            controller: &self.controller,
            config: &self.config,
            picking,
        };
        self.run.show(ui, left, &scene);
        ui.scope_builder(egui::UiBuilder::new().max_rect(right), |ui| {
            self.right_panel(ui, t, editable, picking.is_some());
        });
    }

    fn footer(&mut self, ui: &mut egui::Ui, t: &Texts, editable: bool) {
        // Un aviso cada vez. Los que piden confirmación van primero.
        for (show, text) in [
            (&mut self.damaged, t.damaged),
            (&mut self.save_failed, t.not_saved),
        ] {
            if *show {
                *show = !ui.button(t.accept).clicked();
                return widgets::note(ui, text);
            }
        }
        // En marcha o eligiendo el punto, avisar de lo que falta solo confundiría.
        if !editable {
            return;
        }
        let stats = self.controller.stats();
        if let Some(error) = run_panel::start_problem(&self.controller, &self.config) {
            widgets::note(ui, t.start_error(error));
        } else if let Some(End::Failed(failure)) = stats.end {
            widgets::note(ui, t.failure(failure));
        } else if let Status::Available(found) = self.updater.status() {
            if ui.button(t.see_update).clicked() {
                system::open_page(&found.page());
            }
            let text = format!("{} {found}", t.update_available);
            widgets::note_in(ui, &text, theme::palette(ui).text);
        }
    }
}

impl egui_software_backend::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _: &mut SoftwareBackend) {
        let ctx = ui.ctx().clone();
        self.apply_theme(&ctx);
        self.apply_tray();
        let t = self.texts();
        let before = self.config;

        // Los cambios de tamaño pedidos en el fotograma anterior ya se han aplicado.
        if let Some(place) = self.move_to.take() {
            system::move_window(place);
        }
        if self.rounded != self.config.pocket {
            self.rounded = self.config.pocket;
            system::round_corners(self.rounded);
        }
        if self.config.pocket {
            self.pocket(ui, t);
            // Tras un cambio hay que esperar a que la ventana esté en su sitio para recordarlo.
            if self.config.pocket && self.move_to.is_none() {
                self.config.pocket_at = system::window_corner().or(self.config.pocket_at);
            }
        } else {
            self.full(ui, t);
        }

        if self.config != before {
            self.controller.set_config(self.config);
            tray::refresh(&self.tray_id);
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

    fn on_close(&mut self) -> bool {
        let stay = self.config.on_close == OnClose::Tray
            && !self.quitting.load(SeqCst)
            && self.tray.as_ref().is_some_and(Tray::visible);
        if stay {
            // Con la ventana oculta no se dibuja, así que nada guardaría lo pendiente.
            self.settings.leave(&self.controller);
            if self.unsaved_since.is_some() {
                self.save();
            }
            system::hide_window();
        }
        !stay
    }

    fn on_exit(&mut self, _: &egui::Context) {
        self.controller.stop();
        self.tray_id.store(0, SeqCst);
        self.tray = None;
        if self.unsaved_since.is_some() {
            self.save();
        }
    }
}

fn tray_menu(controller: &Controller, system_is_spanish: bool) -> Menu {
    let config = controller.config();
    let t = i18n::texts(config.language, system_is_spanish);
    let running = controller.stats().running;
    let state = if running { t.running } else { t.stopped };
    // El tabulador pone el atajo a la derecha, como en los demás menús de Windows.
    let with_key = |text: &str, key: Hotkey| format!("{text}\t{key}");
    Menu {
        tip: format!("AClicker: {}", state.to_lowercase()),
        items: [
            (Command::Open, t.open.into(), true),
            (
                Command::Start,
                with_key(t.start, config.hotkeys.start),
                !running,
            ),
            (
                Command::Stop,
                with_key(t.stop, config.hotkeys.stop),
                running,
            ),
            (Command::Quit, t.quit.into(), true),
        ],
    }
}
