//! Some programs describe their pages only once somebody asks for it, and some of those only to a screen reader.
use crate::machine::system::ax::Ax;
use objc2_core_foundation::CFBoolean;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::{Duration, Instant};

/// It may say no and still do it, this long after it was asked. Each time it is asked it starts anew, so it is not
/// asked twice.
const SLOW: Duration = Duration::from_millis(2500);
/// Longer than this no page is on its way.
const LATE: Duration = Duration::from_secs(8);

struct Asked {
    at: Instant,
    /// It has programs of its own for drawing pages.
    draws_pages: bool,
    seen: bool,
    /// It was told that a screen reader is there. In a program without pages that changes how windows behave.
    strongly: bool,
}

impl Asked {
    fn needs_more(&self, now: Instant) -> bool {
        self.draws_pages && !self.seen && !self.strongly && now.duration_since(self.at) > SLOW
    }
    fn is_waking(&self, now: Instant) -> bool {
        self.draws_pages && !self.seen && now.duration_since(self.at) < LATE
    }
}

extern "C" {
    /// Where the program of a process is. Gives the length of the path, or nothing.
    fn proc_pidpath(pid: i32, path: *mut u8, size: u32) -> i32;
}
const LONGEST_PATH: usize = 4096;

fn program(pid: u32) -> PathBuf {
    let mut path = vec![0u8; LONGEST_PATH];
    let n = unsafe { proc_pidpath(pid as i32, path.as_mut_ptr(), LONGEST_PATH as u32) };
    path.truncate(n.max(0) as usize);
    String::from_utf8_lossy(&path).into_owned().into()
}

static ASKED: Mutex<Option<HashMap<u32, Asked>>> = Mutex::new(None);

fn names(folder: &Path) -> Vec<PathBuf> {
    std::fs::read_dir(folder).into_iter().flatten().flatten().map(|e| e.path()).collect()
}

/// Browsers and what is built like one carry a second program that draws each page.
fn draws_pages(pid: u32) -> bool {
    // It lies in Contents/MacOS, next to Contents/Frameworks.
    let program = program(pid);
    let Some(contents) = program.ancestors().nth(2) else { return false };
    let parts = names(&contents.join("Frameworks"));
    let within = parts.iter().flat_map(|p| names(&p.join("Helpers")));
    let is_it = |p: &PathBuf| p.file_name().is_some_and(|n| n.to_string_lossy().ends_with("(Renderer).app"));
    parts.iter().any(is_it) || within.collect::<Vec<_>>().iter().any(is_it)
}

/// Asks once, and once more strongly if no page came of it.
pub(super) fn wake(pid: u32) {
    let (mut all, now) = (ASKED.lock().unwrap(), Instant::now());
    let all = all.get_or_insert_default();
    match all.get_mut(&pid) {
        None => {
            Ax::program(pid).set("AXManualAccessibility", CFBoolean::new(true));
            all.insert(pid, Asked { at: now, draws_pages: draws_pages(pid), seen: false, strongly: false });
        }
        Some(a) if a.needs_more(now) => {
            Ax::program(pid).set("AXEnhancedUserInterface", CFBoolean::new(true));
            (a.strongly, a.at) = (true, now)
        }
        _ => {}
    }
}

/// Is its page still on the way? `seen` says that this look found something in one.
pub(super) fn is_waking(pid: u32, seen: bool) -> bool {
    let mut all = ASKED.lock().unwrap();
    let Some(a) = all.get_or_insert_default().get_mut(&pid) else { return false };
    a.seen |= seen;
    a.is_waking(Instant::now())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_program_with_pages_that_stay_away_is_asked_strongly() {
        let start = Instant::now();
        let asked = |draws_pages, seen, strongly| Asked { at: start, draws_pages, seen, strongly };
        let later = start + Duration::from_secs(3);
        assert!(asked(true, false, false).needs_more(later));
        assert!(!asked(true, false, false).needs_more(start), "it may only be slow");
        assert!(!asked(false, false, false).needs_more(later));
        assert!(!asked(true, true, false).needs_more(later));
        assert!(!asked(true, false, true).needs_more(later));
        assert!(asked(true, false, false).is_waking(later) && !asked(true, false, false).is_waking(start + LATE));
    }
}
