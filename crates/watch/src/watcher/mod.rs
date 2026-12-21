//! Frames and sound in; a timeline, positions and a few kept pictures out. Each frame climbs the ladder and stops
//! at the first step with nothing new. The AI is asked only through the `Oracle`, within a budget of tokens.
use crate::belief::{counter::Counter, surprise::{Budget, Moment}};
use crate::echo::{fingerprint::{Library, RATE as PRINT}, level::Level, spectrum::resample};
use crate::frame::{Area, Frame, Grey};
use crate::memory::{keep::{Keep, Ring}, positions::Positions, timeline::{Event, Timeline}};
use crate::plan::{parse::Plan, rules::{Rules, World}};
use crate::trail::{change::{Background, Tiles}, glyphs::Glyphs, motion::Motion, shots::Shots, things::{things, Thing}, track::Tracker};
use std::collections::HashMap;
use std::time::Instant;

mod follow;
mod hear;
mod see;

/// The AI, asked only about what nothing on the computer could settle.
pub trait Oracle {
    /// The text in a small crop that the font codebook does not know yet.
    fn read(&mut self, crop: &Frame) -> Option<String>;
}

/// No AI at all: what cannot be read stays unread.
pub struct Nobody;

impl Oracle for Nobody {
    fn read(&mut self, _: &Frame) -> Option<String> {
        None
    }
}

#[derive(Clone, Debug, Default)]
pub struct Stats {
    pub frames: usize,
    /// Frames that stopped at step 1: nothing changed.
    pub still: usize,
    pub shifted: usize,
    pub cuts: usize,
    pub asked: usize,
    pub tokens: u32,
    pub sight_ms: f64,
    pub sound_ms: f64,
}

struct Reading {
    name: String,
    area: Area,
    glyphs: Glyphs,
    counter: Counter,
}

pub struct Watcher {
    rules: Rules,
    readings: Vec<Reading>,
    values: HashMap<String, String>,
    tiles: Option<Tiles>,
    grey: Option<Grey>,
    motion: Motion,
    shots: Shots,
    background: Option<Background>,
    pub tracker: Tracker,
    budget: Budget,
    level: Level,
    rate: u32,
    library: Library,
    audio: Vec<f32>,
    audio_start: f64,
    since_search: usize,
    last_heard: HashMap<String, f64>,
    heard: Vec<(String, f64)>,
    loud_until: f64,
    pub timeline: Timeline,
    pub positions: Positions,
    ring: Option<Ring>,
    pub kept: Vec<(f64, String, Frame)>,
    pub said: Vec<(f64, String)>,
    pub keys: Vec<(f64, String)>,
    pub stopped: bool,
    pub stats: Stats,
    last_time: Option<f64>,
}

