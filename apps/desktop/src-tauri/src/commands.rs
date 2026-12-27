//! The complete surface the window can reach. File paths are only ever chosen
//! in native dialogs on this side.

use crate::session::{Source, Status};
use crate::settings::Settings;
use crate::state::*;
use serde::{Deserialize, Serialize};
use snipcensor_core::{
    encode_png, redact, scan, Detector, ImageFrame, Mask, Profile, Rect, Region,
};
use snipcensor_platform::capture::{self, CaptureError};
use snipcensor_platform::clipboard;
use std::path::{Path, PathBuf};
use std::sync::atomic::Ordering;
use std::time::Duration;
use tauri::ipc::{InvokeBody, Request, Response};
use tauri::{AppHandle, Manager};
use tauri_plugin_dialog::DialogExt;
use tauri_plugin_global_shortcut::{GlobalShortcutExt, ShortcutState};

type Result<T> = std::result::Result<T, String>;

#[tauri::command]
pub fn get_state(app: AppHandle) -> Snapshot {
    snapshot(&app)
}

// ---- getting images in --------------------------------------------------------

#[tauri::command]
pub fn import_image(app: AppHandle, request: Request<'_>) -> Result<u64> {
    let InvokeBody::Raw(bytes) = request.body() else {
        return Err("expected image data".into());
    };
    let frame = ImageFrame::decode(bytes).map_err(|e| e.to_string())?;
    Ok(open_image(&app, Source::Import, frame, None, None))
}

#[tauri::command]
pub fn load_sample(app: AppHandle) -> Result<u64> {
    let bytes = include_bytes!("../../../../fixtures/synthetic/dashboard.png");
    let frame = ImageFrame::decode(bytes).map_err(|e| e.to_string())?;
    Ok(open_image(&app, Source::Sample, frame, None, None))
}

#[tauri::command]
pub async fn paste_image(app: AppHandle) -> Result<u64> {
    paste(&app)
}

pub fn paste(app: &AppHandle) -> Result<u64> {
    let frame = clipboard::read_image().map_err(|e| e.to_string())?;
    Ok(open_image(app, Source::Import, frame, None, None))
}

#[tauri::command]
pub async fn choose_image(app: AppHandle) {
    open_dialog(&app);
}

pub fn open_dialog(app: &AppHandle) {
    let handle = app.clone();
    app.dialog()
        .file()
        .add_filter("PNG, JPEG", &["png", "jpg", "jpeg"])
        .pick_file(move |f| {
            let Some(path) = f.and_then(|f| f.into_path().ok()) else {
                return;
            };
            match std::fs::read(&path)
                .map_err(|e| e.kind().to_string())
                .and_then(|b| ImageFrame::decode(&b).map_err(|e| e.to_string()))
            {
                Ok(frame) => {
                    open_image(&handle, Source::Import, frame, Some(path), None);
                }
                Err(e) => problem(&handle, &e),
            }
        });
}

fn problem(app: &AppHandle, message: &str) {
    use tauri::Emitter;
    let _ = app.emit("problem", message);
}

#[tauri::command]
pub fn start_capture(app: AppHandle) {
    capture(&app);
}

/// Private Capture. Safe to call from any thread, and ignored while a
/// capture is already in progress.
pub fn capture(app: &AppHandle) {
    let s = state(app);
    if s.capturing.swap(true, Ordering::SeqCst) {
        return;
    }
    changed(app);
    let app = app.clone();
    std::thread::spawn(move || {
        let window = app.get_webview_window("main");
        let was_visible = window
            .as_ref()
            .is_some_and(|w| w.is_visible().unwrap_or(false));
        if let Some(w) = &window {
            let _ = w.hide();
        }
        std::thread::sleep(Duration::from_millis(220)); // let the window fade out
        let result = capture::interactive();
        let s = state(&app);
        s.capturing.store(false, Ordering::SeqCst);
        let mut denied = false;
        match result {
            Ok(Some(frame)) => {
                open_image(&app, Source::Capture, frame, None, None);
                show_window(&app);
            }
            Ok(None) => {
                if was_visible {
                    show_window(&app);
                }
            }
            Err(e) => {
                denied = matches!(e, CaptureError::PermissionDenied);
                if denied {
                    capture::request_permission();
                } else {
                    problem(&app, &e.to_string());
                }
                show_window(&app);
            }
        }
        lock(&s.problems).permission = denied;
        changed(&app);
    });
}

// ---- reviewing ------------------------------------------------------------------

/// The unredacted image for the editor, from memory straight to the window.
#[tauri::command]
pub async fn frame_png(app: AppHandle, id: u64) -> Result<Response> {
    let frame = lock(&state(&app).sessions)
        .get(id)
        .map(|s| s.frame.clone())
        .ok_or("closed")?;
    Ok(Response::new(
        encode_png(frame.pixels()).map_err(|e| e.to_string())?,
    ))
}

