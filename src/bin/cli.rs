//! starfall from the command line.
use starfall::agents::{Agent, READY};
use starfall::brain::{Choice, Plan, Pool, Server};
use starfall::crew::{Event, Outcome, Session, RULES};
use starfall::feed::{Filling, Known, Reader, Watch};
use starfall::hand::Hand;
use starfall::machine::desktop::{family, open, programs, title, use_real_pixels};
use starfall::sight::Sight;
use std::time::{Duration, Instant};

const HELP: &str = "starfall-cli go [--chatgpt | --at address] [-m model] [-e effort] [--as researcher] [-v] <job>
starfall-cli state <window title>    what the AI would be told about a window
starfall-cli see <window title> <file.png>    what it would be shown if it asked
starfall-cli places <window title>   where everything in a window is, and what lies over it
starfall-cli programs                what this machine can open";

fn main() {
    // A copy started as administrator only helps the one that started it.
    if starfall::machine::high::serves() {
        return;
    }
    use_real_pixels();
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    let command = if args.is_empty() { String::new() } else { args.remove(0) };
    match command.as_str() {
        "go" => go(args),
        "state" => state(&args.join(" ")),
        "places" => places(&args.join(" ")),
        "see" if args.len() == 2 => see(&args[0], &args[1]),
        "programs" => programs().iter().for_each(|p| println!("{}", p.name)),
        _ => println!("{HELP}"),
    }
}

fn go(mut args: Vec<String>) {
    let mut flag = |name: &str| args.iter().position(|a| a == name).map(|i| args.remove(i)).is_some();
    let (chatgpt, trace, twice) = (flag("--chatgpt"), flag("-v"), flag("--twice"));
    let mut option = |name: &str| {
        let i = args.iter().position(|a| a == name).filter(|i| i + 1 < args.len())?;
        args.remove(i);
        Some(args.remove(i))
    };
    let mut choice = if chatgpt { Choice::of(Plan::ChatGpt) } else { Choice::default() };
    if let Some(address) = option("--at") {
        choice = Choice { server: Server { address, key: String::new() }, ..Choice::of(Plan::Api) }
    }
    choice.model = option("-m").unwrap_or(choice.model);
    choice.effort = option("-e").unwrap_or(choice.effort);

    let role = option("--as").and_then(|key| READY.iter().find(|r| r.key == key));
    let role = role.map(|r| Agent::from_ready(r).role(false));
    let pool = Pool::new(choice, &RULES, 1);
    let start = Instant::now();
    let show = move |e: Event| {
        let at = start.elapsed().as_secs_f64();
        match e {
            Event::Step { worker, line, .. } => println!("{at:>6.2}s {worker}  {line}"),
            Event::Note { worker, text } => println!("{at:>6.2}s {worker}  ({text})"),
            Event::Turn { worker, told, thought, read } => {
                let (first, read) = (thought.as_secs_f64(), read.as_secs_f64());
                println!("{at:>6.2}s {worker}  · first word {first:.2}s, state {} bytes in {read:.2}s", told.len());
                if trace {
                    println!("{told}")
                }
            }
            Event::Scheduled { when, job } => println!("{at:>6.2}s 1  [set {when}] {job}"),
            Event::Unscheduled { id } => println!("{at:>6.2}s 1  [cancelled {id}]"),
            Event::Again { at: then } => println!("{at:>6.2}s 1  [looks again {then}]"),
            Event::Show(shown) => println!("{at:>6.2}s 1  [shows {:?}]", shown.map(|s| s.how)),
            Event::Learned { line, .. } => println!("{at:>6.2}s 1  [keeps] {line}"),
            Event::Board { title, .. } => println!("{at:>6.2}s 1  [board] {title:?}"),
            Event::Plan { total: 0, .. } => {}
            Event::Plan { worker, done, total, now } => println!("{at:>6.2}s {worker}  [plan {done}/{total}] {now}"),
        }
    };
    for _ in 0..1 + twice as usize {
        let hand = match Hand::new(Duration::from_millis(12)) {
            Ok(h) => h,
            Err(e) => return println!("{e}"),
        };
        let mut session = match Session::begin(pool.clone(), hand, Default::default(), Box::new(show)) {
            Ok(s) => s,
            Err(e) => return println!("{e}"),
        };
        println!("{:>6.2}s    ready", start.elapsed().as_secs_f64());
        let (outcome, r) = session.ask(&args.join(" "), "", role.as_ref());
        match outcome {
            Outcome::Done(x) => println!("\n{x}"),
            Outcome::Asks(x) => println!("\nIt asks: {} {:?}", x.text, x.answers),
            Outcome::Failed(x) => println!("\nIt failed: {x}"),
            Outcome::Stopped => println!("\nStopped."),
        }
        println!(
        "\n{:.1} s (and {:.1} s waiting for you), {} turns, {} actions, {} workers. A person's hands alone: about {:.0} s, {:.1}x",
        r.seconds, r.polite, r.turns, r.actions, r.workers, r.by_hand, r.by_hand / r.seconds
    );
    }
}

/// What the AI would be shown, written to a file, to check it by eye.
fn see(name: &str, file: &str) {
    let start = Instant::now();
    let found = open().into_iter().find(|w| title(*w).contains(name)).ok_or("no such window".to_string());
    match found.and_then(|w| Sight::of(w, None, None)) {
        Ok(s) => {
            println!("{}x{}, {} KB in {:?}", s.width, s.height, s.png.len() / 1024, start.elapsed());
            let _ = std::fs::write(file, s.bytes());
        }
        Err(e) => println!("{e}"),
    }
}

fn state(name: &str) {
    for w in open().into_iter().filter(|w| title(*w).contains(name)) {
        let (eye, mut filling, start) = (Watch::start(), Filling::default(), Instant::now());
        let Some(mut r) = eye.since(w, start) else { continue };
        while filling.goes_on(&r) {
            std::thread::sleep(Duration::from_millis(100));
            r = eye.since(w, Instant::now()).unwrap_or(r)
        }
        println!("filled after {:?}", start.elapsed());
        println!("{} controls in {:?}\n{}", r.controls.len(), r.took, Known::default().state(&r, None))
    }
}

fn places(name: &str) {
    let Ok(reader) = Reader::new() else { return println!("cannot read") };
    for w in open().into_iter().filter(|w| title(*w).contains(name)) {
        for c in family(w).into_iter().filter_map(|w| reader.read(w).ok()).flat_map(|r| r.controls) {
            let at = c.place();
            let over = at.as_ref().ok().and_then(|p| reader.covering(&c, *p));
            println!("{:?} {:?} {:?} in {} pressed at {at:?} covered by {over:?}", c.kind, c.name, c.rect, c.window)
        }
    }
}
