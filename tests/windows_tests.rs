//! Pruebas contra Windows de verdad: mueven el ratón y registran atajos.

use std::ptr::{null, null_mut};
use std::sync::atomic::{AtomicU32, Ordering::SeqCst};
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::thread::sleep;
use std::time::{Duration, Instant};

use aclicker::clicker::engine::{Failure, Outcome, Target};
use aclicker::config::*;
use aclicker::controller::{Controller, StartError};
use aclicker::input::mouse::{self, Mouse};
use aclicker::system;
use aclicker::system::tray::{Command, Menu, Tray};
use windows_sys::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
use windows_sys::Win32::UI::Input::KeyboardAndMouse::*;
use windows_sys::Win32::UI::WindowsAndMessaging::*;

static ONE_AT_A_TIME: Mutex<()> = Mutex::new(());
static DOWN: AtomicU32 = AtomicU32::new(0);
static UP: AtomicU32 = AtomicU32::new(0);

fn alone() -> MutexGuard<'static, ()> {
    ONE_AT_A_TIME.lock().unwrap_or_else(PoisonError::into_inner)
}

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain([0]).collect()
}

fn pump(time: Duration) {
    let t = Instant::now();
    while t.elapsed() < time {
        unsafe {
            let mut m: MSG = std::mem::zeroed();
            while PeekMessageW(&mut m, null_mut(), 0, 0, PM_REMOVE) != 0 {
                DispatchMessageW(&m);
            }
        }
        sleep(Duration::from_millis(2));
    }
}

unsafe extern "system" fn on_message(h: HWND, m: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    match m {
        WM_LBUTTONDOWN => DOWN.fetch_add(1, SeqCst),
        WM_LBUTTONUP => UP.fetch_add(1, SeqCst),
        _ => return unsafe { DefWindowProcW(h, m, w, l) },
    };
    0
}

struct Window(HWND);

impl Window {
    /// Ventana siempre visible en (200, 200)-(400, 400), con el cursor en su centro.
    fn under_the_cursor() -> Self {
        let class = wide("AClickerPrueba");
        let window = unsafe {
            let mut c: WNDCLASSW = std::mem::zeroed();
            c.lpfnWndProc = Some(on_message);
            c.lpszClassName = class.as_ptr();
            RegisterClassW(&c);
            CreateWindowExW(
                WS_EX_TOPMOST | WS_EX_TOOLWINDOW,
                class.as_ptr(),
                null(),
                WS_POPUP | WS_VISIBLE,
                200,
                200,
                200,
                200,
                null_mut(),
                null_mut(),
                null_mut(),
                null(),
            )
        };
        assert!(!window.is_null());
        pump(Duration::from_millis(300));
        assert_ne!(unsafe { SetCursorPos(300, 300) }, 0);
        pump(Duration::from_millis(100));
        Self(window)
    }
}

impl Drop for Window {
    fn drop(&mut self) {
        unsafe { DestroyWindow(self.0) };
    }
}

fn press(vk: u16) {
    for flags in [0, KEYEVENTF_KEYUP] {
        unsafe {
            let mut input: INPUT = std::mem::zeroed();
            input.r#type = INPUT_KEYBOARD;
            input.Anonymous.ki.wVk = vk;
            input.Anonymous.ki.dwFlags = flags;
            assert_eq!(SendInput(1, &input, size_of::<INPUT>() as i32), 1);
        }
        sleep(Duration::from_millis(30));
    }
}

fn wait_for(mut done: impl FnMut() -> bool) -> bool {
    let t = Instant::now();
    while t.elapsed() < Duration::from_secs(2) {
        if done() {
            return true;
        }
        sleep(Duration::from_millis(5));
    }
    false
}

/// Un clic por hora: sirve para comprobar el control sin llenar la pantalla de clics.
fn slow() -> Config {
    let mut c = Config::default();
    c.speed.interval_ms = 3_600_000;
    c
}

#[test]
fn swapped_buttons_keep_the_primary_click() {
    let left = (MOUSEEVENTF_LEFTDOWN, MOUSEEVENTF_LEFTUP);
    let right = (MOUSEEVENTF_RIGHTDOWN, MOUSEEVENTF_RIGHTUP);
    let middle = (MOUSEEVENTF_MIDDLEDOWN, MOUSEEVENTF_MIDDLEUP);
    assert_eq!(mouse::events(Button::Left, false), left);
    assert_eq!(mouse::events(Button::Right, false), right);
    assert_eq!(mouse::events(Button::Left, true), right);
    assert_eq!(mouse::events(Button::Right, true), left);
    assert_eq!(mouse::events(Button::Middle, true), middle);
}

#[test]
fn a_click_reaches_a_window_with_its_release() {
    let _alone = alone();
    let _window = Window::under_the_cursor();
    let (down, up) = (DOWN.load(SeqCst), UP.load(SeqCst));
    assert!(mouse::send_click(Button::Left));
    pump(Duration::from_millis(200));
    assert_eq!(DOWN.load(SeqCst) - down, 1);
    assert_eq!(UP.load(SeqCst) - up, 1);
}

