//! Pixel rectangles in image space: origin top-left, half-open on the far edges.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Rect {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
}

impl Rect {
    pub const fn new(x: i32, y: i32, w: i32, h: i32) -> Self {
        Self { x, y, w, h }
    }

    pub fn right(&self) -> i32 {
        self.x.saturating_add(self.w)
    }

    pub fn bottom(&self) -> i32 {
        self.y.saturating_add(self.h)
    }

    pub fn is_empty(&self) -> bool {
        self.w <= 0 || self.h <= 0
    }

    pub fn union(&self, o: &Rect) -> Rect {
        if self.is_empty() {
            return *o;
        }
        if o.is_empty() {
            return *self;
        }
        let (x, y) = (self.x.min(o.x), self.y.min(o.y));
        Rect::new(
            x,
            y,
            self.right().max(o.right()) - x,
            self.bottom().max(o.bottom()) - y,
        )
    }

    pub fn intersect(&self, o: &Rect) -> Option<Rect> {
        let (x, y) = (self.x.max(o.x), self.y.max(o.y));
        let r = Rect::new(
            x,
            y,
            self.right().min(o.right()) - x,
            self.bottom().min(o.bottom()) - y,
        );
        (!r.is_empty()).then_some(r)
    }

    pub fn contains(&self, o: &Rect) -> bool {
        self.x <= o.x && self.y <= o.y && self.right() >= o.right() && self.bottom() >= o.bottom()
    }

    pub fn pad(&self, dx: i32, dy: i32) -> Rect {
        Rect::new(
            self.x.saturating_sub(dx),
            self.y.saturating_sub(dy),
            self.w.saturating_add(dx * 2),
            self.h.saturating_add(dy * 2),
        )
    }

    /// Clip to an image of `width` x `height`. `None` when nothing is left.
    pub fn clip(&self, width: u32, height: u32) -> Option<Rect> {
        self.intersect(&Rect::new(0, 0, width as i32, height as i32))
    }

    pub fn area(&self) -> i64 {
        if self.is_empty() {
            0
        } else {
            self.w as i64 * self.h as i64
        }
    }

    /// Fraction of `self` that `o` covers, 0.0..=1.0.
    pub fn covered_by(&self, o: &Rect) -> f64 {
        match (self.intersect(o), self.area()) {
            (Some(i), a) if a > 0 => i.area() as f64 / a as f64,
            _ => 0.0,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn union_ignores_empty() {
        let a = Rect::new(5, 5, 10, 10);
        assert_eq!(a.union(&Rect::new(0, 0, 0, 0)), a);
        assert_eq!(a.union(&Rect::new(20, 0, 5, 5)), Rect::new(5, 0, 20, 15));
    }

    #[test]
    fn clip_handles_offscreen_and_partial() {
        assert_eq!(
            Rect::new(-5, -5, 10, 10).clip(100, 100),
            Some(Rect::new(0, 0, 5, 5))
        );
        assert_eq!(Rect::new(200, 0, 10, 10).clip(100, 100), None);
    }

    #[test]
    fn extreme_values_do_not_overflow() {
        let r = Rect::new(i32::MAX - 1, 0, i32::MAX, 10);
        assert_eq!(r.clip(100, 100), None);
    }

    #[test]
    fn coverage() {
        assert_eq!(
            Rect::new(0, 0, 10, 10).covered_by(&Rect::new(0, 0, 5, 10)),
            0.5
        );
    }
}
