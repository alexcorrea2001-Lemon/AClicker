//! Preferencias: qué valores existen, cuáles son válidos y dónde se guardan.

use std::fmt;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::str::FromStr;

use serde::{Deserialize, Deserializer, Serialize, Serializer};

pub const MIN_INTERVAL_MS: u64 = 1;
pub const MAX_INTERVAL_MS: u64 = 24 * 60 * 60 * 1000;
pub const MIN_CPS: f64 = 0.01;
pub const MAX_CPS: f64 = 1000.0;
pub const MAX_SECONDS: u64 = 999 * 3600 + 59 * 60 + 59;
pub const MAX_COUNT: u64 = 1_000_000_000;

const FILE: &str = "aclicker.toml";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Button {
    #[default]
    Left,
    Right,
    Middle,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SpeedMode {
    #[default]
    Interval,
    Cps,
    Random,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Speed {
    pub mode: SpeedMode,
    pub interval_ms: u64,
    pub cps: f64,
    pub min_ms: u64,
    pub max_ms: u64,
}

impl Default for Speed {
    fn default() -> Self {
        Self {
            mode: SpeedMode::Interval,
            interval_ms: 100,
            cps: 10.0,
            min_ms: 80,
            max_ms: 120,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum RepeatMode {
    #[default]
    Infinite,
    Duration,
    Count,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Repeat {
    pub mode: RepeatMode,
    pub seconds: u64,
    pub count: u64,
}

impl Default for Repeat {
    fn default() -> Self {
        Self {
            mode: RepeatMode::Infinite,
            seconds: 60,
            count: 100,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum PositionMode {
    #[default]
    Cursor,
    Fixed,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Position {
    pub mode: PositionMode,
    /// Píxeles físicos del escritorio. Puede ser negativo con varios monitores.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub point: Option<(i32, i32)>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Key {
    /// F1 a F24.
    F(u8),
    /// A–Z en mayúscula o 0–9.
    Char(char),
}

/// Atajo global válido. Solo se construye con [`Hotkey::new`] o desde texto.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Hotkey {
    ctrl: bool,
    alt: bool,
    shift: bool,
    key: Key,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HotkeyError {
    Unknown,
    /// Una letra sola dejaría de poder escribirse en todo Windows.
    NeedsModifier,
    /// Windows se reserva F12 y Alt+F4.
    Reserved,
}

impl Hotkey {
    pub fn new(ctrl: bool, alt: bool, shift: bool, key: Key) -> Result<Self, HotkeyError> {
        match key {
            Key::F(12) => return Err(HotkeyError::Reserved),
            Key::F(4) if alt => return Err(HotkeyError::Reserved),
            Key::F(1..=24) => {}
            Key::Char('A'..='Z' | '0'..='9') if ctrl || alt => {}
            Key::Char('A'..='Z' | '0'..='9') => return Err(HotkeyError::NeedsModifier),
            _ => return Err(HotkeyError::Unknown),
        }
        Ok(Self {
            ctrl,
            alt,
            shift,
            key,
        })
    }

    pub fn ctrl(&self) -> bool {
        self.ctrl
    }
    pub fn alt(&self) -> bool {
        self.alt
    }
    pub fn shift(&self) -> bool {
        self.shift
    }
    pub fn key(&self) -> Key {
        self.key
    }

    const fn function(n: u8) -> Self {
        Self {
            ctrl: false,
            alt: false,
            shift: false,
            key: Key::F(n),
        }
    }
}

impl fmt::Display for Hotkey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for (on, name) in [
            (self.ctrl, "Ctrl+"),
            (self.alt, "Alt+"),
            (self.shift, "Shift+"),
        ] {
            if on {
                f.write_str(name)?;
            }
        }
        match self.key {
            Key::F(n) => write!(f, "F{n}"),
            Key::Char(c) => write!(f, "{c}"),
        }
    }
}

impl FromStr for Hotkey {
    type Err = HotkeyError;

    fn from_str(text: &str) -> Result<Self, HotkeyError> {
        let (mut ctrl, mut alt, mut shift, mut key) = (false, false, false, None);
        for part in text.split('+').map(|p| p.trim().to_ascii_uppercase()) {
            if key.is_some() {
                return Err(HotkeyError::Unknown);
            }
            let modifier = match part.as_str() {
                "CTRL" => &mut ctrl,
                "ALT" => &mut alt,
                "SHIFT" => &mut shift,
                other => {
                    let mut chars = other.chars();
                    key = Some(match (chars.next(), chars.as_str()) {
                        (Some(c), "") => Key::Char(c),
                        (Some('F'), n) => Key::F(n.parse().map_err(|_| HotkeyError::Unknown)?),
                        _ => return Err(HotkeyError::Unknown),
                    });
                    continue;
                }
            };
            if std::mem::replace(modifier, true) {
                return Err(HotkeyError::Unknown);
            }
        }
        Self::new(ctrl, alt, shift, key.ok_or(HotkeyError::Unknown)?)
    }
}

impl Serialize for Hotkey {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.collect_str(self)
    }
}

impl<'de> Deserialize<'de> for Hotkey {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let text = String::deserialize(d)?;
        text.parse()
            .map_err(|_| serde::de::Error::custom(format!("atajo no válido: {text}")))
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Hotkeys {
    // La 0.1 los guardaba con otros nombres.
    #[serde(alias = "toggle")]
    pub start: Hotkey,
    #[serde(alias = "emergency")]
    pub stop: Hotkey,
}

impl Default for Hotkeys {
    fn default() -> Self {
        Self {
            start: Hotkey::function(6),
            stop: Hotkey::function(8),
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Theme {
    #[default]
    System,
    Light,
    Dark,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Language {
    #[default]
    System,
    Es,
    En,
}

/// Qué hace el botón de cerrar la ventana.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum OnClose {
    #[default]
    Exit,
    Tray,
}

// En TOML, los valores sueltos deben ir antes que las tablas.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    pub button: Button,
    pub theme: Theme,
    pub language: Language,
    pub on_close: OnClose,
    /// Buscar versiones nuevas al abrir. Sin esto, AClicker solo se conecta si se le pide.
    pub check_updates: bool,
    /// Ventana pequeña, con solo el botón y la espera.
    pub pocket: bool,
    /// Esquina de esa ventana, en píxeles físicos del escritorio.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pocket_at: Option<(i32, i32)>,
    pub speed: Speed,
    pub repeat: Repeat,
    pub position: Position,
    pub hotkeys: Hotkeys,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ConfigError {
    Interval,
    Cps,
    RandomRange,
    RandomOrder,
    Duration,
    Count,
    NoPoint,
    SameHotkey,
}

impl Config {
    /// Comprueba solo lo que se va a usar: un campo oculto no impide iniciar.
    pub fn validate(&self) -> Result<(), ConfigError> {
        match self.speed.mode {
            SpeedMode::Interval => self.check_interval()?,
            SpeedMode::Cps => self.check_cps()?,
            SpeedMode::Random => self.check_random()?,
        }
        match self.repeat.mode {
            RepeatMode::Infinite => {}
            RepeatMode::Duration => self.check_duration()?,
            RepeatMode::Count => self.check_count()?,
        }
        if self.position.mode == PositionMode::Fixed && self.position.point.is_none() {
            return Err(ConfigError::NoPoint);
        }
        self.check_hotkeys()
    }

    /// Comprueba también los modos que no están en uso. Se aplica a lo leído del archivo.
    fn validate_all(&self) -> Result<(), ConfigError> {
        self.check_interval()?;
        self.check_cps()?;
        self.check_random()?;
        self.check_duration()?;
        self.check_count()?;
        self.check_hotkeys()
    }

    fn check_interval(&self) -> Result<(), ConfigError> {
        ensure(in_range(self.speed.interval_ms), ConfigError::Interval)
    }
    fn check_cps(&self) -> Result<(), ConfigError> {
        ensure(
            (MIN_CPS..=MAX_CPS).contains(&self.speed.cps),
            ConfigError::Cps,
        )
    }
    fn check_random(&self) -> Result<(), ConfigError> {
        let (min, max) = (self.speed.min_ms, self.speed.max_ms);
        ensure(in_range(min) && in_range(max), ConfigError::RandomRange)?;
        ensure(min <= max, ConfigError::RandomOrder)
    }
    fn check_duration(&self) -> Result<(), ConfigError> {
        ensure(
            (1..=MAX_SECONDS).contains(&self.repeat.seconds),
            ConfigError::Duration,
        )
    }
    fn check_count(&self) -> Result<(), ConfigError> {
        ensure(
            (1..=MAX_COUNT).contains(&self.repeat.count),
            ConfigError::Count,
        )
    }
    fn check_hotkeys(&self) -> Result<(), ConfigError> {
        ensure(
            self.hotkeys.start != self.hotkeys.stop,
            ConfigError::SameHotkey,
        )
    }
}

fn ensure(ok: bool, error: ConfigError) -> Result<(), ConfigError> {
    if ok { Ok(()) } else { Err(error) }
}

fn in_range(ms: u64) -> bool {
    (MIN_INTERVAL_MS..=MAX_INTERVAL_MS).contains(&ms)
}

/// Dónde se guarda la configuración: en la carpeta del usuario o, si se pide, junto al programa.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Store {
    exe_dir: PathBuf,
    user_dir: PathBuf,
    portable: bool,
}

impl Store {
    pub fn portable(&self) -> bool {
        self.portable
    }

    pub fn path(&self) -> PathBuf {
        let dir = if self.portable {
            &self.exe_dir
        } else {
            &self.user_dir
        };
        dir.join(FILE)
    }

    /// Escribe primero en un archivo temporal, para que un corte de luz no deje medio archivo.
    pub fn save(&self, config: &Config) -> io::Result<()> {
        let text = toml::to_string(config).map_err(io::Error::other)?;
        let path = self.path();
        if let Some(dir) = path.parent() {
            fs::create_dir_all(dir)?;
        }
        let temp = path.with_extension("toml.tmp");
        fs::write(&temp, text)?;
        fs::rename(&temp, &path)
    }

    /// Lleva la configuración al otro sitio y borra la anterior. Si falla, todo queda como estaba.
    pub fn set_portable(&mut self, portable: bool, config: &Config) -> io::Result<()> {
        if portable == self.portable {
            return Ok(());
        }
        let moved = Self {
            portable,
            ..self.clone()
        };
        moved.save(config)?;
        match fs::remove_file(self.path()) {
            Err(e) if e.kind() != io::ErrorKind::NotFound => {
                let _ = fs::remove_file(moved.path());
                Err(e)
            }
            _ => {
                *self = moved;
                Ok(())
            }
        }
    }
}

pub struct Loaded {
    pub config: Config,
    pub store: Store,
    /// El archivo no se entendía: se guardó una copia y se usan los valores iniciales.
    pub damaged: bool,
}

/// Lee la configuración. Un `aclicker.toml` junto al programa indica que se usa de forma portable;
/// si no lo hay, se usa la carpeta del usuario y junto al programa no se deja nada.
pub fn load(exe_dir: &Path, user_dir: &Path) -> Loaded {
    let beside = exe_dir.join(FILE);
    let has_beside = beside.is_file();
    let store = Store {
        exe_dir: exe_dir.into(),
        user_dir: user_dir.into(),
        portable: has_beside && is_writable(exe_dir),
    };
    // En una unidad de solo lectura los cambios van a la carpeta del usuario y tienen prioridad.
    let source = if store.portable || (has_beside && !user_dir.join(FILE).is_file()) {
        beside
    } else {
        store.path()
    };
    match fs::read(&source) {
        Err(_) => Loaded {
            config: Config::default(),
            store,
            damaged: false,
        },
        Ok(bytes) => match parse(&bytes) {
            Some(config) => Loaded {
                config,
                store,
                damaged: false,
            },
            None => {
                let backup = store.path().with_extension("toml.bak");
                if let Some(dir) = backup.parent() {
                    let _ = fs::create_dir_all(dir);
                }
                let _ = fs::write(backup, bytes);
                Loaded {
                    config: Config::default(),
                    store,
                    damaged: true,
                }
            }
        },
    }
}

fn parse(bytes: &[u8]) -> Option<Config> {
    let text = std::str::from_utf8(bytes).ok()?;
    let config: Config = toml::from_str(text.trim_start_matches('\u{feff}')).ok()?;
    config.validate_all().ok()?;
    Some(config)
}

fn is_writable(dir: &Path) -> bool {
    let probe = dir.join(format!(".aclicker-{}.tmp", std::process::id()));
    let ok = fs::write(&probe, b"").is_ok();
    let _ = fs::remove_file(&probe);
    ok
}
