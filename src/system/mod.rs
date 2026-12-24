//! Pequeñas consultas a Windows que no son ratón ni teclado.

use std::path::PathBuf;
use std::ptr::{null, null_mut};

use windows_sys::Win32::Foundation::{CloseHandle, ERROR_ALREADY_EXISTS, GetLastError, HANDLE};
use windows_sys::Win32::Globalization::GetUserDefaultUILanguage;
use windows_sys::Win32::System::Threading::CreateMutexW;
use windows_sys::Win32::UI::WindowsAndMessaging::{
    FindWindowW, IsIconic, MB_ICONERROR, MessageBoxW, SPI_GETCLIENTAREAANIMATION, SW_RESTORE,
    SetForegroundWindow, ShowWindow, SystemParametersInfoW,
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

/// Trae al frente la ventana de la copia que ya estaba abierta.
pub fn show_existing_window() {
    let (class, title) = (wide(WINDOW_CLASS), wide(TITLE));
    // SAFETY: los textos terminan en cero; las funciones admiten una ventana que ya no exista.
    unsafe {
        let window = FindWindowW(class.as_ptr(), title.as_ptr());
        if !window.is_null() {
            if IsIconic(window) != 0 {
                ShowWindow(window, SW_RESTORE);
            }
            SetForegroundWindow(window);
        }
    }
}

fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain([0]).collect()
}

pub fn show_error(message: &str) {
    let (text, title) = (wide(message), wide(TITLE));
    // SAFETY: los textos terminan en cero y viven durante la llamada.
    unsafe { MessageBoxW(null_mut(), text.as_ptr(), title.as_ptr(), MB_ICONERROR) };
}
