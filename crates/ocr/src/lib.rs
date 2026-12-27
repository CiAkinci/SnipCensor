//! The bundled OCR engine: [ocrs](https://github.com/robertknight/ocrs)
//! running on the CPU, with its models compiled into the binary.
//!
//! Every image is read three times: as it is, resampled so that its text has a
//! size the model likes, and resampled with inverted colours. The passes rarely
//! make the same mistake, and a value has to be legible in only one of them.

use image::imageops::{self, FilterType};
use image::RgbImage;
use ocrs::{ImageSource, OcrEngineParams, TextItem};
use rten::Model;
use snipcensor_core::ocr::{OcrChar, OcrLine};
use snipcensor_core::{CancelToken, ImageFrame, OcrEngine, OcrError, OcrPage, OcrReading, Rect};
use std::collections::HashMap;

static DETECTION: &[u8] = include_bytes!("../models/text-detection.onnx");
static RECOGNITION: &[u8] = include_bytes!("../models/text-recognition.onnx");

/// Passes after the first, as (text height in pixels, inverted). Chosen by
/// measuring single passes on fixtures/synthetic, see docs/accuracy.md.
const EXTRA_PASSES: [(f32, bool); 2] = [(17.0, false), (23.0, true)];

pub struct BundledOcr {
    engine: ocrs::OcrEngine,
}

impl BundledOcr {
    pub fn new() -> Result<Self, OcrError> {
        let load = |bytes| {
            Model::load_static_slice(bytes)
                .map_err(|_| OcrError::Unavailable("the bundled model could not be loaded".into()))
        };
        let engine = ocrs::OcrEngine::new(OcrEngineParams {
            detection_model: Some(load(DETECTION)?),
            recognition_model: Some(load(RECOGNITION)?),
            ..Default::default()
        })
        .map_err(|_| OcrError::Unavailable("the OCR engine could not start".into()))?;
        Ok(Self { engine })
    }

    fn read(&self, img: &RgbImage, scale: f32, cancel: &CancelToken) -> Result<OcrPage, OcrError> {
        let failed = |stage: &'static str| move |_| OcrError::Failed(stage.into());
        let source = ImageSource::from_bytes(img.as_raw(), img.dimensions())
            .map_err(|_| OcrError::Failed("unsupported image layout".into()))?;
        let input = self
            .engine
            .prepare_input(source)
            .map_err(failed("preparing the image"))?;
        cancel.check()?;
        let words = self
            .engine
            .detect_words(&input)
            .map_err(failed("locating text"))?;
        cancel.check()?;
        let lines = self.engine.find_text_lines(&input, &words);
        let mut page = OcrPage::default();
        // Recognise in batches so that cancelling takes effect quickly.
        for batch in lines.chunks(24) {
            cancel.check()?;
            let text = self
                .engine
                .recognize_text(&input, batch)
                .map_err(failed("reading text"))?;
            for line in text.into_iter().flatten() {
                let chars = line
                    .chars()
                    .iter()
                    .map(|c| OcrChar {
                        ch: c.char,
                        rect: unscale(&c.rect, scale),
                    })
                    .collect::<Vec<_>>();
                if !chars.is_empty() {
                    let mut line = OcrLine {
                        chars,
                        confidence: None,
                    };
                    restore_underscores(&mut line, img, scale);
                    page.lines.push(line);
                }
            }
        }
        Ok(page)
    }
}

impl OcrEngine for BundledOcr {
    fn name(&self) -> &'static str {
        "ocrs (bundled)"
    }

    fn recognize(&self, frame: &ImageFrame, cancel: &CancelToken) -> Result<OcrReading, OcrError> {
        let mut passes = vec![self.read(frame.pixels(), 1.0, cancel)?];
        let height = median_text_height(&passes[0]);
        for (target, invert) in EXTRA_PASSES {
            cancel.check()?;
            let scale = pass_scale(target, height, frame);
            if scale == 1.0 && !invert {
                continue; // identical to the first pass
            }
            let mut img = if scale == 1.0 {
                frame.pixels().clone()
            } else {
                let size = |v: u32| ((v as f32 * scale).round() as u32).max(1);
                imageops::resize(
                    frame.pixels(),
                    size(frame.width()),
                    size(frame.height()),
                    FilterType::CatmullRom,
                )
            };
            if invert {
                imageops::invert(&mut img);
            }
            passes.push(self.read(&img, scale, cancel)?);
        }
        let pairs = passes.len() - 1;
        let agreed: f32 = passes.windows(2).map(|p| agreement(&p[0], &p[1])).sum();
        Ok(OcrReading {
            confidence: Some(agreed / pairs as f32),
            passes,
        })
    }
}

