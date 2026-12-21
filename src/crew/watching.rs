//! Watching the window it works in, as a person watches a match, a film or a game: frame by frame through the video
//! engine, which follows cuts and the areas the plan names without the AI. What the plan says is said when it
//! happens; when it is over the AI gets the timeline and answers from it.
use super::{team::Event, worker::*};
use crate::hand::person;
use crate::machine::desktop::exists;
use crate::sight::sheet::{self, choose};
use crate::sight::{self, frame_of};
use starfall_watch::frame::{Area, Frame};
use starfall_watch::memory::timeline::clock;
use starfall_watch::plan::{self, parse::Until};
use starfall_watch::watcher::{Nobody, Watcher};
use std::time::{Duration, Instant};

/// Pictures a second: enough to follow what people follow, while a picture costs a few milliseconds.
const RATE: f64 = 8.0;
/// Seconds, when the plan does not say, and at most.
const USUAL: f64 = 600.0;
const LONGEST: f64 = 3.0 * 3600.0;
/// A still is kept this often, and the first picture after each scene change, for the sheet the AI is shown.
const STILL_EVERY: f64 = 2.0;
/// The timeline the AI gets back stays readable: past this, scene changes are only counted.
const MOST: usize = 12_000;

impl Worker {
    pub(super) fn watch(&mut self, words: &str) -> String {
        let mut plan = match plan::parse(&words.replace(';', "\n")) {
            Ok(p) => p,
            Err(e) => return format!("The watch plan does not read: {e}.\n"),
        };
        if self.window == 0 {
            return "You have no window to watch. Open or use one first.\n".into();
        }
        // Areas come in the pixels of a picture of the whole window; the frames watched are smaller.
        let by = sight::picture_scale(self.window) / sight::watch_scale(self.window);
        let to = |v: usize| (v as f64 * by) as usize;
        plan.areas.iter_mut().for_each(|(_, a, _)| {
            *a = Area {
                left: to(a.left),
                top: to(a.top),
                right: to(a.right).max(to(a.left) + 1),
                bottom: to(a.bottom).max(to(a.top) + 1),
            }
        });
        let most = match plan.until {
            Some(Until::Time(t)) => t.min(LONGEST),
            _ => USUAL,
        };
        // Only looking: the mouse and keyboard stay the person's.
        self.release();
        let (tell, worker) = (&self.team.tell, self.id);
        let say = |words: &str| tell(Event::Step { worker, line: "(watching)".into(), words: words.into() });
        say("Watching for you");
        let (mut w, start, mut said) = (Watcher::new(&plan, 16_000), Instant::now(), 0);
        let mut ended = "the plan's time was up";
        let (mut stills, mut due, mut cuts) = (vec![], 0.0, 0);
        while start.elapsed().as_secs_f64() < most {
            let began = Instant::now();
            if person::stopped() {
                ended = "the person stopped it";
                break;
            }
            if !exists(self.window) {
                ended = "the window closed";
                break;
            }
            let p = match frame_of(self.window) {
                Ok(p) => p,
                Err(e) => return format!("Nothing could be watched: {e}.\n"),
            };
            let time = start.elapsed().as_secs_f64();
            if time >= due {
                let copy = sight::Picture { width: p.width, height: p.height, pixels: p.pixels.clone() };
                stills.push((time, sheet::small(copy)));
                due = time + STILL_EVERY;
            }
            w.see(&Frame { width: p.width as usize, height: p.height as usize, rgb: p.pixels, time }, &mut Nobody);
            w.said[said..].iter().for_each(|(_, line)| say(line));
            said = w.said.len();
            // A new scene: its first picture is the next one kept.
            if w.stats.cuts > cuts {
                (cuts, due) = (w.stats.cuts, 0.0)
            }
            if w.stopped {
                ended = "the plan said stop";
                break;
            }
            std::thread::sleep(Duration::from_secs_f64(1.0 / RATE).saturating_sub(began.elapsed()));
        }
        let mut timeline = w.timeline.text(0.0, f64::MAX);
        if timeline.len() > MOST {
            let cuts = w.timeline.of("cut").count();
            timeline = w.timeline.events.iter().filter(|e| e.kind != "cut").map(|e| e.line() + "\n").collect();
            timeline = format!("({cuts} scene changes, not listed)\n{timeline}");
            timeline = timeline.chars().take(MOST).collect();
        }
        let s = &w.stats;
        let chosen: Vec<&(f64, sight::Picture)> = choose(stills.len()).into_iter().map(|i| &stills[i]).collect();
        let at: Vec<String> = chosen.iter().map(|c| clock(c.0)).collect();
        let shown = match sheet::sheet(&chosen.iter().map(|c| &c.1).collect::<Vec<_>>()) {
            Ok(s) if !chosen.is_empty() => {
                (self.sight, self.unsent) = (Some(s), true);
                format!(
                    "SHEET of {} stills from it, left to right then down, at {}. Not for pressing.\n",
                    at.len(),
                    at.join(", ")
                )
            }
            _ => String::new(),
        };
        format!(
            "WATCHED {} of the window, {} pictures ({} unchanged), {} scene changes; it ended because {ended}.\n{shown}\
             TIMELINE\n{}Answer the person from this: what is shown and what happened.\n",
            clock(start.elapsed().as_secs_f64()),
            s.frames,
            s.still,
            s.cuts,
            if timeline.is_empty() { "(nothing the plan names happened)\n".into() } else { timeline }
        )
    }
}
