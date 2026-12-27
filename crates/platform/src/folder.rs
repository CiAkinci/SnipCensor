//! Screenshot Watch: notice new images in folders the user picked.
//!
//! Read-only by design. Files are never moved, changed or deleted.

use notify::{EventKind, RecommendedWatcher, RecursiveMode, Watcher};
use snipcensor_core::frame::MAX_ENCODED_BYTES;
use std::collections::{HashMap, HashSet, VecDeque};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{sync_channel, Receiver, RecvTimeoutError, SyncSender, TrySendError};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant, SystemTime};

/// Jobs waiting for a scan. More than this is not a person taking
/// screenshots, so further files are skipped and counted.
pub const QUEUE_LIMIT: usize = 8;
const SETTLE: Duration = Duration::from_millis(250);
const GIVE_UP: Duration = Duration::from_secs(10);

#[derive(Debug, thiserror::Error)]
pub enum WatchError {
    #[error("the folder cannot be read")]
    Unreadable,
    #[error("the folder cannot be watched")]
    Failed,
}

/// Files SnipCensor wrote itself.
#[derive(Clone, Default)]
pub struct OwnFiles(Arc<Mutex<VecDeque<PathBuf>>>);

impl OwnFiles {
    pub fn add(&self, path: &Path) {
        let mut q = self.0.lock().expect("own files");
        q.push_back(canonical(path));
        while q.len() > 256 {
            q.pop_front();
        }
    }

    fn contains(&self, path: &Path) -> bool {
        self.0.lock().expect("own files").contains(&canonical(path))
    }
}

fn canonical(path: &Path) -> PathBuf {
    match (
        path.parent().and_then(|p| p.canonicalize().ok()),
        path.file_name(),
    ) {
        (Some(dir), Some(name)) => dir.join(name),
        _ => path.to_path_buf(),
    }
}

/// Stops watching when dropped.
pub struct FolderWatch {
    _watcher: RecommendedWatcher,
    skipped: Arc<Mutex<usize>>,
}

impl FolderWatch {
    /// Watch `dirs` (not their subfolders) and send each new image once.
    pub fn start(dirs: &[PathBuf], own: OwnFiles) -> Result<(Self, Receiver<PathBuf>), WatchError> {
        let (raw_tx, raw_rx) = std::sync::mpsc::channel();
        let mut watcher = notify::recommended_watcher(move |ev: notify::Result<notify::Event>| {
            if let Ok(ev) = ev {
                if matches!(
                    ev.kind,
                    EventKind::Create(_) | EventKind::Modify(_) | EventKind::Any
                ) {
                    for p in ev.paths {
                        let _ = raw_tx.send(p);
                    }
                }
            }
        })
        .map_err(|_| WatchError::Failed)?;
        let mut existing = HashSet::new();
        for dir in dirs {
            for e in std::fs::read_dir(dir)
                .map_err(|_| WatchError::Unreadable)?
                .flatten()
            {
                existing.insert(canonical(&e.path()));
            }
            watcher
                .watch(dir, RecursiveMode::NonRecursive)
                .map_err(|_| WatchError::Failed)?;
        }
        let allowed: Vec<PathBuf> = dirs.iter().filter_map(|d| d.canonicalize().ok()).collect();
        let (tx, rx) = sync_channel(QUEUE_LIMIT);
        let skipped = Arc::new(Mutex::new(0));
        let settle = Settler {
            allowed,
            existing,
            own,
            started: SystemTime::now(),
            tx,
            skipped: skipped.clone(),
        };
        std::thread::Builder::new()
            .name("snipcensor-watch".into())
            .spawn(move || settle.run(raw_rx))
            .map_err(|_| WatchError::Failed)?;
        Ok((
            Self {
                _watcher: watcher,
                skipped,
            },
            rx,
        ))
    }

    pub fn skipped(&self) -> usize {
        *self.skipped.lock().expect("skipped")
    }
}

