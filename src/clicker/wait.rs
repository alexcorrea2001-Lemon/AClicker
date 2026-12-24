//! Espera precisa que se puede interrumpir, sin consumir CPU.

use std::ptr::null;
use std::time::Instant;

use windows_sys::Win32::Foundation::{CloseHandle, HANDLE, WAIT_OBJECT_0};
use windows_sys::Win32::System::Threading::{
    CREATE_WAITABLE_TIMER_HIGH_RESOLUTION, CreateEventW, CreateWaitableTimerExW, INFINITE,
    SetEvent, SetWaitableTimer, TIMER_ALL_ACCESS, WaitForMultipleObjects,
};

pub struct Waiter {
    stop: HANDLE,
    timer: HANDLE,
}

// SAFETY: son identificadores del sistema y todas las funciones usadas admiten varios hilos.
unsafe impl Send for Waiter {}
unsafe impl Sync for Waiter {}

impl Waiter {
    pub fn new() -> Self {
        // SAFETY: sin punteros propios; se comprueba el resultado.
        let (stop, timer) = unsafe {
            let mut timer = CreateWaitableTimerExW(
                null(),
                null(),
                CREATE_WAITABLE_TIMER_HIGH_RESOLUTION,
                TIMER_ALL_ACCESS,
            );
            if timer.is_null() {
                // Windows 10 anterior a la versión 1803: temporizador normal.
                timer = CreateWaitableTimerExW(null(), null(), 0, TIMER_ALL_ACCESS);
            }
            (CreateEventW(null(), 1, 0, null()), timer)
        };
        assert!(
            !stop.is_null() && !timer.is_null(),
            "Windows no ha podido crear el temporizador"
        );
        Self { stop, timer }
    }

    /// Interrumpe la espera actual y todas las siguientes.
    pub fn stop(&self) {
        // SAFETY: el evento vive mientras vive `self`.
        unsafe { SetEvent(self.stop) };
    }

    /// Espera hasta `deadline`. Devuelve falso si se ha pedido parar.
    pub fn until(&self, deadline: Instant) -> bool {
        let left = deadline.saturating_duration_since(Instant::now());
        // Unidades de 100 ns; negativo significa «a partir de ahora».
        let due = -((left.as_nanos() / 100).clamp(1, i64::MAX as u128) as i64);
        let handles = [self.stop, self.timer];
        // SAFETY: `due` y `handles` viven durante las llamadas y ambos identificadores son válidos.
        unsafe {
            if SetWaitableTimer(self.timer, &due, 0, None, null(), 0) == 0 {
                return false;
            }
            WaitForMultipleObjects(2, handles.as_ptr(), 0, INFINITE) != WAIT_OBJECT_0
        }
    }
}

impl Drop for Waiter {
    fn drop(&mut self) {
        // SAFETY: nadie más usa los identificadores.
        unsafe {
            CloseHandle(self.stop);
            CloseHandle(self.timer);
        }
    }
}
