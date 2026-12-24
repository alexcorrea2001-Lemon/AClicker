//! Atajos globales, en un hilo propio para que respondan aunque la ventana esté ocupada.

use std::ptr::null_mut;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::thread::{self, JoinHandle};

use windows_sys::Win32::System::Threading::GetCurrentThreadId;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
    MOD_ALT, MOD_CONTROL, MOD_NOREPEAT, MOD_SHIFT, RegisterHotKey, UnregisterHotKey, VK_F1,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    GetMessageW, MSG, PM_NOREMOVE, PeekMessageW, PostThreadMessageW, WM_APP, WM_HOTKEY, WM_QUIT,
};

use crate::config::{Hotkey, Key};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    Toggle,
    Emergency,
}

/// Qué atajos ha aceptado Windows. Falla si otro programa ya usa la combinación.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Registered {
    pub toggle: bool,
    pub emergency: bool,
}

struct Request {
    toggle: Option<Hotkey>,
    emergency: Option<Hotkey>,
    reply: Sender<Registered>,
}

pub struct HotkeyThread {
    id: u32,
    requests: Sender<Request>,
    handle: Option<JoinHandle<()>>,
}

const TOGGLE: i32 = 1;
const EMERGENCY: i32 = 2;

impl HotkeyThread {
    pub fn spawn(on_hotkey: impl Fn(Action) + Send + 'static) -> Self {
        let (requests, inbox) = channel();
        let (ready, is_ready) = channel();
        let handle = thread::spawn(move || {
            // SAFETY: crea la cola de mensajes del hilo antes de que nadie le escriba.
            let id = unsafe {
                let mut m: MSG = std::mem::zeroed();
                PeekMessageW(&mut m, null_mut(), 0, 0, PM_NOREMOVE);
                GetCurrentThreadId()
            };
            let _ = ready.send(id);
            listen(&inbox, on_hotkey);
        });
        let id = is_ready.recv().expect("el hilo de atajos no ha arrancado");
        Self {
            id,
            requests,
            handle: Some(handle),
        }
    }

    /// Sustituye los atajos actuales y espera el resultado. `None` deja ese atajo sin efecto.
    pub fn set(&self, toggle: Option<Hotkey>, emergency: Option<Hotkey>) -> Registered {
        let (reply, answer) = channel();
        let request = Request {
            toggle,
            emergency,
            reply,
        };
        if self.requests.send(request).is_err() {
            return Registered::default();
        }
        // SAFETY: sin punteros; el hilo tiene cola de mensajes.
        unsafe { PostThreadMessageW(self.id, WM_APP, 0, 0) };
        answer.recv().unwrap_or_default()
    }
}

impl Drop for HotkeyThread {
    fn drop(&mut self) {
        // SAFETY: sin punteros.
        unsafe { PostThreadMessageW(self.id, WM_QUIT, 0, 0) };
        // Si el último en soltarlo es el propio hilo de atajos, no puede esperarse a sí mismo.
        if let Some(handle) = self.handle.take()
            && handle.thread().id() != thread::current().id()
        {
            let _ = handle.join();
        }
    }
}

fn listen(inbox: &Receiver<Request>, on_hotkey: impl Fn(Action)) {
    // SAFETY: `m` es válido durante cada llamada. GetMessageW devuelve 0 con WM_QUIT.
    unsafe {
        let mut m: MSG = std::mem::zeroed();
        while GetMessageW(&mut m, null_mut(), 0, 0) > 0 {
            match (m.message, m.wParam as i32) {
                (WM_HOTKEY, TOGGLE) => on_hotkey(Action::Toggle),
                (WM_HOTKEY, EMERGENCY) => on_hotkey(Action::Emergency),
                (WM_APP, _) => {
                    for request in inbox.try_iter() {
                        // La emergencia se registra primero: es la que no puede faltar.
                        let emergency = register(EMERGENCY, request.emergency);
                        let toggle = register(TOGGLE, request.toggle);
                        let _ = request.reply.send(Registered { toggle, emergency });
                    }
                }
                _ => {}
            }
        }
        UnregisterHotKey(null_mut(), TOGGLE);
        UnregisterHotKey(null_mut(), EMERGENCY);
    }
}

fn register(id: i32, hotkey: Option<Hotkey>) -> bool {
    // SAFETY: sin punteros; se llama desde el hilo dueño de los atajos.
    unsafe {
        UnregisterHotKey(null_mut(), id);
        let Some(h) = hotkey else { return false };
        let mut modifiers = MOD_NOREPEAT;
        for (on, flag) in [
            (h.ctrl(), MOD_CONTROL),
            (h.alt(), MOD_ALT),
            (h.shift(), MOD_SHIFT),
        ] {
            if on {
                modifiers |= flag;
            }
        }
        let vk = match h.key() {
            Key::F(n) => u32::from(VK_F1) + u32::from(n) - 1,
            // Los códigos de A–Z y 0–9 coinciden con sus caracteres.
            Key::Char(c) => c as u32,
        };
        RegisterHotKey(null_mut(), id, modifiers, vk) != 0
    }
}
