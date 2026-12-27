//! Clipboard images, plus the change counter that makes automatic copying safe.

use image::RgbImage;
use snipcensor_core::ImageFrame;
use std::borrow::Cow;

#[derive(Debug, thiserror::Error)]
pub enum ClipboardError {
    #[error("the clipboard does not contain an image")]
    NoImage,
    #[error("the clipboard is not available")]
    Unavailable,
    #[error("the clipboard changed in the meantime")]
    Changed,
}

/// A number that changes whenever any app writes to the clipboard. `None`
/// where the system offers no such counter; watching is then disabled.
pub fn generation() -> Option<u64> {
    #[cfg(target_os = "macos")]
    {
        Some(objc2_app_kit::NSPasteboard::generalPasteboard().changeCount() as u64)
    }
    #[cfg(windows)]
    {
        // SAFETY: no arguments. Returns 0 without clipboard access.
        match unsafe { windows_sys::Win32::System::DataExchange::GetClipboardSequenceNumber() } {
            0 => None,
            n => Some(n as u64),
        }
    }
    #[cfg(not(any(target_os = "macos", windows)))]
    {
        None
    }
}

/// Read an image. Text and other content is never requested.
pub fn read_image() -> Result<ImageFrame, ClipboardError> {
    let mut cb = arboard::Clipboard::new().map_err(|_| ClipboardError::Unavailable)?;
    let img = cb.get_image().map_err(|e| match e {
        arboard::Error::ContentNotAvailable => ClipboardError::NoImage,
        _ => ClipboardError::Unavailable,
    })?;
    ImageFrame::from_rgba(img.width as u32, img.height as u32, img.bytes.into_owned())
        .map_err(|_| ClipboardError::NoImage)
}

/// Write an image. Returns the generation after writing so the watcher can
/// recognise it as our own.
pub fn write_image(img: &RgbImage) -> Result<Option<u64>, ClipboardError> {
    let mut rgba = Vec::with_capacity(img.width() as usize * img.height() as usize * 4);
    for p in img.pixels() {
        rgba.extend_from_slice(&[p[0], p[1], p[2], 255]);
    }
    let mut cb = arboard::Clipboard::new().map_err(|_| ClipboardError::Unavailable)?;
    cb.set_image(arboard::ImageData {
        width: img.width() as usize,
        height: img.height() as usize,
        bytes: Cow::Owned(rgba),
    })
    .map_err(|_| ClipboardError::Unavailable)?;
    Ok(generation())
}

/// Replace the clipboard only if nobody has written to it since `expected`.
///
/// There is no atomic compare-and-set for system clipboards, so a write by
/// another app within the same instant can still be lost.
pub fn replace_if_unchanged(img: &RgbImage, expected: u64) -> Result<Option<u64>, ClipboardError> {
    if generation() != Some(expected) {
        return Err(ClipboardError::Changed);
    }
    write_image(img)
}

/// Decides which clipboard changes are worth looking at.
#[derive(Debug, Default)]
pub struct ChangeTracker {
    seen: Option<u64>,
}

impl ChangeTracker {
    /// Ignore whatever is on the clipboard right now.
    pub fn starting_at(current: Option<u64>) -> Self {
        Self { seen: current }
    }

    /// Mark a write of our own as already handled.
    pub fn ignore(&mut self, generation: Option<u64>) {
        self.seen = generation.or(self.seen);
    }

    pub fn is_new(&mut self, current: Option<u64>) -> bool {
        let new = current.is_some() && current != self.seen;
        if new {
            self.seen = current;
        }
        new
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tracker_skips_existing_content_and_own_writes() {
        let mut t = ChangeTracker::starting_at(Some(7));
        assert!(!t.is_new(Some(7)), "content from before watching started");
        assert!(t.is_new(Some(8)));
        assert!(!t.is_new(Some(8)), "reported once");
        t.ignore(Some(9));
        assert!(!t.is_new(Some(9)), "our own copy");
        assert!(t.is_new(Some(10)));
        assert!(!t.is_new(None));
    }
}
