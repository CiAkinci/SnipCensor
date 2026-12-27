use crate::session::{Sessions, Source, Status};
use crate::settings::Settings;
use serde::Serialize;
use snipcensor_core::ocr::recognize_with_timeout;
use snipcensor_core::scan::{self, DEFAULT_TIMEOUT};
use snipcensor_core::{redact, verify, Detector, ImageFrame, Mask, OcrEngine, Rect, ScanReport};
use snipcensor_ocr::BundledOcr;
use snipcensor_platform::clipboard::{self, ChangeTracker};
use snipcensor_platform::folder::{FolderWatch, OwnFiles};
use snipcensor_platform::Features;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{Duration, Instant};
use tauri::{AppHandle, Emitter, Manager};
use tauri_plugin_notification::NotificationExt;

pub struct AppState {
    pub engine: Option<Arc<BundledOcr>>,
    pub settings: Mutex<Settings>,
    pub settings_path: PathBuf,
    pub sessions: Mutex<Sessions>,
    pub paused: AtomicBool,
    pub capturing: AtomicBool,
    pub own_files: OwnFiles,
    pub clipboard: Mutex<ChangeTracker>,
    pub folder_watch: Mutex<Option<FolderWatch>>,
    /// Problems the user can fix, by key. Shown until resolved.
    pub problems: Mutex<Problems>,
}

#[derive(Default, Clone, Serialize)]
pub struct Problems {
    pub shortcut: bool,
    pub folder: bool,
    pub permission: bool,
}

#[derive(Serialize)]
pub struct Snapshot {
    settings: Settings,
    features: Features,
    paused: bool,
    capturing: bool,
    autostart: bool,
    ocr_ready: bool,
    problems: Problems,
    sessions: Vec<crate::session::SessionView>,
}

/// A poisoned lock means another thread panicked mid-update. The data here is
/// replaceable, so keep going instead of taking the whole app down.
pub fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

pub fn state(app: &AppHandle) -> &AppState {
    app.state::<AppState>().inner()
}

pub fn snapshot(app: &AppHandle) -> Snapshot {
    use tauri_plugin_autostart::ManagerExt;
    let s = state(app);
    Snapshot {
        settings: lock(&s.settings).clone(),
        features: snipcensor_platform::features(),
        paused: s.paused.load(Ordering::SeqCst),
        capturing: s.capturing.load(Ordering::SeqCst),
        autostart: app.autolaunch().is_enabled().unwrap_or(false),
        ocr_ready: s.engine.is_some(),
        problems: lock(&s.problems).clone(),
        sessions: lock(&s.sessions).views(),
    }
}

/// Tell the window and the tray that something changed.
pub fn changed(app: &AppHandle) {
    crate::tray::refresh(app);
    let _ = app.emit("changed", ());
}

pub fn show_window(app: &AppHandle) {
    if let Some(w) = app.get_webview_window("main") {
        let _ = w.show();
        let _ = w.unminimize();
        let _ = w.set_focus();
    }
}

pub fn detector(app: &AppHandle) -> Result<Detector, String> {
    Detector::new(&lock(&state(app).settings).profile).map_err(|e| e.to_string())
}

/// Queue an image for scanning and return immediately.
pub fn open_image(
    app: &AppHandle,
    source: Source,
    frame: ImageFrame,
    origin: Option<PathBuf>,
    generation: Option<u64>,
) -> u64 {
    let frame = Arc::new(frame);
    let (id, cancel) = lock(&state(app).sessions).add(source, frame.clone(), origin);
    changed(app);
    let app = app.clone();
    std::thread::spawn(move || {
        let s = state(&app);
        let started = Instant::now();
        let result = match &s.engine {
            Some(e) => recognize_with_timeout(e.clone(), frame.clone(), cancel, DEFAULT_TIMEOUT)
                .map_err(|e| e.to_string()),
            None => Err("text recognition could not be started".into()),
        };
        let result = result.and_then(|reading| {
            let name = s.engine.as_ref().map_or("", |e| e.name());
            let report = scan::report(name, &reading, &detector(&app)?, &frame, started.elapsed());
            Ok((reading, report))
        });
        let mut sessions = lock(&s.sessions);
        // Closed while scanning: drop the result.
        let Some(session) = sessions.get_mut(id) else {
            return;
        };
        let mut done = None;
        session.status = match result {
            Ok((reading, report)) => {
                session.reading = Some(reading);
                done = Some(report.clone());
                Status::Ready { report }
            }
            // A failed scan stays a failure. It is never shown as clean.
            Err(reason) => Status::Failed { reason },
        };
        drop(sessions);
        changed(&app);
        if matches!(source, Source::Clipboard | Source::Folder) {
            let copied = match (&done, generation) {
                (Some(report), Some(g)) => auto_copy(&app, &frame, report, g),
                _ => false,
            };
            if copied {
                lock(&s.sessions).close(id);
                changed(&app);
            }
            notify(&app, done.as_ref(), copied);
        }
    });
    id
}

/// Whether a scan is good enough to act on without a human. Anything that is
/// uncertain, or that found nothing, waits for review.
pub fn may_auto_copy(enabled: bool, report: &ScanReport) -> bool {
    enabled && !report.regions.is_empty() && report.warnings.is_empty()
}

