#![allow(dead_code)]
//! Test helpers: lay text out on a monospace grid without any OCR.

use snipcensor_core::ocr::{OcrChar, OcrLine};
use snipcensor_core::{
    CancelToken, Category, Detector, ImageFrame, OcrEngine, OcrError, OcrPage, OcrReading, Profile,
    Rect, Region,
};

pub const CW: i32 = 10;
pub const CH: i32 = 20;
pub const LINE: i32 = 30;

/// Join parts so that no token-shaped literal exists in the source.
pub fn j(parts: &[&str]) -> String {
    parts.concat()
}

pub fn github_token() -> String {
    j(&["gh", "p_", "R7xK2mQ9vT4nW8bL1cY6dF3hJ5sZ0aPqEuGi"])
}

pub fn jwt() -> String {
    j(&[
        "ey",
        "JhbGciOiJIUzI1NiJ9.",
        "ey",
        "JzdWIiOiIxMjM0NTY3ODkwIn0.",
        "dQw4w9WgXcQ7sV2kR5tY8uI1oP3aS6dF",
    ])
}

pub fn line_at(text: &str, x: i32, y: i32) -> OcrLine {
    let chars = text
        .chars()
        .enumerate()
        .map(|(i, ch)| OcrChar {
            ch,
            rect: Rect::new(x + i as i32 * CW, y, CW, CH),
        })
        .collect();
    OcrLine {
        chars,
        confidence: None,
    }
}

pub fn page(lines: &[&str]) -> OcrPage {
    OcrPage {
        lines: lines
            .iter()
            .enumerate()
            .map(|(i, t)| line_at(t, 20, 20 + i as i32 * LINE))
            .collect(),
    }
}

pub fn cell(line: i32, col: i32, len: i32) -> Rect {
    Rect::new(20 + col * CW, 20 + line * LINE, len * CW, CH)
}

pub fn only(c: Category) -> Detector {
    let mut p = Profile::everything();
    p.categories = [c].into();
    Detector::new(&p).expect("profile")
}

pub fn everything() -> Detector {
    Detector::new(&Profile::everything()).expect("profile")
}

pub fn regions(d: &Detector, lines: &[&str]) -> Vec<Region> {
    snipcensor_core::scan::regions_from(&OcrReading::single(page(lines)), d, 2000, 2000)
}

/// Text that the detector matched, for assertions on synthetic input.
pub fn matched(d: &Detector, lines: &[&str]) -> Vec<(Category, String)> {
    d.detect(&page(lines))
        .into_iter()
        .map(|m| {
            let t: Vec<String> = m
                .spans
                .iter()
                .map(|s| {
                    lines[s.line]
                        .chars()
                        .skip(s.start)
                        .take(s.end - s.start)
                        .collect()
                })
                .collect();
            (m.category, t.join("\n"))
        })
        .collect()
}

pub fn has(d: &Detector, c: Category, line: &str, want: &str) {
    let got = matched(d, &[line]);
    assert!(
        got.iter().any(|(k, t)| *k == c && t == want),
        "expected {c:?} {want:?} in {line:?}, got {got:?}"
    );
}

/// Engine that returns a prepared page, or an error, after an optional delay.
pub struct FakeOcr {
    pub result: Result<OcrPage, OcrError>,
    pub delay_ms: u64,
}

impl OcrEngine for FakeOcr {
    fn name(&self) -> &'static str {
        "fake"
    }

    fn recognize(&self, _: &ImageFrame, _: &CancelToken) -> Result<OcrReading, OcrError> {
        std::thread::sleep(std::time::Duration::from_millis(self.delay_ms));
        self.result.clone().map(OcrReading::single)
    }
}
