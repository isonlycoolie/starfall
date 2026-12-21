//! A made-up match with known truth, for tests: six players and a ball on a textured pitch, a score drawn in a
//! fixed font, a cut to a replay after each goal, a camera pan, whistles, a horn at each goal and a crowd that
//! gets louder. Everything is made from numbers, so every run is the same.
use crate::frame::{Area, Frame};

pub const WIDTH: usize = 320;
pub const HEIGHT: usize = 180;
pub const FPS: f64 = 25.0;
pub const RATE: u32 = 16000;

/// Digits 0 to 9 and "-", three pixels wide and five high.
const FONT: [[u8; 5]; 11] = [
    [7, 5, 5, 5, 7],
    [2, 6, 2, 2, 7],
    [7, 1, 7, 4, 7],
    [7, 1, 7, 1, 7],
    [5, 5, 7, 1, 1],
    [7, 4, 7, 1, 7],
    [7, 4, 7, 5, 7],
    [7, 1, 1, 1, 1],
    [7, 5, 7, 5, 7],
    [7, 5, 7, 1, 7],
    [0, 0, 7, 0, 0],
];

fn noise(seed: u64) -> f32 {
    let mut x = seed.wrapping_mul(0x9e37_79b9_7f4a_7c15);
    x ^= x >> 31;
    x = x.wrapping_mul(0xbf58_476d_1ce4_e5b9);
    x ^= x >> 29;
    (x >> 40) as f32 / (1u64 << 23) as f32 - 1.0
}

pub struct Truth {
    pub goals: Vec<f64>,
    pub whistles: Vec<f64>,
    pub cuts: Vec<f64>,
}

pub struct Match {
    pub seconds: f64,
    pub truth: Truth,
    sides: [usize; 3],
}

impl Match {
    pub fn new(seconds: f64) -> Match {
        let goals = vec![seconds * 0.2, seconds * 0.45, seconds * 0.7];
        let cuts = goals.iter().flat_map(|g| [g + 1.5, g + 4.5]).collect();
        let truth = Truth { goals, whistles: vec![1.0, seconds * 0.5, seconds - 2.0], cuts };
        Match { seconds, truth, sides: [0, 1, 0] }
    }
    pub fn frames(&self) -> usize {
        (self.seconds * FPS) as usize
    }
    pub fn score_at(&self, t: f64) -> String {
        let mut s = [0; 2];
        self.truth.goals.iter().zip(self.sides).filter(|(g, _)| **g <= t + 1e-9).for_each(|(_, side)| s[side] += 1);
        format!("{}-{}", s[0], s[1])
    }
    pub fn score_area() -> Area {
        Area { left: 6, top: 6, right: 60, bottom: 32 }
    }
    fn replay(&self, t: f64) -> bool {
        self.truth.goals.iter().any(|g| t >= g + 1.5 && t < g + 4.5)
    }
    /// How far the camera has panned, in pixels: two a frame through a stretch in the middle of the first half.
    fn pan(&self, t: f64) -> i64 {
        let (a, b) = (self.seconds * 0.3, self.seconds * 0.35);
        ((t.clamp(a, b) - a) * FPS * 2.0) as i64
    }
    pub fn frame(&self, i: usize) -> Frame {
        let t = i as f64 / FPS;
        let mut f = Frame::blank(WIDTH, HEIGHT, t);
        let (off, base) = (self.pan(t), if self.replay(t) { [90, 90, 120] } else { [40, 140, 50] });
        for y in 0..HEIGHT {
            for x in 0..WIDTH {
                let n = (noise(((x as i64 + off) / 4) as u64 * 7919 + (y / 4) as u64) * 14.0) as i32;
                f.put(x, y, base.map(|c: i32| (c + n).clamp(0, 255) as u8));
            }
        }
        for k in 0..6 {
            let x = 60.0 + 40.0 * k as f64 + 30.0 * (0.8 * t + k as f64).sin();
            let y = 90.0 + 40.0 * (0.6 * t + 1.3 * k as f64).cos();
            let colour = if k < 3 { [200, 40, 40] } else { [40, 60, 200] };
            f.fill(Area { left: x as usize, top: y as usize, right: x as usize + 10, bottom: y as usize + 10 }, colour);
        }
        let (bx, by) = (160.0 + 120.0 * (1.1 * t).sin(), 100.0 + 50.0 * (1.7 * t).sin());
        f.fill(Area { left: bx as usize, top: by as usize, right: bx as usize + 6, bottom: by as usize + 6 }, [255; 3]);
        f.fill(Match::score_area(), [0; 3]);
        for (n, ch) in self.score_at(t).chars().enumerate() {
            let glyph = FONT[ch.to_digit(10).map_or(10, |d| d as usize)];
            for (row, bits) in glyph.iter().enumerate() {
                for col in 0..3 {
                    if bits >> (2 - col) & 1 == 1 {
                        let (x, y) = (10 + n * 16 + col * 4, 9 + row * 4);
                        f.fill(Area { left: x, top: y, right: x + 4, bottom: y + 4 }, [255; 3]);
                    }
                }
            }
        }
        f
    }
}

/// The sound of the match: a crowd, louder after each goal, a whistle and a horn.
impl Match {
    pub fn whistle() -> Vec<f32> {
        let mut phase = 0.0f32;
        (0..RATE as usize / 2)
            .map(|i| {
                let hz = if (i / 400) % 2 == 0 { 2800.0 } else { 3300.0 };
                phase += 2.0 * std::f32::consts::PI * hz / RATE as f32;
                0.3 * phase.sin()
            })
            .collect()
    }
    pub fn horn() -> Vec<f32> {
        (0..RATE as usize).map(|i| 0.25 * ((i as f32 * 220.0 / RATE as f32).fract() * 2.0 - 1.0)).collect()
    }
    pub fn sound(&self) -> Vec<f32> {
        let mut s: Vec<f32> = (0..(self.seconds * RATE as f64) as usize)
            .map(|i| {
                let t = i as f64 / RATE as f64;
                let cheer: f64 =
                    self.truth.goals.iter().filter(|&&g| t > g).map(|g| 6.0 * (-(t - g) / 1.5).exp()).sum();
                noise(i as u64 + 17) * 0.02 * (1.0 + cheer) as f32
            })
            .collect();
        let mut add = |at: f64, sound: &[f32]| {
            let from = (at * RATE as f64) as usize;
            s.iter_mut().skip(from).zip(sound).for_each(|(a, b)| *a += b);
        };
        self.truth.whistles.iter().for_each(|&w| add(w, &Match::whistle()));
        self.truth.goals.iter().for_each(|&g| add(g, &Match::horn()));
        s
    }
}
