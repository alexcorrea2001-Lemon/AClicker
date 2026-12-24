//! Textos de la ventana. Al ser campos de una estructura, no puede faltar ninguno en un idioma.

use crate::clicker::engine::Failure;
use crate::config::{ConfigError, HotkeyError, Language, Speed, SpeedMode};
use crate::controller::StartError;

pub struct Texts {
    pub decimal_comma: bool,

    pub stopped: &'static str,
    pub ready: &'static str,
    pub running: &'static str,
    pub finished: &'static str,
    pub start: &'static str,
    pub stop: &'static str,
    pub to_stop: &'static str,

    pub click: &'static str,
    pub left: &'static str,
    pub right: &'static str,
    pub middle: &'static str,

    pub speed: &'static str,
    pub interval: &'static str,
    pub cps: &'static str,
    pub random: &'static str,
    pub every: &'static str,
    pub second: &'static str,
    pub seconds: &'static str,
    pub clicks_per_second: &'static str,
    pub between: &'static str,
    pub and: &'static str,

    pub repeat: &'static str,
    pub infinite: &'static str,
    pub until_stopped: &'static str,
    pub for_time: &'static str,
    pub for_count: &'static str,
    pub one_click: &'static str,
    pub many_clicks: &'static str,

    pub position: &'static str,
    pub cursor: &'static str,
    pub follows_cursor: &'static str,
    pub fixed: &'static str,
    pub pick: &'static str,
    pub picking: &'static str,
    pub not_picked: &'static str,

    pub per_second: &'static str,
    pub per_minute: &'static str,
    pub per_hour: &'static str,
    pub next_in: &'static str,

    pub settings: &'static str,
    pub clicks_tab: &'static str,
    pub pocket: &'static str,
    pub leave_pocket: &'static str,
    pub close: &'static str,
    pub pocket_problem: &'static str,
    pub theme: &'static str,
    pub system: &'static str,
    pub light: &'static str,
    pub dark: &'static str,
    pub language: &'static str,
    pub hotkeys: &'static str,
    pub change: &'static str,
    pub cancel: &'static str,
    pub press_key: &'static str,
    pub hotkey_in_use: &'static str,
    pub on_close: &'static str,
    pub close_exits: &'static str,
    pub close_to_tray: &'static str,
    pub open: &'static str,
    pub quit: &'static str,
    pub version: &'static str,
    pub check_now: &'static str,
    pub checking: &'static str,
    pub up_to_date: &'static str,
    pub check_failed: &'static str,
    pub update_available: &'static str,
    pub see_update: &'static str,
    pub check_at_start: &'static str,
    pub portable: &'static str,
    pub saved_beside: &'static str,
    pub saved_in_user: &'static str,

    pub damaged: &'static str,
    pub not_saved: &'static str,
    pub accept: &'static str,

    pub blocked: &'static str,
    pub off_screen: &'static str,
    pub no_stop_hotkey: &'static str,
    pub bad_interval: &'static str,
    pub bad_cps: &'static str,
    pub bad_order: &'static str,
    pub bad_duration: &'static str,
    pub bad_count: &'static str,
    pub no_point: &'static str,
    pub same_hotkey: &'static str,
    pub needs_modifier: &'static str,
    pub reserved: &'static str,
    pub unknown_key: &'static str,
}

