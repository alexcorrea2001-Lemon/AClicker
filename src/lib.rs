//! AClicker: autoclicker ligero y portable para Windows.

#[cfg(not(windows))]
compile_error!("AClicker solo funciona en Windows");

pub mod clicker;
pub mod config;
pub mod controller;
pub mod i18n;
pub mod input;
pub mod system;
pub mod ui;
pub mod updater;
