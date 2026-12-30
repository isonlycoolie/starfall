//! What agents do by themselves, kept on this computer, and the alarm of the system that wakes starfall for it.
use crate::history::now as seconds;
use crate::locked::{Found, Locked};
use crate::machine::{alarm, clock::local, secret};
use std::io::{ErrorKind, Result};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;

pub use starfall_schedule::*;

const FILE: Locked = Locked { name: "schedule", lock: secret::seal, unlock: secret::unseal };

/// What the clock on the wall says.
pub fn now() -> Wall {
    let [year, month, day, _, hour, minute] = local(seconds()).map(i64::from);
    Wall::new(year, month, day, hour * 60 + minute).unwrap_or_default()
}
pub fn capital(words: &str) -> String {
    let mut letters = words.chars();
    letters.next().map(|c| c.to_uppercase().chain(letters).collect()).unwrap_or_default()
}
/// For the person: "Tomorrow 09:00", "Weekdays at 09:00".
pub fn words(when: &When) -> String {
    match when {
        When::Once(at) => capital(&at.near(now())),
        _ => when.words(),
    }
}

#[derive(Default)]
pub struct Schedule {
    pub book: Book,
    /// It is there, but cannot be opened. Nothing may be written over it.
    closed: bool,
}

impl Schedule {
    /// Is there anything to open at all?
    pub fn is_there() -> bool {
        FILE.file().is_some_and(|f| f.exists())
    }
    pub fn load() -> Schedule {
        match FILE.file().map_or(Found::Nothing, |f| FILE.read(&f)) {
            Found::Open(v) => Schedule { book: Book::from(&v), closed: false },
            Found::Nothing => Schedule::default(),
            Found::Closed => Schedule { closed: true, ..Schedule::default() },
        }
    }
    /// Written down, and the alarm set for what comes next.
    pub fn save(&self) -> Result<()> {
        self.write_down()?;
        wake_at(self.book.alarm(now()));
        Ok(())
    }
    /// Only written down: nothing about the times changed.
    pub fn write_down(&self) -> Result<()> {
        let file = FILE.file().filter(|_| !self.closed).ok_or(ErrorKind::PermissionDenied)?;
        FILE.write(&file, &self.book.to_json())
    }
}

/// What the AI reads when it asks for the schedules: one line each, with the number it takes to cancel it.
static LISTED: Mutex<Vec<(u64, String)>> = Mutex::new(vec![]);

pub fn listed() -> Vec<(u64, String)> {
    LISTED.lock().unwrap().clone()
}
/// `who`: the name of the agent of each.
pub fn list(book: &Book, now: Wall, who: impl Fn(u64) -> String) {
    *LISTED.lock().unwrap() = book.all.iter().map(|p| (p.id, line(p, now, &who(p.agent)))).collect()
}
fn line(p: &Plan, now: Wall, who: &str) -> String {
    let next = match p.next(now) {
        Some(at) => format!("next {}", at.near(now)),
        None if p.on => "over".into(),
        None => "switched off".into(),
    };
    let last = p.runs.last().map(|r| {
        let how = match r.how {
            How::Begun => "at work now",
            How::Cut => "cut off when the computer went off",
            How::Done => "done",
            How::Asks => "waits for their answer",
            How::Failed => "failed",
            How::Skipped => "they said not now",
            How::Stopped => "they stopped it",
            How::Missed => "missed, the computer was off or locked",
        };
        let said = if r.said.is_empty() { String::new() } else { format!(": {}", r.said) };
        format!("; last {} {how}{said}", r.slot.near(now))
    });
    format!("{who}, {}, {next}, {:?}{}", p.when.words(), p.job, last.unwrap_or_default())
}

/// False if the system did not take the alarm: then starfall has to stay open.
pub fn wakes() -> bool {
    WAKES.load(Ordering::Relaxed)
}
static WAKES: AtomicBool = AtomicBool::new(true);

/// Setting it takes the system a moment, so nobody waits for it. Only the newest counts.
fn wake_at(at: Option<Wall>) {
    static WANTED: Mutex<Option<Wall>> = Mutex::new(None);
    static ONE: Mutex<Option<Option<Wall>>> = Mutex::new(None);
    *WANTED.lock().unwrap() = at;
    std::thread::spawn(|| {
        let mut set = ONE.lock().unwrap();
        let wanted = *WANTED.lock().unwrap();
        if *set == Some(wanted) {
            return;
        }
        let parts = wanted.map(|w| {
            let (y, m, d) = w.date();
            [y, m, d, w.minute() / 60, w.minute() % 60]
        });
        let done = alarm::set(parts);
        WAKES.store(done.is_ok(), Ordering::Relaxed);
        match done {
            Ok(()) => *set = Some(wanted),
            Err(e) => eprintln!("starfall could not set its alarm: {e}"),
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_ai_reads_a_line_for_each() {
        let now = Wall::new(2027, 1, 1, 600).unwrap();
        let mut plan = Plan::new(2, "Read the orders", "daily 09:00".parse().unwrap(), now);
        assert_eq!(line(&plan, now, "Nia"), "Nia, Every day at 09:00, next tomorrow 09:00, \"Read the orders\"");
        plan.runs.push(Run { slot: Wall(now.0 - 60), how: How::Asks, said: "Which sheet?".into() });
        plan.on = false;
        assert!(line(&plan, now, "Nia").ends_with("; last today 09:00 waits for their answer: Which sheet?"));
    }
}
