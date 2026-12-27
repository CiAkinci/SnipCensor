//! The headless pipeline shared by the desktop app and the CLI.

use crate::detect::{Detection, Detector};
use crate::frame::ImageFrame;
use crate::geometry::Rect;
use crate::ocr::{recognize_with_timeout, CancelToken, OcrEngine, OcrError, OcrPage, OcrReading};
use crate::plan::{merge, to_region, Region};
use crate::raster;
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use std::time::{Duration, Instant};

pub const DEFAULT_TIMEOUT: Duration = Duration::from_secs(45);
const LOW_CONFIDENCE: f32 = 0.55;
const TINY_TEXT_PX: i32 = 11;
/// Share of a match that must lie on masks to count as covered. Below 1 because
/// OCR boxes are approximate and reach slightly past the label they read.
pub(crate) const MASKED: f64 = 0.85;

/// Reasons the user should look more closely.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ScanWarning {
    /// OCR found no text at all. That is not the same as "nothing to hide".
    NoText,
    LowConfidence,
    TinyText,
}

/// Safe to log or show: positions and counts, never recognised text.
#[derive(Debug, Clone, Serialize)]
pub struct ScanReport {
    pub engine: &'static str,
    pub regions: Vec<Region>,
    pub warnings: Vec<ScanWarning>,
    pub elapsed_ms: u64,
}

pub fn regions_from(reading: &OcrReading, detector: &Detector, w: u32, h: u32) -> Vec<Region> {
    collect(reading, detector, (w, h), |_, _| true)
}

fn collect(
    reading: &OcrReading,
    detector: &Detector,
    (w, h): (u32, u32),
    keep: impl Fn(&Detection, &OcrPage) -> bool,
) -> Vec<Region> {
    let found = reading.passes.iter().flat_map(|page| {
        detector
            .detect(page)
            .into_iter()
            .filter(|d| keep(d, page))
            .filter_map(|d| to_region(&d, page, w, h))
            .collect::<Vec<_>>()
    });
    merge(found.collect())
}

/// "Password: SECRET" is how an image looks that SnipCensor has already
/// redacted. The decision is made on pixels, never on the text.
fn is_mask_label(d: &Detection, page: &OcrPage, frame: &ImageFrame) -> bool {
    let [span] = d.spans[..] else { return false };
    let chars = page
        .lines
        .get(span.line)
        .and_then(|l| l.chars.get(span.start..span.end));
    chars.is_some_and(|chars| {
        let bounds = chars
            .iter()
            .fold(Rect::new(0, 0, 0, 0), |acc, c| acc.union(&c.rect));
        raster::is_label(frame.pixels(), bounds)
    })
}

pub fn scan(
    engine: Arc<dyn OcrEngine>,
    frame: Arc<ImageFrame>,
    detector: &Detector,
    cancel: CancelToken,
    timeout: Duration,
) -> Result<ScanReport, OcrError> {
    let started = Instant::now();
    let name = engine.name();
    let reading = recognize_with_timeout(engine, frame.clone(), cancel, timeout)?;
    Ok(report(name, &reading, detector, &frame, started.elapsed()))
}

/// Apply detectors to an existing reading, e.g. after the user changed which
/// categories to hide.
pub fn report(
    engine: &'static str,
    reading: &OcrReading,
    detector: &Detector,
    frame: &ImageFrame,
    elapsed: Duration,
) -> ScanReport {
    ScanReport {
        engine,
        regions: collect(
            reading,
            detector,
            (frame.width(), frame.height()),
            |d, page| !is_mask_label(d, page, frame),
        ),
        warnings: warnings(reading),
        elapsed_ms: elapsed.as_millis() as u64,
    }
}

fn warnings(reading: &OcrReading) -> Vec<ScanWarning> {
    if !reading.has_text() {
        return vec![ScanWarning::NoText];
    }
    let mut out = Vec::new();
    if reading.confidence.is_some_and(|c| c < LOW_CONFIDENCE) {
        out.push(ScanWarning::LowConfidence);
    }
    let mut heights: Vec<i32> = reading
        .passes
        .iter()
        .flat_map(|p| p.lines.iter().map(|l| l.bounds().h))
        .collect();
    heights.sort_unstable();
    if heights[heights.len() / 2] < TINY_TEXT_PX {
        out.push(ScanWarning::TinyText);
    }
    out
}

/// Scan an already redacted image again and report what is still readable.
/// Matches that lie on a mask are the mask's own label, not a leak.
pub fn verify(
    engine: Arc<dyn OcrEngine>,
    redacted: Arc<ImageFrame>,
    masks: &[Rect],
    detector: &Detector,
    cancel: CancelToken,
    timeout: Duration,
) -> Result<Vec<Region>, OcrError> {
    let report = scan(engine, redacted, detector, cancel, timeout)?;
    Ok(report
        .regions
        .into_iter()
        .filter(|r| {
            r.rects
                .iter()
                .any(|a| masks.iter().map(|m| a.covered_by(m)).sum::<f64>() < MASKED)
        })
        .collect())
}
