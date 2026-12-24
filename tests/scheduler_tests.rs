use std::time::Duration;

use aclicker::clicker::scheduler::*;
use aclicker::config::*;

fn ms(n: u64) -> Duration {
    Duration::from_millis(n)
}

/// Ejecuta el plan en un reloj simulado. `late` es el retraso con el que despierta cada espera.
fn simulate(plan: Plan, until: Duration, late: Duration) -> (Vec<Duration>, bool) {
    let mut s = Scheduler::new(plan, 7);
    let (mut now, mut clicks) = (Duration::ZERO, Vec::new());
    loop {
        match s.step(now) {
            Step::Finished => return (clicks, true),
            Step::Click => {
                clicks.push(now);
                s.done(now, true);
            }
            Step::WaitUntil(t) => {
                assert!(t > now, "esperar al pasado sería un bucle sin fin");
                if t > until {
                    return (clicks, false);
                }
                now = t + late;
            }
        }
    }
}

fn fixed(interval: Duration, limit: Limit) -> Plan {
    Plan {
        pace: Pace::Fixed(interval),
        limit,
    }
}

#[test]
fn ten_cps_for_a_minute_is_600_clicks() {
    let mut c = Config::default();
    c.speed.mode = SpeedMode::Cps;
    c.speed.cps = 10.0;
    c.repeat.mode = RepeatMode::Duration;
    c.repeat.seconds = 60;
    let (clicks, finished) = simulate(Plan::from_config(&c).unwrap(), ms(100_000), ms(0));
    assert_eq!(clicks.len(), 600);
    assert_eq!(clicks[0], ms(0), "el primer clic es inmediato");
    assert!(finished);
}

#[test]
fn late_wakeups_do_not_accumulate_drift() {
    let (clicks, _) = simulate(fixed(ms(100), Limit::Time(ms(60_000))), ms(100_000), ms(3));
    assert_eq!(clicks.len(), 600);
}

#[test]
fn no_burst_after_a_long_pause() {
    let mut s = Scheduler::new(fixed(ms(10), Limit::None), 1);
    s.done(ms(0), true);
    // El equipo ha estado suspendido 5 segundos.
    let resumed = ms(5_000);
    assert_eq!(s.step(resumed), Step::Click);
    s.done(resumed, true);
    assert_eq!(s.step(resumed), Step::WaitUntil(ms(5_010)));
}

#[test]
fn count_is_exact() {
    let (clicks, finished) = simulate(fixed(ms(1), Limit::Count(7)), ms(1_000), ms(0));
    assert_eq!((clicks.len(), finished), (7, true));
}

#[test]
fn skipped_clicks_do_not_count() {
    let mut s = Scheduler::new(fixed(ms(10), Limit::Count(1)), 1);
    s.done(ms(0), false);
    assert_eq!(s.step(ms(0)), Step::WaitUntil(ms(10)));
    assert_eq!(s.step(ms(10)), Step::Click);
    s.done(ms(10), true);
    assert_eq!(s.step(ms(10)), Step::Finished);
}

#[test]
fn time_limit_stops_on_time() {
    let mut s = Scheduler::new(fixed(ms(60_000), Limit::Time(ms(1_500))), 1);
    s.done(ms(0), true);
    assert_eq!(s.step(ms(1)), Step::WaitUntil(ms(1_500)));
    assert_eq!(s.step(ms(1_500)), Step::Finished);
}

#[test]
fn random_intervals_stay_in_range_and_cover_it() {
    let plan = Plan {
        pace: Pace::Random {
            min: ms(20),
            max: ms(30),
        },
        limit: Limit::Count(20_000),
    };
    let (clicks, _) = simulate(plan, ms(10_000_000), ms(0));
    let gaps: Vec<_> = clicks.windows(2).map(|w| w[1] - w[0]).collect();
    assert!(gaps.iter().all(|g| (ms(20)..=ms(30)).contains(g)));
    // Reparto uniforme: cada décima parte del rango recibe cerca del 10 %.
    let mut bins = [0u32; 10];
    for g in &gaps {
        let i = (g.as_micros() as usize - 20_000) / 1_000;
        bins[i.min(9)] += 1;
    }
    assert!(
        bins.iter().all(|&b| (1_700..=2_300).contains(&b)),
        "{bins:?}"
    );
}

#[test]
fn equal_random_limits_work() {
    let plan = Plan {
        pace: Pace::Random {
            min: ms(5),
            max: ms(5),
        },
        limit: Limit::Count(3),
    };
    let (clicks, _) = simulate(plan, ms(1_000), ms(0));
    assert_eq!(clicks, [ms(0), ms(5), ms(10)]);
}

#[test]
fn half_cps_is_two_seconds() {
    let mut c = Config::default();
    c.speed.mode = SpeedMode::Cps;
    c.speed.cps = 0.5;
    assert_eq!(Plan::from_config(&c).unwrap().pace, Pace::Fixed(ms(2_000)));
}

#[test]
fn invalid_config_has_no_plan() {
    let mut c = Config::default();
    c.speed.interval_ms = 0;
    assert_eq!(Plan::from_config(&c).unwrap_err(), ConfigError::Interval);
}
