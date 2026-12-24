//! Decide cuándo toca el siguiente clic y cuándo terminar.
//!
//! No mira el reloj ni usa Windows: recibe siempre el tiempo transcurrido desde el inicio.

use std::time::Duration;

use crate::config::{Config, ConfigError, RepeatMode, SpeedMode};

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Pace {
    Fixed(Duration),
    Random { min: Duration, max: Duration },
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Limit {
    None,
    Time(Duration),
    Count(u64),
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Plan {
    pub pace: Pace,
    pub limit: Limit,
}

impl Plan {
    pub fn from_config(config: &Config) -> Result<Self, ConfigError> {
        config.validate()?;
        let speed = &config.speed;
        Ok(Self {
            pace: match speed.mode {
                SpeedMode::Interval => Pace::Fixed(Duration::from_millis(speed.interval_ms)),
                SpeedMode::Cps => Pace::Fixed(Duration::from_secs_f64(1.0 / speed.cps)),
                SpeedMode::Random => Pace::Random {
                    min: Duration::from_millis(speed.min_ms),
                    max: Duration::from_millis(speed.max_ms),
                },
            },
            limit: match config.repeat.mode {
                RepeatMode::Infinite => Limit::None,
                RepeatMode::Duration => Limit::Time(Duration::from_secs(config.repeat.seconds)),
                RepeatMode::Count => Limit::Count(config.repeat.count),
            },
        })
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Step {
    WaitUntil(Duration),
    Click,
    Finished,
}

pub struct Scheduler {
    plan: Plan,
    due: Duration,
    counted: u64,
    random: fastrand::Rng,
}

impl Scheduler {
    pub fn new(plan: Plan, seed: u64) -> Self {
        Self {
            plan,
            due: Duration::ZERO,
            counted: 0,
            random: fastrand::Rng::with_seed(seed),
        }
    }

    /// Momento del siguiente clic.
    pub fn due(&self) -> Duration {
        self.due
    }

    pub fn step(&self, now: Duration) -> Step {
        let end = match self.plan.limit {
            Limit::Count(n) if self.counted >= n => return Step::Finished,
            Limit::Time(t) if now >= t => return Step::Finished,
            Limit::Time(t) => t,
            _ => Duration::MAX,
        };
        if now >= self.due {
            Step::Click
        } else {
            Step::WaitUntil(self.due.min(end))
        }
    }

    /// Anota que el turno actual ya se ha usado. `counted` es falso si el clic se omitió.
    pub fn done(&mut self, now: Duration, counted: bool) {
        self.counted += u64::from(counted);
        let interval = match self.plan.pace {
            Pace::Fixed(d) => d,
            Pace::Random { min, max } => {
                let (min, max) = (min.as_micros() as u64, max.as_micros() as u64);
                Duration::from_micros(self.random.u64(min..=max))
            }
        };
        // Se suma al turno previsto, no a la hora real, para que los retrasos pequeños no se acumulen.
        // Con un retraso mayor que un intervalo se empieza de nuevo desde ahora: nunca hay ráfagas.
        self.due = if now > self.due + interval {
            now + interval
        } else {
            self.due + interval
        };
    }
}
