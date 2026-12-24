//! Panel izquierdo: el botón de iniciar y detener y lo que está pasando.

use std::collections::VecDeque;
use std::time::{Duration, Instant};

use egui::{Align2, Color32, Pos2, Rect, Vec2};

use super::dial::{self, Dial};
use super::theme::{self, CYAN, ICE, NAVY, ON_NAVY_MUTED};
use super::widgets::keycap;
use crate::clicker::engine::{End, Stats};
use crate::config::{Config, RepeatMode};
use crate::controller::{Controller, StartError};
use crate::i18n::{Texts, clock};

pub const WIDTH: f32 = 244.0;
/// Centro del botón en la ventana completa y en el modo bolsillo.
pub const CENTER: Vec2 = Vec2::new(WIDTH / 2.0, 40.0 + dial::SIZE / 2.0);
pub const POCKET_CENTER: Vec2 = Vec2::new(POCKET.x / 2.0, 94.0);
pub const POCKET: Vec2 = Vec2::new(188.0, 216.0);
const POCKET_SCALE: f32 = 0.82;
const POCKET_WARNING: Color32 = Color32::from_rgb(0xFF, 0xB8, 0x70);
const TURN_PER_SECOND: f32 = 70.0;
const PULSE_SECONDS: f32 = 0.55;
/// Con clics más seguidos que esto, las ondas se pisarían unas a otras.
const MIN_PULSE_INTERVAL: Duration = Duration::from_millis(300);
/// A partir de aquí da tiempo a ver cómo se llena el anillo hasta el siguiente clic.
const MIN_COUNTDOWN: Duration = Duration::from_secs(1);

pub struct RunPanel {
    animate: bool,
    rate: RateMeter,
    motion: Motion,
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

/// Lo que necesita el botón para dibujarse.
#[derive(Clone, Copy)]
pub struct Scene<'a> {
    pub t: &'a Texts,
    pub controller: &'a Controller,
    pub config: &'a Config,
    /// Segundos que faltan para fijar el punto, si se está eligiendo.
    pub picking: Option<u32>,
}

impl RunPanel {
    pub fn new(animate: bool) -> Self {
        Self {
            animate,
            rate: RateMeter::default(),
            motion: Motion::default(),
        }
    }

