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