/// The recognition model tends to read `_` as a space. Look at the pixels: a
/// flat stroke at the baseline that fills the gap, and does not continue
/// under the neighbouring letters (that would be an underline), is a `_`.
fn restore_underscores(line: &mut OcrLine, img: &RgbImage, scale: f32) {
    let luma = |x: i32, y: i32| -> i32 {
        let x = (x.max(0) as u32).min(img.width() - 1);
        let y = (y.max(0) as u32).min(img.height() - 1);
        let p = img.get_pixel(x, y);
        (p[0] as i32 * 299 + p[1] as i32 * 587 + p[2] as i32 * 114) / 1000
    };
    let px = |v: i32| (v as f32 * scale).round() as i32;
    let bounds = line.bounds();
    let (top, h) = (px(bounds.y), px(bounds.h).max(1));
    for i in 1..line.chars.len().saturating_sub(1) {
        if line.chars[i].ch != ' ' {
            continue;
        }
        let (prev, next) = (line.chars[i - 1].rect, line.chars[i + 1].rect);
        let (x0, x1) = (px(prev.right()), px(next.x));
        let gap = x1 - x0;
        if gap < 4 || gap > h * 2 {
            continue;
        }
        let paper = luma((x0 + x1) / 2, top + h / 2);
        let ink = |x: i32, y: i32| (luma(x, y) - paper).abs() > 45;
        let inner = (x0 + gap / 5)..(x1 - gap / 5).max(x0 + gap / 5 + 1);
        let stroke = (top + h * 6 / 10..top + h * 13 / 10).any(|y| {
            let n = inner.clone().filter(|x| ink(*x, y)).count();
            let underline =
                ink(px(prev.x) + px(prev.w) / 4, y) && ink(px(next.x) + px(next.w) * 3 / 4, y);
            n * 10 >= inner.len() * 9 && !underline
        });
        if stroke {
            line.chars[i].ch = '_';
        }
    }
}

fn unscale(r: &rten_imageproc::Rect, scale: f32) -> Rect {
    let lo = |v: i32| (v as f32 / scale).floor() as i32;
    let hi = |v: i32| (v as f32 / scale).ceil() as i32;
    let (x, y) = (lo(r.left()), lo(r.top()));
    Rect::new(x, y, hi(r.right()) - x, hi(r.bottom()) - y)
}

fn median_text_height(page: &OcrPage) -> Option<f32> {
    let mut heights: Vec<i32> = page.lines.iter().map(|l| l.bounds().h).collect();
    heights.sort_unstable();
    heights.get(heights.len() / 2).map(|h| (*h).max(1) as f32)
}

/// Factor that brings typical text to `target` pixels, without letting a large
/// image grow out of bounds. Small differences are not worth resampling.
fn pass_scale(target: f32, height: Option<f32>, frame: &ImageFrame) -> f32 {
    let Some(height) = height else { return 1.0 };
    let pixels = frame.width() as f32 * frame.height() as f32;
    let cap = (16_000_000.0 / pixels).sqrt().max(0.4);
    let scale = (target / height).clamp(0.4, 2.5).min(cap);
    if (scale - 1.0).abs() < 0.08 {
        1.0
    } else {
        scale
    }
}

/// Dice similarity of the words seen by two passes. When two readings of the
/// same picture disagree, neither should be trusted.
fn agreement(a: &OcrPage, b: &OcrPage) -> f32 {
    let bag = |p: &OcrPage| {
        let mut m: HashMap<String, i32> = HashMap::new();
        for l in &p.lines {
            let text: String = l.chars.iter().map(|c| c.ch).collect();
            for w in text
                .split(|c: char| !c.is_alphanumeric())
                .filter(|w| w.len() > 2)
            {
                *m.entry(w.to_lowercase()).or_default() += 1;
            }
        }
        m
    };
    let (a, b) = (bag(a), bag(b));
    let total: i32 = a.values().chain(b.values()).sum();
    if total == 0 {
        return 1.0;
    }
    let shared: i32 = a
        .iter()
        .map(|(w, n)| (*n).min(b.get(w).copied().unwrap_or(0)))
        .sum();
    2.0 * shared as f32 / total as f32
}
