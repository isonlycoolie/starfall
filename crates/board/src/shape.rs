//! Shapes as a hand makes them: never quite straight, never quite closed.
use crate::pen::{curve, Chance, Rect, P};
use std::f32::consts::{PI, TAU};

/// From here to there, with a bow of so much in the middle.
pub fn straight(a: P, b: P, bow: f32, c: &mut Chance) -> Vec<P> {
    let long = (b.0 - a.0).hypot(b.1 - a.1).max(0.01);
    let off = (long * 0.06).min(1.6);
    let side = (-(b.1 - a.1) / long, (b.0 - a.0) / long);
    let at = |t: f32| {
        let out = (t * PI).sin() * bow;
        let x = a.0 + (b.0 - a.0) * t + side.0 * out + c.next() * off;
        (x, a.1 + (b.1 - a.1) * t + side.1 * out + c.next() * off)
    };
    curve(&[0.0, 0.33, 0.66, 1.0].map(at))
}

/// Through all of these, with straight parts.
pub fn along(points: &[P], c: &mut Chance) -> Vec<P> {
    let mut all: Vec<P> = vec![];
    for w in points.windows(2) {
        let from = all.last().copied().unwrap_or(w[0]);
        all.extend(straight(from, w[1], 0.0, c).into_iter().skip(usize::from(!all.is_empty())))
    }
    all
}

/// A smooth line that touches each of these.
pub fn through(points: &[P]) -> Vec<P> {
    if points.len() < 3 {
        return points.to_vec();
    }
    let at = |i: isize| points[i.clamp(0, points.len() as isize - 1) as usize];
    let mut out = vec![points[0]];
    for i in 0..points.len() as isize - 1 {
        let (a, b, c, d) = (at(i - 1), at(i), at(i + 1), at(i + 2));
        let n = (((c.0 - b.0).hypot(c.1 - b.1)) / 4.0).ceil().clamp(2.0, 40.0) as i32;
        for k in 1..=n {
            let t = k as f32 / n as f32;
            let one = |a: f32, b: f32, c: f32, d: f32| {
                let (p, q, r) = (c - a, 2.0 * a - 5.0 * b + 4.0 * c - d, 3.0 * (b - c) + d - a);
                0.5 * (2.0 * b + p * t + q * t * t + r * t * t * t)
            };
            out.push((one(a.0, b.0, c.0, d.0), one(a.1, b.1, c.1, d.1)))
        }
    }
    out
}

/// A round that does not quite meet itself. `over`: how far it goes past its beginning.
pub fn round(m: P, w: f32, h: f32, over: f32, c: &mut Chance) -> Vec<P> {
    let n = 22;
    let at = |i: i32| {
        let t = i as f32 / n as f32 * (1.0 + over);
        let (a, k) = (-2.1 + t * TAU, 1.0 + 0.045 * (t - 0.5) + c.next() * 0.012);
        (m.0 + a.cos() * w * k, m.1 + a.sin() * h * k)
    };
    curve(&(0..=n).map(at).collect::<Vec<_>>())
}

