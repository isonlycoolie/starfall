//! Small drawings by name: a person, a server, a tree.
use crate::pen::{Chance, Ink, Rect, Stroke, P};
use crate::shape::{along, round, through};
use std::collections::HashMap;
use std::sync::LazyLock;

struct Part {
    ink: Ink,
    how: How,
    points: Vec<P>,
}
enum How {
    Smooth,
    Straight,
    Round,
}

static ICONS: LazyLock<HashMap<&str, Vec<Part>>> = LazyLock::new(|| {
    let lines = include_str!("../assets/icons.txt").lines().filter(|l| !l.starts_with('#'));
    lines
        .filter_map(|l| l.split_once('|'))
        .map(|(name, all)| (name.trim(), all.split(';').map(part).collect()))
        .collect()
});

fn part(s: &str) -> Part {
    let mut part = Part { ink: Ink::Black, how: How::Smooth, points: vec![] };
    let mut numbers: Vec<f32> = vec![];
    for w in s.split_whitespace() {
        match w {
            "-" => part.how = How::Straight,
            "o" => part.how = How::Round,
            "b" => part.ink = Ink::Blue,
            "r" => part.ink = Ink::Red,
            "g" => part.ink = Ink::Green,
            n => numbers.extend(n.parse::<f32>()),
        }
    }
    part.points = numbers.chunks_exact(2).map(|p| (p[0], p[1])).collect();
    part
}

/// What people call it otherwise.
fn also(name: &str) -> &str {
    match name {
        "man" | "woman" | "student" | "teacher" | "user" | "you" | "child" | "boy" | "girl" | "farmer" => "person",
        "agent" | "ai" | "bot" => "robot",
        "home" => "house",
        "world" | "earth" | "internet" | "web" => "globe",
        "db" | "disk" | "storage" => "database",
        "pc" | "screen" | "monitor" => "computer",
        "mobile" => "phone",
        "smile" | "smiley" => "happy",
        "document" | "file" | "page" => "paper",
        "mail" | "envelope" | "email" => "letter",
        "idea" | "lamp" => "bulb",
        "water" => "drop",
        "sea" | "ocean" => "wave",
        "prize" | "cup-gold" | "win" => "trophy",
        "search" | "lens" => "magnifier",
        "engine" | "machine" | "settings" => "gear",
        "tick" | "ok" => "check",
        "goal" => "target",
        "market" | "store" => "shop",
        "airplane" => "plane",
        "boat" => "ship",
        "bicycle" => "bike",
        "message" => "chat",
        "food" => "bread",
        "tea" | "coffee" => "cup",
        "flame" => "fire",
        "place" => "pin",
        "note" => "music",
        "balance" => "scale",
        _ => name,
    }
}

pub fn is(name: &str) -> bool {
    ICONS.contains_key(also(name))
}
pub fn names() -> Vec<&'static str> {
    let mut all: Vec<_> = ICONS.keys().copied().collect();
    all.sort();
    all
}

/// Drawn into this place. One that has a colour of its own keeps it, unless another is asked for.
pub fn draw(name: &str, at: &Rect, ink: Option<Ink>, wide: f32, c: &mut Chance) -> Vec<Stroke> {
    let Some(parts) = ICONS.get(also(name)) else { return vec![] };
    let z = at.w.min(at.h) / 100.0;
    let (x, y) = (at.x + (at.w - 100.0 * z) / 2.0, at.y + (at.h - 100.0 * z) / 2.0);
    let one = |p: &Part| {
        let points: Vec<P> = p.points.iter().map(|q| (x + q.0 * z, y + q.1 * z)).collect();
        let way = match (&p.how, &points[..]) {
            (How::Round, [m, _]) => round(*m, p.points[1].0 * z, p.points[1].1 * z, 0.06, c),
            (How::Straight, _) => along(&points, c),
            _ => through(&points),
        };
        Stroke::free(way, ink.unwrap_or(p.ink), wide)
    };
    parts.iter().map(one).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_drawing_stays_in_its_place() {
        assert!(names().len() > 70);
        let at = Rect::new(100.0, 100.0, 80.0, 80.0);
        for name in names() {
            let ink = draw(name, &at, None, 2.8, &mut Chance(7));
            assert!(!ink.is_empty(), "{name}");
            let all = ink.iter().map(Stroke::area).reduce(|a, b| a.with(&b)).unwrap();
            assert!(all.shared(&at.wider(9.0)) > all.w * all.h * 0.97, "{name}: {all:?}");
        }
        assert!(is("student") && !is("unicorn"));
    }
}
