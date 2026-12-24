//! Aviso de versiones nuevas. Solo consulta GitHub: nunca descarga ni ejecuta nada.

mod github;

use std::fmt;
use std::str::FromStr;
use std::sync::{Arc, Mutex, PoisonError};
use std::thread;

use serde::Deserialize;

pub use github::fetch_newest;

const RELEASES: &str = "https://github.com/alexcorrea2001-Lemon/AClicker/releases";

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Version(u32, u32, u32);

impl Version {
    pub fn installed() -> Self {
        env!("CARGO_PKG_VERSION")
            .parse()
            .expect("versión de Cargo.toml no válida")
    }

    /// Página de esta versión. Se construye aquí: de la respuesta de Internet solo se usan los números.
    pub fn page(&self) -> String {
        format!("{RELEASES}/tag/v{self}")
    }
}

impl FromStr for Version {
    type Err = ();

    /// Acepta `1.2.3` y `v1.2.3`. Lo demás, como `1.2.3-beta`, no se ofrece a nadie.
    fn from_str(text: &str) -> Result<Self, ()> {
        let mut parts = text.strip_prefix('v').unwrap_or(text).split('.');
        let mut next = || {
            parts
                .next()
                .filter(|p| p.bytes().all(|b| b.is_ascii_digit()))
                .and_then(|p| p.parse().ok())
                .ok_or(())
        };
        let version = Self(next()?, next()?, next()?);
        if parts.next().is_some() {
            return Err(());
        }
        Ok(version)
    }
}

impl fmt::Display for Version {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}.{}.{}", self.0, self.1, self.2)
    }
}

#[derive(Deserialize)]
struct Release {
    tag_name: String,
    #[serde(default)]
    draft: bool,
}

/// La versión publicada más alta de la respuesta de GitHub, o `None` si no se entiende.
pub fn newest(json: &[u8]) -> Option<Version> {
    let releases: Vec<Release> = serde_json::from_slice(json).ok()?;
    releases
        .iter()
        .filter(|r| !r.draft)
        .filter_map(|r| r.tag_name.parse().ok())
        .max()
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Status {
    #[default]
    Unknown,
    Checking,
    UpToDate,
    Available(Version),
    Failed,
}

/// Última comprobación hecha en esta sesión.
#[derive(Clone, Default)]
pub struct Updater(Arc<Mutex<Status>>);

impl Updater {
    pub fn status(&self) -> Status {
        *self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn set(&self, status: Status) {
        *self.0.lock().unwrap_or_else(PoisonError::into_inner) = status;
    }

    /// Consulta GitHub en otro hilo y llama a `done` al acabar. Si ya hay una consulta, no hace nada.
    pub fn check(&self, done: impl FnOnce() + Send + 'static) {
        if self.status() == Status::Checking {
            return;
        }
        self.set(Status::Checking);
        let me = self.clone();
        thread::spawn(move || {
            me.set(match fetch_newest() {
                Some(found) if found > Version::installed() => Status::Available(found),
                Some(_) => Status::UpToDate,
                None => Status::Failed,
            });
            done();
        });
    }
}
