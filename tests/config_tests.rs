use std::fs;
use std::path::{Path, PathBuf};

use aclicker::config::*;

fn hotkey(text: &str) -> Hotkey {
    text.parse().unwrap()
}

/// Una carpeta en la que no se puede escribir, sin depender de permisos: es un archivo.
fn unwritable(dir: &Path) -> PathBuf {
    let path = dir.join("no-es-carpeta");
    fs::write(&path, "x").unwrap();
    path
}

#[test]
fn defaults_match_the_design() {
    let c = Config::default();
    assert_eq!(c.button, Button::Left);
    assert_eq!(c.speed.mode, SpeedMode::Interval);
    assert_eq!(c.speed.interval_ms, 100);
    assert_eq!(c.repeat.mode, RepeatMode::Infinite);
    assert_eq!(c.position.mode, PositionMode::Cursor);
    assert_eq!(c.hotkeys.start, hotkey("F6"));
    assert_eq!(c.hotkeys.stop, hotkey("F8"));
    assert_eq!(c.on_close, OnClose::Exit);
    assert!(!c.check_updates, "no se conecta a Internet sin permiso");
    assert!(!c.pocket);
    assert_eq!(c.theme, Theme::System);
    assert_eq!(c.language, Language::System);
    assert_eq!(c.validate(), Ok(()));
}

#[test]
fn every_field_survives_a_round_trip() {
    let dir = tempfile::tempdir().unwrap();
    let c = Config {
        button: Button::Middle,
        speed: Speed {
            mode: SpeedMode::Random,
            interval_ms: 250,
            cps: 0.5,
            min_ms: 20,
            max_ms: 90,
        },
        repeat: Repeat {
            mode: RepeatMode::Count,
            seconds: 3_661,
            count: 77,
        },
        position: Position {
            mode: PositionMode::Fixed,
            point: Some((-1200, 45)),
        },
        hotkeys: Hotkeys {
            start: hotkey("Ctrl+Alt+K"),
            stop: hotkey("Shift+F9"),
        },
        theme: Theme::Dark,
        language: Language::En,
        on_close: OnClose::Tray,
        check_updates: true,
        pocket: true,
        pocket_at: Some((-300, 40)),
    };
    load(dir.path(), dir.path()).store.save(&c).unwrap();
    let again = load(dir.path(), dir.path());
    assert_eq!(again.config, c);
    assert!(!again.damaged);
}

#[test]
fn limits() {
    let check = |f: fn(&mut Config)| {
        let mut c = Config::default();
        f(&mut c);
        c.validate()
    };
    assert_eq!(check(|c| c.speed.interval_ms = 1), Ok(()));
    assert_eq!(check(|c| c.speed.interval_ms = 86_400_000), Ok(()));
    assert_eq!(
        check(|c| c.speed.interval_ms = 0),
        Err(ConfigError::Interval)
    );
    assert_eq!(
        check(|c| c.speed.interval_ms = 86_400_001),
        Err(ConfigError::Interval)
    );

    let cps = |v: f64| {
        let mut c = Config::default();
        c.speed.mode = SpeedMode::Cps;
        c.speed.cps = v;
        c.validate()
    };
    assert_eq!(cps(1000.0), Ok(()));
    assert_eq!(cps(0.01), Ok(()));
    for bad in [1000.1, 0.0, -3.0, f64::NAN, f64::INFINITY] {
        assert_eq!(cps(bad), Err(ConfigError::Cps), "{bad}");
    }

    let random = |min, max| {
        let mut c = Config::default();
        c.speed.mode = SpeedMode::Random;
        (c.speed.min_ms, c.speed.max_ms) = (min, max);
        c.validate()
    };
    assert_eq!(random(50, 50), Ok(()));
    assert_eq!(random(0, 50), Err(ConfigError::RandomRange));
    assert_eq!(random(1, 86_400_001), Err(ConfigError::RandomRange));
    assert_eq!(random(60, 50), Err(ConfigError::RandomOrder));

    assert_eq!(
        check(|c| (c.repeat.mode, c.repeat.count) = (RepeatMode::Count, 0)),
        Err(ConfigError::Count)
    );
    assert_eq!(
        check(|c| (c.repeat.mode, c.repeat.seconds) = (RepeatMode::Duration, 0)),
        Err(ConfigError::Duration)
    );
    assert_eq!(
        check(|c| c.position.mode = PositionMode::Fixed),
        Err(ConfigError::NoPoint)
    );
}

#[test]
fn values_of_modes_not_in_use_do_not_block() {
    let mut c = Config::default();
    c.speed.cps = 0.0;
    c.repeat.count = 0;
    assert_eq!(c.validate(), Ok(()));
}

#[test]
fn same_hotkeys_are_rejected() {
    let mut c = Config::default();
    c.hotkeys.start = c.hotkeys.stop;
    assert_eq!(c.validate(), Err(ConfigError::SameHotkey));
}

#[test]
fn hotkeys_are_read_and_written() {
    for text in ["F6", "Ctrl+F6", "Ctrl+Alt+Shift+K", "Alt+7", "F24"] {
        assert_eq!(hotkey(text).to_string(), text);
    }
    assert_eq!(hotkey("ctrl + f6"), hotkey("Ctrl+F6"));
    for bad in [
        "",
        "F0",
        "F25",
        "Ctrl",
        "Ctrl+",
        "Ñ",
        "F6+F7",
        "Ctrl+Ctrl+K",
    ] {
        assert!(bad.parse::<Hotkey>().is_err(), "{bad}");
    }
}

