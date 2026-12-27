mod common;
use common::*;
use image::{DynamicImage, ExtendedColorType, ImageEncoder, Rgb, RgbImage};
use snipcensor_core::scan::{scan, verify, ScanWarning};
use snipcensor_core::*;
use std::sync::Arc;
use std::time::Duration;

fn noise(w: u32, h: u32) -> RgbImage {
    RgbImage::from_fn(w, h, |x, y| {
        Rgb([
            (x * 7 % 251) as u8,
            (y * 13 % 251) as u8,
            ((x ^ y) % 251) as u8,
        ])
    })
}

fn plain(rect: Rect) -> Mask {
    Mask {
        rect,
        category: None,
    }
}

fn run(ocr: FakeOcr, timeout: u64) -> Result<ScanReport, OcrError> {
    let frame = Arc::new(ImageFrame::from_rgb(noise(400, 200)));
    scan(
        Arc::new(ocr),
        frame,
        &everything(),
        CancelToken::default(),
        Duration::from_millis(timeout),
    )
}

#[test]
fn every_masked_pixel_is_replaced_and_no_other() {
    let src = noise(120, 90);
    let frame = ImageFrame::from_rgb(src.clone());
    let mask = Rect::new(10, 20, 50, 30);
    let style = MaskStyle {
        color: [0, 0, 0],
        labels: false,
    };
    let out = redact(&frame, &[plain(mask)], style);
    for (x, y, p) in out.enumerate_pixels() {
        let inside = mask.contains(&Rect::new(x as i32, y as i32, 1, 1));
        assert_eq!(
            *p,
            if inside {
                Rgb([0, 0, 0])
            } else {
                *src.get_pixel(x, y)
            }
        );
    }
    assert_eq!(frame.pixels(), &src, "the source frame is untouched");
}

#[test]
fn output_under_a_mask_does_not_depend_on_what_was_there() {
    // Same scene, different secret: the results must be byte-identical,
    // labels included.
    let (mut a, mut b) = (noise(300, 100), noise(300, 100));
    let r = Rect::new(30, 30, 200, 40);
    for y in 30..70 {
        for x in 30..230 {
            a.put_pixel(x, y, Rgb([255, 0, 0]));
            b.put_pixel(x, y, Rgb([x as u8, 9, y as u8]));
        }
    }
    let mask = [Mask {
        rect: r,
        category: Some(Category::Email),
    }];
    let png = |i| {
        encode_png(&redact(
            &ImageFrame::from_rgb(i),
            &mask,
            MaskStyle::default(),
        ))
        .unwrap()
    };
    assert_eq!(png(a), png(b));
}

#[test]
fn masks_outside_the_image_are_clipped() {
    let frame = ImageFrame::from_rgb(noise(50, 50));
    let masks = [
        plain(Rect::new(-20, -20, 30, 30)),
        plain(Rect::new(45, 45, 500, 500)),
        plain(Rect::new(900, 0, 5, 5)),
    ];
    let out = redact(
        &frame,
        &masks,
        MaskStyle {
            color: [1, 2, 3],
            labels: false,
        },
    );
    assert_eq!(out.get_pixel(0, 0), &Rgb([1, 2, 3]));
    assert_eq!(out.get_pixel(49, 49), &Rgb([1, 2, 3]));
    assert_eq!(out.dimensions(), (50, 50));
}

fn png_chunks(png: &[u8]) -> Vec<String> {
    let mut i = 8;
    let mut out = Vec::new();
    while i + 8 <= png.len() {
        let len = u32::from_be_bytes(png[i..i + 4].try_into().unwrap()) as usize;
        out.push(String::from_utf8_lossy(&png[i + 4..i + 8]).into_owned());
        i += 12 + len;
    }
    out
}

