//! Step 1: what changed. A still picture stops here and costs almost nothing.
use crate::frame::{Area, Frame, Grey};

pub const TILE: usize = 32;

/// A 64-bit fingerprint of every tile, row by row.
#[derive(Clone, Debug, Default)]
pub struct Tiles {
    pub cols: usize,
    pub rows: usize,
    pub hashes: Vec<u64>,
}

/// FNV-1a: quick, and one changed byte changes the whole number.
fn fnv(bytes: &[u8], mut h: u64) -> u64 {
    for &b in bytes {
        h ^= b as u64;
        h = h.wrapping_mul(0x100_0000_01b3);
    }
    h
}

impl Tiles {
    pub fn of(f: &Frame) -> Tiles {
        let (cols, rows) = (f.width.div_ceil(TILE), f.height.div_ceil(TILE));
        let mut hashes = vec![0xcbf2_9ce4_8422_2325u64; cols * rows];
        for y in 0..f.height {
            let row = &f.rgb[y * f.width * 3..(y + 1) * f.width * 3];
            for c in 0..cols {
                let (from, to) = (c * TILE * 3, ((c + 1) * TILE).min(f.width) * 3);
                let t = &mut hashes[(y / TILE) * cols + c];
                *t = fnv(&row[from..to], *t);
            }
        }
        Tiles { cols, rows, hashes }
    }
    /// The tiles that differ from `before`; all of them when the size changed.
    pub fn changed(&self, before: &Tiles) -> Vec<usize> {
        if before.hashes.len() != self.hashes.len() {
            return (0..self.hashes.len()).collect();
        }
        (0..self.hashes.len()).filter(|&i| self.hashes[i] != before.hashes[i]).collect()
    }
    pub fn area(&self, i: usize) -> Area {
        let (c, r) = (i % self.cols, i / self.cols);
        Area { left: c * TILE, top: r * TILE, right: (c + 1) * TILE, bottom: (r + 1) * TILE }
    }
}

/// What does not move, learned slowly, so that what moves stands out whole, not only its edges.
pub struct Background {
    pixels: Vec<f32>,
    pub width: usize,
    pub height: usize,
}

impl Background {
    pub fn new(g: &Grey) -> Background {
        Background { pixels: g.pixels.iter().map(|&p| p as f32).collect(), width: g.width, height: g.height }
    }
    /// Pixels further than `threshold` from the background, then the background moves a little towards `g`.
    pub fn foreground(&mut self, g: &Grey, threshold: f32, learn: f32) -> Vec<bool> {
        if g.pixels.len() != self.pixels.len() {
            *self = Background::new(g);
        }
        let mut mask = Vec::with_capacity(g.pixels.len());
        for (b, &p) in self.pixels.iter_mut().zip(&g.pixels) {
            let p = p as f32;
            mask.push((p - *b).abs() > threshold);
            *b += (p - *b) * learn;
        }
        mask
    }
}

/// For a camera or film grain, where no two frames are the same: the typical difference between two frames.
pub fn noise(before: &Grey, now: &Grey) -> u8 {
    let mut count = [0usize; 256];
    for (&a, &b) in before.pixels.iter().zip(&now.pixels) {
        count[a.abs_diff(b) as usize] += 1
    }
    let (half, mut seen) = (before.pixels.len() / 2, 0);
    for (d, &n) in count.iter().enumerate() {
        seen += n;
        if seen > half {
            return d as u8;
        }
    }
    0
}