#[tauri::command]
pub fn close_image(app: AppHandle, id: u64) {
    lock(&state(&app).sessions).close(id);
    changed(&app);
}

#[derive(Deserialize)]
pub struct ExportRequest {
    id: u64,
    masks: Vec<Mask>,
    /// Suggestions the user switched off on purpose.
    kept: Vec<Rect>,
    target: Target,
    /// The user has seen the warning about readable leftovers.
    confirmed: bool,
}

#[derive(Deserialize, Clone, Copy, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum Target {
    Clipboard,
    File,
}

#[derive(Serialize)]
#[serde(tag = "result", rename_all = "snake_case")]
pub enum ExportResult {
    Done {
        verified: bool,
    },
    /// The finished image was scanned again and these can still be read.
    Leftovers {
        regions: Vec<Region>,
    },
    /// The second scan did not work, so nothing is known about the result.
    Unverified,
    Cancelled,
}

#[tauri::command]
pub async fn export_image(app: AppHandle, req: ExportRequest) -> Result<ExportResult> {
    let s = state(&app);
    let (frame, origin, failed) = {
        let sessions = lock(&s.sessions);
        let session = sessions.get(req.id).ok_or("the image was closed")?;
        let failed = match session.status {
            Status::Scanning => return Err("the scan is still running".into()),
            Status::Failed { .. } => true,
            Status::Ready { .. } => false,
        };
        (session.frame.clone(), session.origin.clone(), failed)
    };
    if failed && req.masks.is_empty() {
        return Err("this image could not be scanned. Cover something by hand first".into());
    }
    let style = lock(&s.settings).mask;
    let clean = redact(&frame, &req.masks, style);
    let mut verified = false;
    if !req.confirmed {
        let covered: Vec<Rect> = req.masks.iter().map(|m| m.rect).chain(req.kept).collect();
        match leftovers(&app, clean.clone(), &covered) {
            Ok(l) if l.is_empty() => verified = true,
            Ok(regions) => return Ok(ExportResult::Leftovers { regions }),
            Err(_) => return Ok(ExportResult::Unverified),
        }
    }
    match req.target {
        Target::Clipboard => {
            let mut tracker = lock(&s.clipboard);
            let g = clipboard::write_image(&clean).map_err(|e| e.to_string())?;
            tracker.ignore(g);
        }
        Target::File => {
            let png = encode_png(&clean).map_err(|e| e.to_string())?;
            let picked = app
                .dialog()
                .file()
                .add_filter("PNG", &["png"])
                .set_file_name("screenshot-redacted.png")
                .blocking_save_file();
            let Some(path) = picked.and_then(|p| p.into_path().ok()) else {
                return Ok(ExportResult::Cancelled);
            };
            if origin.as_deref().is_some_and(|o| same_file(o, &path)) {
                return Err(
                    "choose a different name; SnipCensor does not replace the original".into(),
                );
            }
            s.own_files.add(&path);
            std::fs::write(&path, png).map_err(|e| format!("could not save: {}", e.kind()))?;
        }
    }
    Ok(ExportResult::Done { verified })
}

fn same_file(a: &Path, b: &Path) -> bool {
    match (a.canonicalize(), b.canonicalize()) {
        (Ok(a), Ok(b)) => a == b,
        _ => a == b,
    }
}

// ---- settings ---------------------------------------------------------------------

/// Everything the window may change. Folders are added through a dialog.
#[derive(Deserialize)]
pub struct SettingsUpdate {
    onboarded: bool,
    locale: String,
    profile: Profile,
    mask: snipcensor_core::MaskStyle,
    shortcut: String,
    watch_folders: bool,
    watch_clipboard: bool,
    auto_copy: bool,
}

#[tauri::command]
pub fn update_settings(app: AppHandle, update: SettingsUpdate) -> Result<()> {
    // Reject bad rules before anything is stored.
    let detector = Detector::new(&update.profile).map_err(|e| e.to_string())?;
    let s = state(&app);
    let (profile_changed, shortcut_changed) = {
        let mut cur = lock(&s.settings);
        let changes = (
            cur.profile != update.profile,
            cur.shortcut != update.shortcut,
        );
        *cur = Settings {
            onboarded: update.onboarded,
            locale: update.locale,
            profile: update.profile,
            mask: update.mask,
            shortcut: update.shortcut,
            watch_folders: update.watch_folders,
            folders: cur.folders.clone(),
            watch_clipboard: update.watch_clipboard,
            // Copying automatically only makes sense while watching.
            auto_copy: update.auto_copy && update.watch_clipboard,
        };
        changes
    };
    if profile_changed {
        redetect(&app, &detector);
    }
    if shortcut_changed {
        register_shortcut(&app);
    }
    settings_changed(&app);
    Ok(())
}

