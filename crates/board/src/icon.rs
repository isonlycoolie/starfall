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
