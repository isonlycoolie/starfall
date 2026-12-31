//! A drawing on the board. It is 100 wide, and everything in it is placed by its middle.
use crate::pen::{width, write, Chance, Ink, Rect, Stroke, P};
use crate::read::{Bit, Line};
use crate::shape::{along, arrow, boxed, edge, round, straight, through};
use crate::{graph::reckon, icon};

/// So much of the board is one of the drawing.
pub const UNIT: f32 = 5.2;
const LINE: f32 = 2.8;
const LABEL: f32 = 32.0;
const LEAST: f32 = 23.0;

/// Words that stand somewhere, so that they can be found again.
#[derive(Clone, Debug, PartialEq)]
pub struct Spot {
    pub words: String,
    pub area: Rect,
    pub size: f32,
}

struct Axes {
    area: Rect,
    x: P,
    y: P,
}

pub struct Drawing {
    pub at: P,
    /// What has a name: arrows go from one to the other.
    named: Vec<(String, Rect)>,
    /// Where something is already.
    taken: Vec<Rect>,
    /// Points on lines, which no words should lie on.
    lines: Vec<P>,
    axes: Option<Axes>,
    pub low: f32,
}

pub struct Made {
    pub strokes: Vec<Stroke>,
    pub spots: Vec<Spot>,
}

/// Words apart into lines no wider than this. A word that is wider than a line is cut.
pub fn wrap(s: &str, size: f32, wide: f32) -> Vec<String> {
    let mut lines = vec![];
    for part in s.split('\n') {
        let mut line = String::new();
        for word in part.split(' ') {
            let mut word = word.to_string();
            while width(&word, size) > wide && word.chars().count() > 1 {
                let fits = (1..word.chars().count()).rev();
                let head = |n: usize| word.chars().take(n).collect::<String>();
                let n = fits.into_iter().find(|n| width(&head(*n), size) <= wide).unwrap_or(1);
                if !line.is_empty() {
                    lines.push(std::mem::take(&mut line))
                }
                lines.push(head(n));
                word = word.chars().skip(n).collect()
            }
            let more = if line.is_empty() { word.clone() } else { format!("{line} {word}") };
            if width(&more, size) > wide && !line.is_empty() {
                lines.push(std::mem::replace(&mut line, word))
            } else {
                line = more
            }
        }
        lines.push(line)
    }
    lines
}

impl Drawing {
    pub fn new(x: f32, y: f32) -> Drawing {
        Drawing { at: (x, y), named: vec![], taken: vec![], lines: vec![], axes: None, low: y }
    }
    fn on(&self, p: P) -> P {
        (self.at.0 + p.0.clamp(0.0, 100.0) * UNIT, self.at.1 + p.1.max(0.0) * UNIT)
    }
    pub fn named(self) -> Vec<(String, Rect)> {
        self.named
    }
    pub fn place_of(&self, name: &str) -> Option<Rect> {
        let low = name.trim().to_lowercase();
        self.named.iter().rev().find(|n| n.0 == low).map(|n| n.1)
    }
