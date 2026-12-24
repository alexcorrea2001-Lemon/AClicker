//! Icono junto al reloj, con su menú. Vive en un hilo propio y no toca la ventana directamente.

use std::cell::Cell;
use std::ptr::{null, null_mut};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicIsize, Ordering::SeqCst};
use std::sync::mpsc::{Receiver, channel};
use std::thread;
use std::time::Duration;

use windows_sys::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::UI::Shell::{
    NIF_ICON, NIF_MESSAGE, NIF_SHOWTIP, NIF_TIP, NIM_ADD, NIM_DELETE, NIM_MODIFY, NIM_SETVERSION,
    NIN_SELECT, NOTIFYICON_VERSION_4, NOTIFYICONDATAW, Shell_NotifyIconW,
};
use windows_sys::Win32::UI::WindowsAndMessaging::*;

use super::wide;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Command {
    Open = 1,
    Start,
    Stop,
    Quit,
}

/// Lo que muestra el icono en cada momento.
pub struct Menu {
    pub tip: String,
    /// Orden, texto y si se puede elegir.
    pub items: [(Command, String, bool); 4],
}

const WM_ICON: u32 = WM_APP + 1;
const WM_REFRESH: u32 = WM_APP + 2;
/// Intro o espacio sobre el icono (NIN_KEYSELECT).
const KEY_SELECT: u32 = NIN_SELECT + 1;
/// Identificador del icono dentro del .exe.
const EXE_ICON: usize = 1;

pub struct Tray {
    window: isize,
    visible: Arc<AtomicBool>,
    finished: Receiver<()>,
}

struct Context {
    menu: Box<dyn Fn() -> Menu>,
    on_command: Box<dyn Fn(Command)>,
    visible: Arc<AtomicBool>,
    /// Mensaje con el que el Explorador avisa de que se ha reiniciado.
    taskbar_created: u32,
    menu_open: Cell<bool>,
}

impl Tray {
    /// `menu` se consulta al abrir el menú y al refrescar. Ambas funciones se llaman desde el hilo del icono.
    pub fn new(
        menu: impl Fn() -> Menu + Send + 'static,
        on_command: impl Fn(Command) + Send + 'static,
    ) -> Self {
        let visible = Arc::new(AtomicBool::new(false));
        let shared = visible.clone();
        let (ready, is_ready) = channel();
        let (done, finished) = channel();
        thread::spawn(move || {
            let context = Box::new(Context {
                menu: Box::new(menu),
                on_command: Box::new(on_command),
                visible: shared,
                // SAFETY: el texto termina en cero.
                taskbar_created: unsafe { RegisterWindowMessageW(wide("TaskbarCreated").as_ptr()) },
                menu_open: Cell::new(false),
            });
            // SAFETY: `context` vive hasta que acaba el bucle, y la ventana se destruye antes.
            unsafe {
                let window = create_window(&context);
                if !window.is_null() {
                    add_icon(window, &context);
                }
                let _ = ready.send(window as isize);
                let mut m: MSG = std::mem::zeroed();
                while !window.is_null() && GetMessageW(&mut m, null_mut(), 0, 0) > 0 {
                    DispatchMessageW(&m);
                }
            }
            drop(context);
            let _ = done.send(());
        });
        Self {
            window: is_ready.recv().unwrap_or_default(),
            visible,
            finished,
        }
    }

    /// Falso si Windows no ha aceptado el icono: ocultar la ventana la dejaría sin forma de volver.
    pub fn visible(&self) -> bool {
        self.visible.load(SeqCst)
    }

    /// Para avisar desde otros hilos de que el estado ha cambiado. Ver [`refresh`].
    pub fn id(&self) -> isize {
        self.window
    }
}

/// Actualiza el texto del icono. No espera, y no hace nada si el icono ya no existe.
pub fn refresh(id: &AtomicIsize) {
    let window = id.load(SeqCst);
    if window != 0 {
        // SAFETY: sin punteros; un identificador antiguo solo hace que falle.
        unsafe { PostMessageW(window as HWND, WM_REFRESH, 0, 0) };
    }
}

impl Drop for Tray {
    fn drop(&mut self) {
        // SAFETY: sin punteros.
        unsafe { PostMessageW(self.window as HWND, WM_CLOSE, 0, 0) };
        // Hay que esperar a que quite el icono, pero nunca bloquear el cierre del programa.
        let _ = self.finished.recv_timeout(Duration::from_millis(500));
    }
}

