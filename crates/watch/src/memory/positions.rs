//! Where every tracked thing was, a fixed number of times a second, written as small differences from the time
//! before. A whole match of 23 things comes to a few megabytes, and any moment can be drawn again from it.
use std::collections::HashMap;

/// Every 100 samples, all positions are written in full, so a moment is found without reading from the start.
const EVERY: usize = 100;

fn varint(out: &mut Vec<u8>, mut v: u64) {
    while v >= 0x80 {
        out.push(v as u8 | 0x80);
        v >>= 7;
    }
    out.push(v as u8)
}

fn read_varint(data: &[u8], at: &mut usize) -> u64 {
    let (mut v, mut shift) = (0u64, 0);
    while let Some(&b) = data.get(*at) {
        *at += 1;
        v |= ((b & 0x7f) as u64) << shift;
        if b < 0x80 {
            break;
        }
        shift += 7;
    }
    v
}

fn zig(v: i64) -> u64 {
    ((v << 1) ^ (v >> 63)) as u64
}

fn zag(v: u64) -> i64 {
    (v >> 1) as i64 ^ -((v & 1) as i64)
}

pub struct Positions {
    /// Samples a second.
    pub rate: f64,
    pub start: Option<f64>,
    data: Vec<u8>,
    marks: Vec<usize>,
    last: HashMap<u32, (i64, i64)>,
    samples: usize,
}

impl Positions {
    pub fn new(rate: f64) -> Positions {
        Positions { rate, start: None, data: vec![], marks: vec![], last: HashMap::new(), samples: 0 }
    }
    /// Positions to a tenth of a unit (pixel, or 10 cm on a pitch).
    pub fn push(&mut self, time: f64, things: &[(u32, f64, f64)]) {
        self.start.get_or_insert(time);
        if self.samples % EVERY == 0 {
            self.marks.push(self.data.len());
            self.last.clear();
        }
        varint(&mut self.data, things.len() as u64);
        for &(id, x, y) in things {
            let (x, y) = ((x * 10.0).round() as i64, (y * 10.0).round() as i64);
            let (px, py) = self.last.get(&id).copied().unwrap_or((0, 0));
            varint(&mut self.data, id as u64);
            varint(&mut self.data, zig(x - px));
            varint(&mut self.data, zig(y - py));
            self.last.insert(id, (x, y));
        }
        self.samples += 1;
    }
    /// Where everything was at `time`, from the nearest sample.
    pub fn at(&self, time: f64) -> Vec<(u32, f64, f64)> {
        let Some(start) = self.start else { return vec![] };
        let want = (((time - start) * self.rate).round().max(0.0) as usize).min(self.samples.saturating_sub(1));
        let (mut at, mut last, mut now) = (self.marks[want / EVERY], HashMap::new(), vec![]);
        for _ in want / EVERY * EVERY..=want {
            now.clear();
            for _ in 0..read_varint(&self.data, &mut at) {
                let id = read_varint(&self.data, &mut at) as u32;
                let (px, py) = last.get(&id).copied().unwrap_or((0i64, 0i64));
                let (x, y) = (px + zag(read_varint(&self.data, &mut at)), py + zag(read_varint(&self.data, &mut at)));
                last.insert(id, (x, y));
                now.push((id, x as f64 / 10.0, y as f64 / 10.0));
            }
        }
        now
    }
    pub fn samples(&self) -> usize {
        self.samples
    }
    pub fn bytes(&self) -> usize {
        self.data.len()
    }
}
