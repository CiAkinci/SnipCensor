//! Burning masks into a fresh raster and encoding a fresh PNG.

use crate::category::Category;
use crate::frame::ImageFrame;
use crate::geometry::Rect;
use image::codecs::png::{CompressionType, FilterType, PngEncoder};
use image::{ExtendedColorType, ImageEncoder, Rgb, RgbImage};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct MaskStyle {
    pub color: [u8; 3],
    /// Print the category name on top of the solid box.
    pub labels: bool,
}

impl Default for MaskStyle {
    fn default() -> Self {
        Self {
            color: [15, 118, 110],
            labels: true,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Mask {
    pub rect: Rect,
    /// `None` for a mask the user drew.
    pub category: Option<Category>,
}

#[derive(Debug, thiserror::Error)]
#[error("the PNG could not be encoded")]
pub struct EncodeError;

/// Copy the frame and overwrite every masked pixel with an opaque colour.
/// Nothing derived from the covered pixels is kept.
pub fn redact(frame: &ImageFrame, masks: &[Mask], style: MaskStyle) -> RgbImage {
    let mut out = frame.pixels().clone();
    let (w, h) = out.dimensions();
    let boxes: Vec<(Rect, Option<Category>)> = masks
        .iter()
        .filter_map(|m| m.rect.clip(w, h).map(|r| (r, m.category)))
        .collect();
    for (r, _) in &boxes {
        fill(&mut out, *r, style.color);
    }
    if style.labels {
        let ink = label_ink(style.color);
        for (i, (r, cat)) in boxes.iter().enumerate() {
            // Skip labels that another box would overlap.
            let hidden = boxes
                .iter()
                .enumerate()
                .any(|(j, (o, _))| i != j && r.intersect(o).is_some());
            if let (Some(cat), false) = (cat, hidden) {
                draw_label(&mut out, *r, cat.mask_label(), ink);
            }
        }
    }
    out
}

/// Encode pixels only: no text chunks, EXIF, ICC profile or thumbnail.
pub fn encode_png(img: &RgbImage) -> Result<Vec<u8>, EncodeError> {
    let mut buf = Vec::new();
    PngEncoder::new_with_quality(&mut buf, CompressionType::Fast, FilterType::Adaptive)
        .write_image(
            img.as_raw(),
            img.width(),
            img.height(),
            ExtendedColorType::Rgb8,
        )
        .map_err(|_| EncodeError)?;
    Ok(buf)
}

fn fill(img: &mut RgbImage, r: Rect, color: [u8; 3]) {
    let stride = img.width() as usize * 3;
    let buf: &mut [u8] = img;
    for y in r.y..r.bottom() {
        let start = y as usize * stride + r.x as usize * 3;
        for px in buf[start..start + r.w as usize * 3].as_chunks_mut::<3>().0 {
            *px = color;
        }
    }
}

fn label_ink(bg: [u8; 3]) -> [u8; 3] {
    let luma = bg[0] as u32 * 299 + bg[1] as u32 * 587 + bg[2] as u32 * 114;
    if luma > 128_000 {
        [17, 24, 32]
    } else {
        [240, 253, 250]
    }
}

// A 5x7 bitmap font, drawn for this project. Rows are 5-bit masks, MSB left.
const GLYPH_W: i32 = 5;
const GLYPH_H: i32 = 7;

fn glyph(c: char) -> [u8; 7] {
    match c {
        'A' => [14, 17, 17, 31, 17, 17, 17],
        'B' => [30, 17, 17, 30, 17, 17, 30],
        'C' => [14, 17, 16, 16, 16, 17, 14],
        'D' => [30, 17, 17, 17, 17, 17, 30],
        'E' => [31, 16, 16, 30, 16, 16, 31],
        'F' => [31, 16, 16, 30, 16, 16, 16],
        'G' => [14, 17, 16, 23, 17, 17, 15],
        'H' => [17, 17, 17, 31, 17, 17, 17],
        'I' => [14, 4, 4, 4, 4, 4, 14],
        'K' => [17, 18, 20, 24, 20, 18, 17],
        'L' => [16, 16, 16, 16, 16, 16, 31],
        'M' => [17, 27, 21, 21, 17, 17, 17],
        'N' => [17, 25, 21, 19, 17, 17, 17],
        'O' => [14, 17, 17, 17, 17, 17, 14],
        'P' => [30, 17, 17, 30, 16, 16, 16],
        'R' => [30, 17, 17, 30, 20, 18, 17],
        'S' => [15, 16, 16, 14, 1, 1, 30],
        'T' => [31, 4, 4, 4, 4, 4, 4],
        'U' => [17, 17, 17, 17, 17, 17, 14],
        'V' => [17, 17, 17, 17, 17, 10, 4],
        'W' => [17, 17, 17, 21, 21, 27, 17],
        'X' => [17, 17, 10, 4, 10, 17, 17],
        'Y' => [17, 17, 10, 4, 4, 4, 4],
        _ => [0; 7],
    }
}

fn draw_label(img: &mut RgbImage, r: Rect, text: &str, ink: [u8; 3]) {
    let n = text.len() as i32;
    let units = n * (GLYPH_W + 1) - 1;
    let scale = ((r.h * 5 / 10) / GLYPH_H).min((r.w * 8 / 10) / units);
    if scale < 1 {
        return;
    }
    let (x0, y0) = (
        r.x + (r.w - units * scale) / 2,
        r.y + (r.h - GLYPH_H * scale) / 2,
    );
    for (i, c) in text.chars().enumerate() {
        for (row, bits) in glyph(c).iter().enumerate() {
            for col in 0..GLYPH_W {
                if bits >> (GLYPH_W - 1 - col) & 1 == 0 {
                    continue;
                }
                let gx = x0 + (i as i32 * (GLYPH_W + 1) + col) * scale;
                let gy = y0 + row as i32 * scale;
                for y in gy..gy + scale {
                    for x in gx..gx + scale {
                        img.put_pixel(x as u32, y as u32, Rgb(ink));
                    }
                }
            }
        }
    }
}

/// Whether `at` lies on a box that is, pixel for pixel, a mask with one of our
/// labels. A real value can never pass, because nothing but the label is there.
pub(crate) fn is_label(img: &RgbImage, at: Rect) -> bool {
    let Some(at) = at.clip(img.width(), img.height()) else {
        return false;
    };
    let mut counts: Vec<([u8; 3], u32)> = Vec::new();
    for y in at.y..at.bottom() {
        for x in at.x..at.right() {
            let p = img.get_pixel(x as u32, y as u32).0;
            if let Some((_, n)) = counts.iter_mut().find(|(c, _)| *c == p) {
                *n += 1;
            } else if counts.len() < 64 {
                counts.push((p, 1));
            } else {
                return false; // a photo or antialiased text
            }
        }
    }
    counts.sort_by_key(|(_, n)| std::cmp::Reverse(*n));
    counts.iter().take(2).any(|(bg, _)| {
        let ink = label_ink(*bg);
        let r = solid_box(img, at.x + at.w / 2, at.y + at.h / 2, [*bg, ink]);
        r.is_some_and(|r| {
            at.covered_by(&r) >= crate::scan::MASKED
                && Category::ALL
                    .iter()
                    .any(|c| shows(img, r, c.mask_label(), *bg, ink))
        })
    })
}

/// The box around a point, walking until a pixel is neither colour.
fn solid_box(img: &RgbImage, x: i32, y: i32, colors: [[u8; 3]; 2]) -> Option<Rect> {
    let inside = |x: i32, y: i32| {
        x >= 0
            && y >= 0
            && (x as u32) < img.width()
            && (y as u32) < img.height()
            && colors.contains(&img.get_pixel(x as u32, y as u32).0)
    };
    if !inside(x, y) {
        return None;
    }
    let walk = |dx: i32| (1..).take_while(|i| inside(x + dx * i, y)).count() as i32;
    let (left, right) = (x - walk(-1), x + walk(1));
    // A row belongs to the box only over its full width, because the mask of
    // the next line can touch this one.
    let rows = |dy: i32| {
        (1..)
            .take_while(|i| (left..=right).all(|x| inside(x, y + dy * i)))
            .count() as i32
    };
    let (top, bottom) = (y - rows(-1), y + rows(1));
    Some(Rect::new(left, top, right - left + 1, bottom - top + 1))
}

fn shows(img: &RgbImage, r: Rect, label: &str, bg: [u8; 3], ink: [u8; 3]) -> bool {
    let mut want = RgbImage::from_pixel(r.w as u32, r.h as u32, Rgb(bg));
    draw_label(&mut want, Rect::new(0, 0, r.w, r.h), label, ink);
    want.pixels().any(|p| p.0 == ink)
        && want
            .enumerate_pixels()
            .all(|(x, y, p)| img.get_pixel(r.x as u32 + x, r.y as u32 + y) == p)
}
