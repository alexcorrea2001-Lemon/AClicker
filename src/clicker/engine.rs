//! Hilo que ejecuta los clics.
//!
//! Regla principal: la parada siempre gana. Cada clic se hace con el cerrojo de `Run` tomado y
//! [`Engine::stop`] toma ese mismo cerrojo, así que cuando `stop` vuelve ya no puede salir ninguno.

use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::thread;
use std::time::{Duration, Instant};

use super::scheduler::{Plan, Scheduler, Step};
use super::wait::Waiter;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Failure {
    /// Windows no deja enviar clics: pantalla bloqueada, aviso de administrador…
    Blocked,
    /// El punto fijo ya no está en ningún monitor.
    OffScreen,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome {
    Clicked,
    /// El cursor estaba donde no se debe hacer clic: sobre AClicker o en la barra de tareas.
    Skipped,
    Failed(Failure),
}

/// Lo que recibe los clics. Se llama con el cerrojo tomado: debe volver enseguida.
pub trait Target: Send {
    fn click(&mut self) -> Outcome;
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum End {
    Stopped,
    Finished,
    Failed(Failure),
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Stats {
    pub running: bool,
    pub clicks: u64,
    pub skipped: u64,
    pub elapsed: Duration,
    /// Último turno y el siguiente, en el mismo reloj que `elapsed`.
    pub turn: Option<(Duration, Duration)>,
    /// Cómo acabó la última ejecución, si ha acabado.
    pub end: Option<End>,
}

#[derive(Default)]
struct Run {
    stats: Stats,
    /// Presente solo mientras hay una ejecución en marcha.
    active: Option<(Instant, Arc<Waiter>)>,
}

impl Run {
    fn end(&mut self, end: End) {
        if let Some((started, waiter)) = self.active.take() {
            self.stats.running = false;
            self.stats.elapsed = started.elapsed();
            self.stats.end = Some(end);
            waiter.stop();
        }
    }

    fn is(&self, waiter: &Arc<Waiter>) -> bool {
        matches!(&self.active, Some((_, w)) if Arc::ptr_eq(w, waiter))
    }
}

struct Shared {
    run: Mutex<Run>,
    on_change: Box<dyn Fn() + Send + Sync>,
}

impl Shared {
    fn lock(&self) -> MutexGuard<'_, Run> {
        self.run.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

pub struct Engine {
    shared: Arc<Shared>,
}

impl Engine {
    /// `on_change` se llama desde cualquier hilo cuando empieza o acaba una ejecución.
    pub fn new(on_change: impl Fn() + Send + Sync + 'static) -> Self {
        Self {
            shared: Arc::new(Shared {
                run: Mutex::default(),
                on_change: Box::new(on_change),
            }),
        }
    }

    /// Devuelve falso, sin hacer nada, si ya hay una ejecución en marcha.
    pub fn start(&self, plan: Plan, target: Box<dyn Target>) -> bool {
        let waiter = Arc::new(Waiter::new());
        let started = {
            let mut run = self.shared.lock();
            if run.active.is_some() {
                return false;
            }
            let started = Instant::now();
            run.stats = Stats {
                running: true,
                ..Stats::default()
            };
            run.active = Some((started, waiter.clone()));
            started
        };
        let shared = self.shared.clone();
        thread::spawn(move || work(&shared, &waiter, started, plan, target));
        (self.shared.on_change)();
        true
    }

    /// Cuando vuelve, no puede salir ningún clic más.
    pub fn stop(&self) {
        let was_running = {
            let mut run = self.shared.lock();
            let was_running = run.active.is_some();
            run.end(End::Stopped);
            was_running
        };
        if was_running {
            (self.shared.on_change)();
        }
    }

    pub fn stats(&self) -> Stats {
        let run = self.shared.lock();
        let mut stats = run.stats;
        if let Some((started, _)) = &run.active {
            stats.elapsed = started.elapsed();
        }
        stats
    }
}

impl Drop for Engine {
    fn drop(&mut self) {
        self.stop();
    }
}

fn work(
    shared: &Shared,
    waiter: &Arc<Waiter>,
    started: Instant,
    plan: Plan,
    mut target: Box<dyn Target>,
) {
    let mut scheduler = Scheduler::new(plan, fastrand::u64(..));
    let end = loop {
        let now = started.elapsed();
        match scheduler.step(now) {
            Step::Finished => break End::Finished,
            Step::WaitUntil(t) => {
                if !waiter.until(started + t) {
                    return;
                }
            }
            Step::Click => {
                let mut run = shared.lock();
                if !run.is(waiter) {
                    return;
                }
                let outcome = target.click();
                match outcome {
                    Outcome::Clicked => run.stats.clicks += 1,
                    Outcome::Skipped => run.stats.skipped += 1,
                    Outcome::Failed(failure) => break End::Failed(failure),
                }
                scheduler.done(now, outcome == Outcome::Clicked);
                run.stats.turn = Some((now, scheduler.due()));
            }
        }
    };
    {
        let mut run = shared.lock();
        if !run.is(waiter) {
            return;
        }
        run.end(end);
    }
    (shared.on_change)();
}
