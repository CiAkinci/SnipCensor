#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod commands;
#[cfg(feature = "demo")]
mod demo;
mod i18n;
mod session;
mod settings;
mod state;
mod tray;

use settings::Settings;
use snipcensor_ocr::BundledOcr;
use snipcensor_platform::clipboard::{self, ChangeTracker};
use state::AppState;
use std::sync::{Arc, Mutex};
use tauri::{Manager, WindowEvent};

fn main() {
    let app = tauri::Builder::default()
        // Must come first: a second launch only brings the window forward.
        .plugin(tauri_plugin_single_instance::init(|app, _, _| {
            state::show_window(app)
        }))
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .plugin(tauri_plugin_autostart::init(
            tauri_plugin_autostart::MacosLauncher::LaunchAgent,
            None,
        ))
        .invoke_handler(tauri::generate_handler![
            commands::get_state,
            commands::import_image,
            commands::load_sample,
            commands::paste_image,
            commands::choose_image,
            commands::start_capture,
            commands::frame_png,
            commands::close_image,
            commands::export_image,
            commands::update_settings,
            commands::set_paused,
            commands::set_autostart,
            commands::add_folder,
            commands::remove_folder,
            commands::export_profile,
            commands::import_profile,
        ])
        .setup(|app| {
            snipcensor_platform::private_dir::clean_leftovers(&std::env::temp_dir());
            let handle = app.handle().clone();
            let settings_path = app.path().app_config_dir()?.join("settings.json");
            app.manage(AppState {
                engine: BundledOcr::new().ok().map(Arc::new),
                settings: Mutex::new(Settings::load(&settings_path)),
                settings_path,
                sessions: Mutex::default(),
                paused: false.into(),
                capturing: false.into(),
                own_files: Default::default(),
                clipboard: Mutex::new(ChangeTracker::starting_at(clipboard::generation())),
                folder_watch: Mutex::new(None),
                problems: Mutex::default(),
            });
            tray::create(&handle)?;
            commands::register_shortcut(&handle);
            state::sync_folder_watch(&handle);
            state::spawn_clipboard_watch(handle.clone());
            #[cfg(feature = "demo")]
            demo::start(handle);
            Ok(())
        })
        .on_window_event(|window, event| {
            // Closing keeps SnipCensor in the menu bar. Quit is in its menu.
            if let WindowEvent::CloseRequested { api, .. } = event {
                api.prevent_close();
                let _ = window.hide();
            }
        })
        .build(tauri::generate_context!())
        .expect("SnipCensor could not start");

    app.run(|_app, _event| {
        #[cfg(target_os = "macos")]
        if let tauri::RunEvent::Reopen { .. } = _event {
            state::show_window(_app);
        }
    });
}
