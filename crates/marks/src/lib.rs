//! Marks as a hand draws them: around something, under it, over it, or an arrow to it. It knows no screen: it is told
//! where the thing is, and answers which dots to colour, in the order a pen would reach them.
mod ink;
mod shape;

use std::str::FromStr;

/// A part of the screen, in its pixels.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Area {
    pub left: f32,
    pub top: f32,
    pub right: f32,
    pub bottom: f32,
}

#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
pub enum How {
    #[default]
    Box,
    Circle,
    Underline,
    Arrow,
    Highlight,
}

#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
pub enum Colour {
    #[default]
    Blue,
    Yellow,
    Green,
    Red,
}

impl Colour {
    pub fn rgb(self) -> [f32; 3] {
        match self {
            Colour::Blue => [47.0, 107.0, 255.0],
            Colour::Yellow => [255.0, 204.0, 0.0],
            Colour::Green => [38.0, 178.0, 90.0],
            Colour::Red => [240.0, 62.0, 52.0],
        }
    }
}

impl FromStr for How {
    type Err = ();
    fn from_str(s: &str) -> Result<How, ()> {
        Ok(match s {
            "box" => How::Box,
            "circle" => How::Circle,
            "underline" => How::Underline,
            "arrow" => How::Arrow,
            "highlight" => How::Highlight,
            _ => return Err(()),
        })
    }
}
impl FromStr for Colour {
    type Err = ();
    fn from_str(s: &str) -> Result<Colour, ()> {
        Ok(match s {
            "blue" => Colour::Blue,
            "yellow" => Colour::Yellow,
            "green" => Colour::Green,
            "red" => Colour::Red,
            _ => return Err(()),
        })
    }
}

/// One pixel of a mark.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Dot {
    pub x: i32,
    pub y: i32,
    pub rgb: [f32; 3],
    /// From 0, not there, to 1, all colour.
    pub light: f32,
    /// When the pen gets here, from 0 to 1.
    pub at: f32,
}

/// Larger than this, a marker becomes a box, and a box has no colour inside. In units of the interface.
const MARKED: f32 = 500_000.0;
const TINTED: f32 = 120_000.0;

/// `areas`: the thing, or each line of a text. `unit`: so many pixels are one of the interface.
pub fn draw(areas: &[Area], how: How, colour: Colour, unit: f32) -> Vec<Dot> {
    let Some(all) = areas.iter().copied().reduce(Area::with) else { return vec![] };
    let (rgb, large) = (colour.rgb(), all.wide() * all.high() / (unit * unit));
    match how {
        // Nobody drags a marker over half a screen.
        How::Highlight if large > MARKED => draw(areas, How::Box, colour, unit),
        How::Highlight => areas.iter().enumerate().flat_map(|(i, a)| ink::over(a, i, areas.len(), rgb, unit)).collect(),
        How::Underline => {
            let line = |(i, a): (usize, &Area)| ink::along(&[shape::under(a, unit)], (i, areas.len()), rgb, unit);
            areas.iter().enumerate().flat_map(line).collect()
        }
        How::Box => {
            let around = all.wider(5.0 * unit);
            let mut dots = if large < TINTED { ink::inside(&around, rgb, 9.0 * unit) } else { vec![] };
            dots.extend(ink::along(&[shape::around(&around, unit)], (0, 1), rgb, unit));
            dots
        }
        How::Circle => ink::along(&[shape::circle(&all, unit)], (0, 1), rgb, unit),
        How::Arrow => ink::along(&shape::arrow(&all, unit), (0, 1), rgb, unit),
    }
}

impl Area {
    fn with(self, o: Area) -> Area {
        Area {
            left: self.left.min(o.left),
            top: self.top.min(o.top),
            right: self.right.max(o.right),
            bottom: self.bottom.max(o.bottom),
        }
    }
    fn wider(self, by: f32) -> Area {
        Area { left: self.left - by, top: self.top - by, right: self.right + by, bottom: self.bottom + by }
    }
    fn wide(&self) -> f32 {
        self.right - self.left
    }
    fn high(&self) -> f32 {
        self.bottom - self.top
    }
}
