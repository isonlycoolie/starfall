//! Reading text drawn in a fixed font, such as a score or a clock in a game. Each letter is learned once from a
//! picture whose text the AI named, then known by Hamming distance: the font's own codebook.
use crate::frame::{Area, Grey};

const W: usize = 8;
const H: usize = 12;

/// The letters of a line of text, left to right: columns with ink, split at columns without.
fn letters(g: &Grey) -> (Vec<Area>, u8) {
    let (low, high) = g.pixels.iter().fold((255u8, 0u8), |(l, h), &p| (l.min(p), h.max(p)));
    let ink = ((low as u16 + high as u16) / 2) as u8;
    if high - low < 40 {
        return (vec![], ink);
    }
    let inked = |x: usize| (0..g.height).any(|y| g.at(x, y) > ink);
    let mut found = vec![];
    let mut x = 0;
    while x < g.width {
        if !inked(x) {
            x += 1;
            continue;
        }
        let left = x;
        while x < g.width && inked(x) {
            x += 1
        }
        let rows: Vec<usize> = (0..g.height).filter(|&y| (left..x).any(|u| g.at(u, y) > ink)).collect();
        found.push(Area { left, top: rows[0], right: x, bottom: rows[rows.len() - 1] + 1 });
    }
    (found, ink)
}

/// A letter as 96 bits: its box scaled to 8 x 12, ink or not. Its height relative to the line keeps "-" apart.
fn code(g: &Grey, a: Area, ink: u8, line: usize) -> u128 {
    let mut c = 0u128;
    for y in 0..H {
        for x in 0..W {
            let (u, v) = (a.left + x * a.width() / W, a.top + y * a.height() / H);
            c = c << 1 | (g.at(u, v) > ink) as u128;
        }
    }
    c ^ ((a.height() * 8 / line.max(1)) as u128) << 100
}

#[derive(Default)]
pub struct Glyphs {
    known: Vec<(u128, char)>,
}

impl Glyphs {
    /// Learns every letter in `g` from `text`, which the AI read from the same picture. False if they do not line up.
    pub fn teach(&mut self, g: &Grey, text: &str) -> bool {
        let (parts, ink) = letters(g);
        let chars: Vec<char> = text.chars().filter(|c| !c.is_whitespace()).collect();
        if parts.len() != chars.len() || parts.is_empty() {
            return false;
        }
        let line = parts.iter().map(Area::height).max().unwrap_or(1);
        for (a, ch) in parts.into_iter().zip(chars) {
            let c = code(g, a, ink, line);
            if !self.known.iter().any(|&(k, _)| k == c) {
                self.known.push((c, ch))
            }
        }
        true
    }
    /// The text, and how sure: 1 when every letter is exactly one already learned.
    pub fn read(&self, g: &Grey) -> Option<(String, f32)> {
        let (parts, ink) = letters(g);
        if parts.is_empty() || self.known.is_empty() {
            return None;
        }
        let line = parts.iter().map(Area::height).max().unwrap_or(1);
        let (mut text, mut worst) = (String::new(), 0);
        for a in parts {
            let c = code(g, a, ink, line);
            let (d, ch) = self.known.iter().map(|&(k, ch)| ((k ^ c).count_ones(), ch)).min()?;
            text.push(ch);
            worst = worst.max(d);
        }
        Some((text, 1.0 - worst as f32 / (W * H) as f32))
    }
}
