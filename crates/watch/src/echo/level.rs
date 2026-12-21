//! Loudness every 10 ms. Silence stops here, and a sudden jump (a shot, a slam, a cheer) is an event in itself.
use std::collections::VecDeque;

pub fn rms(s: &[f32]) -> f32 {
    (s.iter().map(|v| v * v).sum::<f32>() / s.len().max(1) as f32).sqrt()
}

pub fn decibels(rms: f32) -> f32 {
    20.0 * rms.max(1e-6).log10()
}

#[derive(Clone, Copy, Debug)]
pub struct Loud {
    pub time: f64,
    pub db: f32,
    /// Far louder than the second before.
    pub jump: bool,
}

pub struct Level {
    piece: usize,
    rate: u32,
    rest: Vec<f32>,
    recent: VecDeque<f32>,
    pub time: f64,
    /// Decibels above the median of the last second that count as a jump.
    pub jump: f32,
}

impl Level {
    pub fn new(rate: u32) -> Level {
        Level { piece: rate as usize / 100, rate, rest: vec![], recent: VecDeque::new(), time: 0.0, jump: 12.0 }
    }
    pub fn push(&mut self, samples: &[f32]) -> Vec<Loud> {
        self.rest.extend_from_slice(samples);
        let mut out = vec![];
        while self.rest.len() >= self.piece {
            let db = decibels(rms(&self.rest[..self.piece]));
            self.rest.drain(..self.piece);
            let mut sorted: Vec<f32> = self.recent.iter().copied().collect();
            sorted.sort_by(f32::total_cmp);
            let median = sorted.get(sorted.len() / 2).copied().unwrap_or(db);
            out.push(Loud {
                time: self.time,
                db,
                jump: self.recent.len() >= 50 && db - median > self.jump && db > -50.0,
            });
            self.recent.push_back(db);
            if self.recent.len() > 100 {
                self.recent.pop_front();
            }
            self.time += self.piece as f64 / self.rate as f64;
        }
        out
    }
}