    /// Dibuja el botón y lo atiende. Devuelve el estado y si se puede iniciar.
    fn dial(
        &mut self,
        ui: &mut egui::Ui,
        center: Pos2,
        scale: f32,
        scene: &Scene,
    ) -> (Stats, bool) {
        let Scene {
            t,
            controller,
            config,
            picking,
        } = *scene;
        let stats = controller.stats();
        self.rate.update(&stats);
        if self.animate {
            self.motion.update(ui.ctx(), &stats);
        }
        let active = if self.animate {
            let id = egui::Id::new("en marcha");
            ui.ctx().animate_bool_with_time(id, stats.running, 0.2)
        } else {
            f32::from(stats.running)
        };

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
            enabled: picking.is_none() && (stats.running || ready),
            active,
            turn: self.motion.turn,
            progress: progress(config, &stats),
            pulse: self.motion.pulse(),
            scale,
        }
        .show(ui, center);
        if pressed && stats.running {
            controller.stop();
        } else if pressed {
            let _ = controller.start();
        }
        (stats, ready)
    }

    /// Modo bolsillo: el botón y, debajo, cuánto falta para el siguiente clic.
    pub fn show_pocket(&mut self, ui: &mut egui::Ui, rect: Rect, scene: &Scene) {
        ui.painter().rect_filled(rect, 0.0, NAVY);
        let (stats, _) = self.dial(ui, rect.min + POCKET_CENTER, POCKET_SCALE, scene);
        let t = scene.t;
        let problem = start_problem(scene.controller, scene.config).is_some()
            || matches!(stats.end, Some(End::Failed(_)));
        let (text, color) = if stats.running {
            let text = match seconds_left(&stats) {
                Some(left) => t.countdown(left),
                None => t.speed_text(&scene.config.speed),
            };
            (text, ICE)
        } else if problem {
            (t.pocket_problem.to_owned(), POCKET_WARNING)
        } else if stats.end == Some(End::Finished) {
            (t.finished.to_owned(), ON_NAVY_MUTED)
        } else {
            (t.speed_text(&scene.config.speed), ON_NAVY_MUTED)
        };
        let at = Pos2::new(rect.center().x, rect.bottom() - 20.0);
        let font = theme::regular(14.0);
        ui.painter()
            .text(at, Align2::CENTER_CENTER, text, font, color);
    }

    pub fn show(&mut self, ui: &mut egui::Ui, rect: Rect, scene: &Scene) {
        ui.painter().rect_filled(rect, 0.0, NAVY);
        let center = rect.min + CENTER;
        let (stats, ready) = self.dial(ui, center, 1.0, scene);
        let Scene {
            t,
            controller,
            config,
            picking,
        } = *scene;
        let registered = controller.registered();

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
        line(262.0, state.into(), theme::regular(14.0), color);
        let count = format!(
            "{} {}",
            t.grouped(stats.clicks),
            t.clicks_unit(stats.clicks)
        );
        line(292.0, count, theme::strong(24.0), ICE);
        let mut time = clock(stats.elapsed.as_secs());
        if let Some(left) = seconds_left(&stats) {
            time = format!("{time}   {} {left} s", t.next_in);
        } else if let Some(rate) = self.rate.value().filter(|_| stats.running) {
            time = format!("{time}   {} {}", t.decimal(rate, 1), t.per_second);
        }
        line(321.0, time, theme::regular(14.0), ON_NAVY_MUTED);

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

/// Segundos hasta el siguiente clic, si la espera es lo bastante larga para leerlos.
fn seconds_left(stats: &Stats) -> Option<u64> {
    let (last, next) = stats.turn.filter(|_| stats.running)?;
    let left = next.saturating_sub(stats.elapsed);
    (next.saturating_sub(last) >= 2 * MIN_COUNTDOWN).then(|| left.as_millis().div_ceil(1000) as u64)
}

fn progress(config: &Config, stats: &Stats) -> Option<f32> {
    match config.repeat.mode {
        // Sin final, el anillo se llena hasta el siguiente clic si la espera es larga.
        RepeatMode::Infinite => {
            let (last, next) = stats.turn.filter(|_| stats.running)?;
            let wait = next.saturating_sub(last);
            let passed = stats.elapsed.saturating_sub(last);
            (wait >= MIN_COUNTDOWN).then(|| passed.as_secs_f32() / wait.as_secs_f32())
        }
        RepeatMode::Count => Some(stats.clicks as f32 / config.repeat.count.max(1) as f32),
        RepeatMode::Duration => {
            Some(stats.elapsed.as_secs_f32() / config.repeat.seconds.max(1) as f32)
        }
    }
}

/// Movimiento de los anillos. Acelera al iniciar y, al detener, vuelve con suavidad a la posición del logotipo.
#[derive(Default)]
struct Motion {
    turn: f32,
    speed: f32,
    last_frame: Option<Instant>,
    seen_clicks: u64,
    last_click: Option<Instant>,
}

impl Motion {
    fn update(&mut self, ctx: &egui::Context, stats: &Stats) {
        let now = Instant::now();
        // Tras un rato en reposo no hay fotograma anterior: se empieza sin dar un salto.
        let dt = self
            .last_frame
            .map_or(0.0, |t| (now - t).as_secs_f32().min(0.05));
        if stats.running {
            self.speed += (TURN_PER_SECOND - self.speed) * (1.0 - (-6.0 * dt).exp());
            self.turn = (self.turn + self.speed * dt) % 360.0;
        } else {
            self.speed = 0.0;
            // Por el camino más corto.
            let rest = if self.turn > 180.0 { 360.0 } else { 0.0 };
            self.turn += (rest - self.turn) * (1.0 - (-9.0 * dt).exp());
            if (self.turn - rest).abs() < 0.2 {
                self.turn = 0.0;
            }
        }

        let spaced = stats
            .turn
            .is_some_and(|(last, next)| next.saturating_sub(last) >= MIN_PULSE_INTERVAL);
        if stats.clicks > self.seen_clicks && spaced {
            self.last_click = Some(now);
        }
        self.seen_clicks = stats.clicks;

        if stats.running || self.turn != 0.0 || self.pulse().is_some() {
            self.last_frame = Some(now);
            ctx.request_repaint_after(super::FRAME);
        } else {
            self.last_frame = None;
        }
    }

    fn pulse(&self) -> Option<f32> {
        let passed = self.last_click?.elapsed().as_secs_f32() / PULSE_SECONDS;
        (passed < 1.0).then_some(passed)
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
