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
