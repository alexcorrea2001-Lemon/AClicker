//! Panel izquierdo: el botón de iniciar y detener y lo que está pasando.

use std::collections::VecDeque;
use std::time::Duration;

use egui::{Align2, Pos2, Rect};

use super::dial::{self, Dial};
use super::theme::{self, CYAN, ICE, NAVY, ON_NAVY_MUTED};
use super::widgets::keycap;
use crate::clicker::engine::{End, Stats};
use crate::config::{Config, RepeatMode};
use crate::controller::{Controller, StartError};
use crate::i18n::{Texts, clock};

pub const WIDTH: f32 = 236.0;
/// El anillo avanza a saltos, uno por cada refresco de la ventana.
const TURN_PER_STEP: f32 = 15.0;

pub struct RunPanel {
    animate: bool,
    rate: RateMeter,
}

/// Lo que impide iniciar, si hay algo.
pub fn start_problem(controller: &Controller, config: &Config) -> Option<StartError> {
    if !controller.registered().stop {
        Some(StartError::NoStopHotkey)
    } else if let Err(e) = config.validate() {
        Some(StartError::Config(e))
    } else {
        controller.last_error()
    }
}

impl RunPanel {
    pub fn new(animate: bool) -> Self {
        Self {
            animate,
            rate: RateMeter::default(),
        }
    }

    /// `picking` son los segundos que faltan para fijar el punto, si se está eligiendo.
    pub fn show(
        &mut self,
        ui: &mut egui::Ui,
        rect: Rect,
        t: &Texts,
        controller: &Controller,
        config: &Config,
        picking: Option<u32>,
    ) {
        let stats = controller.stats();
        self.rate.update(&stats);
        ui.painter().rect_filled(rect, 0.0, NAVY);
        let center = Pos2::new(rect.center().x, rect.top() + 26.0 + dial::SIZE / 2.0);

        let registered = controller.registered();
        let (key, works) = if stats.running {
            (config.hotkeys.stop, registered.stop)
        } else {
            (config.hotkeys.start, registered.start)
        };
        let key = works.then(|| key.to_string());
        let countdown = picking.map(|s| s.to_string());
        // Un punto fuera de la pantalla puede volver a ser válido al conectar el monitor.
        let ready = matches!(
            start_problem(controller, config),
            None | Some(StartError::OffScreen)
        );
        let pressed = Dial {
            text: match (&countdown, stats.running) {
                (Some(seconds), _) => seconds,
                (None, true) => t.stop,
                (None, false) => t.start,
            },
            key: key.as_deref().filter(|_| picking.is_none()),
            running: stats.running,
            enabled: picking.is_none() && (stats.running || ready),
            turn: if stats.running && self.animate {
                (stats.elapsed.as_millis() / super::REFRESH.as_millis() % 24) as f32 * TURN_PER_STEP
            } else {
                0.0
            },
            progress: progress(config, &stats),
        }
        .show(ui, center);
        if pressed && stats.running {
            controller.stop();
        } else if pressed {
            let _ = controller.start();
        }

        let painter = ui.painter();
        let line = |y: f32, text: String, font, color| {
            let at = Pos2::new(center.x, rect.top() + y);
            painter.text(at, Align2::CENTER_CENTER, text, font, color);
        };
        let (state, color) = match (stats.running, stats.end) {
            _ if picking.is_some() => (t.picking, CYAN),
            (true, _) => (t.running, CYAN),
            (false, Some(End::Finished)) => (t.finished, ON_NAVY_MUTED),
            (false, Some(_)) => (t.stopped, ON_NAVY_MUTED),
            (false, None) if ready => (t.ready, ON_NAVY_MUTED),
            (false, None) => (t.stopped, ON_NAVY_MUTED),
        };
        line(236.0, state.into(), theme::regular(14.0), color);
        let count = format!(
            "{} {}",
            t.grouped(stats.clicks),
            t.clicks_unit(stats.clicks)
        );
        line(264.0, count, theme::strong(24.0), ICE);
        let mut time = clock(stats.elapsed.as_secs());
        if let Some(rate) = self.rate.value().filter(|_| stats.running) {
            time = format!("{time}   {} {}", t.decimal(rate, 1), t.per_second);
        }
        line(291.0, time, theme::regular(14.0), ON_NAVY_MUTED);

        // En marcha, la tecla para detener ya está en el botón.
        if registered.stop && !stats.running {
            let y = rect.bottom() - 30.0;
            let key = config.hotkeys.stop.to_string();
            // Se mide la tecla fuera de la vista para centrar el conjunto.
            let hidden = painter.with_clip_rect(Rect::NOTHING);
            let key_width = keycap(&hidden, Pos2::ZERO, &key, ICE, ICE).width();
            let text = t.to_stop.to_owned();
            let galley = painter.layout_no_wrap(text, theme::regular(13.0), ON_NAVY_MUTED);
            let left = center.x - (key_width + 8.0 + galley.size().x) / 2.0;
            let cap = keycap(painter, Pos2::new(left, y), &key, ICE, ON_NAVY_MUTED);
            let text_at = Pos2::new(cap.right() + 8.0, y - galley.size().y / 2.0);
            painter.galley(text_at, galley, ON_NAVY_MUTED);
        }
    }
}

fn progress(config: &Config, stats: &Stats) -> Option<f32> {
    match config.repeat.mode {
        RepeatMode::Infinite => None,
        RepeatMode::Count => Some(stats.clicks as f32 / config.repeat.count.max(1) as f32),
        RepeatMode::Duration => {
            Some(stats.elapsed.as_secs_f32() / config.repeat.seconds.max(1) as f32)
        }
    }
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
