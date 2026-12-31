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

/// A box with soft corners, in one go.
pub fn boxed(r: &Rect, c: &mut Chance) -> Vec<P> {
    let s = 9f32.min(r.w / 4.0).min(r.h / 4.0);
    let (l, t, e, b) = (r.x, r.y, r.right(), r.bottom());
    let corners = [(l + s, t), (e - s, t), (e, t + s), (e, b - s), (e - s, b), (l + s, b), (l, b - s), (l, t + s)];
    let bends = [None, Some((e, t)), None, Some((e, b)), None, Some((l, b)), None, Some((l, t))];
    let mut all = vec![corners[0]];
    for i in 1..=8 {
        let (from, to) = (all[all.len() - 1], corners[i % 8]);
        match bends[i - 1] {
            None => all.extend(straight(from, to, c.next() * 2.0, c)),
            Some(lead) => all.extend((1..=5).map(|k| {
                let t = k as f32 / 5.0;
                let at = |a: f32, b: f32, c: f32| (1.0 - t) * (1.0 - t) * a + 2.0 * (1.0 - t) * t * b + t * t * c;
                (at(from.0, lead.0, to.0), at(from.1, lead.1, to.1))
            })),
        }
    }
    let end = all[0];
    all.push((end.0 + 7.0, end.1 - 1.0));
    all
}

/// The shaft and the point of an arrow, bent to its side by so much.
pub fn arrow(a: P, b: P, bow: f32) -> [Vec<P>; 2] {
    let long = (b.0 - a.0).hypot(b.1 - a.1).max(0.01);
    let side = ((b.1 - a.1) / long, -(b.0 - a.0) / long);
    // Twice as far, since a curve goes only half the way to what leads it.
    let lead = ((a.0 + b.0) / 2.0 + side.0 * bow * 2.0, (a.1 + b.1) / 2.0 + side.1 * bow * 2.0);
    let n = (long / 5.0).clamp(8.0, 60.0) as i32;
    let shaft = (0..=n).map(|i| {
        let t = i as f32 / n as f32;
        let u = 1.0 - t;
        let at = |a: f32, l: f32, b: f32| u * u * a + 2.0 * u * t * l + t * t * b;
        (at(a.0, lead.0, b.0), at(a.1, lead.1, b.1))
    });
    let back = (lead.1 - b.1).atan2(lead.0 - b.0);
    let head = 14f32.min(long * 0.4);
    let wing = |turn: f32| (b.0 + head * (back + turn).cos(), b.1 + head * (back + turn).sin());
    [shaft.collect(), vec![wing(0.5), b, wing(-0.5)]]
}

/// Where a line from the middle of an area to this point leaves it, and a little further.
pub fn edge(r: &Rect, to: P, more: f32) -> P {
    let m = r.middle();
    let (dx, dy) = (to.0 - m.0, to.1 - m.1);
    let long = dx.hypot(dy).max(0.01);
    let reach = |half: f32, d: f32| if d.abs() < 0.001 { f32::MAX } else { half / d.abs() };
    let t = reach(r.w / 2.0, dx).min(reach(r.h / 2.0, dy)).min(1.0);
    (m.0 + dx * t + dx / long * more, m.1 + dy * t + dy / long * more)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_line_leaves_a_box_at_its_edge() {
        let r = Rect::new(0.0, 0.0, 100.0, 50.0);
        assert_eq!(edge(&r, (200.0, 25.0), 5.0), (105.0, 25.0));
        assert_eq!(edge(&r, (50.0, 200.0), 0.0), (50.0, 50.0));
    }
    #[test]
    fn a_smooth_line_touches_its_points() {
        let line = through(&[(0.0, 0.0), (50.0, 40.0), (100.0, 0.0)]);
        assert!(line.contains(&(50.0, 40.0)) && line.ends_with(&[(100.0, 0.0)]));
    }
}