#[test]
fn plain_letters_need_a_modifier() {
    assert!("K".parse::<Hotkey>().is_err());
    assert!("Shift+K".parse::<Hotkey>().is_err());
    assert!("5".parse::<Hotkey>().is_err());
    assert!("Ctrl+K".parse::<Hotkey>().is_ok());
}

#[test]
fn keys_reserved_by_windows_are_rejected() {
    assert!("F12".parse::<Hotkey>().is_err());
    assert!("Alt+F4".parse::<Hotkey>().is_err());
}

fn names(dir: &Path) -> Vec<String> {
    let entries = fs::read_dir(dir).unwrap();
    entries
        .map(|e| e.unwrap().file_name().into_string().unwrap())
        .collect()
}

#[test]
fn nothing_is_left_beside_the_program_by_default() {
    let (exe, user) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    let user_dir = user.path().join("AClicker");
    let mut loaded = load(exe.path(), &user_dir);
    assert!(!loaded.store.portable());
    assert_eq!(loaded.store.path(), user_dir.join("aclicker.toml"));

    loaded.config.speed.interval_ms = 333;
    loaded.store.save(&loaded.config).unwrap();
    assert!(names(exe.path()).is_empty());
    let again = load(exe.path(), &user_dir);
    assert_eq!(again.config.speed.interval_ms, 333);
    assert!(names(exe.path()).is_empty());
}

#[test]
fn a_file_beside_the_program_means_portable() {
    let (exe, user) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    fs::write(exe.path().join("aclicker.toml"), "button = \"right\"").unwrap();
    fs::write(user.path().join("aclicker.toml"), "button = \"middle\"").unwrap();
    let loaded = load(exe.path(), user.path());
    assert!(loaded.store.portable());
    assert_eq!(loaded.store.path(), exe.path().join("aclicker.toml"));
    assert_eq!(loaded.config.button, Button::Right);
}

#[test]
fn switching_portable_moves_the_file() {
    let (exe, user) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    let mut loaded = load(exe.path(), user.path());
    loaded.config.speed.interval_ms = 444;
    loaded.store.save(&loaded.config).unwrap();

    loaded.store.set_portable(true, &loaded.config).unwrap();
    assert_eq!(names(exe.path()), ["aclicker.toml"]);
    assert!(names(user.path()).is_empty());
    let mut loaded = load(exe.path(), user.path());
    assert!(loaded.store.portable());
    assert_eq!(loaded.config.speed.interval_ms, 444);

    loaded.store.set_portable(false, &loaded.config).unwrap();
    assert!(
        names(exe.path()).is_empty(),
        "no deja nada junto al programa"
    );
    let loaded = load(exe.path(), user.path());
    assert!(!loaded.store.portable());
    assert_eq!(loaded.config.speed.interval_ms, 444);
}

#[test]
fn a_failed_switch_keeps_the_settings_where_they_were() {
    let dir = tempfile::tempdir().unwrap();
    let user = dir.path().join("datos");
    let mut loaded = load(&unwritable(dir.path()), &user);
    loaded.store.save(&loaded.config).unwrap();
    assert!(loaded.store.set_portable(true, &loaded.config).is_err());
    assert!(!loaded.store.portable());
    assert_eq!(names(&user), ["aclicker.toml"]);
}

#[test]
fn damaged_file_is_backed_up() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("aclicker.toml");
    fs::write(&file, "esto no es = = toml").unwrap();
    let loaded = load(dir.path(), dir.path());
    assert!(loaded.damaged);
    assert_eq!(loaded.config, Config::default());
    let copy = fs::read_to_string(dir.path().join("aclicker.toml.bak")).unwrap();
    assert_eq!(copy, "esto no es = = toml");
}

#[test]
fn out_of_range_values_count_as_damaged() {
    for text in [
        "[speed]\ninterval_ms = 0",
        "[speed]\ninterval_ms = -5",
        "[speed]\ncps = nan",
        "[hotkeys]\nstart = \"F8\"",
        "[hotkeys]\nstop = \"hola\"",
        "button = \"cuarto\"",
        // Un modo que no está en uso también debe quedar en un valor que se pueda mostrar.
        "[repeat]\ncount = 0",
    ] {
        let dir = tempfile::tempdir().unwrap();
        fs::write(dir.path().join("aclicker.toml"), text).unwrap();
        let loaded = load(dir.path(), dir.path());
        assert!(loaded.damaged, "{text}");
        assert_eq!(loaded.config, Config::default(), "{text}");
    }
}

#[test]
fn missing_fields_use_defaults() {
    let dir = tempfile::tempdir().unwrap();
    // Con la marca BOM que añaden algunos editores de Windows.
    fs::write(
        dir.path().join("aclicker.toml"),
        "\u{feff}button = \"right\"\r\nnuevo = 1\r\n[speed]\r\ninterval_ms = 40\r\n",
    )
    .unwrap();
    let loaded = load(dir.path(), dir.path());
    assert!(!loaded.damaged);
    assert_eq!(loaded.config.button, Button::Right);
    assert_eq!(loaded.config.speed.interval_ms, 40);
    assert_eq!(loaded.config.speed.max_ms, Config::default().speed.max_ms);
}

#[test]
fn hotkeys_saved_by_the_first_version_are_kept() {
    let dir = tempfile::tempdir().unwrap();
    let text = "[hotkeys]\ntoggle = \"F2\"\nemergency = \"Ctrl+Alt+P\"";
    fs::write(dir.path().join("aclicker.toml"), text).unwrap();
    let loaded = load(dir.path(), dir.path());
    assert!(!loaded.damaged);
    assert_eq!(loaded.config.hotkeys.start, hotkey("F2"));
    assert_eq!(loaded.config.hotkeys.stop, hotkey("Ctrl+Alt+P"));
}
