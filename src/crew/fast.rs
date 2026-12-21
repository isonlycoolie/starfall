//! The AI's own program for what is faster than it can answer, such as driving through traffic: written by the AI,
//! run here on every picture of the window, about 20 a second, while the AI watches and writes it anew. It can only read
//! the pictures and press, hold and move, in a language that reaches nothing else on the computer.
use crate::hand::{held, person};
use crate::machine::desktop::Window;
use crate::machine::keys::named;
use crate::machine::pointer::nudge;
use crate::sight::{frame_at, Picture};
use rhai::{Array, Dynamic, Engine, EvalAltResult, Scope};
use std::cell::RefCell;
use std::rc::Rc;
use std::sync::atomic::{AtomicBool, Ordering::SeqCst};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

/// One pixel of its pictures for so many of the window.
const SCALE: f64 = 2.0;
const RATE: f64 = 20.0;
/// No program runs longer: the AI writes it again if the play goes on.
const LONGEST: Duration = Duration::from_secs(180);
/// What one picture's run may do, so a mistake cannot hang it.
const MOST: u64 = 2_000_000;
/// A key held by the program stays down while the program goes on holding it, and this long after.
const KEEP: u64 = 150;

#[derive(Default)]
struct Told {
    notes: Vec<String>,
    frames: u64,
    began: Option<Instant>,
    ended: Option<String>,
}

struct Running {
    stop: Arc<AtomicBool>,
    told: Arc<Mutex<Told>>,
}

static RUNNING: Mutex<Option<Running>> = Mutex::new(None);

fn running() -> std::sync::MutexGuard<'static, Option<Running>> {
    RUNNING.lock().unwrap_or_else(|b| b.into_inner())
}

struct Seen {
    now: Picture,
    before: Picture,
    began: Instant,
    stop: bool,
}

/// A spot as a share of the picture's width or height, onto its pixels.
fn at(v: &Dynamic, most: i32) -> i32 {
    let f = v.as_float().or_else(|_| v.as_int().map(|i| i as f64)).unwrap_or(0.0);
    ((f.clamp(0.0, 1.0) * most as f64) as i32).min(most - 1).max(0)
}

fn number(v: &Dynamic) -> f64 {
    v.as_float().or_else(|_| v.as_int().map(|i| i as f64)).unwrap_or(0.0)
}

/// The pixels of a box given in shares of the picture.
fn each<'a>(p: &'a Picture, b: [&Dynamic; 4]) -> impl Iterator<Item = (usize, &'a [u8])> + 'a {
    let (x1, y1, x2, y2) = (at(b[0], p.width), at(b[1], p.height), at(b[2], p.width), at(b[3], p.height));
    let (left, right, top, bottom) = (x1.min(x2), x1.max(x2), y1.min(y2), y1.max(y2));
    (top..=bottom)
        .flat_map(move |y| (left..=right).map(move |x| ((y * p.width + x) * 3) as usize))
        .map(|i| (i, &p.pixels[i..i + 3]))
}

fn near(p: &[u8], r: f64, g: f64, b: f64, by: f64) -> bool {
    (p[0] as f64 - r).abs() + (p[1] as f64 - g).abs() + (p[2] as f64 - b).abs() <= by
}

