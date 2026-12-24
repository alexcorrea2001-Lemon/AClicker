# AClicker, versión básica: plan de implementación

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** un `aclicker.exe` portable que hace clics según la configuración elegida y que siempre se detiene al instante.

**Architecture:** la lógica de tiempos es pura y se prueba sin Windows. El motor vive en su propio hilo y espera a la vez el siguiente clic y la orden de parada. Los atajos tienen otro hilo y actúan sobre el motor sin pasar por la ventana. La biblioteca de dibujo solo se nombra en `src/ui`.

**Tech Stack:** Rust 1.97.1, egui 0.34, copia corregida de `egui_software_backend` 0.0.3, `windows-sys`, `serde` y `toml`.

**Spec:** `docs/superpowers/specs/2026-12-23-version-basica-design.md`

## Global Constraints

- Windows 10 y 11, x64. Un solo .exe, sin runtimes externos ni conexión a Internet.
- Licencia GPL-3.0. Todas las dependencias deben ser compatibles.
- Intervalo de 1 ms a 24 h. CPS de 0,01 a 1000. Cantidad desde 1.
- F6 inicia y detiene; F8 es la emergencia y nunca inicia. No pueden coincidir.
- Sin atajo de emergencia activo no se puede iniciar.
- Nunca hace clic sobre su propia ventana ni empieza solo al abrirse.
- Ningún clic nuevo pasados 50 ms de la parada. CPU en reposo menor del 1 %. RAM menor de 50 MB. Ejecutable menor de 10 MB.
- Interfaz en español e inglés; si Windows no está en español, inglés.

## Review Focus

1. **Botones del ratón intercambiados (zurdos):** «clic izquierdo» debe seguir siendo el clic principal. Tarea 4.
2. **Pantalla bloqueada o aviso de administrador durante la ejecución:** se detiene y lo explica, sin insistir. Tarea 3.
3. **Equipo suspendido o muy cargado:** al volver no lanza una ráfaga de clics atrasados. Tarea 2.
4. **Unidad USB de solo lectura:** los cambios se guardan en la carpeta del usuario y se recuperan al volver a abrir. Tarea 1.
5. **Configuración escrita a mano con valores imposibles:** no se cierra ni la borra; guarda copia, usa los valores iniciales y avisa. Tarea 1.

---

### Task 0: Base del repositorio

**Files:** `LICENSE`, `README.md`, `PROJECT.md`, `CHANGELOG.md`, `CONTRIBUTING.md`, `.gitignore`, `Cargo.toml`, `rust-toolchain.toml`, `.cargo/config.toml`, `deny.toml`, `src/main.rs`, `src/lib.rs`, `.github/workflows/build.yml`, `.github/workflows/release.yml`

- [ ] `build.yml` en `windows-latest`: formato, clippy con `-D warnings`, pruebas, compilación release y artefacto con el .exe y su SHA-256. Trabajo aparte para licencias con `cargo-deny`.
- [ ] `release.yml` con etiquetas `v*`: compila, calcula SHA-256 y publica la versión.
- [ ] Compilar en local y subir a `main`.

### Task 1: Configuración

**Files:** Create `src/config.rs`; Test `tests/config_tests.rs`

