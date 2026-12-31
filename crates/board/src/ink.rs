//! Strokes as pixels. The sheet is far too long for one picture, so it is made of tiles.
use crate::pen::{long, Ink, Stroke, P};
use crate::sheet::{Does, Sheet};

/// Of light or dark: what each ink looks like.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Colours {
    pub dark: bool,
}

impl Colours {
    /// Red, green and blue, and how much it covers.
    pub fn of(&self, ink: Ink) -> ([u8; 3], f32) {
        match (ink, self.dark) {
            (Ink::Black, false) => ([0x1a, 0x1a, 0x1c], 1.0),
            (Ink::Blue, false) => ([0x20, 0x59, 0xf0], 1.0),
            (Ink::Red, false) => ([0xdc, 0x3a, 0x2c], 1.0),
            (Ink::Green, false) => ([0x1f, 0x8f, 0x4e], 1.0),
            (Ink::Marker, false) => ([0xff, 0xd8, 0x4a], 0.75),
            (Ink::Black, true) => ([0xf1, 0xf1, 0xef], 1.0),
            (Ink::Blue, true) => ([0x7e, 0xa8, 0xff], 1.0),
            (Ink::Red, true) => ([0xff, 0x8a, 0x7d], 1.0),
            (Ink::Green, true) => ([0x7f, 0xd6, 0x9b], 1.0),
            (Ink::Marker, true) => ([0xb8, 0x93, 0x1c], 0.55),
        }
    }
}

/// A part of the sheet, see-through where nothing is. Four bytes a pixel, already multiplied by what they cover.
#[derive(Clone)]
pub struct Tile {
    pub wide: usize,
    pub high: usize,
    /// The first column and row of the sheet in it, in pixels.
    pub left: i32,
    pub top: i32,
    pub pixels: Vec<u8>,
}

impl Tile {
    pub fn new(wide: usize, high: usize, (left, top): (i32, i32)) -> Tile {
        Tile { wide, high, left, top, pixels: vec![0; wide * high * 4] }
    }
    /// Just large enough for one stroke.
    pub fn around(stroke: &Stroke, scale: f32) -> Tile {
        let a = stroke.area().wider(2.0);
        let (left, top) = ((a.x * scale).floor(), (a.y * scale).floor());
        let size = |v: f32| (v * scale).ceil().max(1.0) as usize + 1;
        Tile::new(size(a.w), size(a.h), (left as i32, top as i32))
    }

