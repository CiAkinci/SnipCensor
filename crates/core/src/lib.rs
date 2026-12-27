//! SnipCensor's redaction engine.
//!
//! `ImageFrame` -> [`ocr::OcrEngine`] -> [`detect::Detector`] ->
//! [`plan::Region`]s -> user review -> [`raster::redact`] -> PNG.
//!
//! This crate has no UI, no OS integration and no network access.

pub mod category;
pub mod detect;
pub mod frame;
pub mod geometry;
pub mod ocr;
pub mod plan;
pub mod profile;
pub mod raster;
pub mod scan;
pub mod validate;

pub use category::Category;
pub use detect::{Confidence, Detector, RuleError};
pub use frame::{FrameError, ImageFrame};
pub use geometry::Rect;
pub use ocr::{CancelToken, OcrEngine, OcrError, OcrPage, OcrReading};
pub use plan::Region;
pub use profile::Profile;
pub use raster::{encode_png, redact, Mask, MaskStyle};
pub use scan::{scan, verify, ScanReport, ScanWarning};
