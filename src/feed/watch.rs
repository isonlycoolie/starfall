//! A thread that only keeps the newest reading of one window, so nobody waits for one that could already exist.
use super::{Control, Kind, Reader};
use crate::hand::person::quiet;
use crate::machine::desktop::{exists, family, pid, Window};
use crate::machine::feed::TRUST;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::sync::{Arc, Condvar, Mutex, OnceLock};
use std::time::{Duration, Instant};

/// One reading of a window and everything that popped out of it.
pub struct Reading {
    pub at: Instant,
    /// When it was first seen as it is now.
    pub since: Instant,
    pub window: Window,
    pub controls: Vec<Control>,
    /// A page with nothing in it yet.
    pub arriving: bool,
    /// Not all of it could be read.
    pub partial: bool,
    pub popups: usize,
    pub took: Duration,
    pub(super) text: OnceLock<String>,
}

impl Reading {
    /// The system has announced no change since this was read.
    pub fn still_true(&self) -> bool {
        !self.partial && self.at.elapsed() < TRUST && quiet(pid(self.window)) as u128 >= self.at.elapsed().as_millis()
    }
    /// What there is to use in it, whatever it says: a clock or a film changes only words.
    pub fn shape(&self) -> u64 {
        let mut h = DefaultHasher::new();
        let used = self.controls.iter().filter(|c| !matches!(c.kind, Kind::Text | Kind::Progress | Kind::Image));
        used.for_each(|c| (&c.key, c.state, c.disabled).hash(&mut h));
        (self.window, self.arriving, h.finish()).hash(&mut h);
        h.finish()
    }
    /// Nothing in it differs from this other one.
    pub fn says_the_same(&self, other: &Reading) -> bool {
        let same = |(a, b): (&Control, &Control)| {
            a.state == b.state
                && (&a.key, &a.name, &a.value, a.disabled, a.focused)
                    == (&b.key, &b.name, &b.value, b.disabled, b.focused)
        };
        self.window == other.window
            && self.controls.len() == other.controls.len()
            && self.controls.iter().zip(&other.controls).all(same)
    }
}

struct Eye {
    window: Window,
    wanted_at: Instant,
    newest: Option<Arc<Reading>>,
    /// A moment to read it at, whatever happens, and what it was like then.
    mark: Option<Instant>,
    marked: Option<Arc<Reading>>,
    over: bool,
}

/// Ends its thread when dropped.
pub struct Watch(Arc<(Mutex<Eye>, Condvar)>);

impl Watch {
    pub fn start() -> Watch {
        let eye = Eye { window: 0, wanted_at: Instant::now(), newest: None, mark: None, marked: None, over: false };
        let shared = Arc::new((Mutex::new(eye), Condvar::new()));
        let mine = shared.clone();
        std::thread::spawn(move || keep_reading(&mine));
        Watch(shared)
    }
    pub fn latest(&self) -> Option<Arc<Reading>> {
        self.0 .0.lock().unwrap().newest.clone()
    }
    /// Reads nothing until it is asked again, so a program is not kept busy with looks nobody needs.
    pub fn rest(&self) {
        self.0 .0.lock().unwrap().window = 0
    }
    /// Has it read at this moment, to be compared later.
    pub fn mark(&self, moment: Instant) {
        let mut e = self.0 .0.lock().unwrap();
        (e.mark, e.marked) = (Some(moment), None)
    }
    pub fn marked(&self) -> Option<Arc<Reading>> {
        self.0 .0.lock().unwrap().marked.clone()
    }
    /// The window as read at or after `moment`, waiting for that reading if needed.
    pub fn since(&self, window: Window, moment: Instant) -> Option<Arc<Reading>> {
        let (eye, bell) = &*self.0;
        let mut e = eye.lock().unwrap();
        e.window = window;
        e.wanted_at = e.wanted_at.max(moment);
        bell.notify_all();
        let start = Instant::now();
        loop {
            let newest = e.newest.clone().filter(|r| r.window == window);
            if newest.as_ref().is_some_and(|r| r.at >= moment) || start.elapsed() > Duration::from_secs(8) {
                return newest;
            }
            e = bell.wait_timeout(e, Duration::from_millis(20)).unwrap().0;
        }
    }
}

impl Drop for Watch {
    fn drop(&mut self) {
        self.0 .0.lock().unwrap().over = true;
        self.0 .1.notify_all();
    }
}

fn keep_reading((eye, bell): &(Mutex<Eye>, Condvar)) {
    let Ok(reader) = Reader::new() else { return };
    let mut rest = Duration::ZERO;
    loop {
        let window = {
            let mut e = eye.lock().unwrap();
            loop {
                if e.over {
                    return;
                }
                let wanted = e.newest.as_ref().is_none_or(|r| r.window != e.window || r.at < e.wanted_at);
                let moved = e.newest.as_ref().is_some_and(|r| r.at.elapsed() > rest && !r.still_true());
                let due = e.mark.is_some_and(|m| m <= Instant::now()) && e.marked.is_none();
                if e.window != 0 && (wanted || moved || due) {
                    break e.window;
                }
                e = bell.wait_timeout(e, Duration::from_millis(30)).unwrap().0;
            }
        };
        let at = Instant::now();
        let windows = family(window);
        let (mut controls, mut arriving, mut partial) = (vec![], false, false);
        for w in &windows {
            match reader.read(*w) {
                Ok(found) => {
                    controls.extend(found.controls);
                    arriving |= found.arriving;
                    partial |= found.partial
                }
                // A pop-up that closed meanwhile is really gone.
                Err(_) => partial |= exists(*w),
            }
        }
        let took = at.elapsed();
        rest = took * 3; // reading costs the program time too
        let (popups, text) = (windows.len() - 1, OnceLock::new());
        let mut reading = Reading { at, since: at, window, controls, arriving, partial, popups, took, text };
        let mut e = eye.lock().unwrap();
        if let Some(old) = e.newest.as_ref().filter(|old| old.says_the_same(&reading)) {
            reading.since = old.since
        }
        let reading = Arc::new(reading);
        if e.mark.is_some_and(|m| m <= at) && e.marked.is_none() {
            e.marked = Some(reading.clone())
        }
        e.newest = Some(reading);
        drop(e);
        bell.notify_all();
    }
}
