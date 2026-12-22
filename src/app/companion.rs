//! The mark that stays on the screen while starfall works: where it stands, what it says, when it can be clicked.
use super::home::{on_window, Home, Spot, OURS};
use super::Mood;
use crate::hand::person;
use crate::machine::{own_window as window, Rect};
use slint::platform::{PointerEventButton, WindowEvent};
use slint::{ComponentHandle, Timer, TimerMode};
use std::cell::{Cell, RefCell};
use std::sync::atomic::Ordering::SeqCst;
use std::time::{Duration, Instant};

/// The same numbers as in companion.slint: the window, and the room around the card for its shadow.
const SIZE: (f32, f32) = (468.0, 390.0);
const ROOM: f32 = 24.0;
/// The card takes this long to change its shape.
const CHANGING: Duration = Duration::from_millis(300);
const LETTERS: Duration = Duration::from_millis(16);
const LINES: usize = 11;
const LETTERS_A_LINE: usize = 50;
const LONGEST: Duration = Duration::from_secs(2);

/// Words on their way to the screen.
#[derive(Default)]
pub struct Spoken {
    words: RefCell<String>,
    began: Cell<Option<Instant>>,
    letters: Timer,
    shape: Timer,
    /// The part of the window that exists.
    part: Cell<Rect>,
    /// Which of our windows the system moves right now.
    pub dragged: Cell<Option<Spot>>,
}

/// How many of so many letters stand there by now: half a second and a bit for a sentence, two seconds at most for a
/// page. By the clock, so a slow computer writes in larger pieces and is not kept busy.
fn written(all: usize, since: Duration) -> usize {
    let whole = (LETTERS * all as u32 / 2).min(LONGEST);
    if since >= whole {
        return all;
    }
    (all as f64 * since.as_secs_f64() / whole.as_secs_f64()) as usize
}

/// Letters, not arrows, Enter or a key held with others: those are told as control characters or private ones.
fn writes(key: &str) -> bool {
    !key.is_empty() && !key.chars().any(|c| c.is_control() || ('\u{e000}'..='\u{f8ff}').contains(&c))
}

/// As much of an answer as the bar has room for. All of it is in the conversation.
fn beginning(words: &str) -> String {
    let (mut lines, mut along) = (1, 0);
    for (at, c) in words.char_indices() {
        // Chinese, Japanese and pictures take twice the room.
        along += if c as u32 >= 0x2e80 { 2 } else { 1 };
        if c == '\n' || along > LETTERS_A_LINE {
            (lines, along) = (lines + 1, 0)
        }
        if lines > LINES {
            return format!("{}…", words[..at].trim_end());
        }
    }
    words.into()
}

impl Home {
    pub fn connect_companion(&self) {
        let c = &self.companion;
        c.on_send(|words| on_window(move |h| h.send(&words)));
        c.on_listen(|| on_window(|h| h.listen()));
        c.on_stop(|| on_window(|h| h.stop()));
        c.on_open(|| on_window(|h| h.open_instead()));
        c.on_dismiss(|| on_window(|h| h.hide_companion()));
        c.on_shape_changed(|| on_window(|h| h.reshape()));
        c.on_writes(|key| writes(&key));
        c.on_drag(|| on_window(|h| h.drag(Spot::Companion)));
    }

    pub fn show_companion(&self) {
        self.spoken.letters.stop();
        self.companion.set_said("".into());
        self.companion.set_asks(false);
        self.companion.set_writing(false);
        self.companion.invoke_await_letters();
        self.refresh_mood();
        self.appear()
    }
    fn appear(&self) {
        let c = &self.companion;
        if c.window().is_visible() {
            return;
        }
        let _ = c.show();
        window::place(c.window(), SIZE.0, SIZE.1, self.settings.borrow().place);
        let Some(w) = self.handle(Spot::Companion) else { return };
        OURS[1].store(w, SeqCst);
        window::be_a_tool(w);
        window::let_clicks_through(w, false);
        self.spoken.part.take();
        self.show_only(self.card())
    }
    pub fn hide_companion(&self) {
        self.stop_listening();
        self.spoken.letters.stop();
        let _ = self.companion.hide();
    }
    fn open_instead(&self) {
        if !self.busy() {
            let _ = self.companion.hide();
        }
        self.open()
    }

