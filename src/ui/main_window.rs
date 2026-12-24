//! Vista principal: estado, inicio y parada, y configuración de los clics.

use std::collections::VecDeque;
use std::time::{Duration, Instant};

use egui::{Color32, RichText};

use super::widgets::{GREEN, RED, choices, decimal, interval, row, warning, whole};
use crate::clicker::engine::{End, Stats};
use crate::config::{
    Button, Config, MAX_COUNT, MAX_CPS, MIN_CPS, PositionMode, RepeatMode, SpeedMode,
};
use crate::controller::{Controller, StartError};
use crate::i18n::{Texts, clock};
use crate::input::mouse;

const PICK_DELAY: Duration = Duration::from_secs(3);

#[derive(Default)]
pub struct MainWindow {
    /// Momento en que se guardará la posición del cursor como punto fijo.
    pick_at: Option<Instant>,
    rate: RateMeter,
}

impl MainWindow {
    /// Devuelve verdadero si se ha pulsado Ajustes.
    pub fn show(
        &mut self,
        ui: &mut egui::Ui,
        t: &Texts,
        controller: &Controller,
        config: &mut Config,
    ) -> bool {
        let stats = controller.stats();
        self.rate.update(&stats);
        self.finish_picking(ui.ctx(), config);

        // Durante la ejecución no se cambia nada: solo se puede detener.
        let editable = !stats.running && self.pick_at.is_none();
        let mut open_settings = false;
        ui.horizontal(|ui| {
            status(ui, t, &stats);
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                open_settings = ui
                    .add_enabled(editable, egui::Button::new(t.settings))
                    .clicked();
            });
        });
        ui.add_space(2.0);
        let problem = self.buttons(ui, t, controller, config, &stats);
        ui.separator();

        ui.add_enabled_ui(editable, |ui| self.fields(ui, t, config));
        ui.separator();

        ui.horizontal(|ui| {
            ui.label(t.clicks);
            ui.label(RichText::new(stats.clicks.to_string()).strong());
            ui.add_space(12.0);
            ui.label(t.time);
            ui.label(RichText::new(clock(stats.elapsed.as_secs())).strong());
            if let Some(rate) = self.rate.value().filter(|_| stats.running) {
                ui.add_space(12.0);
                ui.label(t.real_speed);
                ui.label(RichText::new(format!("{} CPS", t.decimal(rate, 1))).strong());
            }
        });
        ui.label(format!("{}: {}", t.emergency, config.hotkeys.emergency));
        // Al final, para que los controles no se muevan cuando aparece.
        ui.add_space(4.0);
        if let Some(at) = self.pick_at {
            let left = at.saturating_duration_since(Instant::now());
            let seconds = left.as_secs_f32().ceil().max(1.0);
            ui.heading(format!("{} {seconds:.0}", t.picking));
        } else if let Some(problem) = problem {
            warning(ui, problem);
        }

        open_settings
    }

    /// Dibuja los botones y devuelve lo que impide iniciar o lo que detuvo la última ejecución.
    fn buttons(
        &self,
        ui: &mut egui::Ui,
        t: &Texts,
        controller: &Controller,
        config: &Config,
        stats: &Stats,
    ) -> Option<&'static str> {
        let error = if !controller.registered().emergency {
            Some(StartError::NoEmergency)
        } else if let Err(e) = config.validate() {
            Some(StartError::Config(e))
        } else {
            controller.last_error()
        };
        // Un punto fuera de la pantalla puede volver a ser válido al conectar el monitor.
        let can_start = matches!(error, None | Some(StartError::OffScreen));
        let hotkey = if controller.registered().toggle {
            format!(" ({})", config.hotkeys.toggle)
        } else {
            String::new()
        };
        ui.horizontal(|ui| {
            let size = egui::vec2((ui.available_width() - 8.0) / 2.0, 38.0);
            let big = |text: &str, color| {
                egui::Button::new(
                    RichText::new(format!("{text}{hotkey}"))
                        .size(15.0)
                        .color(Color32::WHITE),
                )
                .fill(color)
                .min_size(size)
            };
            let start = !stats.running && can_start && self.pick_at.is_none();
            if ui.add_enabled(start, big(t.start, GREEN)).clicked() {
                let _ = controller.start();
            }
            if ui.add_enabled(stats.running, big(t.stop, RED)).clicked() {
                controller.stop();
            }
        });
        match (stats.running, error, stats.end) {
            (true, ..) => None,
            (false, Some(error), _) => Some(t.start_error(error)),
            (false, None, Some(End::Failed(failure))) => Some(t.failure(failure)),
            _ => None,
        }
    }

    fn fields(&mut self, ui: &mut egui::Ui, t: &Texts, config: &mut Config) {
        row(ui, t.click, |ui| {
            choices(
                ui,
                &mut config.button,
                &[
                    (Button::Left, t.left),
                    (Button::Right, t.right),
                    (Button::Middle, t.middle),
                ],
            );
        });

        let speed = &mut config.speed;
        row(ui, t.speed, |ui| {
            choices(
                ui,
                &mut speed.mode,
                &[
                    (SpeedMode::Interval, t.interval),
                    (SpeedMode::Cps, t.cps),
                    (SpeedMode::Random, t.random),
                ],
            );
        });
        row(ui, "", |ui| match speed.mode {
            SpeedMode::Interval => {
                ui.label(t.every);
                interval(ui, t, &mut speed.interval_ms);
                ui.label(if speed.interval_ms == 1000 {
                    t.second
                } else {
                    t.seconds
                });
            }
            SpeedMode::Cps => {
                decimal(ui, t, &mut speed.cps, MIN_CPS..=MAX_CPS, 2);
                ui.label(t.clicks_per_second);
            }
            SpeedMode::Random => {
                ui.label(t.between);
                interval(ui, t, &mut speed.min_ms);
                ui.label(t.and);
                interval(ui, t, &mut speed.max_ms);
                ui.label(t.seconds);
            }
        });

        let repeat = &mut config.repeat;
        row(ui, t.repeat, |ui| {
            choices(
                ui,
                &mut repeat.mode,
                &[
                    (RepeatMode::Infinite, t.infinite),
                    (RepeatMode::Duration, t.for_time),
                    (RepeatMode::Count, t.for_count),
                ],
            );
        });
        match repeat.mode {
            RepeatMode::Infinite => {}
            RepeatMode::Duration => row(ui, "", |ui| {
                let total = repeat.seconds;
                let (mut h, mut m, mut s) = (total / 3600, total / 60 % 60, total % 60);
                whole(ui, &mut h, 0..=999);
                ui.label("h");
                whole(ui, &mut m, 0..=59);
                ui.label("min");
                whole(ui, &mut s, 0..=59);
                ui.label("s");
                repeat.seconds = h * 3600 + m * 60 + s;
            }),
            RepeatMode::Count => row(ui, "", |ui| {
                whole(ui, &mut repeat.count, 1..=MAX_COUNT);
                ui.label(t.clicks_unit);
            }),
        }

        let position = &mut config.position;
        row(ui, t.position, |ui| {
            choices(
                ui,
                &mut position.mode,
                &[
                    (PositionMode::Cursor, t.cursor),
                    (PositionMode::Fixed, t.fixed),
                ],
            );
        });
        if position.mode == PositionMode::Fixed {
            row(ui, "", |ui| {
                match position.point {
                    Some((x, y)) => ui.label(format!("X {x}   Y {y}")),
                    None => ui.label(t.not_picked),
                };
                if ui.button(t.pick).clicked() {
                    self.pick_at = Some(Instant::now() + PICK_DELAY);
                    ui.ctx().request_repaint();
                }
            });
        }
    }

    fn finish_picking(&mut self, ctx: &egui::Context, config: &mut Config) {
        let Some(at) = self.pick_at else { return };
        if Instant::now() < at {
            ctx.request_repaint_after(Duration::from_millis(100));
            return;
        }
        self.pick_at = None;
        if let Some(point) = mouse::cursor() {
            config.position.point = Some(point);
        }
    }
}

