//! The way a pen goes. Never quite straight, never quite closed: that is what makes it a hand.
use crate::Area;
use std::f32::consts::{PI, TAU};

pub type Line = Vec<(f32, f32)>;

/// A slow, small sway along the way, the same every time.
fn sway(at: f32, seed: f32) -> f32 {
    (at * 0.021 + seed).sin() * 0.6 + (at * 0.047 + seed * 2.7).sin() * 0.4
}
/// Moves every point of a line a little to its side.
fn by_hand(line: Line, unit: f32, seed: f32) -> Line {
    let mut long = 0.0;
    let mut last = line.first().copied().unwrap_or_default();
    let one = |(i, &(x, y)): (usize, &(f32, f32))| {
        let (dx, dy) = (x - last.0, y - last.1);
        long += dx.hypot(dy);
        last = (x, y);
        let next = line.get(i + 1).copied().unwrap_or((x + dx, y + dy));
        let (dx, dy) = (next.0 - x, next.1 - y);
        let step = dx.hypot(dy).max(0.001);
        let off = sway(long / unit, seed) * 1.3 * unit;
        (x - dy / step * off, y + dx / step * off)
    };
    line.iter().enumerate().map(one).collect()
}
fn straight(line: &mut Line, to: (f32, f32), step: f32) {
    let from = *line.last().unwrap_or(&to);
    let steps = ((to.0 - from.0).hypot(to.1 - from.1) / step).ceil().max(1.0) as i32;
    line.extend((1..=steps).map(|i| {
        let u = i as f32 / steps as f32;
        (from.0 + (to.0 - from.0) * u, from.1 + (to.1 - from.1) * u)
    }))
}
/// A quarter of a circle around this middle, from this angle on.
fn corner(line: &mut Line, middle: (f32, f32), round: f32, from: f32) {
    line.extend((1..=6).map(|i| {
        let a = from + PI / 2.0 * i as f32 / 6.0;
        (middle.0 + round * a.cos(), middle.1 + round * a.sin())
    }))
}

pub fn around(a: &Area, unit: f32) -> Line {
    let round = (9.0 * unit).min(a.wide() / 2.0).min(a.high() / 2.0);
    let (step, start) = (5.0 * unit, (a.left + round * 1.6).min(a.right - round));
    let mut line = vec![(start, a.top)];
    straight(&mut line, (a.right - round, a.top), step);
    corner(&mut line, (a.right - round, a.top + round), round, -PI / 2.0);
    straight(&mut line, (a.right, a.bottom - round), step);
    corner(&mut line, (a.right - round, a.bottom - round), round, 0.0);
    straight(&mut line, (a.left + round, a.bottom), step);
    corner(&mut line, (a.left + round, a.bottom - round), round, PI / 2.0);
    straight(&mut line, (a.left, a.top + round), step);
    corner(&mut line, (a.left + round, a.top + round), round, PI);
    // A little past where it began.
    straight(&mut line, (start + 12.0 * unit, a.top - 1.5 * unit), step);
    by_hand(line, unit, 0.8)
}

pub fn circle(a: &Area, unit: f32) -> Line {
    let middle = ((a.left + a.right) / 2.0, (a.top + a.bottom) / 2.0);
    // Around words it is flatter at the top and the bottom, so it stays out of the lines next to them.
    let flat = ((a.wide() / a.high().max(1.0) - 1.0) / 2.0).clamp(0.0, 1.0);
    let far = |half: f32, more: f32| half * (1.18 - 0.14 * flat) + more * unit;
    let (wide, high) = (far(a.wide() / 2.0, 11.0), far(a.high() / 2.0, 11.0 - 6.0 * flat));
    let bent = |x: f32| x.signum() * x.abs().powf(1.0 - 0.3 * flat);
    let steps = (((wide + high) / unit / 3.0) as i32).clamp(48, 400);
    let line = (0..=steps).map(|i| {
        let u = i as f32 / steps as f32;
        let angle = -2.2 + u * TAU * 1.07;
        // It opens a little, so the end passes outside of the beginning.
        let grows = 1.0 + 0.045 * u;
        (middle.0 + wide * grows * bent(angle.cos()), middle.1 + high * grows * bent(angle.sin()))
    });
    by_hand(line.collect(), unit, 2.1)
}

pub fn under(a: &Area, unit: f32) -> Line {
    let y = a.bottom + 3.0 * unit;
    let (from, to) = (a.left - 2.0 * unit, a.right + 3.0 * unit);
    let steps = ((to - from) / (5.0 * unit)).ceil().max(2.0) as i32;
    let line = (0..=steps).map(|i| {
        let u = i as f32 / steps as f32;
        (from + (to - from) * u, y + (1.0 - (2.0 * u - 1.0).powi(2)) * 1.6 * unit - u * 1.4 * unit)
    });
    by_hand(line.collect(), unit * 0.7, 1.4)
}

/// The shaft and the two sides of its point. From the left, or from the right where there is no room.
pub fn arrow(a: &Area, unit: f32) -> Vec<Line> {
    let far = 92.0 * unit;
    let side = if a.left > far + 12.0 * unit { -1.0 } else { 1.0 };
    let edge = if side < 0.0 { a.left } else { a.right };
    let tip = (edge + side * 7.0 * unit, (a.top + a.bottom) / 2.0);
    let from = (tip.0 + side * far, tip.1 + 46.0 * unit);
    let bend = (tip.0 + side * far * 0.55, tip.1 - 4.0 * unit);
    let steps = 26;
    let shaft: Line = (0..=steps)
        .map(|i| {
            let u = i as f32 / steps as f32;
            let v = 1.0 - u;
            let at = |a: f32, b: f32, c: f32| v * v * a + 2.0 * v * u * b + u * u * c;
            (at(from.0, bend.0, tip.0), at(from.1, bend.1, tip.1))
        })
        .collect();
    let back = (bend.1 - tip.1).atan2(bend.0 - tip.0);
    let wing = |turn: f32| {
        let (mut line, a) = (vec![tip], back + turn);
        straight(&mut line, (tip.0 + 17.0 * unit * a.cos(), tip.1 + 17.0 * unit * a.sin()), 5.0 * unit);
        line
    };
    vec![by_hand(shaft, unit * 0.6, 0.3), wing(0.52), wing(-0.52)]
}
