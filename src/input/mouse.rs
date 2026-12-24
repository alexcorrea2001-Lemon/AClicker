//! Envío de clics.

use windows_sys::Win32::Foundation::POINT;
use windows_sys::Win32::Graphics::Gdi::{MONITOR_DEFAULTTONULL, MonitorFromPoint};
use windows_sys::Win32::System::Threading::GetCurrentProcessId;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
    INPUT, INPUT_0, INPUT_MOUSE, MOUSEEVENTF_LEFTDOWN, MOUSEEVENTF_LEFTUP, MOUSEEVENTF_MIDDLEDOWN,
    MOUSEEVENTF_MIDDLEUP, MOUSEEVENTF_RIGHTDOWN, MOUSEEVENTF_RIGHTUP, MOUSEINPUT, SendInput,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    GA_ROOT, GetAncestor, GetClassNameW, GetCursorPos, GetSystemMetrics, GetWindowThreadProcessId,
    SM_SWAPBUTTON, SetCursorPos, WindowFromPoint,
};

use crate::clicker::engine::{Failure, Outcome, Target};
use crate::config::Button;

pub struct Mouse {
    pub button: Button,
    /// Punto fijo, o `None` para hacer clic donde esté el cursor.
    pub point: Option<(i32, i32)>,
    /// No hacer clic en la barra de tareas. Al usar el menú de la bandeja el cursor está ahí, y los
    /// clics impedirían volver a abrirlo para detener.
    pub avoid_taskbar: bool,
}

impl Target for Mouse {
    fn click(&mut self) -> Outcome {
        // Con la pantalla bloqueada o un aviso de administrador, Windows no da la posición.
        let Some(current) = cursor() else {
            return Outcome::Failed(Failure::Blocked);
        };
        let place = self.point.unwrap_or(current);
        if self.point.is_some() && !on_screen(place) {
            return Outcome::Failed(Failure::OffScreen);
        }
        if is_own_window(place) || (self.avoid_taskbar && is_taskbar(place)) {
            return Outcome::Skipped;
        }
        if place != current && !move_to(place) {
            return Outcome::Failed(Failure::Blocked);
        }
        if send_click(self.button) {
            Outcome::Clicked
        } else {
            Outcome::Failed(Failure::Blocked)
        }
    }
}

pub fn cursor() -> Option<(i32, i32)> {
    let mut p = POINT { x: 0, y: 0 };
    // SAFETY: `p` es válido durante la llamada.
    (unsafe { GetCursorPos(&mut p) } != 0).then_some((p.x, p.y))
}

pub fn on_screen((x, y): (i32, i32)) -> bool {
    // SAFETY: sin punteros.
    !unsafe { MonitorFromPoint(POINT { x, y }, MONITOR_DEFAULTTONULL) }.is_null()
}

fn is_own_window((x, y): (i32, i32)) -> bool {
    let mut process = 0;
    // SAFETY: `process` es válido durante la llamada; una ventana nula deja el valor en 0.
    unsafe {
        let window = WindowFromPoint(POINT { x, y });
        if !window.is_null() {
            GetWindowThreadProcessId(window, &mut process);
        }
        process == GetCurrentProcessId()
    }
}

fn is_taskbar((x, y): (i32, i32)) -> bool {
    let mut name = [0u16; 64];
    // SAFETY: `name` admite la longitud indicada; con una ventana nula se devuelve 0.
    let length = unsafe {
        let window = GetAncestor(WindowFromPoint(POINT { x, y }), GA_ROOT);
        GetClassNameW(window, name.as_mut_ptr(), name.len() as i32)
    };
    is_taskbar_class(&String::from_utf16_lossy(&name[..length.max(0) as usize]))
}

/// Barra principal, las de otros monitores y el panel de iconos ocultos de Windows 10 y 11.
pub fn is_taskbar_class(name: &str) -> bool {
    matches!(
        name,
        "Shell_TrayWnd"
            | "Shell_SecondaryTrayWnd"
            | "NotifyIconOverflowWindow"
            | "TopLevelWindowForOverflowXamlIsland"
    )
}

fn move_to(place: (i32, i32)) -> bool {
    // Al cruzar entre monitores con distinta escala, Windows puede quedarse corto la primera vez.
    for _ in 0..2 {
        // SAFETY: sin punteros.
        if unsafe { SetCursorPos(place.0, place.1) } == 0 {
            return false;
        }
        if cursor() == Some(place) {
            break;
        }
    }
    true
}

/// Eventos de pulsar y soltar. `swapped` indica que Windows tiene los botones intercambiados.
pub fn events(button: Button, swapped: bool) -> (u32, u32) {
    match (button, swapped) {
        (Button::Left, false) | (Button::Right, true) => (MOUSEEVENTF_LEFTDOWN, MOUSEEVENTF_LEFTUP),
        (Button::Right, false) | (Button::Left, true) => {
            (MOUSEEVENTF_RIGHTDOWN, MOUSEEVENTF_RIGHTUP)
        }
        (Button::Middle, _) => (MOUSEEVENTF_MIDDLEDOWN, MOUSEEVENTF_MIDDLEUP),
    }
}

/// Pulsa y suelta en una sola operación, para que el botón nunca quede pulsado.
pub fn send_click(button: Button) -> bool {
    // SAFETY: sin punteros.
    let (down, up) = events(button, unsafe { GetSystemMetrics(SM_SWAPBUTTON) } != 0);
    let inputs = [down, up].map(|flags| INPUT {
        r#type: INPUT_MOUSE,
        Anonymous: INPUT_0 {
            mi: MOUSEINPUT {
                dx: 0,
                dy: 0,
                mouseData: 0,
                dwFlags: flags,
                time: 0,
                dwExtraInfo: 0,
            },
        },
    });
    // SAFETY: `inputs` tiene dos elementos del tamaño indicado.
    unsafe { SendInput(2, inputs.as_ptr(), size_of::<INPUT>() as i32) == 2 }
}
