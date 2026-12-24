use aclicker::config::Language;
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
fn clock_shows_long_runs() {
    assert_eq!(clock(0), "0:00:00");
    assert_eq!(clock(3_723), "1:02:03");
    assert_eq!(clock(360_000), "100:00:00");
}
