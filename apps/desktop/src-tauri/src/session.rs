//! Images waiting for review. Everything here lives in memory only and is
//! dropped when the user closes the image or quits.

use serde::Serialize;
use snipcensor_core::{CancelToken, ImageFrame, OcrReading, ScanReport};
use std::path::PathBuf;
use std::sync::Arc;

/// Oldest images from watching are dropped beyond this.
pub const MAX_OPEN: usize = 8;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Source {
    Capture,
    Clipboard,
    Folder,
    Import,
    Sample,
}

#[derive(Clone, Serialize)]
#[serde(tag = "state", rename_all = "snake_case")]
pub enum Status {
    Scanning,
    Ready { report: ScanReport },
    Failed { reason: String },
}

pub struct Session {
    pub id: u64,
    pub source: Source,
    pub frame: Arc<ImageFrame>,
    pub status: Status,
    pub cancel: CancelToken,
    pub reading: Option<OcrReading>,
    /// The file it came from, so that saving can never replace it.
    pub origin: Option<PathBuf>,
}

/// The part the window gets to see. No paths, no recognised text.
#[derive(Serialize)]
pub struct SessionView {
    id: u64,
    source: Source,
    width: u32,
    height: u32,
    #[serde(flatten)]
    status: Status,
}

#[derive(Default)]
pub struct Sessions {
    next: u64,
    list: Vec<Session>,
}

impl Sessions {
    pub fn add(
        &mut self,
        source: Source,
        frame: Arc<ImageFrame>,
        origin: Option<PathBuf>,
    ) -> (u64, CancelToken) {
        self.next += 1;
        let cancel = CancelToken::default();
        self.list.push(Session {
            id: self.next,
            source,
            frame,
            status: Status::Scanning,
            cancel: cancel.clone(),
            reading: None,
            origin,
        });
        if self.list.len() > MAX_OPEN {
            let victim = self
                .list
                .iter()
                .position(|s| matches!(s.source, Source::Clipboard | Source::Folder))
                .unwrap_or(0);
            self.list.remove(victim).cancel.cancel();
        }
        (self.next, cancel)
    }

    pub fn get(&self, id: u64) -> Option<&Session> {
        self.list.iter().find(|s| s.id == id)
    }

    pub fn get_mut(&mut self, id: u64) -> Option<&mut Session> {
        self.list.iter_mut().find(|s| s.id == id)
    }

    pub fn iter_mut(&mut self) -> impl Iterator<Item = &mut Session> {
        self.list.iter_mut()
    }

    pub fn close(&mut self, id: u64) {
        if let Some(i) = self.list.iter().position(|s| s.id == id) {
            self.list.remove(i).cancel.cancel();
        }
    }

    pub fn views(&self) -> Vec<SessionView> {
        self.list
            .iter()
            .map(|s| SessionView {
                id: s.id,
                source: s.source,
                width: s.frame.width(),
                height: s.frame.height(),
                status: s.status.clone(),
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn frame() -> Arc<ImageFrame> {
        Arc::new(ImageFrame::from_rgba(1, 1, vec![0; 4]).unwrap())
    }

    #[test]
    fn list_is_bounded_and_drops_watched_images_first() {
        let mut s = Sessions::default();
        let (mine, _) = s.add(Source::Capture, frame(), None);
        let (watched, cancel) = s.add(Source::Folder, frame(), None);
        for _ in 0..MAX_OPEN - 1 {
            s.add(Source::Import, frame(), None);
        }
        assert_eq!(s.views().len(), MAX_OPEN);
        assert!(s.get(mine).is_some());
        assert!(s.get(watched).is_none());
        assert!(cancel.is_cancelled());
    }

    #[test]
    fn closing_cancels_the_scan() {
        let mut s = Sessions::default();
        let (id, cancel) = s.add(Source::Import, frame(), None);
        s.close(id);
        assert!(cancel.is_cancelled() && s.get(id).is_none());
    }
}
