//! Decoding untrusted image bytes into a plain RGB raster.

use image::{DynamicImage, ImageDecoder, ImageFormat, ImageReader, Limits, RgbImage};
use std::io::Cursor;

/// Largest encoded input accepted.
pub const MAX_ENCODED_BYTES: usize = 64 * 1024 * 1024;
/// Largest decoded image accepted (about two 8K displays side by side).
pub const MAX_PIXELS: u64 = 70_000_000;
const MAX_SIDE: u32 = 20_000;

#[derive(Debug, thiserror::Error)]
pub enum FrameError {
    #[error("the file is larger than the {} MB limit", MAX_ENCODED_BYTES / 1024 / 1024)]
    TooManyBytes,
    #[error("the image has more pixels than the supported limit")]
    TooManyPixels,
    #[error("only PNG and JPEG images are supported")]
    UnsupportedFormat,
    #[error("the image is damaged or incomplete")]
    Corrupt,
    #[error("the image is empty")]
    Empty,
}

/// A decoded image. Holds pixels only: no path, no metadata, no original bytes.
#[derive(Clone)]
pub struct ImageFrame {
    pixels: RgbImage,
}

impl std::fmt::Debug for ImageFrame {
    // Never dump pixel data into logs.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "ImageFrame({}x{})", self.width(), self.height())
    }
}

impl ImageFrame {
    /// Decode PNG or JPEG. Size is checked from the header before any pixel
    /// buffer is allocated, and EXIF orientation is applied so that what OCR
    /// sees, what the user sees and what is exported all agree.
    pub fn decode(bytes: &[u8]) -> Result<Self, FrameError> {
        if bytes.len() > MAX_ENCODED_BYTES {
            return Err(FrameError::TooManyBytes);
        }
        let format = image::guess_format(bytes).map_err(|_| FrameError::UnsupportedFormat)?;
        if !matches!(format, ImageFormat::Png | ImageFormat::Jpeg) {
            return Err(FrameError::UnsupportedFormat);
        }
        let mut reader = ImageReader::with_format(Cursor::new(bytes), format);
        let mut limits = Limits::default();
        limits.max_image_width = Some(MAX_SIDE);
        limits.max_image_height = Some(MAX_SIDE);
        limits.max_alloc = Some(MAX_PIXELS * 8);
        reader.limits(limits);
        let mut decoder = reader.into_decoder().map_err(map_image_error)?;
        let (w, h) = decoder.dimensions();
        if w as u64 * h as u64 > MAX_PIXELS {
            return Err(FrameError::TooManyPixels);
        }
        let orientation = decoder
            .orientation()
            .unwrap_or(image::metadata::Orientation::NoTransforms);
        let mut img = DynamicImage::from_decoder(decoder).map_err(map_image_error)?;
        img.apply_orientation(orientation);
        Self::from_dynamic(img)
    }

    /// Wrap raw RGBA pixels, e.g. from the clipboard.
    pub fn from_rgba(width: u32, height: u32, rgba: Vec<u8>) -> Result<Self, FrameError> {
        if width as u64 * height as u64 > MAX_PIXELS {
            return Err(FrameError::TooManyPixels);
        }
        let img = image::RgbaImage::from_raw(width, height, rgba).ok_or(FrameError::Corrupt)?;
        Self::from_dynamic(DynamicImage::ImageRgba8(img))
    }

    fn from_dynamic(img: DynamicImage) -> Result<Self, FrameError> {
        if img.width() == 0 || img.height() == 0 {
            return Err(FrameError::Empty);
        }
        let pixels = if img.color().has_alpha() {
            flatten_on_white(img)
        } else {
            img.into_rgb8()
        };
        Ok(Self { pixels })
    }

    pub fn from_rgb(pixels: RgbImage) -> Self {
        Self { pixels }
    }

    pub fn width(&self) -> u32 {
        self.pixels.width()
    }

    pub fn height(&self) -> u32 {
        self.pixels.height()
    }

    pub fn pixels(&self) -> &RgbImage {
        &self.pixels
    }
}

/// Window screenshots have transparent shadows. Flattening also guarantees
/// that no hidden colour survives underneath a fully transparent pixel.
fn flatten_on_white(img: DynamicImage) -> RgbImage {
    let rgba = img.into_rgba8();
    let (w, h) = rgba.dimensions();
    let mut out = Vec::with_capacity(w as usize * h as usize * 3);
    for p in rgba.pixels() {
        let a = p[3] as u32;
        for c in 0..3 {
            out.push(((p[c] as u32 * a + 255 * (255 - a) + 127) / 255) as u8);
        }
    }
    RgbImage::from_raw(w, h, out).expect("buffer sized from dimensions")
}

fn map_image_error(e: image::ImageError) -> FrameError {
    match e {
        image::ImageError::Limits(_) => FrameError::TooManyPixels,
        image::ImageError::Unsupported(_) => FrameError::UnsupportedFormat,
        _ => FrameError::Corrupt,
    }
}