pub static ES: Texts = Texts {
    decimal_comma: true,

    stopped: "Detenido",
    ready: "Listo para empezar",
    running: "En marcha",
    finished: "Terminado",
    start: "Iniciar",
    stop: "Detener",
    to_stop: "para detener",

    click: "Clic",
    left: "Izquierdo",
    right: "Derecho",
    middle: "Central",

    speed: "Velocidad",
    interval: "Intervalo",
    cps: "CPS",
    random: "Aleatoria",
    every: "Cada",
    second: "segundo",
    seconds: "segundos",
    clicks_per_second: "clics por segundo",
    between: "Entre",
    and: "y",

    repeat: "Repetir",
    infinite: "Sin límite",
    until_stopped: "Hasta que lo detengas",
    for_time: "Tiempo",
    for_count: "Cantidad",
    one_click: "clic",
    many_clicks: "clics",

    position: "Posición",
    cursor: "En el cursor",
    follows_cursor: "Hace clic donde tengas el ratón",
    fixed: "Punto fijo",
    pick: "Elegir",
    picking: "Coloca el cursor en el punto",
    not_picked: "Sin elegir",

    per_second: "por segundo",
    per_minute: "por minuto",
    per_hour: "por hora",
    next_in: "siguiente en",

    settings: "Ajustes",
    clicks_tab: "Clics",
    pocket: "Modo bolsillo",
    leave_pocket: "Ampliar",
    close: "Cerrar",
    pocket_problem: "Amplía para ver qué falta",
    theme: "Tema",
    system: "Del sistema",
    light: "Claro",
    dark: "Oscuro",
    language: "Idioma",
    hotkeys: "Atajos",
    change: "Cambiar",
    cancel: "Cancelar",
    press_key: "Pulsa una tecla…",
    hotkey_in_use: "Otro programa ya usa este atajo. Elige otro.",
    on_close: "Al cerrar",
    close_exits: "Salir",
    close_to_tray: "Ir a la bandeja",
    open: "Abrir AClicker",
    quit: "Salir",
    version: "Versión",
    check_now: "Buscar nueva",
    checking: "Buscando…",
    up_to_date: "es la última",
    check_failed: "No se ha podido comprobar",
    update_available: "Versión nueva:",
    see_update: "Ver",
    check_at_start: "Buscar al abrir",
    portable: "Guardar junto al programa",
    saved_beside: "Tus preferencias viajan con el programa",
    saved_in_user: "Tus preferencias están en tu carpeta de usuario",

    damaged: "El archivo de configuración estaba dañado. Se han puesto los valores iniciales y se ha guardado una copia (aclicker.toml.bak).",
    not_saved: "No se ha podido guardar la configuración.",
    accept: "Entendido",

    blocked: "Se ha detenido: Windows no permite hacer clic ahora (pantalla bloqueada o aviso de administrador).",
    off_screen: "El punto fijo está fuera de los monitores conectados. Elige otro.",
    no_stop_hotkey: "Otro programa ya usa el atajo para detener. Elige otro en Ajustes para poder iniciar.",
    bad_interval: "El intervalo debe estar entre 0,001 segundos y 24 horas.",
    bad_cps: "La velocidad debe estar entre 0,01 y 1000 clics por segundo.",
    bad_order: "El mínimo no puede ser mayor que el máximo.",
    bad_duration: "Indica al menos 1 segundo.",
    bad_count: "Indica al menos 1 clic.",
    no_point: "Pulsa Elegir para indicar dónde hacer clic.",
    same_hotkey: "Los dos atajos no pueden ser iguales.",
    needs_modifier: "Las letras y los números necesitan Ctrl o Alt.",
    reserved: "Windows se reserva esa combinación.",
    unknown_key: "Usa F1 a F24, o una letra o un número con Ctrl o Alt.",
};

