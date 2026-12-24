use aclicker::config::{Language, Speed, SpeedMode};
use aclicker::i18n::*;

#[test]
fn language_follows_the_choice_or_the_system() {
    assert_eq!(texts(Language::System, true).start, "Iniciar");
    assert_eq!(texts(Language::System, false).start, "Start");
    assert_eq!(texts(Language::Es, false).start, "Iniciar");
    assert_eq!(texts(Language::En, true).start, "Start");
}

#[test]
fn numbers_accept_comma_and_point() {
    assert_eq!(parse_number("0,5"), Some(0.5));
    assert_eq!(parse_number(" 0.5 "), Some(0.5));
    assert_eq!(parse_number("abc"), None);
    assert_eq!(parse_number("inf"), None);
    assert_eq!(ES.decimal(9.96, 1), "10,0");
    assert_eq!(EN.decimal(0.5, 2), "0.50");
}

#[test]
fn numbers_show_only_the_decimals_they_need() {
    for (value, text) in [
        (0.1, "0,1"),
        (0.001, "0,001"),
        (0.29, "0,29"),
        (1.0, "1"),
        (2.5, "2,5"),
        (86_400.0, "86400"),
        (0.057, "0,057"),
    ] {
        assert_eq!(ES.short_decimal(value), text);
    }
    assert_eq!(EN.short_decimal(0.25), "0.25");
}

#[test]
fn every_interval_survives_being_shown_in_seconds() {
    for ms in (1..=5_000).chain([86_399_999, 86_400_000]) {
        let shown = ES.short_decimal(to_seconds(ms));
        assert_eq!(to_ms(parse_number(&shown).unwrap()), ms, "{shown}");
    }
}

#[test]
fn clock_shows_long_runs() {
    assert_eq!(clock(0), "0:00:00");
    assert_eq!(clock(3_723), "1:02:03");
    assert_eq!(clock(360_000), "100:00:00");
}

#[test]
fn counts_are_grouped_and_agree() {
    assert_eq!(ES.grouped(0), "0");
    assert_eq!(ES.grouped(999), "999");
    assert_eq!(ES.grouped(1_234_567), "1.234.567");
    assert_eq!(EN.grouped(12_345), "12,345");
    assert_eq!(ES.clicks_unit(1), "clic");
    assert_eq!(ES.clicks_unit(0), "clics");
}

#[test]
fn the_pace_uses_a_natural_unit() {
    for (seconds, text) in [
        (0.001, "1000 por segundo"),
        (0.1, "10 por segundo"),
        (0.4, "2,5 por segundo"),
        (1.0, "1 por segundo"),
        (30.0, "2 por minuto"),
        (60.0, "1 por minuto"),
        (3_600.0, "1 por hora"),
    ] {
        assert_eq!(ES.pace(seconds), text);
    }
}

#[test]
fn the_speed_fits_in_a_few_words() {
    let with = |mode, interval_ms| Speed {
        mode,
        interval_ms,
        cps: 0.5,
        min_ms: 80,
        max_ms: 1_200,
    };
    for (speed, text) in [
        (with(SpeedMode::Interval, 30_000), "Cada 30 s"),
        (with(SpeedMode::Interval, 1_500), "Cada 1,5 s"),
        (with(SpeedMode::Interval, 100), "10 por segundo"),
        (with(SpeedMode::Cps, 1), "0,5 por segundo"),
        (with(SpeedMode::Random, 1), "Entre 0,08 y 1,2 s"),
    ] {
        assert_eq!(ES.speed_text(&speed), text);
    }
}

#[test]
fn the_countdown_reads_as_a_sentence() {
    assert_eq!(ES.countdown(12), "Siguiente en 12 s");
    assert_eq!(EN.countdown(1), "Next in 1 s");
}
