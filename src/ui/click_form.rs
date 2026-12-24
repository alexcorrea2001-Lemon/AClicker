//! Panel derecho: cómo, cuánto y dónde hacer clic.

use std::time::{Duration, Instant};

use super::widgets::{
    card, decimal, detail, hint, interval, mouse_icon, segmented, segmented_with, setting, whole,
};
use crate::config::{
    Button, Config, MAX_COUNT, MAX_CPS, MIN_CPS, PositionMode, RepeatMode, Speed, SpeedMode,
};
use crate::i18n::{Texts, to_seconds};
use crate::input::mouse;

const PICK_DELAY: Duration = Duration::from_secs(3);

#[derive(Default)]
pub struct ClickForm {
    /// Momento en que se guardará la posición del cursor como punto fijo.
    pick_at: Option<Instant>,
}

impl ClickForm {
    /// Segundos que faltan para fijar el punto. Al llegar a cero, lo guarda.
    pub fn picking(&mut self, ctx: &egui::Context, config: &mut Config) -> Option<u32> {
        let at = self.pick_at?;
        let left = at.saturating_duration_since(Instant::now());
        if left.is_zero() {
            self.pick_at = None;
            if let Some(point) = mouse::cursor() {
                config.position.point = Some(point);
            }
            return None;
        }
        ctx.request_repaint_after(Duration::from_millis(100));
        Some(left.as_secs_f32().ceil() as u32)
    }

    pub fn show(&mut self, ui: &mut egui::Ui, t: &Texts, config: &mut Config) {
        card(ui, |ui| {
            setting(ui, t.click, |ui| {
                let options = [
                    (Button::Left, t.left),
                    (Button::Right, t.right),
                    (Button::Middle, t.middle),
                ];
                segmented_with(ui, "clic", &mut config.button, &options, 12.0, mouse_icon);
            });
        });

        let speed = &mut config.speed;
        card(ui, |ui| {
            setting(ui, t.speed, |ui| {
                let options = [
                    (SpeedMode::Interval, t.interval),
                    (SpeedMode::Cps, t.cps),
                    (SpeedMode::Random, t.random),
                ];
                segmented(ui, "velocidad", &mut speed.mode, &options);
            });
            detail(ui, &equivalent(t, speed), |ui| match speed.mode {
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
        });

        let repeat = &mut config.repeat;
        card(ui, |ui| {
            setting(ui, t.repeat, |ui| {
                let options = [
                    (RepeatMode::Infinite, t.infinite),
                    (RepeatMode::Duration, t.for_time),
                    (RepeatMode::Count, t.for_count),
                ];
                segmented(ui, "repetir", &mut repeat.mode, &options);
            });
            detail(ui, "", |ui| match repeat.mode {
                RepeatMode::Infinite => hint(ui, t.until_stopped),
                RepeatMode::Duration => {
                    let total = repeat.seconds;
                    let (mut h, mut m, mut s) = (total / 3600, total / 60 % 60, total % 60);
                    whole(ui, 48.0, &mut h, 0..=999);
                    ui.label("h");
                    whole(ui, 44.0, &mut m, 0..=59);
                    ui.label("min");
                    whole(ui, 44.0, &mut s, 0..=59);
                    ui.label("s");
                    repeat.seconds = h * 3600 + m * 60 + s;
                }
                RepeatMode::Count => {
                    whole(ui, 96.0, &mut repeat.count, 1..=MAX_COUNT);
                    ui.label(t.clicks_unit(repeat.count));
                }
            });
        });

        let position = &mut config.position;
        card(ui, |ui| {
            setting(ui, t.position, |ui| {
                let options = [
                    (PositionMode::Cursor, t.cursor),
                    (PositionMode::Fixed, t.fixed),
                ];
                segmented(ui, "posicion", &mut position.mode, &options);
            });
            detail(ui, "", |ui| match position.mode {
                PositionMode::Cursor => hint(ui, t.follows_cursor),
                PositionMode::Fixed => {
                    if ui.button(t.pick).clicked() {
                        self.pick_at = Some(Instant::now() + PICK_DELAY);
                        ui.ctx().request_repaint();
                    }
                    match position.point {
                        Some((x, y)) => ui.label(format!("X {x}   Y {y}")),
                        None => ui.label(t.not_picked),
                    };
                }
            });
        });
    }
}

/// La velocidad elegida, dicha de otra manera.
fn equivalent(t: &Texts, speed: &Speed) -> String {
    match speed.mode {
        SpeedMode::Interval => t.pace(to_seconds(speed.interval_ms.max(1))),
        SpeedMode::Cps if speed.cps > 0.0 => {
            let seconds = t.short_decimal(1.0 / speed.cps);
            format!("{} {seconds} s", t.every.to_lowercase())
        }
        SpeedMode::Cps => String::new(),
        SpeedMode::Random => {
            let middle = (speed.min_ms.max(1) as f64 + speed.max_ms.max(1) as f64) / 2000.0;
            format!("~{}", t.pace(middle))
        }
    }
}
