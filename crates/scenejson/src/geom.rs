//! Deterministic scene-to-paper mapping. Source units have no asserted physical scale.
use crate::{
    ImportError, Limits,
    scene::{Element, bad_number},
};
#[derive(Debug, Clone, Copy)]
pub(crate) struct Point {
    pub x: f64,
    pub y: f64,
}
#[derive(Debug, Clone, Copy)]
pub(crate) struct Bounds {
    pub min: Point,
    pub max: Point,
}
#[derive(Debug, Clone, Copy)]
pub(crate) struct PageTransform {
    bounds: Bounds,
    width: f64,
    height: f64,
}
impl Bounds {
    pub fn of(e: &Element) -> Self {
        let (s, c) = e.angle.sin_cos();
        let w = c.abs() * e.width + s.abs() * e.height;
        let h = s.abs() * e.width + c.abs() * e.height;
        let x = e.x + e.width * 0.5;
        let y = e.y + e.height * 0.5;
        Self { min: Point { x: x - w * 0.5, y: y - h * 0.5 }, max: Point { x: x + w * 0.5, y: y + h * 0.5 } }
    }
    pub fn include(&mut self, other: Self) {
        self.min.x = self.min.x.min(other.min.x);
        self.min.y = self.min.y.min(other.min.y);
        self.max.x = self.max.x.max(other.max.x);
        self.max.y = self.max.y.max(other.max.y);
    }
}
impl PageTransform {
    pub fn for_bounds(bounds: Bounds, limits: &Limits) -> Result<Self, ImportError> {
        let width = (bounds.max.x - bounds.min.x).max(1.0) + 48.0;
        let height = (bounds.max.y - bounds.min.y).max(1.0) + 48.0;
        let max = limits.max_page_extent.min(1_000_000.0);
        if !width.is_finite() || !height.is_finite() || width > max || height > max {
            return Err(bad_number());
        }
        Ok(Self { bounds, width, height })
    }
    pub fn map(&self, p: Point) -> Result<Point, ImportError> {
        let q = Point { x: (p.x - self.bounds.min.x + 24.0) / 96.0, y: (self.bounds.max.y - p.y + 24.0) / 96.0 };
        if !q.x.is_finite() || !q.y.is_finite() {
            return Err(bad_number());
        }
        Ok(q)
    }
    pub fn page_inches(&self) -> (f64, f64) {
        (self.width / 96.0, self.height / 96.0)
    }
}