fn auto_copy(
    app: &AppHandle,
    frame: &Arc<ImageFrame>,
    report: &ScanReport,
    generation: u64,
) -> bool {
    let s = state(app);
    let (enabled, style) = {
        let settings = lock(&s.settings);
        (settings.auto_copy, settings.mask)
    };
    if !may_auto_copy(enabled, report) || s.paused.load(Ordering::SeqCst) {
        return false;
    }
    let masks: Vec<Mask> = report
        .regions
        .iter()
        .flat_map(|r| {
            r.rects.iter().map(|rect| Mask {
                rect: *rect,
                category: Some(r.category),
            })
        })
        .collect();
    let clean = redact(frame, &masks, style);
    let rects: Vec<Rect> = masks.iter().map(|m| m.rect).collect();
    if !matches!(leftovers(app, clean.clone(), &rects), Ok(l) if l.is_empty()) {
        return false;
    }
    // Hold the tracker so the watcher cannot see our write as a new image.
    let mut tracker = lock(&s.clipboard);
    match clipboard::replace_if_unchanged(&clean, generation) {
        Ok(g) => {
            tracker.ignore(g);
            true
        }
        Err(_) => false,
    }
}

/// Scan the finished image once more.
pub fn leftovers(
    app: &AppHandle,
    img: image::RgbImage,
    covered: &[Rect],
) -> Result<Vec<snipcensor_core::Region>, String> {
    let engine = state(app)
        .engine
        .clone()
        .ok_or("text recognition could not be started")?;
    let frame = Arc::new(ImageFrame::from_rgb(img));
    verify(
        engine,
        frame,
        covered,
        &detector(app)?,
        Default::default(),
        DEFAULT_TIMEOUT,
    )
    .map_err(|e| e.to_string())
}

fn notify(app: &AppHandle, report: Option<&ScanReport>, copied: bool) {
    let tr = crate::i18n::is_turkish(app);
    // Counts only. Notifications are visible on lock screens and in history.
    let body = match (report.map(|r| r.regions.len()), copied, tr) {
        (_, true, false) => "A redacted copy is on the clipboard.".into(),
        (_, true, true) => "Maskelenmiş kopya panoda.".into(),
        (Some(0), _, false) => "No configured matches detected. Review before sharing.".into(),
        (Some(0), _, true) => {
            "Ayarlı kurallarla eşleşme yok. Paylaşmadan önce gözden geçirin.".into()
        }
        (Some(n), _, false) => format!("{n} suggested redactions. Review before sharing."),
        (Some(n), _, true) => format!("{n} maskeleme önerisi. Paylaşmadan önce gözden geçirin."),
        (None, _, false) => "A screenshot could not be scanned. Review it by hand.".into(),
        (None, _, true) => "Ekran görüntüsü taranamadı. Elle gözden geçirin.".into(),
    };
    let _ = app
        .notification()
        .builder()
        .title("SnipCensor")
        .body(body)
        .show();
}

// ---- watching ---------------------------------------------------------------

/// Start or stop the folder watcher to match the settings.
pub fn sync_folder_watch(app: &AppHandle) {
    let s = state(app);
    let mut slot = lock(&s.folder_watch);
    *slot = None; // dropping stops the previous watcher
    let (on, dirs) = {
        let settings = lock(&s.settings);
        (settings.watch_folders, settings.folders.clone())
    };
    let active = on && !dirs.is_empty() && !s.paused.load(Ordering::SeqCst);
    let mut failed = false;
    if active {
        match FolderWatch::start(&dirs, s.own_files.clone()) {
            Ok((watch, rx)) => {
                *slot = Some(watch);
                let app = app.clone();
                // Ends when the watcher is dropped and the channel closes.
                std::thread::spawn(move || {
                    for path in rx {
                        if state(&app).paused.load(Ordering::SeqCst) {
                            continue;
                        }
                        let frame = std::fs::read(&path)
                            .ok()
                            .and_then(|b| ImageFrame::decode(&b).ok());
                        if let Some(frame) = frame {
                            open_image(&app, Source::Folder, frame, Some(path), None);
                        }
                    }
                });
            }
            Err(_) => failed = true,
        }
    }
    lock(&s.problems).folder = failed;
}

/// One long-lived thread. It only ever asks for a change number until the user
/// has switched clipboard watching on.
pub fn spawn_clipboard_watch(app: AppHandle) {
    std::thread::spawn(move || loop {
        std::thread::sleep(Duration::from_millis(600));
        let s = state(&app);
        let on = lock(&s.settings).watch_clipboard && !s.paused.load(Ordering::SeqCst);
        let generation = clipboard::generation();
        let new = {
            let mut tracker = lock(&s.clipboard);
            if on {
                tracker.is_new(generation)
            } else {
                tracker.ignore(generation); // nothing copied while off is picked up later
                false
            }
        };
        if new {
            if let Ok(frame) = clipboard::read_image() {
                open_image(&app, Source::Clipboard, frame, None, generation);
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use snipcensor_core::{Category, Confidence, Region, ScanWarning};

    fn report(regions: usize, warnings: Vec<ScanWarning>) -> ScanReport {
        let r = Region {
            category: Category::Email,
            confidence: Confidence::High,
            rects: vec![Rect::new(0, 0, 5, 5)],
        };
        ScanReport {
            engine: "t",
            regions: vec![r; regions],
            warnings,
            elapsed_ms: 0,
        }
    }

    #[test]
    fn auto_copy_needs_opt_in_matches_and_a_confident_scan() {
        assert!(may_auto_copy(true, &report(2, vec![])));
        assert!(!may_auto_copy(false, &report(2, vec![])));
        assert!(!may_auto_copy(true, &report(0, vec![])));
        for w in [
            ScanWarning::NoText,
            ScanWarning::LowConfidence,
            ScanWarning::TinyText,
        ] {
            assert!(!may_auto_copy(true, &report(2, vec![w])));
        }
    }
}
