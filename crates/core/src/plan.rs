//! Turning detections into rectangles the user can review.

use crate::category::Category;
use crate::detect::{Confidence, Detection};
use crate::geometry::Rect;
use crate::ocr::OcrPage;
use serde::{Deserialize, Serialize};

/// One proposed redaction. A value wrapped over several lines is one region
/// with several rectangles, so it is always toggled as a whole.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Region {
    pub category: Category,
    pub confidence: Confidence,
    pub rects: Vec<Rect>,
}

impl Region {
    fn area(&self) -> i64 {
        self.rects.iter().map(Rect::area).sum()
    }

    fn overlap(&self, o: &Region) -> i64 {
        self.rects
            .iter()
            .flat_map(|a| o.rects.iter().filter_map(move |b| a.intersect(b)))
            .map(|r| r.area())
            .sum()
    }
}

/// Which name wins when two detectors find the same text.
fn priority(c: Category) -> u8 {
    match c {
        Category::ApiKey => 0,
        Category::Password => 1,
        Category::Custom => 2,
        Category::Email => 3,
        Category::Card | Category::Iban => 4,
        Category::Phone | Category::IpAddress => 5,
        Category::Hostname | Category::UserPath => 6,
        Category::RandomString => 7,
    }
}

/// Map a detection to padded, clipped pixel rectangles, one per line.
pub fn to_region(d: &Detection, page: &OcrPage, width: u32, height: u32) -> Option<Region> {
    let mut rects = Vec::new();
    for s in &d.spans {
        let line = page.lines.get(s.line)?;
        let chars = line.chars.get(s.start..s.end)?;
        let tight = chars
            .iter()
            .fold(Rect::new(0, 0, 0, 0), |acc, c| acc.union(&c.rect));
        if tight.is_empty() {
            continue;
        }
        // Character boxes from OCR are approximate; widen by over half a
        // character so that no edge of a glyph stays visible.
        let advance = tight.w as f32 / chars.len().max(1) as f32;
        let dx = (advance * 0.6).round().max(2.0) as i32;
        let dy = (tight.h as f32 * 0.14).round().max(2.0) as i32;
        rects.extend(tight.pad(dx, dy).clip(width, height));
    }
    (!rects.is_empty()).then_some(Region {
        category: d.category,
        confidence: d.confidence,
        rects,
    })
}

/// Combine regions that cover the same text: overlapping detectors, or the
/// same value found by several OCR passes. Coverage only ever grows.
pub fn merge(mut regions: Vec<Region>) -> Vec<Region> {
    let mut i = 0;
    while i < regions.len() {
        let hit = (i + 1..regions.len()).find(|&j| {
            let smaller = regions[i].area().min(regions[j].area());
            regions[i].overlap(&regions[j]) * 5 > smaller * 2
        });
        if let Some(j) = hit {
            let b = regions.remove(j);
            let a = &mut regions[i];
            if (priority(b.category), std::cmp::Reverse(b.confidence))
                < (priority(a.category), std::cmp::Reverse(a.confidence))
            {
                a.category = b.category;
            }
            a.confidence = a.confidence.max(b.confidence);
            for r in b.rects {
                add_rect(&mut a.rects, r);
            }
        } else {
            i += 1;
        }
    }
    for r in &mut regions {
        r.rects.sort_by_key(|r| (r.y, r.x));
    }
    regions.sort_by_key(|r| (r.rects[0].y, r.rects[0].x));
    regions
}

fn add_rect(rects: &mut Vec<Rect>, r: Rect) {
    let mut r = r;
    // Union with every rectangle on the same row that it touches.
    while let Some(i) = rects
        .iter()
        .position(|o| o.intersect(&r).is_some_and(|x| x.h * 2 > o.h.min(r.h)))
    {
        r = r.union(&rects.remove(i));
    }
    rects.push(r);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn region(category: Category, rects: &[Rect]) -> Region {
        Region {
            category,
            confidence: Confidence::Medium,
            rects: rects.to_vec(),
        }
    }

    #[test]
    fn merge_keeps_union_and_strongest_name() {
        let out = merge(vec![
            region(Category::RandomString, &[Rect::new(10, 10, 100, 20)]),
            region(Category::ApiKey, &[Rect::new(5, 11, 100, 20)]),
            region(Category::Email, &[Rect::new(10, 100, 100, 20)]),
        ]);
        assert_eq!(out.len(), 2);
        assert_eq!(out[0].category, Category::ApiKey);
        assert_eq!(out[0].rects, vec![Rect::new(5, 10, 105, 21)]);
        assert_eq!(out[1].category, Category::Email);
    }

    #[test]
    fn neighbours_that_only_touch_stay_separate() {
        let out = merge(vec![
            region(Category::Email, &[Rect::new(0, 0, 50, 20)]),
            region(Category::Phone, &[Rect::new(48, 0, 50, 20)]),
        ]);
        assert_eq!(out.len(), 2);
    }
}
