use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering::SeqCst};
use std::thread::sleep;
use std::time::{Duration, Instant};

use aclicker::clicker::engine::*;
use aclicker::clicker::scheduler::*;

fn ms(n: u64) -> Duration {
    Duration::from_millis(n)
}

fn every(interval: Duration, limit: Limit) -> Plan {
    Plan {
        pace: Pace::Fixed(interval),
        limit,
    }
}

/// Destino falso: cuenta los clics y puede fallar u omitirlos a partir de uno dado.
#[derive(Clone, Default)]
struct Fake {
    clicks: Arc<AtomicU64>,
    after: Option<(u64, Outcome)>,
}

impl Target for Fake {
    fn click(&mut self) -> Outcome {
        let n = self.clicks.fetch_add(1, SeqCst);
        match self.after {
            Some((from, outcome)) if n >= from => outcome,
            _ => Outcome::Clicked,
        }
    }
}

fn wait_for(limit: Duration, mut done: impl FnMut() -> bool) {
    let t = Instant::now();
    while !done() {
        assert!(t.elapsed() < limit, "no ha terminado a tiempo");
        sleep(ms(1));
    }
}

#[test]
fn no_click_after_stop_returns() {
    let engine = Engine::new(|| {});
    for _ in 0..50 {
        let fake = Fake::default();
        assert!(engine.start(every(ms(1), Limit::None), Box::new(fake.clone())));
        wait_for(ms(2_000), || fake.clicks.load(SeqCst) >= 3);
        engine.stop();
        let at_stop = fake.clicks.load(SeqCst);
        sleep(ms(5));
        assert_eq!(fake.clicks.load(SeqCst), at_stop);
        let stats = engine.stats();
        assert!(!stats.running);
        assert_eq!(stats.clicks, at_stop);
        assert_eq!(stats.end, Some(End::Stopped));
    }
}

#[test]
fn stop_interrupts_a_long_wait_and_can_start_again() {
    let engine = Engine::new(|| {});
    let fake = Fake::default();
    let hour = every(Duration::from_secs(3_600), Limit::None);
    assert!(engine.start(hour, Box::new(fake.clone())));
    wait_for(ms(1_000), || fake.clicks.load(SeqCst) == 1);
    let t = Instant::now();
    engine.stop();
    assert!(engine.start(hour, Box::new(fake.clone())));
    assert!(t.elapsed() < ms(50), "{:?}", t.elapsed());
    wait_for(ms(1_000), || fake.clicks.load(SeqCst) == 2);
}

#[test]
fn second_start_is_ignored() {
    let engine = Engine::new(|| {});
    let (a, b) = (Fake::default(), Fake::default());
    assert!(engine.start(every(ms(5), Limit::None), Box::new(a.clone())));
    assert!(!engine.start(every(ms(5), Limit::None), Box::new(b.clone())));
    sleep(ms(50));
    assert_eq!(b.clicks.load(SeqCst), 0);
    assert!(engine.stats().running);
}

#[test]
fn count_run_finishes_alone_and_keeps_stats() {
    let changes = Arc::new(AtomicU64::new(0));
    let seen = changes.clone();
    let engine = Engine::new(move || {
        seen.fetch_add(1, SeqCst);
    });
    let fake = Fake::default();
    engine.start(every(ms(2), Limit::Count(25)), Box::new(fake.clone()));
    wait_for(ms(5_000), || !engine.stats().running);
    let first = engine.stats();
    assert_eq!(first.clicks, 25);
    assert_eq!(fake.clicks.load(SeqCst), 25);
    assert_eq!(first.end, Some(End::Finished));
    sleep(ms(20));
    assert_eq!(
        engine.stats().elapsed,
        first.elapsed,
        "el tiempo se congela"
    );
    wait_for(ms(1_000), || changes.load(SeqCst) == 2);

    // El siguiente inicio empieza de cero.
    engine.start(every(ms(2), Limit::Count(3)), Box::new(fake.clone()));
    wait_for(ms(5_000), || !engine.stats().running);
    assert_eq!(engine.stats().clicks, 3);
}

#[test]
fn failure_ends_the_run() {
    let engine = Engine::new(|| {});
    let fake = Fake {
        after: Some((4, Outcome::Failed(Failure::Blocked))),
        ..Default::default()
    };
    engine.start(every(ms(1), Limit::None), Box::new(fake.clone()));
    wait_for(ms(2_000), || !engine.stats().running);
    assert_eq!(engine.stats().end, Some(End::Failed(Failure::Blocked)));
    assert_eq!(engine.stats().clicks, 4);
    sleep(ms(10));
    assert_eq!(fake.clicks.load(SeqCst), 5, "no insiste");
}

#[test]
fn clicks_on_the_own_window_are_not_counted() {
    let engine = Engine::new(|| {});
    let fake = Fake {
        after: Some((0, Outcome::Skipped)),
        ..Default::default()
    };
    engine.start(every(ms(1), Limit::None), Box::new(fake));
    wait_for(ms(2_000), || engine.stats().skipped >= 3);
    assert_eq!(engine.stats().clicks, 0);
    assert!(engine.stats().running);
}

#[test]
fn ten_cps_is_accurate() {
    let engine = Engine::new(|| {});
    let fake = Fake::default();
    let t = Instant::now();
    engine.start(every(ms(100), Limit::Count(51)), Box::new(fake));
    wait_for(ms(8_000), || !engine.stats().running);
    let took = t.elapsed().as_secs_f64();
    assert!((4.9..5.1).contains(&took), "50 intervalos en {took:.3} s");
}

#[test]
fn drop_stops_clicking() {
    let fake = Fake::default();
    {
        let engine = Engine::new(|| {});
        engine.start(every(ms(1), Limit::None), Box::new(fake.clone()));
        wait_for(ms(2_000), || fake.clicks.load(SeqCst) >= 3);
    }
    let n = fake.clicks.load(SeqCst);
    sleep(ms(20));
    assert_eq!(fake.clicks.load(SeqCst), n);
}

#[test]
fn the_next_click_is_announced() {
    let engine = Engine::new(|| {});
    assert_eq!(engine.stats().turn, None);
    engine.start(every(ms(60_000), Limit::None), Box::new(Fake::default()));
    wait_for(ms(1_000), || engine.stats().turn.is_some());
    let (last, next) = engine.stats().turn.unwrap();
    assert!(last < ms(500));
    assert_eq!(next, ms(60_000));
}
