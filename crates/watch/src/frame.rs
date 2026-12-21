//! A picture of a video, and the parts of one.

/// A box in pixels; `right` and `bottom` are just outside it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Area {
    pub left: usize,
    pub top: usize,
    pub right: usize,
    pub bottom: usize,
}

impl Area {
    pub fn width(&self) -> usize {
        self.right.saturating_sub(self.left)
    }
    pub fn height(&self) -> usize {
        self.bottom.saturating_sub(self.top)
    }
    pub fn size(&self) -> usize {
        self.width() * self.height()
    }
    pub fn centre(&self) -> (f64, f64) {
        ((self.left + self.right) as f64 / 2.0, (self.top + self.bottom) as f64 / 2.0)
    }
    /// How much two boxes overlap, from 0 (not at all) to 1 (the same).
    pub fn overlap(&self, o: &Area) -> f64 {
        let w = self.right.min(o.right).saturating_sub(self.left.max(o.left));
        let h = self.bottom.min(o.bottom).saturating_sub(self.top.max(o.top));
        let both = (w * h) as f64;
        let either = (self.size() + o.size()) as f64 - both;
        if either > 0.0 { both / either } else { 0.0 }
    }
}

/// Colours row by row, three bytes a pixel, and when it was shown, in seconds.
#[derive(Clone, Debug)]
pub struct Frame {
    pub width: usize,
    pub height: usize,
    pub rgb: Vec<u8>,
    pub time: f64,
}

/// Brightness only, one byte a pixel.
#[derive(Clone, Debug)]
pub struct Grey {
    pub width: usize,
    pub height: usize,
    pub pixels: Vec<u8>,
}

