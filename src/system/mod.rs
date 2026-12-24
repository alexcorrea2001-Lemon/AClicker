//! Pequeñas consultas a Windows que no son ratón ni teclado.

pub mod tray;

use std::path::PathBuf;
use std::ptr::{null, null_mut};

use windows_sys::Win32::Foundation::{
    CloseHandle, ERROR_ALREADY_EXISTS, GetLastError, HANDLE, HWND,
};
use windows_sys::Win32::Globalization::GetUserDefaultUILanguage;
use windows_sys::Win32::System::Threading::CreateMutexW;
use windows_sys::Win32::UI::Shell::ShellExecuteW;
use windows_sys::Win32::UI::WindowsAndMessaging::{
    FindWindowW, IsIconic, MB_ICONERROR, MessageBoxW, PostMessageW, SPI_GETCLIENTAREAANIMATION,
    SW_HIDE, SW_RESTORE, SW_SHOW, SW_SHOWNORMAL, SetForegroundWindow, ShowWindow, ShowWindowAsync,
    SystemParametersInfoW, WM_CLOSE,
};

/// Título de la ventana. Sirve también para encontrarla desde una segunda copia.
pub const TITLE: &str = "AClicker";
/// Clase que winit da a sus ventanas; evita confundirla con una carpeta llamada AClicker.
const WINDOW_CLASS: &str = "Window Class";

const LANG_SPANISH: u16 = 0x0a;

pub fn system_is_spanish() -> bool {
    // SAFETY: sin punteros. Los 10 bits bajos son el idioma principal.
    unsafe { GetUserDefaultUILanguage() & 0x3ff == LANG_SPANISH }
}

/// Falso si el usuario ha desactivado las animaciones en Windows.
pub fn animations_enabled() -> bool {
    let mut on = 1i32;
    // SAFETY: Windows escribe un BOOL en `on`, que vive durante la llamada.
    unsafe { SystemParametersInfoW(SPI_GETCLIENTAREAANIMATION, 0, (&raw mut on).cast(), 0) };
    on != 0
}

/// Carpeta de datos del usuario, para cuando no se puede escribir junto al ejecutable.
pub fn user_dir() -> PathBuf {
    std::env::var_os("APPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(std::env::temp_dir)
        .join("AClicker")
}

/// Mientras exista, no se puede abrir otra copia en la misma sesión de Windows.
pub struct InstanceGuard(HANDLE);

impl Drop for InstanceGuard {
    fn drop(&mut self) {
        // SAFETY: es el único dueño del identificador.
        unsafe { CloseHandle(self.0) };
    }
}

/// `None` si AClicker ya está abierto.
pub fn single_instance() -> Option<InstanceGuard> {
    let name = wide("Local\\AClicker-e0b1c9f2");
    // SAFETY: `name` termina en cero y vive durante la llamada.
    unsafe {
        let handle = CreateMutexW(null(), 0, name.as_ptr());
        let exists = GetLastError() == ERROR_ALREADY_EXISTS;
        let guard = InstanceGuard(handle);
        (!exists).then_some(guard)
    }
}

fn main_window() -> HWND {
    let (class, title) = (wide(WINDOW_CLASS), wide(TITLE));
    // SAFETY: los textos terminan en cero. También encuentra la ventana si está oculta.
    unsafe { FindWindowW(class.as_ptr(), title.as_ptr()) }
}

/// Muestra la ventana y la trae al frente, aunque sea de otra copia o esté en la bandeja.
pub fn show_window() {
    let window = main_window();
    // SAFETY: sin punteros; las funciones admiten una ventana que ya no exista. La versión «Async» no
    // espera a la ventana, que podría estar esperando a este hilo.
    unsafe {
        let how = if IsIconic(window) != 0 {
            SW_RESTORE
        } else {
            SW_SHOW
        };
        ShowWindowAsync(window, how);
        SetForegroundWindow(window);
    }
}

/// Quita la ventana de la pantalla y de la barra de tareas. El programa sigue abierto.
pub fn hide_window() {
    // SAFETY: sin punteros.
    unsafe { ShowWindow(main_window(), SW_HIDE) };
}

/// Pide a la ventana que se cierre, como si se pulsara su botón.
pub fn close_window() {
    // SAFETY: sin punteros.
    unsafe { PostMessageW(main_window(), WM_CLOSE, 0, 0) };
}

/// Abre una página en el navegador del usuario.
pub fn open_page(url: &str) {
    debug_assert!(url.starts_with("https://"));
    let (verb, url) = (wide("open"), wide(url));
    // SAFETY: los textos terminan en cero y viven durante la llamada.
    unsafe {
        ShellExecuteW(
            null_mut(),
            verb.as_ptr(),
            url.as_ptr(),
            null(),
            null(),
            SW_SHOWNORMAL,
        )
    };
}

pub(crate) fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain([0]).collect()
}

pub fn show_error(message: &str) {
    let (text, title) = (wide(message), wide(TITLE));
    // SAFETY: los textos terminan en cero y viven durante la llamada.
    unsafe { MessageBoxW(null_mut(), text.as_ptr(), title.as_ptr(), MB_ICONERROR) };
}
