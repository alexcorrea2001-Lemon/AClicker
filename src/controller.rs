//! Une la configuración, los atajos y el motor. La ventana solo habla con este módulo.

use std::sync::{Arc, Mutex, MutexGuard, PoisonError, Weak};

use crate::clicker::engine::{Engine, Stats};
use crate::clicker::scheduler::Plan;
use crate::config::{Config, ConfigError, OnClose, PositionMode};
use crate::input::hotkeys::{Action, HotkeyThread, Registered};
use crate::input::mouse::{self, Mouse};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StartError {
    Config(ConfigError),
    /// Sin un atajo para detener no se inicia nunca.
    NoStopHotkey,
    OffScreen,
}

struct State {
    config: Config,
    registered: Registered,
    last_error: Option<StartError>,
}

pub struct Controller {
    engine: Engine,
    state: Mutex<State>,
    // Nunca se pide junto con `state`: el hilo de atajos usa `state` y podrían bloquearse.
    hotkeys: Mutex<Option<HotkeyThread>>,
    on_change: Arc<dyn Fn() + Send + Sync>,
}

impl Controller {
    /// `on_change` se llama, desde cualquier hilo, cuando hay algo nuevo que mostrar.
    pub fn new(config: Config, on_change: impl Fn() + Send + Sync + 'static) -> Arc<Self> {
        let on_change: Arc<dyn Fn() + Send + Sync> = Arc::new(on_change);
        let notify = on_change.clone();
        let controller = Arc::new_cyclic(|me: &Weak<Self>| {
            let me = me.clone();
            Self {
                engine: Engine::new(move || notify()),
                state: Mutex::new(State {
                    config,
                    registered: Registered::default(),
                    last_error: None,
                }),
                hotkeys: Mutex::new(Some(HotkeyThread::spawn(move |action| {
                    let Some(me) = me.upgrade() else { return };
                    match action {
                        Action::Stop => me.stop(),
                        // Si ya está en marcha, no hace nada.
                        Action::Start => {
                            let _ = me.start();
                        }
                    }
                }))),
                on_change,
            }
        });
        controller.register(true);
        controller
    }

    pub fn start(&self) -> Result<(), StartError> {
        let result = {
            let mut state = self.state();
            let result = Self::prepare(&state).map(|(plan, target)| {
                self.engine.start(plan, Box::new(target));
            });
            state.last_error = result.err();
            result
        };
        if result.is_err() {
            (self.on_change)();
        }
        result
    }

    fn prepare(state: &State) -> Result<(Plan, Mouse), StartError> {
        let config = &state.config;
        let plan = Plan::from_config(config).map_err(StartError::Config)?;
        if !state.registered.stop {
            return Err(StartError::NoStopHotkey);
        }
        let point = match config.position.mode {
            PositionMode::Cursor => None,
            PositionMode::Fixed => config.position.point,
        };
        if point.is_some_and(|p| !mouse::on_screen(p)) {
            return Err(StartError::OffScreen);
        }
        Ok((
            plan,
            Mouse {
                button: config.button,
                point,
                // Con el punto fijo el cursor no pasa por ahí, salvo que se haya elegido a propósito.
                avoid_taskbar: point.is_none() && config.on_close == OnClose::Tray,
            },
        ))
    }

    /// Cuando vuelve, no sale ningún clic más.
    pub fn stop(&self) {
        self.engine.stop();
    }

    pub fn stats(&self) -> Stats {
        self.engine.stats()
    }

    pub fn config(&self) -> Config {
        self.state().config
    }

    pub fn registered(&self) -> Registered {
        self.state().registered
    }

    pub fn last_error(&self) -> Option<StartError> {
        self.state().last_error
    }

    pub fn set_config(&self, config: Config) {
        let new_hotkeys = {
            let mut state = self.state();
            let changed = state.config.hotkeys != config.hotkeys;
            state.config = config;
            state.last_error = None;
            changed
        };
        if new_hotkeys {
            self.register(true);
        }
    }

    /// Mientras se elige un atajo nuevo, los actuales no actúan. Detiene los clics si los hay.
    pub fn capture_hotkeys(&self, on: bool) {
        self.register(!on);
    }

    fn register(&self, active: bool) {
        let keys = self.state().config.hotkeys;
        let threads = self.hotkeys.lock().unwrap_or_else(PoisonError::into_inner);
        let Some(thread) = threads.as_ref() else {
            return;
        };
        if !active {
            self.state().registered = Registered::default();
            self.stop();
            thread.set(None, None);
            return;
        }
        let start = (keys.start != keys.stop).then_some(keys.start);
        let registered = thread.set(start, Some(keys.stop));
        self.state().registered = registered;
        if !registered.stop {
            self.stop();
        }
    }

    fn state(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }
}
