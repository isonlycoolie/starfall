//! Following things from frame to frame. Each has a Kalman filter per axis: where it is, how fast, and how sure.
use super::things::Thing;
use crate::frame::Area;

#[derive(Clone, Debug)]
struct Axis {
    x: f64,
    v: f64,
    p: [[f64; 2]; 2],
}

impl Axis {
    fn new(x: f64) -> Axis {
        Axis { x, v: 0.0, p: [[25.0, 0.0], [0.0, 400.0]] }
    }
    /// Moves on by `dt` at the speed it has; doubt grows by `q`, how freely it may change speed.
    fn predict(&mut self, dt: f64, q: f64) {
        self.x += self.v * dt;
        let p = self.p;
        let a = p[0][0] + dt * (p[1][0] + p[0][1]) + dt * dt * p[1][1] + q * dt.powi(3) / 3.0;
        let b = p[0][1] + dt * p[1][1] + q * dt * dt / 2.0;
        self.p = [[a, b], [b, p[1][1] + q * dt]];
    }
    /// Weighs a measurement `z` with noise `r` against the prediction.
    fn update(&mut self, z: f64, r: f64) {
        let s = self.p[0][0] + r;
        let (k0, k1, y) = (self.p[0][0] / s, self.p[1][0] / s, z - self.x);
        self.x += k0 * y;
        self.v += k1 * y;
        let p = self.p;
        self.p = [[(1.0 - k0) * p[0][0], (1.0 - k0) * p[0][1]], [p[1][0] - k1 * p[0][0], p[1][1] - k1 * p[0][1]]];
    }
}

#[derive(Clone, Debug)]
pub struct Track {
    pub id: u32,
    x: Axis,
    y: Axis,
    pub area: Area,
    pub missed: u32,
    pub seen: u32,
}

impl Track {
    pub fn at(&self) -> (f64, f64) {
        (self.x.x, self.y.x)
    }
    /// Pixels a second.
    pub fn speed(&self) -> (f64, f64) {
        (self.x.v, self.y.v)
    }
    /// How far off it may be, in pixels.
    pub fn doubt(&self) -> f64 {
        (self.x.p[0][0] + self.y.p[0][0]).sqrt()
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Change {
    Appeared(u32),
    Gone(u32),
}

pub struct Tracker {
    pub tracks: Vec<Track>,
    next: u32,
    /// How far a measured centre may be off, in pixels.
    pub noise: f64,
    /// Frames a thing may go unseen before it counts as gone.
    pub patience: u32,
}

impl Default for Tracker {
    fn default() -> Self {
        Tracker { tracks: vec![], next: 1, noise: 3.0, patience: 5 }
    }
}

impl Tracker {
    /// Matches the things of this frame to the tracks, nearest first, within each track's doubt.
    pub fn step(&mut self, things: &[Thing], dt: f64) -> Vec<Change> {
        for t in &mut self.tracks {
            t.x.predict(dt, 2000.0);
            t.y.predict(dt, 2000.0);
        }
        let mut pairs = vec![];
        for (i, t) in self.tracks.iter().enumerate() {
            let ((px, py), gate) = (t.at(), 20.0 + 3.0 * t.doubt());
            for (j, s) in things.iter().enumerate() {
                let (sx, sy) = s.centre();
                let d = ((px - sx).powi(2) + (py - sy).powi(2)).sqrt();
                if d < gate {
                    pairs.push((d, i, j))
                }
            }
        }
        pairs.sort_by(|a, b| a.0.total_cmp(&b.0));
        let (mut used_t, mut used_s) = (vec![false; self.tracks.len()], vec![false; things.len()]);
        let r = self.noise * self.noise;
        for (_, i, j) in pairs {
            if used_t[i] || used_s[j] {
                continue;
            }
            (used_t[i], used_s[j]) = (true, true);
            let (t, (sx, sy)) = (&mut self.tracks[i], things[j].centre());
            t.x.update(sx, r);
            t.y.update(sy, r);
            (t.area, t.missed, t.seen) = (things[j].area, 0, t.seen + 1);
        }
        let mut changes = vec![];
        self.tracks.iter_mut().zip(&used_t).filter(|(_, &u)| !u).for_each(|(t, _)| t.missed += 1);
        let patience = self.patience;
        self.tracks.retain(|t| {
            let keep = t.missed <= patience;
            if !keep && t.seen >= 3 {
                changes.push(Change::Gone(t.id))
            }
            keep
        });
        for (s, _) in things.iter().zip(&used_s).filter(|(_, &u)| !u) {
            let (x, y) = s.centre();
            self.tracks.push(Track {
                id: self.next,
                x: Axis::new(x),
                y: Axis::new(y),
                area: s.area,
                missed: 0,
                seen: 1,
            });
            self.next += 1;
        }
        changes.extend(self.tracks.iter().filter(|t| t.seen == 3 && t.missed == 0).map(|t| Change::Appeared(t.id)));
        changes
    }
}