**Interfaces — Produces:**
```rust
pub enum Button { Left, Right, Middle }
pub enum SpeedMode { Interval, Cps, Random }
pub struct Speed { pub mode: SpeedMode, pub interval_ms: u64, pub cps: f64, pub min_ms: u64, pub max_ms: u64 }
pub enum RepeatMode { Infinite, Duration, Count }
pub struct Repeat { pub mode: RepeatMode, pub seconds: u64, pub count: u64 }
pub enum PositionMode { Cursor, Fixed }
pub struct Position { pub mode: PositionMode, pub point: Option<(i32, i32)> }
pub struct Hotkey { pub ctrl: bool, pub alt: bool, pub shift: bool, pub key: Key }  // Display y FromStr: "Ctrl+Alt+K"
pub enum Theme { System, Light, Dark }
pub enum Language { System, Es, En }
pub struct Config { pub button, pub speed, pub repeat, pub position, pub hotkeys: Hotkeys, pub theme, pub language }
pub enum ConfigError { Interval, Cps, RandomRange, RandomOrder, Duration, Count, NoPoint, SameHotkey }
impl Config { pub fn validate(&self) -> Result<(), ConfigError> }
pub struct Store { pub path: PathBuf, pub portable: bool }
pub struct Loaded { pub config: Config, pub store: Store, pub damaged: bool }
pub fn load(exe_dir: &Path, user_dir: &Path) -> Loaded
impl Store { pub fn save(&self, c: &Config) -> io::Result<()> }
```

- [ ] Pruebas: `defaults_match_the_design` (izquierdo, 100 ms, sin límite, cursor, F6, F8, sistema); `every_field_survives_a_round_trip`; `limits` (0 ms, 24 h + 1 ms, 1000,1 CPS, NaN, 0 clics y mínimo mayor que máximo fallan); `same_hotkeys_are_rejected`; `plain_letters_need_a_modifier`; `f12_is_rejected` (reservada por Windows); `portable_when_the_folder_is_writable`; `read_only_folder_uses_the_user_folder_and_keeps_changes`; `damaged_file_is_backed_up` (`aclicker.toml.bak`); `out_of_range_values_count_as_damaged`; `missing_fields_use_defaults`.
- [ ] Verlas fallar, implementar, verlas pasar, commit.

### Task 2: Planificador

**Files:** Create `src/clicker/mod.rs`, `src/clicker/scheduler.rs`; Test `tests/scheduler_tests.rs`

**Interfaces — Consumes:** `Config`. **Produces:**
```rust
pub enum Pace { Fixed(Duration), Random { min: Duration, max: Duration } }
pub enum Limit { None, Time(Duration), Count(u64) }
pub struct Plan { pub pace: Pace, pub limit: Limit }
impl Plan { pub fn from_config(c: &Config) -> Result<Plan, ConfigError> }
pub enum Step { WaitUntil(Duration), Click, Finished }
impl Scheduler { pub fn new(plan: Plan, seed: u64) -> Self; pub fn step(&self, now: Duration) -> Step; pub fn done(&mut self, now: Duration, counted: bool) }
```
El tiempo es siempre el transcurrido desde el inicio. El primer clic es inmediato. Si va con más de un intervalo de retraso, el siguiente se calcula desde ahora.

- [ ] Pruebas: `ten_cps_for_a_minute_is_600_clicks`; `late_wakeups_do_not_accumulate_drift`; `no_burst_after_a_long_pause`; `count_is_exact`; `skipped_clicks_do_not_count`; `time_limit_stops_on_time` aunque el intervalo sea mayor; `random_intervals_stay_in_range_and_cover_it`; `half_cps_is_two_seconds`.
- [ ] Verlas fallar, implementar, verlas pasar, commit.

### Task 3: Motor

**Files:** Create `src/clicker/engine.rs`, `src/clicker/wait.rs`; Test `tests/engine_tests.rs`

**Interfaces — Consumes:** `Plan`, `Scheduler`. **Produces:**
```rust
pub enum Outcome { Clicked, OwnWindow, Failed(Failure) }
pub enum Failure { Blocked, OffScreen }
pub trait Target: Send { fn click(&mut self) -> Outcome; }
pub enum End { Stopped, Finished, Failed(Failure) }
pub struct Stats { pub running: bool, pub clicks: u64, pub skipped: u64, pub elapsed: Duration, pub end: Option<End> }
impl Engine { pub fn new(on_change: impl Fn() + Send + Sync + 'static) -> Self; pub fn start(&self, plan: Plan, target: Box<dyn Target>) -> bool; pub fn stop(&self); pub fn stats(&self) -> Stats }
```
`stop()` toma el mismo cerrojo que protege cada clic: cuando vuelve, ya no puede salir ninguno. La espera usa un temporizador de alta resolución de Windows más un evento de parada.

