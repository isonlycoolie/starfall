//! From the way of a pen to the dots it leaves.
use crate::shape::Line;
use crate::{Area, Dot};
use std::collections::BTreeMap;

/// The pen, and the pale edge that keeps it visible on what has the same colour. In units of the interface.
const PEN: f32 = 3.0;
const EDGE: f32 = 2.2;
const PALE: [f32; 3] = [255.0; 3];
/// A marker lets the words under it be read.
const MARKER: f32 = 0.4;
const TINT: f32 = 0.09;

/// `(i, n)`: the i-th of n pieces that are drawn one after the other.
pub fn along(lines: &[Line], (i, n): (usize, usize), rgb: [f32; 3], unit: f32) -> Vec<Dot> {
    let (half, edge) = (PEN * unit / 2.0, EDGE * unit);
    let long = |l: &Line| l.windows(2).map(|p| (p[1].0 - p[0].0).hypot(p[1].1 - p[0].1)).sum::<f32>();
    let all: f32 = lines.iter().map(long).sum::<f32>().max(0.001);
    // For every pixel the nearest the pen came, and when.
    let mut near: BTreeMap<(i32, i32), (f32, f32)> = BTreeMap::new();
    let mut gone = 0.0;
    let reach = half + edge + 1.0;
    for p in lines.iter().flat_map(|l| l.windows(2)) {
        let ((x, y), (dx, dy)) = (p[0], (p[1].0 - p[0].0, p[1].1 - p[0].1));
        let length = dx.hypot(dy).max(0.001);
        let (left, right) = (x.min(p[1].0) - reach, x.max(p[1].0) + reach);
        let (top, bottom) = (y.min(p[1].1) - reach, y.max(p[1].1) + reach);
        for py in top.floor() as i32..=bottom.ceil() as i32 {
            for px in left.floor() as i32..=right.ceil() as i32 {
                let (cx, cy) = (px as f32 + 0.5 - x, py as f32 + 0.5 - y);
                let u = ((cx * dx + cy * dy) / (length * length)).clamp(0.0, 1.0);
                let off = (cx - dx * u).hypot(cy - dy * u);
                if off > reach {
                    continue;
                }
                let at = ((gone + length * u) / all).min(1.0);
                let was = near.entry((px, py)).or_insert((off, at));
                *was = (was.0.min(off), was.1.min(at))
            }
        }
        gone += length
    }
    let dot = |(&(x, y), &(off, at)): (&(i32, i32), &(f32, f32))| {
        let ink = (half + 0.5 - off).clamp(0.0, 1.0);
        let pale = (1.0 - (off - half) / edge).clamp(0.0, 1.0).powi(2) * 0.5;
        let at = (i as f32 + at) / n as f32;
        let one = |rgb, light| Dot { x, y, rgb, light, at };
        [one(PALE, if ink < 1.0 { pale } else { 0.0 }), one(rgb, ink)].into_iter().filter(|d| d.light > 0.01)
    };
    near.iter().flat_map(dot).collect()
}

/// How much of a pixel lies in an area with round corners.
fn holds(a: &Area, round: f32, x: i32, y: i32) -> f32 {
    let (x, y) = (x as f32 + 0.5, y as f32 + 0.5);
    let round = round.min(a.wide() / 2.0).min(a.high() / 2.0);
    let dx = (a.left + round - x).max(x - a.right + round).max(0.0);
    let dy = (a.top + round - y).max(y - a.bottom + round).max(0.0);
    let side = (x - a.left).min(a.right - x).min(y - a.top).min(a.bottom - y) + 0.5;
    if dx > 0.0 && dy > 0.0 {
        (round + 0.5 - dx.hypot(dy)).clamp(0.0, 1.0)
    } else {
        side.clamp(0.0, 1.0)
    }
}
fn filled(a: &Area, round: f32, rgb: [f32; 3], light: f32, at: impl Fn(f32) -> f32) -> Vec<Dot> {
    let mut dots = vec![];
    for y in a.top.floor() as i32..a.bottom.ceil() as i32 {
        for x in a.left.floor() as i32..a.right.ceil() as i32 {
            let much = holds(a, round, x, y) * light;
            if much > 0.004 {
                let along = (x as f32 - a.left) / a.wide().max(1.0);
                dots.push(Dot { x, y, rgb, light: much, at: at(along.clamp(0.0, 1.0)) })
            }
        }
    }
    dots
}

/// The colour a box has inside, barely there.
pub fn inside(a: &Area, rgb: [f32; 3], round: f32) -> Vec<Dot> {
    filled(a, round, rgb, TINT, |_| 0.0)
}
/// A marker drawn over the i-th of n lines.
pub fn over(a: &Area, i: usize, n: usize, rgb: [f32; 3], unit: f32) -> Vec<Dot> {
    let wide =
        Area { left: a.left - 3.0 * unit, right: a.right + 3.0 * unit, top: a.top - unit, bottom: a.bottom + unit };
    filled(&wide, 4.0 * unit, rgb, MARKER, |along| (i as f32 + along) / n as f32)
}
