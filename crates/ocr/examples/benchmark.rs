//! Measure the full pipeline on the labelled synthetic corpus.
//!
//! cargo run --release -p snipcensor-ocr --example benchmark [-- --holdout --text scene...]
//!
//! `--text` prints what OCR read. Synthetic images only.

use serde::Deserialize;
use snipcensor_core::{
    scan, CancelToken, Category, Detector, ImageFrame, OcrEngine, Profile, Rect,
};
use snipcensor_ocr::BundledOcr;
use std::collections::BTreeMap;
use std::path::Path;
use std::sync::Arc;

#[derive(Deserialize)]
struct Truth {
    items: Vec<Item>,
}

#[derive(Deserialize)]
struct Item {
    category: Category,
    rects: Vec<Rect>,
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let show_text = args.iter().any(|a| a == "--text");
    let only: Vec<&String> = args.iter().filter(|a| !a.starts_with("--")).collect();
    let dir = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../fixtures")
        .join(if args.iter().any(|a| a == "--holdout") {
            "holdout"
        } else {
            "synthetic"
        });
    let engine = Arc::new(BundledOcr::new().expect("engine"));
    let detector = Detector::new(&Profile::everything()).expect("profile");

    let mut files: Vec<_> = std::fs::read_dir(&dir)
        .expect("fixtures")
        .filter_map(|e| Some(e.ok()?.path()))
        .filter(|p| p.extension().is_some_and(|e| e == "json"))
        .filter(|p| {
            only.is_empty()
                || only
                    .iter()
                    .any(|o| p.file_stem().is_some_and(|s| s == o.as_str()))
        })
        .collect();
    files.sort();

    let (mut hits, mut total, mut extra, mut ms) = (0, 0, 0, Vec::new());
    let mut per_cat: BTreeMap<Category, (usize, usize)> = BTreeMap::new();
    println!(
        "{:<16} {:>9} {:>9} {:>6} {:>7}  notes",
        "scene", "pixels", "covered", "extra", "ms"
    );
    for f in files {
        let name = f.file_stem().expect("name").to_string_lossy().into_owned();
        let truth: Truth =
            serde_json::from_slice(&std::fs::read(&f).expect("read")).expect("truth");
        let frame = Arc::new(
            ImageFrame::decode(&std::fs::read(f.with_extension("png")).expect("read"))
                .expect("png"),
        );
        if show_text {
            let r = engine
                .recognize(&frame, &CancelToken::default())
                .expect("ocr");
            for (i, p) in r.passes.iter().enumerate() {
                println!("--- {name} pass {i} (agreement {:?})", r.confidence);
                for l in &p.lines {
                    println!("    {}", l.chars.iter().map(|c| c.ch).collect::<String>());
                }
            }
        }
        let report = scan(
            engine.clone(),
            frame.clone(),
            &detector,
            CancelToken::default(),
            snipcensor_core::scan::DEFAULT_TIMEOUT,
        )
        .expect("scan");
        let boxes: Vec<Rect> = report
            .regions
            .iter()
            .flat_map(|r| r.rects.clone())
            .collect();
        let mut notes = Vec::new();
        let mut covered = 0;
        for item in &truth.items {
            let worst = item
                .rects
                .iter()
                .map(|r| coverage(r, &boxes))
                .fold(1.0, f64::min);
            let ok = worst >= 0.97;
            covered += ok as usize;
            let e = per_cat.entry(item.category).or_default();
            e.0 += ok as usize;
            e.1 += 1;
            if !ok {
                notes.push(format!("{} {:.0}%", item.category.id(), worst * 100.0));
            }
        }
        let false_pos: Vec<_> = report
            .regions
            .iter()
            .filter(|r| {
                !truth
                    .items
                    .iter()
                    .flat_map(|i| &i.rects)
                    .any(|t| r.rects.iter().any(|x| t.covered_by(x) > 0.1))
            })
            .collect();
        notes.extend(false_pos.iter().map(|r| {
            format!(
                "extra:{} at {:?}",
                r.category.id(),
                (r.rects[0].x, r.rects[0].y)
            )
        }));
        // A mask much wider than the value it covers hides too much.
        for r in &report.regions {
            for x in &r.rects {
                let inside: i32 = truth
                    .items
                    .iter()
                    .flat_map(|i| &i.rects)
                    .filter_map(|t| t.intersect(x))
                    .map(|i| i.w)
                    .sum();
                if inside > 0 && x.w - inside > inside / 2 + 30 {
                    notes.push(format!("wide:{} by {}px", r.category.id(), x.w - inside));
                }
            }
        }
        notes.extend(report.warnings.iter().map(|w| format!("{w:?}")));
        println!(
            "{:<16} {:>9} {:>6}/{:<2} {:>6} {:>7}  {}",
            name,
            format!("{}x{}", frame.width(), frame.height()),
            covered,
            truth.items.len(),
            false_pos.len(),
            report.elapsed_ms,
            notes.join(", ")
        );
        hits += covered;
        total += truth.items.len();
        extra += false_pos.len();
        ms.push(report.elapsed_ms);
    }
    ms.sort_unstable();
    println!(
        "\ncovered {hits}/{total}, extra boxes {extra}, median scan {} ms, slowest {} ms",
        ms[ms.len() / 2],
        ms[ms.len() - 1]
    );
    for (c, (a, b)) in per_cat {
        println!("  {:<14} {a}/{b}", c.id());
    }
}

/// Share of `r` covered by the union of `boxes`, sampled per pixel column/row.
fn coverage(r: &Rect, boxes: &[Rect]) -> f64 {
    // Ignore the line-height slack above and below the glyphs.
    let r = Rect::new(r.x, r.y + r.h / 5, r.w, (r.h * 3 / 5).max(1));
    let (mut inside, mut n) = (0u32, 0u32);
    for y in (r.y..r.bottom()).step_by(2) {
        for x in (r.x..r.right()).step_by(2) {
            n += 1;
            inside += boxes.iter().any(|b| b.contains(&Rect::new(x, y, 1, 1))) as u32;
        }
    }
    inside as f64 / n.max(1) as f64
}