/// A PNG with an EXIF orientation of 6 (rotate 90 degrees clockwise) and a
/// recognisable string in its metadata.
fn png_with_exif(img: &RgbImage) -> Vec<u8> {
    let mut exif = b"II*\0\x08\0\0\0\x01\0\x12\x01\x03\0\x01\0\0\0\x06\0\0\0\0\0\0\0".to_vec();
    exif.extend_from_slice(b"GPS-MARKER");
    let mut buf = Vec::new();
    let mut enc = image::codecs::png::PngEncoder::new(&mut buf);
    enc.set_exif_metadata(exif).unwrap();
    enc.write_image(
        img.as_raw(),
        img.width(),
        img.height(),
        ExtendedColorType::Rgb8,
    )
    .unwrap();
    buf
}

#[test]
fn metadata_is_dropped_and_orientation_applied() {
    let src = png_with_exif(&noise(60, 40));
    assert!(src.windows(10).any(|w| w == b"GPS-MARKER"));
    let frame = ImageFrame::decode(&src).unwrap();
    assert_eq!((frame.width(), frame.height()), (40, 60), "rotated upright");
    let out = encode_png(&redact(&frame, &[], MaskStyle::default())).unwrap();
    let mut kinds = png_chunks(&out);
    kinds.dedup();
    assert_eq!(kinds, ["IHDR", "IDAT", "IEND"]);
    assert!(!out.windows(10).any(|w| w == b"GPS-MARKER"));
}

#[test]
fn hidden_colour_under_transparency_is_not_exported() {
    let frame = ImageFrame::from_rgba(1, 1, vec![200, 10, 10, 0]).unwrap();
    assert_eq!(frame.pixels().get_pixel(0, 0), &Rgb([255, 255, 255]));
}

#[test]
fn bad_input_is_refused() {
    let mut ok = Vec::new();
    DynamicImage::ImageRgb8(noise(64, 64))
        .write_to(&mut std::io::Cursor::new(&mut ok), image::ImageFormat::Png)
        .unwrap();
    assert!(matches!(
        ImageFrame::decode(&ok[..ok.len() / 2]),
        Err(FrameError::Corrupt)
    ));
    assert!(matches!(
        ImageFrame::decode(b"GIF89a..."),
        Err(FrameError::UnsupportedFormat)
    ));
    assert!(matches!(
        ImageFrame::decode(b""),
        Err(FrameError::UnsupportedFormat)
    ));
    // A header that claims 19000 x 19000 must be rejected before allocation.
    let mut bomb = ok.clone();
    bomb[16..20].copy_from_slice(&19000u32.to_be_bytes());
    bomb[20..24].copy_from_slice(&19000u32.to_be_bytes());
    assert!(ImageFrame::decode(&bomb).is_err());
}

#[test]
fn ocr_failure_is_an_error_and_never_an_empty_result() {
    let failed = OcrError::Failed("x".into());
    assert_eq!(
        run(
            FakeOcr {
                result: Err(failed.clone()),
                delay_ms: 0
            },
            1000
        )
        .unwrap_err(),
        failed
    );
    assert_eq!(
        run(
            FakeOcr {
                result: Ok(page(&["a"])),
                delay_ms: 400
            },
            60
        )
        .unwrap_err(),
        OcrError::Timeout
    );
}

#[test]
fn engine_panic_is_reported() {
    struct Panics;
    impl OcrEngine for Panics {
        fn name(&self) -> &'static str {
            "panics"
        }
        fn recognize(&self, _: &ImageFrame, _: &CancelToken) -> Result<OcrReading, OcrError> {
            panic!("simulated engine crash")
        }
    }
    let frame = Arc::new(ImageFrame::from_rgb(noise(10, 10)));
    let r = scan(
        Arc::new(Panics),
        frame,
        &everything(),
        CancelToken::default(),
        Duration::from_secs(5),
    );
    assert!(matches!(r, Err(OcrError::Failed(_))));
}

#[test]
fn cancel_stops_waiting() {
    let cancel = CancelToken::default();
    cancel.cancel();
    let frame = Arc::new(ImageFrame::from_rgb(noise(10, 10)));
    let ocr = Arc::new(FakeOcr {
        result: Ok(page(&["a"])),
        delay_ms: 0,
    });
    let r = scan(ocr, frame, &everything(), cancel, Duration::from_secs(5));
    assert_eq!(r.unwrap_err(), OcrError::Cancelled);
}

