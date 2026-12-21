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

fn engine(seen: Rc<RefCell<Seen>>, told: Arc<Mutex<Told>>) -> Engine {
    let mut e = Engine::new();
    e.set_max_operations(MOST).set_max_call_levels(16).set_max_string_size(4000).set_max_array_size(4000);
    e.disable_symbol("eval");
    let s = seen.clone();
    e.register_fn("mean", move |x1: Dynamic, y1: Dynamic, x2: Dynamic, y2: Dynamic| -> Array {
        let s = s.borrow();
        let (mut sum, mut n) = ([0f64; 3], 0f64);
        for (_, p) in each(&s.now, [&x1, &y1, &x2, &y2]) {
            (0..3).for_each(|c| sum[c] += p[c] as f64);
            n += 1.0;
        }
        sum.iter().map(|v| Dynamic::from_float(v / n.max(1.0))).collect()
    });
    let s = seen.clone();
    e.register_fn("pixel", move |x: Dynamic, y: Dynamic| -> Array {
        let s = s.borrow();
        let i = ((at(&y, s.now.height) * s.now.width + at(&x, s.now.width)) * 3) as usize;
        s.now.pixels[i..i + 3].iter().map(|v| Dynamic::from_int(*v as i64)).collect()
    });
    let s = seen.clone();
    e.register_fn(
        "share",
        move |x1: Dynamic, y1: Dynamic, x2: Dynamic, y2: Dynamic, r: Dynamic, g: Dynamic, b: Dynamic, by: Dynamic| {
            let s = s.borrow();
            let (r, g, b, by) = (number(&r), number(&g), number(&b), number(&by));
            let (mut hit, mut n) = (0f64, 0f64);
            for (_, p) in each(&s.now, [&x1, &y1, &x2, &y2]) {
                hit += near(p, r, g, b, by) as u8 as f64;
                n += 1.0;
            }
            hit / n.max(1.0)
        },
    );
    let s = seen.clone();
    e.register_fn("changed", move |x1: Dynamic, y1: Dynamic, x2: Dynamic, y2: Dynamic| {
        let s = s.borrow();
        if s.before.pixels.len() != s.now.pixels.len() {
            return 0.0;
        }
        let (mut hit, mut n) = (0f64, 0f64);
        for (i, p) in each(&s.now, [&x1, &y1, &x2, &y2]) {
            let q = &s.before.pixels[i..i + 3];
            hit += (p.iter().zip(q).map(|(a, b)| a.abs_diff(*b) as u32).sum::<u32>() > 90) as u8 as f64;
            n += 1.0;
        }
        hit / n.max(1.0)
    });
    let s = seen.clone();
    e.register_fn("runs", move |y: Dynamic, r: Dynamic, g: Dynamic, b: Dynamic, by: Dynamic| -> Array {
        let s = s.borrow();
        let (p, y) = (&s.now, at(&y, s.now.height));
        let (r, g, b, by) = (number(&r), number(&g), number(&b), number(&by));
        let (mut out, mut from) = (Array::new(), None);
        for x in 0..=p.width {
            let i = ((y * p.width + x.min(p.width - 1)) * 3) as usize;
            let hit = x < p.width && near(&p.pixels[i..i + 3], r, g, b, by);
            match (hit, from) {
                (true, None) => from = Some(x),
                (false, Some(f)) => {
                    let w = p.width as f64;
                    out.push(Dynamic::from_array(vec![(f as f64 / w).into(), (x as f64 / w).into()]));
                    from = None
                }
                _ => {}
            }
        }
        out
    });
    let s = seen.clone();
    e.register_fn("time", move || s.borrow().began.elapsed().as_secs_f64());
    let s = seen.clone();
    e.register_fn("stop", move || s.borrow_mut().stop = true);
    let hold = |key: &str, ms: u64| -> Result<(), Box<EvalAltResult>> {
        let k = named(key).ok_or(format!("there is no key {key:?}"))?;
        Ok(held::hold_key(key, k, Some(Duration::from_millis(ms)))?)
    };
    e.register_fn("hold", move |key: &str| hold(key, KEEP));
    e.register_fn("hold", move |key: &str, ms: Dynamic| hold(key, number(&ms) as u64));
    e.register_fn("tap", move |key: &str| hold(key, 60));
    e.register_fn("up", |key: &str| held::let_go(&[key.to_string()]));
    e.register_fn("move_by", |x: Dynamic, y: Dynamic| -> Result<(), Box<EvalAltResult>> {
        Ok(nudge(number(&x) as i32, number(&y) as i32)?)
    });
    e.register_fn("note", move |words: &str| {
        let mut t = told.lock().unwrap_or_else(|b| b.into_inner());
        if t.notes.last().is_none_or(|l| l != words) {
            t.notes.push(words.chars().take(200).collect());
            let extra = t.notes.len().saturating_sub(8);
            t.notes.drain(..extra);
        }
    });
    e
}

