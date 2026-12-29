//! The soft shape behind the mark, as a line that is drawn.
use super::Shape;
use slint::{ComponentHandle, Global, SharedString};
use std::fmt::Write;

const POINTS: usize = 60;

/// How far a skin reaches at an angle: three slow waves, none a whole part of another, so it never repeats itself.
fn wave(angle: f32, phase: f32, which: f32) -> f32 {
    (2.0 * angle + 1.1 * phase + 2.1 * which).sin() * 0.5
        + (3.0 * angle - 0.8 * phase + 1.3 * which).sin() * 0.36
        + (5.0 * angle + 1.7 * phase + which).sin() * 0.14
}

/// A closed line around the middle of a box of 100.
pub fn skin(reach: f32, bend: f32, phase: f32, which: f32) -> String {
    let at = |i: usize| {
        let angle = i as f32 / POINTS as f32 * std::f32::consts::TAU;
        let far = reach * (1.0 + bend * wave(angle, phase, which));
        (50.0 + far * angle.cos(), 50.0 + far * angle.sin())
    };
    let mut line = String::with_capacity(POINTS * 26);
    let middle = |a: (f32, f32), b: (f32, f32)| ((a.0 + b.0) / 2.0, (a.1 + b.1) / 2.0);
    let start = middle(at(POINTS - 1), at(0));
    let _ = write!(line, "M{:.2} {:.2}", start.0, start.1);
    for i in 0..POINTS {
        let (p, m) = (at(i), middle(at(i), at(i + 1)));
        let _ = write!(line, "Q{:.2} {:.2} {:.2} {:.2}", p.0, p.1, m.0, m.1);
    }
    line.push('Z');
    line
}

/// Every window draws it by itself.
pub fn give_to<C: ComponentHandle>(window: &C)
where
    for<'a> Shape<'a>: Global<'a, C>,
{
    window.global::<Shape>().on_skin(|reach, bend, phase, which| SharedString::from(skin(reach, bend, phase, which)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_stays_in_its_box_and_never_stands_still() {
        for phase in 0..200 {
            let line = skin(45.0, 0.105, phase as f32 * 0.37, 2.0);
            let far = line.split(['M', 'Q', 'Z', ' ']).filter_map(|n| n.parse::<f32>().ok());
            assert!(far.into_iter().all(|v| (-2.0..=102.0).contains(&v)));
        }
        assert_ne!(skin(39.0, 0.07, 0.0, 0.0), skin(39.0, 0.07, 0.5, 0.0));
    }
}