#[test]
fn image_without_text_is_flagged() {
    let r = run(
        FakeOcr {
            result: Ok(OcrPage::default()),
            delay_ms: 0,
        },
        1000,
    )
    .unwrap();
    assert_eq!(r.warnings, [ScanWarning::NoText]);
}

#[test]
fn report_contains_no_recognised_text() {
    let r = run(
        FakeOcr {
            result: Ok(page(&["dana.demo@example.com"])),
            delay_ms: 0,
        },
        1000,
    )
    .unwrap();
    assert_eq!(r.regions.len(), 1);
    assert!(!serde_json::to_string(&r).unwrap().contains("dana"));
    assert!(!format!("{r:?}").contains("dana"));
}

#[test]
fn passes_are_combined() {
    let reading = OcrReading {
        passes: vec![
            page(&["dana.demo@example.com", "nothing"]),
            page(&["dana.demo@example.com", "10.24.8.113"]),
        ],
        confidence: Some(0.9),
    };
    let r = snipcensor_core::scan::regions_from(&reading, &everything(), 2000, 2000);
    assert_eq!(
        r.iter().map(|r| r.category).collect::<Vec<_>>(),
        [Category::Email, Category::IpAddress]
    );
}

#[test]
fn verify_reports_leftovers_but_not_labels() {
    let ocr = || {
        Arc::new(FakeOcr {
            result: Ok(page(&["dana.demo@example.com", "10.24.8.113"])),
            delay_ms: 0,
        })
    };
    let frame = || Arc::new(ImageFrame::from_rgb(noise(400, 200)));
    let go = |masks: &[Rect]| {
        verify(
            ocr(),
            frame(),
            masks,
            &everything(),
            CancelToken::default(),
            Duration::from_secs(5),
        )
        .unwrap()
    };
    let (email, ip) = (cell(0, 0, 21).pad(8, 6), cell(1, 0, 11).pad(8, 6));
    assert!(go(&[email, ip]).is_empty());
    let left = go(&[email]);
    assert_eq!(left.len(), 1);
    assert_eq!(left[0].category, Category::IpAddress);
    // A box over most of an address still leaves some of it readable.
    let most = cell(0, 0, 15).pad(8, 6);
    assert_eq!(go(&[most, ip])[0].category, Category::Email);
}

#[test]
fn a_mask_label_is_only_skipped_when_the_pixels_are_a_mask() {
    let label = Rect::new(20 + 10 * CW, 20, 6 * CW, CH); // "SECRET" after "Password: "
    let look = |image: RgbImage| {
        let ocr = FakeOcr {
            result: Ok(page(&["Password: SECRET"])),
            delay_ms: 0,
        };
        let r = scan(
            Arc::new(ocr),
            Arc::new(ImageFrame::from_rgb(image)),
            &everything(),
            CancelToken::default(),
            Duration::from_secs(5),
        );
        r.unwrap().regions.len()
    };
    assert_eq!(look(noise(400, 200)), 1, "real text is still reported");
    let mask = Mask {
        rect: label.pad(12, 6),
        category: Some(Category::Password),
    };
    let done = redact(
        &ImageFrame::from_rgb(noise(400, 200)),
        &[mask],
        MaskStyle::default(),
    );
    assert_eq!(look(done.clone()), 0, "our own label is not a leak");
    let below = Rect::new(label.x + 30, label.bottom() + 6, 200, 30); // touches the first mask
    let two = [mask, plain(below)];
    let touching = redact(
        &ImageFrame::from_rgb(noise(400, 200)),
        &two,
        MaskStyle::default(),
    );
    assert_eq!(look(touching), 0, "the mask of the next line may touch it");
    let mut touched = done;
    touched.put_pixel(label.x as u32, label.y as u32, Rgb([15, 118, 111]));
    assert_eq!(look(touched), 1, "anything else on the box counts");
}
