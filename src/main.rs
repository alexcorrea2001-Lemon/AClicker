#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use aclicker::{config, system, ui};

fn main() {
    // Sin consola, un fallo grave cerraría la ventana sin explicación.
    std::panic::set_hook(Box::new(|info| system::show_error(&info.to_string())));

    let Some(_only_copy) = system::single_instance() else {
        system::show_existing_window();
        return;
    };
    let exe_dir = std::env::current_exe()
        .ok()
        .and_then(|exe| exe.parent().map(|dir| dir.to_path_buf()))
        .unwrap_or_default();
    let loaded = config::load(&exe_dir, &system::user_dir());
    if let Err(error) = ui::run(loaded) {
        system::show_error(&error);
    }
}