- [ ] Pruebas: `no_click_after_stop_returns` a 1 ms, repetida 50 veces; `stop_interrupts_a_long_wait` (intervalo de 1 h, menos de 50 ms); `second_start_is_ignored`; `count_run_finishes_alone_and_keeps_stats`; `failure_ends_the_run`; `ten_cps_is_accurate` (5 s, 2 %); `drop_stops_clicking`; `idle_uses_no_cpu_time`.
- [ ] Verlas fallar, implementar, verlas pasar, commit.

### Task 4: Ratón, atajos y controlador

**Files:** Create `src/input/mod.rs`, `src/input/mouse.rs`, `src/input/hotkeys.rs`, `src/controller.rs`, `src/system/mod.rs`; Test `tests/windows_tests.rs`

**Interfaces — Consumes:** `Engine`, `Target`, `Config`, `Hotkey`. **Produces:**
```rust
pub struct Mouse { pub button: Button, pub point: Option<(i32, i32)> }  // impl Target
pub fn cursor() -> Option<(i32, i32)>;  pub fn on_screen(p: (i32, i32)) -> bool
pub enum Action { Toggle, Emergency }
pub struct Registered { pub toggle: bool, pub emergency: bool }
impl HotkeyThread { pub fn spawn(f: impl Fn(Action) + Send + 'static) -> Self; pub fn set(&self, toggle: Option<Hotkey>, emergency: Option<Hotkey>) -> Registered }
pub enum StartError { Config(ConfigError), NoEmergency, OffScreen }
impl Controller { pub fn new(config: Config, on_change: ...) -> Arc<Self>; pub fn start(&self) -> Result<(), StartError>; pub fn stop(&self); pub fn toggle(&self); pub fn set_config(&self, c: Config); pub fn capture_hotkeys(&self, on: bool) }
pub fn system_is_spanish() -> bool;  pub fn single_instance() -> Option<InstanceGuard>
```

- [ ] Pruebas: `swapped_buttons_keep_the_primary_click`; `press_and_release_travel_together`; `a_click_reaches_a_window`; `own_window_is_skipped`; `missing_monitor_is_reported`; `emergency_taken_by_another_program_blocks_start`; `emergency_never_starts`.
- [ ] Verlas fallar, implementar, verlas pasar, commit.

### Task 5: Ventana

**Files:** Create `vendor/egui_software_backend/`, `src/i18n.rs`, `src/ui/mod.rs`, `src/ui/main_window.rs`, `src/ui/settings_panel.rs`, `assets/icon/`, `build.rs`; Modify `src/main.rs`

**Interfaces — Consumes:** `Controller`, `Store`, `Config`. **Produces:** `pub fn run(loaded: Loaded) -> Result<(), String>`

- [ ] Prueba: `every_text_exists_in_both_languages` y `spanish_and_english_differ`.
- [ ] Ventana según el boceto del diseño; los campos se bloquean durante la ejecución; Ajustes en una segunda vista.
- [ ] Tema del sistema, claro y oscuro. Icono propio y datos de versión en el .exe.
- [ ] En reposo no pide repintados. En marcha, uno cada 200 ms.
- [ ] Comprobar en Wine cada control, los dos idiomas y los dos temas con capturas. Commit.

### Task 6: Documentación y medidas

**Files:** Create `docs/MANUAL.md`, `docs/COMPILATION.md`, `docs/FAQ.md`; Modify `README.md`, `CHANGELOG.md`, `build.yml`

- [ ] `build.yml` abre el .exe en Windows, espera y falla si supera 1 % de CPU, 50 MB de RAM o 10 MB de tamaño.
- [ ] Manual con todos los apartados y los límites del diseño.
- [ ] Rama `version-basica` subida y compilación en verde. Entregar el .exe para probarlo antes de unirlo a `main`.
