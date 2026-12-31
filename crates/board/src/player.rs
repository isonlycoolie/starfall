//! When the pen is where. It is told how much time went by, and says what is to be shown.
use crate::pen::{long, Stroke, P};
use crate::sheet::{Does, Item, Sheet};

/// Something for whoever shows the board.
#[derive(Clone, Debug, PartialEq)]
pub enum Happens {
    Say(String),
    /// The pen waits until it is told to go on.
    Page(String),
    Open(usize),
    /// The exam stands ready to begin. The pen waits.
    Gate,
    Rest(f32),
    Save,
    Look(usize),
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Phase {
    /// The pen is lifted and goes to where the next stroke begins.
    Goes,
    Draws,
}

/// Where the pen is in all there is to do.
pub struct Player {
    /// The item, the stroke in it, and how much of that is drawn, from 0 to 1.
    pub at: usize,
    pub stroke: usize,
    pub part: f32,
    pub pen: P,
    /// The pen is on its way or writes.
    pub writes: bool,
    /// Something else has to happen first.
    pub held: bool,
    /// Much faster, as for the questions of an exam.
    pub haste: f32,
    phase: Phase,
    gone: f32,
    from: P,
    /// All the time there was, and until when they still read what was said last.
    clock: f32,
    read: f32,
}

/// What they need to read this.
fn reading(words: &str) -> f32 {
    680.0 + 44.0 * words.chars().count() as f32
}
fn takes(points: &[P], pace: f32) -> f32 {
    30.0 + long(points) / (1.05 * pace)
}
fn travels(far: f32) -> f32 {
    if far < 26.0 {
        24.0
    } else {
        (90.0 + far * 0.55).min(420.0)
    }
}
/// Slow, fast, slow.
fn both(t: f32) -> f32 {
    if t < 0.5 {
        4.0 * t * t * t
    } else {
        1.0 - (2.0 - 2.0 * t).powi(3) / 2.0
    }
}

impl Default for Player {
    fn default() -> Player {
        Player {
            at: 0,
            stroke: 0,
            part: 0.0,
            pen: (300.0, 120.0),
            writes: false,
            held: false,
            haste: 1.0,
            phase: Phase::Goes,
            gone: 0.0,
            from: (300.0, 120.0),
            clock: 0.0,
            read: 0.0,
        }
    }
}

