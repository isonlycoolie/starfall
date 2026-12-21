//! Sounds known again exactly: the peaks of the spectrogram, hashed in pairs, as music-recognition apps do.
//! A game's sounds are the same recording every time, so once one is named, it is found by arithmetic ever after.
use super::spectrum::{resample, stft};
use std::collections::HashMap;

pub const RATE: u32 = 8000;
const SIZE: usize = 512;
const HOP: usize = 128;
const BANDS: [(usize, usize); 6] = [(2, 10), (10, 20), (20, 40), (40, 80), (80, 160), (160, 257)];

fn peaks(samples: &[f32]) -> Vec<(usize, usize)> {
    let s = stft(samples, RATE, SIZE, HOP);
    let mut found = vec![];
    for (t, frame) in s.frames.iter().enumerate() {
        let mean = frame.iter().sum::<f32>() / frame.len() as f32;
        for &(lo, hi) in &BANDS {
            let (bin, &m) = frame[lo..hi].iter().enumerate().max_by(|a, b| a.1.total_cmp(b.1)).unwrap();
            if m > mean * 3.0 && m > 0.05 {
                found.push((t, lo + bin))
            }
        }
    }
    found
}

/// Each peak paired with up to five that follow it soon after: (frequency, frequency, time between).
fn hashes(samples: &[f32]) -> Vec<(u32, usize)> {
    let p = peaks(samples);
    let mut out = vec![];
    for (i, &(t1, f1)) in p.iter().enumerate() {
        let near =
            p[i + 1..].iter().filter(|&&(t2, f2)| (1..=40).contains(&(t2 - t1)) && f2.abs_diff(f1) <= 64).take(5);
        out.extend(near.map(|&(t2, f2)| (((f1 as u32) << 15) | ((f2 as u32) << 6) | (t2 - t1) as u32, t1)));
    }
    out
}

#[derive(Clone, Debug, PartialEq)]
pub struct Found {
    pub name: String,
    /// Seconds from the start of what was searched to where the sound begins.
    pub at: f64,
    pub votes: usize,
    /// How long the known sound lasts: a steady sound matches anywhere along itself, so `at` is only this sure.
    pub length: f64,
}

#[derive(Default)]
pub struct Library {
    names: Vec<String>,
    sizes: Vec<usize>,
    /// How long each sound lasts, in seconds: two finds closer than this are one sound.
    lengths: Vec<f64>,
    index: HashMap<u32, Vec<(usize, usize)>>,
}

impl Library {
    pub fn learn(&mut self, name: &str, samples: &[f32], rate: u32) {
        let id = self.names.len();
        let h = hashes(&resample(samples, rate, RATE));
        self.sizes.push(h.len());
        self.lengths.push(samples.len() as f64 / rate as f64);
        self.names.push(name.into());
        h.into_iter().for_each(|(k, t)| self.index.entry(k).or_default().push((id, t)));
    }
    pub fn is_empty(&self) -> bool {
        self.names.is_empty()
    }
    /// Every known sound in `samples`: pairs that agree on one offset in time vote for it.
    pub fn find(&self, samples: &[f32], rate: u32) -> Vec<Found> {
        let mut votes: HashMap<(usize, i64), usize> = HashMap::new();
        for (k, tq) in hashes(&resample(samples, rate, RATE)) {
            for &(id, t) in self.index.get(&k).into_iter().flatten() {
                *votes.entry((id, tq as i64 - t as i64)).or_default() += 1;
            }
        }
        let mut found: Vec<Found> = vec![];
        let mut ranked: Vec<_> = votes.into_iter().collect();
        // Most votes first; on a tie the earlier offset, so the same sound gives the same answer every run.
        ranked.sort_by_key(|&((id, offset), v)| (std::cmp::Reverse(v), offset, id));
        for ((id, offset), v) in ranked {
            let at = offset as f64 * HOP as f64 / RATE as f64;
            let enough = v >= 6 && v * 5 >= self.sizes[id];
            if enough
                && !found.iter().any(|f| f.name == self.names[id] && (f.at - at).abs() < self.lengths[id].max(0.5))
            {
                found.push(Found { name: self.names[id].clone(), at, votes: v, length: self.lengths[id] })
            }
        }
        found
    }
}