unsafe fn create_window(context: &Context) -> HWND {
    let class = wide("AClickerBandeja");
    unsafe {
        let instance = GetModuleHandleW(null());
        let mut c: WNDCLASSW = std::mem::zeroed();
        c.lpfnWndProc = Some(on_message);
        c.hInstance = instance;
        c.lpszClassName = class.as_ptr();
        RegisterClassW(&c);
        // Oculta, pero normal: las ventanas de solo mensajes no reciben «TaskbarCreated».
        let window = CreateWindowExW(
            WS_EX_TOOLWINDOW,
            class.as_ptr(),
            class.as_ptr(),
            WS_POPUP,
            0,
            0,
            0,
            0,
            null_mut(),
            null_mut(),
            instance,
            null(),
        );
        if !window.is_null() {
            SetWindowLongPtrW(window, GWLP_USERDATA, context as *const Context as isize);
        }
        window
    }
}

unsafe fn icon_data(window: HWND, context: &Context) -> NOTIFYICONDATAW {
    unsafe {
        let mut data: NOTIFYICONDATAW = std::mem::zeroed();
        data.cbSize = size_of::<NOTIFYICONDATAW>() as u32;
        data.hWnd = window;
        data.uID = 1;
        data.uFlags = NIF_MESSAGE | NIF_ICON | NIF_TIP | NIF_SHOWTIP;
        data.uCallbackMessage = WM_ICON;
        data.hIcon = LoadImageW(
            GetModuleHandleW(null()),
            EXE_ICON as *const u16,
            IMAGE_ICON,
            GetSystemMetrics(SM_CXSMICON),
            GetSystemMetrics(SM_CYSMICON),
            LR_SHARED,
        );
        if data.hIcon.is_null() {
            data.hIcon = LoadIconW(null_mut(), IDI_APPLICATION);
        }
        let tip = (context.menu)().tip;
        // El último hueco queda a cero.
        let room = data.szTip.len() - 1;
        for (to, from) in data.szTip[..room].iter_mut().zip(tip.encode_utf16()) {
            *to = from;
        }
        data
    }
}

unsafe fn add_icon(window: HWND, context: &Context) {
    unsafe {
        let mut data = icon_data(window, context);
        let added = Shell_NotifyIconW(NIM_ADD, &data) != 0;
        if added {
            data.Anonymous.uVersion = NOTIFYICON_VERSION_4;
            Shell_NotifyIconW(NIM_SETVERSION, &data);
        }
        context.visible.store(added, SeqCst);
    }
}

unsafe fn show_menu(window: HWND, context: &Context, at: (i32, i32)) {
    if context.menu_open.replace(true) {
        return;
    }
    unsafe {
        let menu = CreatePopupMenu();
        for (command, text, enabled) in (context.menu)().items {
            if command == Command::Quit {
                AppendMenuW(menu, MF_SEPARATOR, 0, null());
            }
            let state = if enabled { MF_ENABLED } else { MF_GRAYED };
            AppendMenuW(
                menu,
                MF_STRING | state,
                command as usize,
                wide(&text).as_ptr(),
            );
        }
        SetMenuDefaultItem(menu, Command::Open as u32, 0);
        // Sin esto, el menú no se cierra al pulsar fuera.
        SetForegroundWindow(window);
        let flags = TPM_RETURNCMD | TPM_NONOTIFY | TPM_RIGHTBUTTON;
        let chosen = TrackPopupMenu(menu, flags, at.0, at.1, 0, window, null());
        PostMessageW(window, WM_NULL, 0, 0);
        DestroyMenu(menu);
        context.menu_open.set(false);
        let commands = [Command::Open, Command::Start, Command::Stop, Command::Quit];
        if let Some(command) = commands.into_iter().find(|c| *c as i32 == chosen) {
            (context.on_command)(command);
        }
    }
}

unsafe extern "system" fn on_message(h: HWND, m: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    unsafe {
        let context = GetWindowLongPtrW(h, GWLP_USERDATA) as *const Context;
        // Durante la creación de la ventana todavía no está.
        let Some(context) = context.as_ref() else {
            return DefWindowProcW(h, m, w, l);
        };
        match m {
            WM_ICON => match (l & 0xffff) as u32 {
                NIN_SELECT | KEY_SELECT => (context.on_command)(Command::Open),
                WM_CONTEXTMENU => {
                    // Dos coordenadas de 16 bits con signo.
                    let at = (w as u16 as i16 as i32, (w >> 16) as u16 as i16 as i32);
                    show_menu(h, context, at);
                }
                _ => {}
            },
            WM_REFRESH => {
                Shell_NotifyIconW(NIM_MODIFY, &icon_data(h, context));
            }
            WM_CLOSE => {
                DestroyWindow(h);
            }
            WM_DESTROY => {
                Shell_NotifyIconW(NIM_DELETE, &icon_data(h, context));
                context.visible.store(false, SeqCst);
                SetWindowLongPtrW(h, GWLP_USERDATA, 0);
                PostQuitMessage(0);
            }
            _ if m == context.taskbar_created => add_icon(h, context),
            _ => return DefWindowProcW(h, m, w, l),
        }
        0
    }
}