pub static EN: Texts = Texts {
    decimal_comma: false,

    stopped: "Stopped",
    ready: "Ready to start",
    running: "Running",
    finished: "Finished",
    start: "Start",
    stop: "Stop",
    to_stop: "to stop",

    click: "Click",
    left: "Left",
    right: "Right",
    middle: "Middle",

    speed: "Speed",
    interval: "Interval",
    cps: "CPS",
    random: "Random",
    every: "Every",
    second: "second",
    seconds: "seconds",
    clicks_per_second: "clicks per second",
    between: "Between",
    and: "and",

    repeat: "Repeat",
    infinite: "No limit",
    until_stopped: "Until you stop it",
    for_time: "Time",
    for_count: "Count",
    one_click: "click",
    many_clicks: "clicks",

    position: "Position",
    cursor: "At the cursor",
    follows_cursor: "Clicks wherever your mouse is",
    fixed: "Fixed point",
    pick: "Pick",
    picking: "Move the cursor to the point",
    not_picked: "Not set",

    per_second: "per second",
    per_minute: "per minute",
    per_hour: "per hour",
    next_in: "next in",

    settings: "Settings",
    clicks_tab: "Clicks",
    pocket: "Pocket mode",
    leave_pocket: "Expand",
    close: "Close",
    pocket_problem: "Expand to see what is missing",
    theme: "Theme",
    system: "System",
    light: "Light",
    dark: "Dark",
    language: "Language",
    hotkeys: "Hotkeys",
    change: "Change",
    cancel: "Cancel",
    press_key: "Press a key…",
    hotkey_in_use: "Another program is using this hotkey. Choose a different one.",
    on_close: "On close",
    close_exits: "Exit",
    close_to_tray: "Go to the tray",
    open: "Open AClicker",
    quit: "Exit",
    version: "Version",
    check_now: "Check now",
    checking: "Checking…",
    up_to_date: "is the latest",
    check_failed: "Could not check",
    update_available: "New version:",
    see_update: "View",
    check_at_start: "Check when opening",
    portable: "Save next to the program",
    saved_beside: "Your preferences travel with the program",
    saved_in_user: "Your preferences are in your user folder",

    damaged: "The settings file was damaged. Default values are in use and a copy was kept (aclicker.toml.bak).",
    not_saved: "The settings could not be saved.",
    accept: "OK",

    blocked: "Stopped: Windows does not allow clicking right now (locked screen or administrator prompt).",
    off_screen: "The fixed point is outside the connected monitors. Pick another one.",
    no_stop_hotkey: "Another program is using the stop hotkey. Choose a different one in Settings to be able to start.",
    bad_interval: "The interval must be between 0.001 seconds and 24 hours.",
    bad_cps: "The speed must be between 0.01 and 1000 clicks per second.",
    bad_order: "The minimum cannot be greater than the maximum.",
    bad_duration: "Enter at least 1 second.",
    bad_count: "Enter at least 1 click.",
    no_point: "Press Pick to choose where to click.",
    same_hotkey: "The two hotkeys cannot be the same.",
    needs_modifier: "Letters and numbers need Ctrl or Alt.",
    reserved: "Windows reserves that combination.",
    unknown_key: "Use F1 to F24, or a letter or number with Ctrl or Alt.",
};

/// `system_is_spanish` decide cuando el idioma es el del sistema. Si no es español, inglés.
pub fn texts(language: Language, system_is_spanish: bool) -> &'static Texts {
    match language {
        Language::Es => &ES,
        Language::En => &EN,
        Language::System if system_is_spanish => &ES,
        Language::System => &EN,
    }
}

impl Texts {
    pub fn start_error(&self, error: StartError) -> &'static str {
        match error {
            StartError::NoStopHotkey => self.no_stop_hotkey,
            StartError::OffScreen => self.off_screen,
            StartError::Config(e) => self.config_error(e),
        }
    }

    pub fn config_error(&self, error: ConfigError) -> &'static str {
        match error {
            ConfigError::Interval | ConfigError::RandomRange => self.bad_interval,
            ConfigError::Cps => self.bad_cps,
            ConfigError::RandomOrder => self.bad_order,
            ConfigError::Duration => self.bad_duration,
            ConfigError::Count => self.bad_count,
            ConfigError::NoPoint => self.no_point,
            ConfigError::SameHotkey => self.same_hotkey,
        }
    }

    pub fn hotkey_error(&self, error: HotkeyError) -> &'static str {
        match error {
            HotkeyError::NeedsModifier => self.needs_modifier,
            HotkeyError::Reserved => self.reserved,
            HotkeyError::Unknown => self.unknown_key,
        }
    }

    pub fn failure(&self, failure: Failure) -> &'static str {
        match failure {
            Failure::Blocked => self.blocked,
            Failure::OffScreen => self.off_screen,
        }
    }

    pub fn decimal(&self, value: f64, digits: usize) -> String {
        let text = format!("{value:.digits$}");
        if self.decimal_comma {
            text.replace('.', ",")
        } else {
            text
        }
    }
}

