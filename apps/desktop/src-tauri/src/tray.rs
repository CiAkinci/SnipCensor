use crate::state::{changed, lock, show_window, state};
use std::sync::atomic::Ordering;
use tauri::menu::{CheckMenuItem, Menu, MenuItem, PredefinedMenuItem};
use tauri::tray::TrayIconBuilder;
use tauri::{AppHandle, Manager, Wry};

struct TrayItems {
    status: MenuItem<Wry>,
    capture: MenuItem<Wry>,
    open: MenuItem<Wry>,
    paste: MenuItem<Wry>,
    folders: CheckMenuItem<Wry>,
    clipboard: CheckMenuItem<Wry>,
    pause: CheckMenuItem<Wry>,
    window: MenuItem<Wry>,
    quit: MenuItem<Wry>,
}

pub fn create(app: &AppHandle) -> tauri::Result<()> {
    let item = |id: &str, on: bool| MenuItem::with_id(app, id, "", on, None::<&str>);
    let check = |id: &str| CheckMenuItem::with_id(app, id, "", true, false, None::<&str>);
    let items = TrayItems {
        status: item("status", false)?,
        capture: item("capture", snipcensor_platform::capture::supported())?,
        open: item("open", true)?,
        paste: item("paste", true)?,
        folders: check("folders")?,
        clipboard: check("clipboard")?,
        pause: check("pause")?,
        window: item("window", true)?,
        quit: item("quit", true)?,
    };
    let line = || PredefinedMenuItem::separator(app);
    let menu = Menu::with_items(
        app,
        &[
            &items.status,
            &line()?,
            &items.capture,
            &items.open,
            &items.paste,
            &line()?,
            &items.folders,
            &items.clipboard,
            &items.pause,
            &line()?,
            &items.window,
            &items.quit,
        ],
    )?;
    app.manage(items);
    TrayIconBuilder::with_id("main")
        .icon_templated(tauri::include_image!("icons/tray.png"))
        .tooltip("SnipCensor")
        .menu(&menu)
        .on_menu_event(|app, e| on_menu(app, e.id().as_ref()))
        .build(app)?;
    refresh(app);
    Ok(())
}

fn on_menu(app: &AppHandle, id: &str) {
    let s = state(app);
    match id {
        "capture" => crate::commands::capture(app),
        "open" => {
            show_window(app);
            crate::commands::open_dialog(app);
        }
        "paste" => {
            show_window(app);
            let _ = crate::commands::paste(app);
        }
        "window" => show_window(app),
        "folders" | "clipboard" => {
            let missing_folder = {
                let mut settings = lock(&s.settings);
                if id == "clipboard" {
                    settings.watch_clipboard = !settings.watch_clipboard;
                    false
                } else if settings.folders.is_empty() {
                    true
                } else {
                    settings.watch_folders = !settings.watch_folders;
                    false
                }
            };
            if missing_folder {
                show_window(app); // a folder has to be chosen first
            }
            crate::commands::settings_changed(app);
        }
        "pause" => crate::commands::set_paused_state(app, !s.paused.load(Ordering::SeqCst)),
        "quit" => app.exit(0),
        _ => {}
    }
    changed(app);
}

/// Bring labels and check marks in line with the current state.
pub fn refresh(app: &AppHandle) {
    let Some(t) = app.try_state::<TrayItems>() else {
        return;
    };
    let s = state(app);
    let settings = lock(&s.settings).clone();
    let paused = s.paused.load(Ordering::SeqCst);
    let tr = crate::i18n::is_turkish(app);
    let say = |en: &'static str, turkish: &'static str| if tr { turkish } else { en };
    let watching =
        (settings.watch_folders && !settings.folders.is_empty()) || settings.watch_clipboard;
    let status = if paused {
        say("Paused", "Duraklatıldı")
    } else if watching {
        say("Watching for screenshots", "Ekran görüntüleri izleniyor")
    } else {
        say("Ready", "Hazır")
    };
    let _ = t.status.set_text(status);
    let _ = t.capture.set_text(format!(
        "{}\t{}",
        say("Private capture", "Özel yakalama"),
        pretty(&settings.shortcut)
    ));
    let _ = t.open.set_text(say("Open image…", "Görsel aç…"));
    let _ = t
        .paste
        .set_text(say("Paste from clipboard", "Panodan yapıştır"));
    let _ = t.folders.set_text(say(
        "Watch screenshot folder",
        "Ekran görüntüsü klasörünü izle",
    ));
    let _ = t
        .folders
        .set_checked(settings.watch_folders && !settings.folders.is_empty());
    let _ = t
        .clipboard
        .set_text(say("Watch clipboard images", "Panodaki görselleri izle"));
    let _ = t.clipboard.set_checked(settings.watch_clipboard);
    let _ = t.pause.set_text(say("Pause watching", "İzlemeyi duraklat"));
    let _ = t.pause.set_checked(paused);
    let _ = t
        .window
        .set_text(say("Show SnipCensor", "SnipCensor'ı göster"));
    let _ = t.quit.set_text(say("Quit", "Çık"));
}

fn pretty(shortcut: &str) -> String {
    if cfg!(target_os = "macos") {
        shortcut
            .replace("CmdOrCtrl", "⌘")
            .replace("Shift", "⇧")
            .replace("Alt", "⌥")
            .replace("Ctrl", "⌃")
            .replace('+', "")
    } else {
        shortcut.replace("CmdOrCtrl", "Ctrl")
    }
}