#[test]
fn own_window_is_skipped() {
    let _alone = alone();
    let _window = Window::under_the_cursor();
    let down = DOWN.load(SeqCst);
    let mut at_cursor = Mouse {
        button: Button::Left,
        point: None,
        avoid_taskbar: false,
    };
    assert_eq!(at_cursor.click(), Outcome::Skipped);

    // Con posición fija, además, el cursor no se mueve.
    unsafe { SetCursorPos(10, 10) };
    let mut fixed = Mouse {
        button: Button::Left,
        point: Some((300, 300)),
        avoid_taskbar: false,
    };
    assert_eq!(fixed.click(), Outcome::Skipped);
    assert_eq!(mouse::cursor(), Some((10, 10)));
    pump(Duration::from_millis(100));
    assert_eq!(DOWN.load(SeqCst), down);
}

#[test]
fn the_taskbar_is_recognized() {
    for name in ["Shell_TrayWnd", "Shell_SecondaryTrayWnd"] {
        assert!(mouse::is_taskbar_class(name));
    }
    assert!(!mouse::is_taskbar_class("Notepad"));
    assert!(!mouse::is_taskbar_class(""));
}

#[test]
fn missing_monitor_is_reported() {
    let far = (90_000, 90_000);
    assert!(mouse::on_screen((10, 10)));
    assert!(!mouse::on_screen(far));
    let mut m = Mouse {
        button: Button::Left,
        point: Some(far),
        avoid_taskbar: false,
    };
    assert_eq!(m.click(), Outcome::Failed(Failure::OffScreen));

    let _alone = alone();
    let mut c = slow();
    c.position.mode = PositionMode::Fixed;
    c.position.point = Some(far);
    let controller = Controller::new(c, || {});
    assert_eq!(controller.start(), Err(StartError::OffScreen));
    assert_eq!(controller.last_error(), Some(StartError::OffScreen));
}

#[test]
fn hotkeys_start_and_stop() {
    let _alone = alone();
    let controller = Controller::new(slow(), || {});
    assert_eq!(controller.start(), Ok(()));
    press(VK_F8);
    assert!(wait_for(|| !controller.stats().running), "F8 detiene");
    press(VK_F6);
    assert!(wait_for(|| controller.stats().running), "F6 inicia");
    let before = controller.stats().elapsed;
    press(VK_F6);
    sleep(Duration::from_millis(150));
    let stats = controller.stats();
    assert!(stats.running, "F6 no detiene");
    assert!(stats.elapsed > before, "F6 no vuelve a empezar");
    press(VK_F8);
    assert!(wait_for(|| !controller.stats().running));
}

#[test]
fn the_stop_key_never_starts() {
    let _alone = alone();
    let controller = Controller::new(slow(), || {});
    for _ in 0..3 {
        press(VK_F8);
    }
    sleep(Duration::from_millis(100));
    assert!(!controller.stats().running);
    assert_eq!(controller.stats().end, None);
}

#[test]
fn a_stop_key_taken_by_another_program_blocks_start() {
    let _alone = alone();
    let taken = unsafe { RegisterHotKey(null_mut(), 77, 0, VK_F9 as u32) };
    assert_ne!(taken, 0);
    let mut c = slow();
    c.hotkeys.stop = "F9".parse().unwrap();
    let controller = Controller::new(c, || {});
    assert!(!controller.registered().stop);
    assert!(controller.registered().start);
    assert_eq!(controller.start(), Err(StartError::NoStopHotkey));

    // Al elegir otra tecla, ya se puede iniciar.
    c.hotkeys.stop = "F10".parse().unwrap();
    controller.set_config(c);
    assert!(controller.registered().stop);
    assert_eq!(controller.last_error(), None);
    assert_eq!(controller.start(), Ok(()));
    controller.stop();
    unsafe { UnregisterHotKey(null_mut(), 77) };
}

#[test]
fn choosing_a_hotkey_pauses_them() {
    let _alone = alone();
    let controller = Controller::new(slow(), || {});
    controller.capture_hotkeys(true);
    press(VK_F6);
    sleep(Duration::from_millis(100));
    assert!(!controller.stats().running);
    assert_eq!(controller.start(), Err(StartError::NoStopHotkey));
    controller.capture_hotkeys(false);
    assert_eq!(controller.start(), Ok(()));
}

#[test]
fn a_running_engine_stops_when_hotkeys_are_paused() {
    let _alone = alone();
    let controller = Controller::new(slow(), || {});
    controller.start().unwrap();
    controller.capture_hotkeys(true);
    assert!(
        !controller.stats().running,
        "nunca en marcha sin poder detenerlo"
    );
}

#[test]
fn only_one_copy_runs() {
    let first = system::single_instance();
    assert!(first.is_some());
    assert!(system::single_instance().is_none());
    drop(first);
    assert!(system::single_instance().is_some());
}

#[test]
fn the_tray_icon_comes_and_goes_without_blocking() {
    let menu = || Menu {
        tip: "AClicker: prueba ".repeat(20),
        items: [Command::Open, Command::Start, Command::Stop, Command::Quit]
            .map(|c| (c, format!("{c:?}"), true)),
    };
    for _ in 0..3 {
        let tray = Tray::new(menu, |_| {});
        assert_ne!(tray.id(), 0);
        assert_ne!(unsafe { IsWindow(tray.id() as HWND) }, 0);
        let (id, t) = (tray.id(), Instant::now());
        drop(tray);
        assert!(
            t.elapsed() < Duration::from_millis(400),
            "ha esperado de más"
        );
        assert_eq!(unsafe { IsWindow(id as HWND) }, 0);
    }
}