fn status(ui: &mut egui::Ui, t: &Texts, stats: &Stats) {
    let gray = Color32::from_gray(0x88);
    let (text, color) = match (stats.running, stats.end) {
        (true, _) => (t.running, GREEN),
        (false, Some(End::Finished)) => (t.finished, gray),
        (false, Some(End::Failed(_))) => (t.stopped, RED),
        (false, _) => (t.stopped, gray),
    };
    let (rect, _) = ui.allocate_exact_size(egui::vec2(14.0, 14.0), egui::Sense::hover());
    ui.painter().circle_filled(rect.center(), 5.5, color);
    ui.heading(text);
}

/// Velocidad real de los últimos segundos.
#[derive(Default)]
struct RateMeter {
    samples: VecDeque<(Duration, u64)>,
}

impl RateMeter {
    fn update(&mut self, stats: &Stats) {
        let restarted = self.samples.back().is_some_and(|s| s.0 > stats.elapsed);
        if !stats.running || restarted {
            self.samples.clear();
        }
        if stats.running {
            self.samples.push_back((stats.elapsed, stats.clicks));
            while self.samples[0].0 + Duration::from_secs(5) < stats.elapsed {
                self.samples.pop_front();
            }
        }
    }

    fn value(&self) -> Option<f64> {
        let (first, last) = (self.samples.front()?, self.samples.back()?);
        let (time, clicks) = ((last.0 - first.0).as_secs_f64(), last.1 - first.1);
        // Con muy pocos clics la cifra bailaría sin decir nada útil.
        (time > 1.0 && clicks >= 10).then(|| clicks as f64 / time)
    }
}
