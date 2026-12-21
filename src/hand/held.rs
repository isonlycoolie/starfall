//! Keys and the mouse button held down for as long as the AI said, while it goes on looking and thinking, as a player
//! keeps the throttle down while watching the road. Each comes up at its time, and all of them when the job ends, when
//! the person stops it, or the moment the person touches the mouse or keyboard.
use super::person;
use crate::machine::keys::{set, Key};
use crate::machine::pointer::hold as button;
use std::sync::Mutex;
use std::time::{Duration, Instant};

/// Held without a time, a key still comes up after this: nothing stays down if the AI forgets it.
const LONGEST: Duration = Duration::from_secs(60);

#[derive(Clone, Copy, PartialEq)]
enum Down {
    Key(Key),
    Button,
}

struct Held {
    name: String,
    what: Down,
    until: Instant,
}

static HELD: Mutex<Vec<Held>> = Mutex::new(Vec::new());

fn held() -> std::sync::MutexGuard<'static, Vec<Held>> {
    HELD.lock().unwrap_or_else(|b| b.into_inner())
}

fn up(what: Down) {
    let _ = match what {
        Down::Key(k) => set(k, false),
        Down::Button => button(false),
    };
}

/// Down now, up after `time`. Held again, it only lasts longer.
fn down(name: &str, what: Down, time: Option<Duration>) -> Result<(), String> {
    person::still_ours()?;
    let until = Instant::now() + time.unwrap_or(LONGEST).min(LONGEST);
    let mut all = held();
    if let Some(h) = all.iter_mut().find(|h| h.what == what) {
        h.until = until;
        return Ok(());
    }
    match what {
        Down::Key(k) => set(k, true)?,
        Down::Button => button(true)?,
    }
    let first = all.is_empty();
    all.push(Held { name: name.into(), what, until });
    if first {
        std::thread::spawn(watch);
    }
    Ok(())
}

pub fn hold_key(name: &str, k: Key, time: Option<Duration>) -> Result<(), String> {
    down(name, Down::Key(k), time)
}

pub fn hold_button(time: Option<Duration>) -> Result<(), String> {
    down("mouse", Down::Button, time)
}

/// These come up now; with no names, all of them.
pub fn let_go(names: &[String]) {
    held().retain(|h| {
        let going = names.is_empty() || names.iter().any(|n| n.eq_ignore_ascii_case(&h.name));
        if going {
            up(h.what)
        }
        !going
    })
}

/// What is down now, and for how much longer: part of what the AI is shown at each look.
pub fn now() -> String {
    let all = held();
    let each = all
        .iter()
        .map(|h| format!("{} {:.1}s more", h.name, h.until.saturating_duration_since(Instant::now()).as_secs_f64()));
    each.collect::<Vec<_>>().join(", ")
}

/// Lets each go at its time, and everything at once when the person steps in.
fn watch() {
    loop {
        std::thread::sleep(Duration::from_millis(5));
        let taken = person::stopped() || person::active_within(100);
        let mut all = held();
        all.retain(|h| {
            let over = taken || Instant::now() >= h.until;
            if over {
                up(h.what)
            }
            !over
        });
        if all.is_empty() {
            return;
        }
    }
}
