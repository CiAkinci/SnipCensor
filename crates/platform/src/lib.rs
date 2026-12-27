//! Everything that touches the operating system, behind small interfaces.

pub mod capture;
pub mod clipboard;
pub mod folder;
pub mod private_dir;

use serde::Serialize;

/// What this build can do on this machine. Shown in the UI as is, so a
/// feature must only be `true` once it has an implementation.
#[derive(Debug, Clone, Copy, Serialize)]
pub struct Features {
    pub os: &'static str,
    pub private_capture: bool,
    pub folder_watch: bool,
    pub clipboard_watch: bool,
}

pub fn features() -> Features {
    Features {
        os: std::env::consts::OS,
        private_capture: capture::supported(),
        folder_watch: true,
        clipboard_watch: clipboard::generation().is_some(),
    }
}
