//! Plays a script in the real window, so that README media can be recorded and
//! end-to-end checks can run without touching the mouse. Compiled only with `--features demo`.

use tauri::{AppHandle, Manager};

pub fn start(app: AppHandle) {
    let Ok(path) = std::env::var("SNIPCENSOR_DEMO") else {
        return;
    };
    let script = std::fs::read_to_string(path).expect("demo script");
    if std::env::var("SNIPCENSOR_DEMO_THEME").as_deref() == Ok("light") {
        app.set_theme(Some(tauri::Theme::Light));
    }
    // The state the window sees, one JSON line at a time, for end-to-end checks.
    if std::env::var_os("SNIPCENSOR_DEMO_LOG").is_some() {
        let app = app.clone();
        std::thread::spawn(move || loop {
            std::thread::sleep(std::time::Duration::from_millis(250));
            if let Ok(line) = serde_json::to_string(&crate::state::snapshot(&app)) {
                println!("{line}");
            }
        });
    }
    std::thread::spawn(move || {
        std::thread::sleep(std::time::Duration::from_millis(1500));
        if let Some(w) = app.get_webview_window("main") {
            let _ = w.eval(&script);
        }
    });
}
