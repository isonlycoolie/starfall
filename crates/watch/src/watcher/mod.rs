//! Frames and sound in; a timeline, positions and a few kept pictures out. Each frame climbs the ladder and stops
//! at the first step with nothing new. The AI is asked only through the `Oracle`, within a budget of tokens.
use crate::belief::{
    counter::Counter,
    surprise::{Budget, Moment},
};
use crate::echo::{
    fingerprint::{Library, RATE as PRINT},
    level::Level,
    spectrum::resample,
    speech::{Listener, Pieces},
};
use crate::frame::{Area, Frame, Grey};
use crate::memory::{
    keep::{Keep, Ring},
    positions::Positions,
    timeline::{Event, Timeline},
};
use crate::plan::{
    parse::Plan,
    rules::{Rules, World},
};
use crate::trail::{
    change::{Background, Tiles},
    glyphs::Glyphs,
    motion::Motion,
    shots::Shots,
    things::{things, Thing},
    track::Tracker,
};
use std::collections::HashMap;
use std::time::Instant;

mod follow;
mod hear;
mod see;

/// The AI, asked only about what nothing on the computer could settle.
pub trait Oracle {
    /// The text in a small crop that the font codebook does not know yet.
    fn read(&mut self, crop: &Frame) -> Option<String>;
    /// Whether asking is worth anything at all. Without a reader, areas are followed by how they look.
    fn can_read(&self) -> bool {
        true
    }
}

/// No AI at all: what cannot be read stays unread.
pub struct Nobody;

impl Oracle for Nobody {
    fn read(&mut self, _: &Frame) -> Option<String> {
        None
    }
    fn can_read(&self) -> bool {
        false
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
    /// Without a reader: the look of the area as it last held still, and the look and time of a change not yet
    /// settled.
    shown: Option<Vec<u8>>,
    moving: Option<(Vec<u8>, f64)>,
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
    /// The speech model the app gave, if any, and the pieces of sound it is given.
    listener: Option<Box<dyn Listener>>,
    pieces: Pieces,
    loud_until: f64,
    /// When loud sounds began, over the last seconds searched.
    onsets: Vec<f64>,
    was_jump: bool,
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

impl Watcher {
    /// `rate` is the rate of the sound that will be heard.
    pub fn new(plan: &Plan, rate: u32) -> Watcher {
        let readings = plan.areas.iter().map(|(name, area, counts)| Reading {
            name: name.clone(),
            area: *area,
            glyphs: Glyphs::default(),
            counter: Counter::new(*counts),
            shown: None,
            moving: None,
        });
        let ring = plan.keep.iter().find_map(|k| match k {
            Keep::Crops { before, .. } => Some(Ring::new(*before, 5.0)),
            _ => None,
        });
        Watcher {
            rules: Rules::new(plan.rules.clone()),
            readings: readings.collect(),
            values: HashMap::new(),
            tiles: None,
            grey: None,
            motion: Motion::default(),
            shots: Shots::default(),
            background: None,
            tracker: Tracker::default(),
            budget: Budget::new(3000),
            level: Level::new(rate),
            rate,
            library: Library::default(),
            audio: vec![],
            audio_start: 0.0,
            since_search: 0,
            last_heard: HashMap::new(),
            heard: vec![],
            listener: None,
            pieces: Pieces::new(rate),
            loud_until: f64::MIN,
            onsets: vec![],
            was_jump: false,
            timeline: Timeline::default(),
            positions: Positions::new(10.0),
            ring,
            kept: vec![],
            said: vec![],
            keys: vec![],
            stopped: false,
            stats: Stats::default(),
            last_time: None,
        }
    }
    /// A sound the AI named once; from now on it is found by its fingerprint.
    /// Words, tone and sounds that are not words come from this, piece by piece.
    pub fn listen_with(&mut self, listener: Box<dyn Listener>) {
        self.listener = Some(listener)
    }
    pub fn learn_sound(&mut self, name: &str, samples: &[f32], rate: u32) {
        self.library.learn(name, samples, rate)
    }
    pub fn areas(&self) -> Vec<String> {
        self.readings.iter().map(|r| r.name.clone()).collect()
    }
}
