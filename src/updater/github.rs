//! Consulta por HTTPS con las funciones de Windows, que comprueban el certificado y respetan el proxy del equipo.

use std::ffi::c_void;
use std::ptr::{null, null_mut};

use windows_sys::Win32::Networking::WinHttp::{
    INTERNET_DEFAULT_HTTPS_PORT, WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY, WINHTTP_FLAG_SECURE,
    WINHTTP_QUERY_FLAG_NUMBER, WINHTTP_QUERY_STATUS_CODE, WinHttpCloseHandle, WinHttpConnect,
    WinHttpOpen, WinHttpOpenRequest, WinHttpQueryHeaders, WinHttpReadData, WinHttpReceiveResponse,
    WinHttpSendRequest, WinHttpSetTimeouts,
};

use super::{Version, newest};
use crate::system::wide;

const HOST: &str = "api.github.com";
const PATH: &str = "/repos/alexcorrea2001-Lemon/AClicker/releases?per_page=30";
/// GitHub exige que el programa se identifique. No se envía nada más.
const AGENT: &str = concat!("AClicker/", env!("CARGO_PKG_VERSION"));
const TIMEOUT_MS: i32 = 10_000;
/// Una respuesta normal ocupa unos pocos KB. Con más de esto, algo va mal.
const MAX_BYTES: usize = 2 * 1024 * 1024;

struct Handle(*mut c_void);

impl Handle {
    fn new(raw: *mut c_void) -> Option<Self> {
        (!raw.is_null()).then_some(Self(raw))
    }
}

impl Drop for Handle {
    fn drop(&mut self) {
        // SAFETY: es el único dueño del identificador.
        unsafe { WinHttpCloseHandle(self.0) };
    }
}

/// `None` si no hay conexión, GitHub no responde bien o no hay ninguna versión publicada.
pub fn fetch_newest() -> Option<Version> {
    newest(&get()?)
}

fn get() -> Option<Vec<u8>> {
    let (agent, host, verb, path) = (wide(AGENT), wide(HOST), wide("GET"), wide(PATH));
    // SAFETY: los textos terminan en cero y viven durante las llamadas. Los identificadores se cierran en
    // orden inverso al de creación.
    unsafe {
        let session = Handle::new(WinHttpOpen(
            agent.as_ptr(),
            WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY,
            null(),
            null(),
            0,
        ))?;
        WinHttpSetTimeouts(session.0, TIMEOUT_MS, TIMEOUT_MS, TIMEOUT_MS, TIMEOUT_MS);
        let port = INTERNET_DEFAULT_HTTPS_PORT;
        let connection = Handle::new(WinHttpConnect(session.0, host.as_ptr(), port, 0))?;
        let request = Handle::new(WinHttpOpenRequest(
            connection.0,
            verb.as_ptr(),
            path.as_ptr(),
            null(),
            null(),
            null(),
            WINHTTP_FLAG_SECURE,
        ))?;
        if WinHttpSendRequest(request.0, null(), 0, null(), 0, 0, 0) == 0
            || WinHttpReceiveResponse(request.0, null_mut()) == 0
            || status(&request) != Some(200)
        {
            return None;
        }
        let (mut body, mut chunk) = (Vec::new(), [0u8; 8192]);
        loop {
            let mut read = 0u32;
            let room = chunk.len() as u32;
            if WinHttpReadData(request.0, chunk.as_mut_ptr().cast(), room, &mut read) == 0 {
                return None;
            }
            if read == 0 {
                return Some(body);
            }
            body.extend_from_slice(&chunk[..read as usize]);
            if body.len() > MAX_BYTES {
                return None;
            }
        }
    }
}

fn status(request: &Handle) -> Option<u32> {
    let (mut code, mut size) = (0u32, size_of::<u32>() as u32);
    // SAFETY: `code` y `size` viven durante la llamada y `size` es el tamaño de `code`.
    let ok = unsafe {
        WinHttpQueryHeaders(
            request.0,
            WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER,
            null(),
            (&raw mut code).cast(),
            &mut size,
            null_mut(),
        )
    };
    (ok != 0).then_some(code)
}
