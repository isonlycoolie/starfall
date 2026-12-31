//! What a pen leaves on the board: strokes, in the order and the direction a hand makes them.
use std::collections::HashMap;
use std::sync::LazyLock;

pub type P = (f32, f32);

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Ink {
    #[default]
    Black,
    Blue,
    Red,
    Green,
    /// Lies under everything else.
    Marker,
}

#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct Rect {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

impl Rect {
    pub fn new(x: f32, y: f32, w: f32, h: f32) -> Rect {
        Rect { x, y, w, h }
    }
    pub fn right(&self) -> f32 {
        self.x + self.w
    }
    pub fn bottom(&self) -> f32 {
        self.y + self.h
    }
    pub fn middle(&self) -> P {
        (self.x + self.w / 2.0, self.y + self.h / 2.0)
    }
    pub fn wider(&self, by: f32) -> Rect {
        Rect::new(self.x - by, self.y - by, self.w + 2.0 * by, self.h + 2.0 * by)
    }
    pub fn with(&self, o: &Rect) -> Rect {
        let (x, y) = (self.x.min(o.x), self.y.min(o.y));
        Rect::new(x, y, self.right().max(o.right()) - x, self.bottom().max(o.bottom()) - y)
    }
    pub fn holds(&self, p: &P) -> bool {
        p.0 >= self.x && p.0 <= self.right() && p.1 >= self.y && p.1 <= self.bottom()
    }
    /// How much of the two lies over each other.
    pub fn shared(&self, o: &Rect) -> f32 {
        let w = self.right().min(o.right()) - self.x.max(o.x);
        let h = self.bottom().min(o.bottom()) - self.y.max(o.y);
        w.max(0.0) * h.max(0.0)
    }
    pub fn around(points: &[P]) -> Rect {
        let far = |f: fn(f32, f32) -> f32, i: fn(&P) -> f32| points.iter().map(i).reduce(f).unwrap_or(0.0);
        let (x, y) = (far(f32::min, |p| p.0), far(f32::min, |p| p.1));
        Rect::new(x, y, far(f32::max, |p| p.0) - x, far(f32::max, |p| p.1) - y)
    }
}

/// A letter: how far it goes, and its strokes as the points a curve is led by. In hundredths of its size.
struct Letter {
    wide: f32,
    strokes: Vec<Vec<P>>,
}

/// The strokes of Caveat, an open handwriting font (its licence lies beside the file), and signs drawn to match.
static LETTERS: LazyLock<HashMap<char, Letter>> = LazyLock::new(|| read(include_bytes!("../assets/letters.pen")));