/// Starts the program on the window, in place of any other. A mistake in how it is written comes back at once.
pub fn start(window: Window, code: &str) -> Result<(), String> {
    let first = frame_at(window, SCALE)?;
    let check = Engine::new();
    check.compile(code).map_err(|e| format!("the program does not read: {e}"))?;
    stop();
    let (stop, told) = (Arc::new(AtomicBool::new(false)), Arc::new(Mutex::new(Told::default())));
    *running() = Some(Running { stop: stop.clone(), told: told.clone() });
    let code = code.to_string();
    std::thread::spawn(move || {
        let ended = run(window, &code, first, &stop, &told);
        held::let_go(&[]);
        told.lock().unwrap_or_else(|b| b.into_inner()).ended = Some(ended);
    });
    Ok(())
}

fn run(window: Window, code: &str, first: Picture, stop: &AtomicBool, told: &Arc<Mutex<Told>>) -> String {
    let blank = Picture { width: first.width, height: first.height, pixels: vec![] };
    let seen = Rc::new(RefCell::new(Seen { now: first, before: blank, began: Instant::now(), stop: false }));
    let engine = engine(seen.clone(), told.clone());
    let Ok(ast) = engine.compile(code) else { return "it did not read".into() };
    let mut scope = Scope::new();
    scope.push("mem", rhai::Map::new());
    told.lock().unwrap_or_else(|b| b.into_inner()).began = Some(Instant::now());
    loop {
        let began = Instant::now();
        if stop.load(SeqCst) {
            return "it was replaced or stopped".into();
        }
        if person::stopped() || person::active_within(100) {
            return "the person took over".into();
        }
        if seen.borrow().began.elapsed() > LONGEST {
            return format!("it ran its {} s; write it again to go on", LONGEST.as_secs());
        }
        if let Err(e) = engine.run_ast_with_scope(&mut scope, &ast) {
            return format!("it failed: {e}");
        }
        scope.rewind(1);
        if seen.borrow().stop {
            return "it called stop()".into();
        }
        told.lock().unwrap_or_else(|b| b.into_inner()).frames += 1;
        std::thread::sleep(Duration::from_secs_f64(1.0 / RATE).saturating_sub(began.elapsed()));
        match frame_at(window, SCALE) {
            Ok(p) => {
                let mut s = seen.borrow_mut();
                s.before = std::mem::replace(&mut s.now, p);
            }
            Err(e) => return format!("the window could not be seen: {e}"),
        }
    }
}

pub fn stop() {
    if let Some(r) = running().take() {
        r.stop.store(true, SeqCst)
    }
}

/// How the program is doing: part of what the AI is shown at each look.
pub fn now() -> String {
    let all = running();
    let Some(r) = all.as_ref() else { return String::new() };
    let t = r.told.lock().unwrap_or_else(|b| b.into_inner());
    let secs = t.began.map_or(0.0, |b| b.elapsed().as_secs_f64());
    let state = match &t.ended {
        Some(why) => format!("PROGRAM ended: {why}."),
        None => format!("PROGRAM running {secs:.0} s, {:.0} pictures a second.", t.frames as f64 / secs.max(0.1)),
    };
    let notes = if t.notes.is_empty() {
        String::new()
    } else {
        format!(" Its notes, last first: {}.", t.notes.iter().rev().cloned().collect::<Vec<_>>().join(" | "))
    };
    format!("{state}{notes}\n")
}