impl Texts {
    pub fn clicks_unit(&self, count: u64) -> &'static str {
        if count == 1 {
            self.one_click
        } else {
            self.many_clicks
        }
    }

    /// Un ritmo en la unidad que mejor se entiende: `10 por segundo`, `2 por minuto`.
    pub fn pace(&self, seconds_between_clicks: f64) -> String {
        let per_second = 1.0 / seconds_between_clicks;
        let (value, unit) = if per_second >= 0.95 {
            (per_second, self.per_second)
        } else if per_second * 60.0 >= 0.95 {
            (per_second * 60.0, self.per_minute)
        } else {
            (per_second * 3600.0, self.per_hour)
        };
        let digits = usize::from(value < 9.95);
        let number = self.decimal(value, digits);
        let number = number.trim_end_matches(",0").trim_end_matches(".0");
        format!("{number} {unit}")
    }

    /// La velocidad elegida, dicha de otra manera que en su campo.
    pub fn speed_equivalent(&self, speed: &Speed) -> String {
        match speed.mode {
            SpeedMode::Interval => self.pace(to_seconds(speed.interval_ms.max(1))),
            SpeedMode::Cps if speed.cps > 0.0 => {
                let seconds = self.short_decimal(1.0 / speed.cps);
                format!("{} {seconds} s", self.every.to_lowercase())
            }
            SpeedMode::Cps => String::new(),
            SpeedMode::Random => {
                let middle = (speed.min_ms.max(1) as f64 + speed.max_ms.max(1) as f64) / 2000.0;
                format!("~{}", self.pace(middle))
            }
        }
    }

    /// La velocidad elegida en pocas palabras: `Cada 30 s`, `10 por segundo`.
    pub fn speed_text(&self, speed: &Speed) -> String {
        let seconds = |ms: u64| self.short_decimal(to_seconds(ms));
        match speed.mode {
            SpeedMode::Interval if speed.interval_ms < 1000 => {
                self.pace(to_seconds(speed.interval_ms.max(1)))
            }
            SpeedMode::Interval => format!("{} {} s", self.every, seconds(speed.interval_ms)),
            SpeedMode::Cps => format!("{} {}", self.short_decimal(speed.cps), self.per_second),
            SpeedMode::Random => format!(
                "{} {} {} {} s",
                self.between,
                seconds(speed.min_ms),
                self.and,
                seconds(speed.max_ms)
            ),
        }
    }

    /// Cuánto falta, como frase suelta: `Siguiente en 12 s`.
    pub fn countdown(&self, seconds: u64) -> String {
        let text = format!("{} {seconds} s", self.next_in);
        let mut chars = text.chars();
        chars.next().map_or_else(String::new, |first| {
            first.to_uppercase().chain(chars).collect()
        })
    }

    /// Separa los millares: `12.345` en español, `12,345` en inglés.
    pub fn grouped(&self, value: u64) -> String {
        let digits = value.to_string();
        let mut text = String::new();
        for (i, digit) in digits.chars().enumerate() {
            if i > 0 && (digits.len() - i).is_multiple_of(3) {
                text.push(if self.decimal_comma { '.' } else { ',' });
            }
            text.push(digit);
        }
        text
    }

    /// Sin ceros de más y con tres decimales como mucho: `0,1`, `2,5`, `10`.
    pub fn short_decimal(&self, value: f64) -> String {
        let text = self.decimal(value, 3);
        text.trim_end_matches('0')
            .trim_end_matches(['.', ','])
            .to_string()
    }
}

/// Los tiempos se guardan en milisegundos exactos y se muestran en segundos.
pub fn to_seconds(ms: u64) -> f64 {
    ms as f64 / 1000.0
}

pub fn to_ms(seconds: f64) -> u64 {
    (seconds * 1000.0).round() as u64
}

/// Acepta coma o punto como separador decimal en los dos idiomas.
pub fn parse_number(text: &str) -> Option<f64> {
    text.trim()
        .replace(',', ".")
        .parse()
        .ok()
        .filter(|v: &f64| v.is_finite())
}

/// Horas, minutos y segundos: `1:02:03`.
pub fn clock(seconds: u64) -> String {
    let (h, m, s) = (seconds / 3600, seconds / 60 % 60, seconds % 60);
    format!("{h}:{m:02}:{s:02}")
}
