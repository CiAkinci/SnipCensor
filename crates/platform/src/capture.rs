//! Private Capture: the screenshot goes straight into SnipCensor and never to
//! the clipboard or the screenshots folder.

use snipcensor_core::ImageFrame;

#[derive(Debug, thiserror::Error)]
pub enum CaptureError {
    #[error("private capture is not available on this system yet")]
    Unsupported,
    #[error("screen recording permission is missing")]
    PermissionDenied,
    #[error("the capture could not be completed")]
    Failed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Permission {
    Granted,
    Denied,
    NotNeeded,
}

pub fn supported() -> bool {
    cfg!(target_os = "macos")
}

/// Let the user pick a region or window with the system's own selection UI.
/// `Ok(None)` means the user pressed Escape. Blocks until they are done.
pub fn interactive() -> Result<Option<ImageFrame>, CaptureError> {
    imp::interactive()
}

pub fn permission() -> Permission {
    imp::permission()
}

/// Show the system permission prompt, if it has not been answered yet.
pub fn request_permission() -> bool {
    imp::request_permission()
}

#[cfg(target_os = "macos")]
mod imp {
    use super::*;
    use crate::private_dir::PrivateDir;
    use std::process::{Command, Stdio};

    #[link(name = "CoreGraphics", kind = "framework")]
    extern "C" {
        fn CGPreflightScreenCaptureAccess() -> bool;
        fn CGRequestScreenCaptureAccess() -> bool;
    }

    pub fn permission() -> Permission {
        // SAFETY: no arguments, no preconditions, available since macOS 10.15.
        if unsafe { CGPreflightScreenCaptureAccess() } {
            Permission::Granted
        } else {
            Permission::Denied
        }
    }

    pub fn request_permission() -> bool {
        // SAFETY: as above.
        unsafe { CGRequestScreenCaptureAccess() }
    }

    pub fn interactive() -> Result<Option<ImageFrame>, CaptureError> {
        if permission() == Permission::Denied {
            return Err(CaptureError::PermissionDenied);
        }
        let dir = PrivateDir::new().map_err(|_| CaptureError::Failed)?;
        let file = dir.file("capture.png");
        // -i: system selection UI, -o: no window shadow, -x: no sound.
        // Absolute path: never resolve a helper through PATH.
        let status = Command::new("/usr/sbin/screencapture")
            .args(["-i", "-o", "-x", "-t", "png"])
            .arg(&file)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .map_err(|_| CaptureError::Failed)?;
        let bytes = match std::fs::read(&file) {
            Ok(b) => b,
            Err(_) if status.success() || status.code() == Some(1) => return Ok(None),
            Err(_) => return Err(CaptureError::Failed),
        };
        drop(dir); // unlink before the slow part
        ImageFrame::decode(&bytes)
            .map(Some)
            .map_err(|_| CaptureError::Failed)
    }
}

#[cfg(not(target_os = "macos"))]
mod imp {
    use super::*;

    pub fn permission() -> Permission {
        Permission::NotNeeded
    }

    pub fn request_permission() -> bool {
        false
    }

    pub fn interactive() -> Result<Option<ImageFrame>, CaptureError> {
        Err(CaptureError::Unsupported)
    }
}
