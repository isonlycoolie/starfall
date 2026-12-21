//! What is kept besides the written data, as the brief says: crops around events, each different still once.
use crate::frame::Frame;
use crate::trail::hash::{hamming, phash};
use std::collections::VecDeque;

#[derive(Clone, Debug, PartialEq)]
pub enum Keep {
    /// The source can be read again: keep nothing but times.
    Pointer,
    Data,
    /// Pictures from `before` seconds ahead of each event to `after` it.
    Crops {
        before: f64,
        after: f64,
    },
    Clips(f64),
    Low,
    Stills,
    State(String),
    /// How long to keep it all.
    For(f64),
}

/// The last seconds of frames, a few a second, so the moments before an event are still there when it is noticed.
pub struct Ring {
    pub seconds: f64,
    pub per_second: f64,
    frames: VecDeque<Frame>,
}

impl Ring {
    pub fn new(seconds: f64, per_second: f64) -> Ring {
        Ring { seconds, per_second, frames: VecDeque::new() }
    }
    /// Whether a frame at `time` would be kept, so a small copy is only made when it will be.
    pub fn wants(&self, time: f64) -> bool {
        self.frames.back().is_none_or(|b| time - b.time >= 1.0 / self.per_second - 1e-6)
    }
    pub fn push(&mut self, f: &Frame) {
        if !self.wants(f.time) {
            return;
        }
        self.frames.push_back(f.clone());
        while self.frames.front().is_some_and(|a| f.time - a.time > self.seconds) {
            self.frames.pop_front();
        }
    }
    pub fn since(&self, t: f64) -> Vec<&Frame> {
        self.frames.iter().filter(|f| f.time >= t).collect()
    }
}

/// Each picture that differs from the last one kept: a slide, a page, a board after a move.
#[derive(Default)]
pub struct Stills {
    last: Option<u64>,
    pub kept: Vec<Frame>,
}

impl Stills {
    pub fn offer(&mut self, f: &Frame) -> bool {
        let h = phash(&f.grey());
        let new = self.last.is_none_or(|l| hamming(l, h) > 10);
        if new {
            self.last = Some(h);
            self.kept.push(f.clone());
        }
        new
    }
}
