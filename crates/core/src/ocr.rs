//! The contract between OCR engines and the rest of the pipeline.

use crate::frame::ImageFrame;
use crate::geometry::Rect;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{mpsc, Arc};
use std::time::Duration;

/// One recognised character and where it sits in the image.
#[derive(Clone, Copy)]
pub struct OcrChar {
    pub ch: char,
    pub rect: Rect,
}

#[derive(Clone)]
pub struct OcrLine {
    pub chars: Vec<OcrChar>,
    /// 0.0..=1.0 when the engine reports one.
    pub confidence: Option<f32>,
}

impl OcrLine {
    pub fn bounds(&self) -> Rect {
        self.chars
            .iter()
            .fold(Rect::new(0, 0, 0, 0), |acc, c| acc.union(&c.rect))
    }

    /// Lay `text` out evenly inside `rect`. For engines that only report
    /// word or line boxes, and for tests.
    pub fn from_text_in_rect(text: &str, rect: Rect, confidence: Option<f32>) -> Self {
        let n = text.chars().count().max(1) as f64;
        let step = rect.w as f64 / n;
        let chars = text
            .chars()
            .enumerate()
            .map(|(i, ch)| {
                let x0 = rect.x + (i as f64 * step).floor() as i32;
                let x1 = rect.x + ((i + 1) as f64 * step).ceil() as i32;
                OcrChar {
                    ch,
                    rect: Rect::new(x0, rect.y, x1 - x0, rect.h),
                }
            })
            .collect();
        Self { chars, confidence }
    }
}

/// Recognised text. Deliberately has no `Debug` or `Serialize`: recognised
/// text must not reach logs, disk or the UI layer.
#[derive(Clone, Default)]
pub struct OcrPage {
    pub lines: Vec<OcrLine>,
}

/// One or more independent readings of the same image.
///
/// Engines may read an image several times with different preprocessing. A
/// secret only has to be legible in one pass to be found, so detections from
/// all passes are combined.
#[derive(Clone, Default)]
pub struct OcrReading {
    pub passes: Vec<OcrPage>,
    /// 0.0..=1.0. How far the reading can be trusted, if the engine can tell.
    pub confidence: Option<f32>,
}

impl OcrReading {
    pub fn single(page: OcrPage) -> Self {
        Self {
            passes: vec![page],
            confidence: None,
        }
    }

    pub fn has_text(&self) -> bool {
        self.passes.iter().any(|p| !p.lines.is_empty())
    }
}

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum OcrError {
    #[error("text recognition is not available: {0}")]
    Unavailable(String),
    #[error("text recognition failed: {0}")]
    Failed(String),
    #[error("text recognition took too long")]
    Timeout,
    #[error("the scan was cancelled")]
    Cancelled,
}

#[derive(Clone, Default)]
pub struct CancelToken(Arc<AtomicBool>);

impl CancelToken {
    pub fn cancel(&self) {
        self.0.store(true, Ordering::SeqCst);
    }

    pub fn is_cancelled(&self) -> bool {
        self.0.load(Ordering::SeqCst)
    }

    pub fn check(&self) -> Result<(), OcrError> {
        if self.is_cancelled() {
            Err(OcrError::Cancelled)
        } else {
            Ok(())
        }
    }
}

pub trait OcrEngine: Send + Sync {
    fn name(&self) -> &'static str;
    fn recognize(&self, frame: &ImageFrame, cancel: &CancelToken) -> Result<OcrReading, OcrError>;
}

/// Run `engine` on its own thread so that a hung OS service cannot hang the
/// app. On timeout the worker is told to stop and its late result is dropped.
pub fn recognize_with_timeout(
    engine: Arc<dyn OcrEngine>,
    frame: Arc<ImageFrame>,
    cancel: CancelToken,
    timeout: Duration,
) -> Result<OcrReading, OcrError> {
    cancel.check()?;
    let (tx, rx) = mpsc::sync_channel(1);
    let worker_cancel = cancel.clone();
    std::thread::Builder::new()
        .name("snipcensor-ocr".into())
        .spawn(move || {
            let _ = tx.send(engine.recognize(&frame, &worker_cancel));
        })
        .map_err(|_| OcrError::Failed("could not start the OCR thread".into()))?;

    let deadline = std::time::Instant::now() + timeout;
    loop {
        cancel.check()?;
        let left = deadline.saturating_duration_since(std::time::Instant::now());
        if left.is_zero() {
            cancel.cancel();
            return Err(OcrError::Timeout);
        }
        match rx.recv_timeout(left.min(Duration::from_millis(50))) {
            Ok(result) => return result,
            Err(mpsc::RecvTimeoutError::Timeout) => {}
            // The worker panicked. Treat as a failed scan, never as "clean".
            Err(mpsc::RecvTimeoutError::Disconnected) => {
                return Err(OcrError::Failed(
                    "the OCR engine stopped unexpectedly".into(),
                ))
            }
        }
    }
}