struct Settler {
    allowed: Vec<PathBuf>,
    /// Everything that was there before, plus everything already reported.
    existing: HashSet<PathBuf>,
    own: OwnFiles,
    started: SystemTime,
    tx: SyncSender<PathBuf>,
    skipped: Arc<Mutex<usize>>,
}

struct Pending {
    size: u64,
    since: Instant,
    first: Instant,
}

impl Settler {
    /// Wait until a file stops growing before reporting it.
    fn run(mut self, raw: Receiver<PathBuf>) {
        let mut pending: HashMap<PathBuf, Pending> = HashMap::new();
        loop {
            match raw.recv_timeout(Duration::from_millis(80)) {
                Ok(p) => {
                    let p = canonical(&p);
                    if self.wanted(&p) && pending.len() < QUEUE_LIMIT * 4 {
                        let now = Instant::now();
                        pending.entry(p).or_insert(Pending {
                            size: 0,
                            since: now,
                            first: now,
                        });
                    }
                }
                Err(RecvTimeoutError::Timeout) => {}
                Err(RecvTimeoutError::Disconnected) => return, // watcher dropped
            }
            let mut ready = Vec::new();
            pending.retain(|path, p| {
                let Some(size) = regular_file_size(path) else {
                    return p.first.elapsed() < Duration::from_secs(1);
                };
                if size != p.size {
                    (p.size, p.since) = (size, Instant::now());
                } else if size > 0 && p.since.elapsed() >= SETTLE {
                    ready.push(path.clone());
                    return false;
                }
                p.first.elapsed() < GIVE_UP
            });
            for path in ready {
                self.existing.insert(path.clone());
                match self.tx.try_send(path) {
                    Ok(()) => {}
                    Err(TrySendError::Full(_)) => *self.skipped.lock().expect("skipped") += 1,
                    Err(TrySendError::Disconnected(_)) => return,
                }
            }
        }
    }

    fn wanted(&self, p: &Path) -> bool {
        let name = p.file_name().and_then(|n| n.to_str()).unwrap_or(".");
        let image = p
            .extension()
            .and_then(|e| e.to_str())
            .is_some_and(|e| ["png", "jpg", "jpeg"].contains(&e.to_ascii_lowercase().as_str()));
        image
            // macOS writes ".Screenshot….png" first and renames it when done.
            && !name.starts_with('.')
            && p.parent().is_some_and(|d| self.allowed.iter().any(|a| a == d))
            && !self.existing.contains(p)
            && !self.own.contains(p)
            && created_after(p, self.started)
    }
}

/// Size of a regular file; `None` for symlinks, folders and oversized files.
fn regular_file_size(p: &Path) -> Option<u64> {
    let m = std::fs::symlink_metadata(p).ok()?;
    (m.is_file() && m.len() <= MAX_ENCODED_BYTES as u64).then_some(m.len())
}

/// An old photo moved into the folder is not a new screenshot.
fn created_after(p: &Path, start: SystemTime) -> bool {
    let Ok(m) = std::fs::symlink_metadata(p) else {
        return false;
    };
    let made = m.created().or_else(|_| m.modified());
    made.is_ok_and(|t| t + Duration::from_secs(5) >= start)
}

/// Where the system saves screenshots, if that can be determined.
pub fn default_screenshot_dir() -> Option<PathBuf> {
    let home = std::env::home_dir()?;
    #[cfg(target_os = "macos")]
    {
        let out = std::process::Command::new("/usr/bin/defaults")
            .args(["read", "com.apple.screencapture", "location"])
            .output()
            .ok();
        let set = out
            .filter(|o| o.status.success())
            .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
            .map(|s| match s.strip_prefix("~/") {
                Some(rest) => home.join(rest),
                None => PathBuf::from(s),
            });
        Some(
            set.filter(|p| p.is_dir())
                .unwrap_or_else(|| home.join("Desktop")),
        )
    }
    #[cfg(not(target_os = "macos"))]
    {
        [home.join("Pictures/Screenshots"), home.join("Pictures")]
            .into_iter()
            .find(|p| p.is_dir())
    }
}