pub fn settings_changed(app: &AppHandle) {
    let s = state(app);
    let settings = lock(&s.settings).clone();
    if settings.save(&s.settings_path).is_err() {
        problem(app, "the settings could not be saved");
    }
    sync_folder_watch(app);
    changed(app);
}

/// Apply new rules to open images without reading them again.
fn redetect(app: &AppHandle, detector: &Detector) {
    for s in lock(&state(app).sessions).iter_mut() {
        if let (Some(reading), Status::Ready { report }) = (&s.reading, &mut s.status) {
            let elapsed = Duration::from_millis(report.elapsed_ms);
            *report = scan::report(report.engine, reading, detector, &s.frame, elapsed);
        }
    }
}

pub fn register_shortcut(app: &AppHandle) {
    let s = state(app);
    let shortcut = lock(&s.settings).shortcut.clone();
    let shortcuts = app.global_shortcut();
    let _ = shortcuts.unregister_all();
    let ok = shortcut.is_empty()
        || !capture::supported()
        || shortcuts
            .on_shortcut(shortcut.as_str(), |app, _, e| {
                if e.state() == ShortcutState::Pressed {
                    capture(app);
                }
            })
            .is_ok();
    lock(&s.problems).shortcut = !ok;
}

#[tauri::command]
pub fn set_paused(app: AppHandle, paused: bool) {
    set_paused_state(&app, paused);
}

pub fn set_paused_state(app: &AppHandle, paused: bool) {
    state(app).paused.store(paused, Ordering::SeqCst);
    sync_folder_watch(app);
    changed(app);
}

#[tauri::command]
pub fn set_autostart(app: AppHandle, on: bool) -> Result<()> {
    use tauri_plugin_autostart::ManagerExt;
    let auto = app.autolaunch();
    if on { auto.enable() } else { auto.disable() }
        .map_err(|_| "start at login could not be changed")?;
    changed(&app);
    Ok(())
}

#[tauri::command]
pub async fn add_folder(app: AppHandle) {
    let mut dialog = app.dialog().file();
    if let Some(dir) = snipcensor_platform::folder::default_screenshot_dir() {
        dialog = dialog.set_directory(dir);
    }
    let Some(dir) = dialog
        .blocking_pick_folder()
        .and_then(|d| d.into_path().ok())
    else {
        return;
    };
    {
        let mut settings = lock(&state(&app).settings);
        if !settings.folders.contains(&dir) {
            settings.folders.push(dir);
        }
        settings.watch_folders = true;
    }
    settings_changed(&app);
}

#[tauri::command]
pub fn remove_folder(app: AppHandle, path: PathBuf) {
    {
        let mut settings = lock(&state(&app).settings);
        settings.folders.retain(|f| *f != path);
        settings.watch_folders &= !settings.folders.is_empty();
    }
    settings_changed(&app);
}

#[tauri::command]
pub async fn export_profile(app: AppHandle) -> Result<bool> {
    let profile = lock(&state(&app).settings).profile.for_export();
    let picked = app
        .dialog()
        .file()
        .add_filter("JSON", &["json"])
        .set_file_name("snipcensor-rules.json")
        .blocking_save_file();
    let Some(path) = picked.and_then(|p| p.into_path().ok()) else {
        return Ok(false);
    };
    let json = serde_json::to_vec_pretty(&profile).map_err(|_| "could not save")?;
    std::fs::write(path, json).map_err(|e| format!("could not save: {}", e.kind()))?;
    Ok(true)
}

#[tauri::command]
pub async fn import_profile(app: AppHandle) -> Result<bool> {
    let picked = app
        .dialog()
        .file()
        .add_filter("JSON", &["json"])
        .blocking_pick_file();
    let Some(path) = picked.and_then(|p| p.into_path().ok()) else {
        return Ok(false);
    };
    let meta = std::fs::metadata(&path).map_err(|_| "could not read the file")?;
    if meta.len() > 256 * 1024 {
        return Err("this is not a rules file".into());
    }
    let bytes = std::fs::read(&path).map_err(|_| "could not read the file")?;
    let mut profile: Profile =
        serde_json::from_slice(&bytes).map_err(|_| "this is not a rules file")?;
    let detector = Detector::new(&profile).map_err(|e| e.to_string())?;
    {
        let mut settings = lock(&state(&app).settings);
        // Imported files do not carry literal terms, so keep the user's own.
        if profile.custom_terms.is_empty() {
            profile.custom_terms = settings.profile.custom_terms.clone();
        }
        settings.profile = profile;
    }
    redetect(&app, &detector);
    settings_changed(&app);
    Ok(true)
}