    /// Writes it on the screen, letter by letter but never slowly.
    pub fn say(&self, words: String, asks: bool) {
        self.companion.set_asks(asks);
        self.companion.set_said("".into());
        self.refresh_mood();
        self.appear();
        *self.spoken.words.borrow_mut() = beginning(&words);
        self.spoken.began.set(Some(Instant::now()));
        self.spoken.letters.start(TimerMode::Repeated, LETTERS, || on_window(|h| h.more_letters()));
        // Never takes the keyboard from someone who is typing elsewhere.
        if asks && !person::active_within(1200) {
            self.companion.set_writing(true);
            if let Some(w) = self.handle(Spot::Companion) {
                window::bring_forward(w);
                self.companion.invoke_take_keyboard()
            }
        }
    }
    fn more_letters(&self) {
        let words = self.spoken.words.borrow();
        let all = words.chars().count();
        let since = self.spoken.began.get().map_or(LONGEST, |b| b.elapsed());
        let shown = written(all, since);
        self.companion.set_said(words.chars().take(shown).collect::<String>().into());
        if shown == all {
            self.spoken.letters.stop()
        }
    }

    pub fn refresh_mood(&self) {
        let c = &self.companion;
        c.set_mood(match () {
            _ if c.get_listening() => Mood::Listening,
            _ if self.busy() && c.get_step().ends_with("hinking") => Mood::Thinking,
            _ if self.busy() => Mood::Working,
            _ => Mood::Still,
        })
    }

    /// Growing needs the room at once; shrinking gives it up when the card has arrived.
    fn reshape(&self) {
        let (was, next) = (self.spoken.part.get(), self.card());
        self.show_only(Rect {
            left: was.left.min(next.left),
            top: was.top.min(next.top),
            right: was.right.max(next.right),
            bottom: next.bottom,
        });
        self.spoken.shape.start(TimerMode::SingleShot, CHANGING, || on_window(|h| h.show_only(h.card())))
    }
    fn show_only(&self, part: Rect) {
        if let Some(w) = self.handle(Spot::Companion).filter(|_| self.spoken.part.replace(part) != part) {
            window::only(w, part)
        }
    }
    /// Where the card is in its window, with the room for its shadow.
    fn card(&self) -> Rect {
        let c = &self.companion;
        let real = |v: f32| (v * c.window().scale_factor()).round() as i32;
        let (wide, tall) = (c.get_card_width() + 2.0 * ROOM, c.get_card_height() + 2.0 * ROOM);
        let left = (SIZE.0 - wide) / 2.0;
        Rect { left: real(left), top: real(SIZE.1 - tall), right: real(left + wide), bottom: real(SIZE.1) }
    }
    pub fn drag(&self, spot: Spot) {
        if let Some(w) = self.handle(spot) {
            window::drag(w);
            self.spoken.dragged.set(Some(spot))
        }
    }
    /// The system moves the window, and keeps the end of it to itself. Until a window hears that the button is up,
    /// everything that is pressed in it goes to the part it was dragged by, and nothing answers.
    pub fn follow_drag(&self) {
        let Some(spot) = self.spoken.dragged.get() else { return };
        let Some(w) = self.handle(spot) else { return self.spoken.dragged.set(None) };
        if !window::drag_is_over(w) {
            return;
        }
        self.spoken.dragged.set(None);
        let up = WindowEvent::PointerReleased { position: Default::default(), button: PointerEventButton::Left };
        match spot {
            Spot::Window => self.app.window().dispatch_event(up),
            Spot::Companion => {
                self.companion.window().dispatch_event(up);
                self.settings.borrow_mut().place = Some(window::corner(w));
                self.save()
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_bar_shows_the_beginning_of_a_long_answer() {
        assert_eq!(beginning("Task 1 is done."), "Task 1 is done.");
        let (long, list) = (beginning(&"a word ".repeat(500)), beginning(&"line\n".repeat(40)));
        assert!(long.ends_with("a…") || long.ends_with("word…"));
        assert!(long.chars().count() < 600 && list.lines().count() == LINES);
        assert!(beginning(&"日本語".repeat(500)).chars().count() < 300);
    }

    #[test]
    fn only_letters_begin_to_write() {
        assert!(writes("a") && writes("é") && writes(" ") && writes("日"));
        assert!(!writes("") && !writes("\n") && !writes("\u{1b}") && !writes("\u{f700}"));
    }

    #[test]
    fn letters_come_by_the_clock_however_slow_the_computer() {
        let ms = Duration::from_millis;
        assert_eq!(written(100, ms(400)), 50);
        assert_eq!(written(100, ms(800)), 100);
        assert_eq!(written(4000, ms(1000)), 2000);
        assert_eq!(written(4000, ms(9000)), 4000);
        assert_eq!(written(0, ms(0)), 0);
    }
}
