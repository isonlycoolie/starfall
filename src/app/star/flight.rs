//! The send button on its way out: it leaves the window along one curve, turns from ink to blue, and is the bubble.
use super::paint::Canvas;
use crate::machine::Point;
use std::time::Instant;

/// In ms: how long it is pressed, when the window behind it has cleared away, how long it goes, and when it has made
/// room for the bubble.
pub const PRESS: f32 = 70.0;
pub const CLEARED: f32 = 230.0;
const GO: f32 = 340.0;
const OVER: f32 = 540.0;
/// The whole disc, and the button it begins as.
const DISC: f32 = 48.0;
const BUTTON: f32 = 32.0;
const BLUE: [(f32, [f32; 3]); 4] =
    [(0.0, [127.0, 169.0, 255.0]), (0.34, [74.0, 128.0, 255.0]), (0.64, [43.0, 99.0, 242.0]), (1.0, [20.0, 61.0, 180.0])];
const WHITE: [f32; 3] = [255.0; 3];

pub struct Flight {
    pub from: Point,
    pub to: Point,
    /// So many pixels of the sheet are one of the interface.
    pub unit: f32,
    /// The button, and the arrow on it.
    pub ink: [f32; 3],
    pub on_ink: [f32; 3],
    pub born: Instant,
}

/// How far something is that moves along such a curve, after this share of its time.
fn ease([x1, y1, x2, y2]: [f32; 4], time: f32) -> f32 {
    let at = |a: f32, b: f32, t: f32| {
        let u = 1.0 - t;
        3.0 * u * u * t * a + 3.0 * u * t * t * b + t * t * t
    };
    let (mut low, mut high) = (0.0f32, 1.0f32);
    for _ in 0..18 {
        let middle = (low + high) / 2.0;
        if at(x1, x2, middle) < time {
            low = middle
        } else {
            high = middle
        }
    }
    at(y1, y2, (low + high) / 2.0)
}
const ACROSS: [f32; 4] = [0.3, 0.0, 0.1, 1.0];
const DOWN: [f32; 4] = [0.6, 0.0, 0.25, 1.0];
const SOFT: [f32; 4] = [0.22, 1.0, 0.36, 1.0];

fn share(now: f32, from: f32, long: f32) -> f32 {
    ((now - from) / long).clamp(0.0, 1.0)
}
fn mix(a: [f32; 3], b: [f32; 3], much: f32) -> [f32; 3] {
    std::array::from_fn(|k| a[k] + (b[k] - a[k]) * much)
}
fn blue(at: f32) -> [f32; 3] {
    let next = BLUE.iter().position(|(p, _)| *p >= at).unwrap_or(BLUE.len() - 1).max(1);
    let ((a, from), (b, to)) = (BLUE[next - 1], BLUE[next]);
    mix(from, to, ((at - a) / (b - a)).clamp(0.0, 1.0))
}

/// How far a point is from a line between two others.
fn beside(p: (f32, f32), a: (f32, f32), b: (f32, f32)) -> f32 {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let along = (((p.0 - a.0) * dx + (p.1 - a.1) * dy) / (dx * dx + dy * dy)).clamp(0.0, 1.0);
    (p.0 - a.0 - dx * along).hypot(p.1 - a.1 - dy * along)
}
/// How far a point is from the arrow of the send button, in its box of 24.
fn from_arrow(p: (f32, f32)) -> f32 {
    // Its head: down from the tip to one side, and the same on the other.
    const HEAD: [(f32, f32); 5] = [(12.0, 5.0), (13.1, 5.5), (14.6, 7.0), (16.4, 9.0), (18.0, 11.0)];
    let side = (12.0 + (p.0 - 12.0).abs(), p.1);
    let head = HEAD.windows(2).map(|w| beside(side, w[0], w[1])).fold(f32::MAX, f32::min);
    head.min(beside(p, (12.0, 5.5), (12.0, 19.0)))
}
/// How much of the mark is at a point of its box of 1, when one pixel is so much of it.
fn mark(p: (f32, f32), pixel: f32) -> f32 {
    let (x, y) = (p.0 - 0.4666, p.1 - 0.5334);
    let (radius, half) = (0.4041f32, 0.0625);
    // Seen from the gap, which looks up and to the right.
    let off = (y.atan2(x).to_degrees() + 45.0 + 540.0).rem_euclid(360.0) - 180.0;
    let ring = if off.abs() > 47.25 {
        (x.hypot(y) - radius).abs()
    } else {
        let end = |by: f32| ((-45.0f32 + by).to_radians().cos() * radius, (-45.0f32 + by).to_radians().sin() * radius);
        let (a, b) = (end(47.25), end(-47.25));
        (x - a.0).hypot(y - a.1).min((x - b.0).hypot(y - b.1))
    };
    let (sx, sy) = (radius * std::f32::consts::FRAC_1_SQRT_2, -radius * std::f32::consts::FRAC_1_SQRT_2);
    let (u, v) = ((x - sx).abs() / 0.245, (y - sy).abs() / 0.245);
    let star = (1.0 - (u.powf(0.56) + v.powf(0.56))) * 0.13 / pixel;
    ((half - ring) / pixel + 0.5).max(star + 0.5 * f32::from(star > 0.0)).clamp(0.0, 1.0)
}