    /// One stroke as far as the pen has come, where so many pixels are one of the board.
    pub fn draw(&mut self, stroke: &Stroke, part: f32, scale: f32, colours: Colours) {
        let points = stroke.points();
        let (half, mut left) = (stroke.wide * scale / 2.0, long(&points) * part);
        let real = |p: P| (p.0 * scale - self.left as f32, p.1 * scale - self.top as f32);
        let area = stroke.area();
        let (a, b) = (real((area.x, area.y)), real((area.right(), area.bottom())));
        let x0 = (a.0 - 2.0).floor().clamp(0.0, self.wide as f32) as usize;
        let x1 = (b.0 + 3.0).ceil().clamp(0.0, self.wide as f32) as usize;
        let y0 = (a.1 - 2.0).floor().clamp(0.0, self.high as f32) as usize;
        let y1 = (b.1 + 3.0).ceil().clamp(0.0, self.high as f32) as usize;
        if x0 >= x1 || y0 >= y1 {
            return;
        }
        // How much of each pixel the whole stroke covers, so that where it crosses itself nothing is drawn twice.
        let w = x1 - x0;
        let mut cover = vec![0f32; w * (y1 - y0)];
        for pair in points.windows(2) {
            if left <= 0.0 {
                break;
            }
            let one = (pair[1].0 - pair[0].0).hypot(pair[1].1 - pair[0].1);
            let t = if one > left { left / one } else { 1.0 };
            left -= one;
            let end = (pair[0].0 + (pair[1].0 - pair[0].0) * t, pair[0].1 + (pair[1].1 - pair[0].1) * t);
            let (a, b) = (real(pair[0]), real(end));
            let (dx, dy) = (b.0 - a.0, b.1 - a.1);
            let square = (dx * dx + dy * dy).max(1e-6);
            let far = half + 1.0;
            let from = |v: f32, w: f32, low: usize| (v.min(w) - far).floor().max(low as f32) as usize;
            let to = |v: f32, w: f32, high: usize| (v.max(w) + far).ceil().clamp(0.0, high as f32) as usize;
            for y in from(a.1, b.1, y0)..to(a.1, b.1, y1) {
                for x in from(a.0, b.0, x0)..to(a.0, b.0, x1) {
                    let (px, py) = (x as f32 + 0.5 - a.0, y as f32 + 0.5 - a.1);
                    let u = ((px * dx + py * dy) / square).clamp(0.0, 1.0);
                    let off = (px - dx * u).hypot(py - dy * u);
                    let much = (half + 0.5 - off).clamp(0.0, 1.0);
                    let c = &mut cover[(y - y0) * w + x - x0];
                    *c = c.max(much)
                }
            }
        }
        let (rgb, covers) = colours.of(stroke.ink);
        for y in y0..y1 {
            for x in x0..x1 {
                let much = cover[(y - y0) * w + x - x0] * covers;
                if much <= 0.003 {
                    continue;
                }
                let p = &mut self.pixels[(y * self.wide + x) * 4..][..4];
                // A marker goes under what is written.
                let (new, old) = if stroke.ink == Ink::Marker {
                    (much * (1.0 - p[3] as f32 / 255.0), 1.0)
                } else {
                    (much, 1.0 - much)
                };
                for (i, c) in rgb.iter().enumerate() {
                    p[i] = (*c as f32 * new + p[i] as f32 * old).round().min(255.0) as u8
                }
                p[3] = (255.0 * new + p[3] as f32 * old).round().min(255.0) as u8
            }
        }
    }

    /// Everything of the sheet that lies here, up to the stroke the pen is at.
    pub fn fill(&mut self, sheet: &Sheet, until: (usize, usize), scale: f32, colours: Colours) {
        let (top, low) = (self.top as f32 / scale, (self.top + self.high as i32) as f32 / scale);
        for (i, item) in sheet.items.iter().enumerate().take(until.0 + 1) {
            let Does::Ink(strokes, _) = &item.does else { continue };
            // A letter may reach a little further than its line.
            if item.area.bottom() + 40.0 < top || item.area.y - 40.0 > low {
                continue;
            }
            let n = if i == until.0 { until.1.min(strokes.len()) } else { strokes.len() };
            strokes[..n].iter().for_each(|s| self.draw(s, 1.0, scale, colours))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_stroke_grows_and_does_not_darken_itself() {
        let line = Stroke::free(vec![(10.0, 10.0), (50.0, 10.0), (90.0, 10.0)], Ink::Black, 4.0);
        let shown = |part: f32| {
            let mut t = Tile::new(100, 20, (0, 0));
            t.draw(&line, part, 1.0, Colours { dark: false });
            t.pixels.chunks(4).filter(|p| p[3] > 128).count()
        };
        assert!(shown(0.5) > 100 && shown(1.0) > shown(0.5) * 3 / 2);
    }
    #[test]
    fn a_marker_stays_under_the_words() {
        let mut t = Tile::new(20, 20, (0, 0));
        let one = |ink| Stroke::free(vec![(2.0, 10.0), (18.0, 10.0)], ink, 6.0);
        t.draw(&one(Ink::Black), 1.0, 1.0, Colours { dark: false });
        let before = t.pixels.clone();
        t.draw(&one(Ink::Marker), 1.0, 1.0, Colours { dark: false });
        let middle = (10 * 20 + 10) * 4;
        assert_eq!(before[middle..middle + 4], t.pixels[middle..middle + 4]);
    }
}
