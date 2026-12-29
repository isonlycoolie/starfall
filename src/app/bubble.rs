//! The bubble that stays on the screen while starfall works or listens: where it stands, what is told under it, when
//! it opens into its small box, and when it can be clicked.
use super::home::{on_window, Home, Spot, OURS};
use super::telling::{fits, fits_with, phrases, time, writes};
use super::{words_of, Line, Mood, Stance, Telling};
use crate::crew::Question;
use crate::hand::person;
use crate::machine::{own_window as window, Rect};
use slint::platform::{PointerEventButton, WindowEvent};
use slint::{ComponentHandle, Model, ModelRc, SharedString, Timer, TimerMode, VecModel};
use std::cell::{Cell, RefCell};
use std::collections::VecDeque;
use std::rc::Rc;
use std::sync::atomic::Ordering::SeqCst;
use std::time::Duration;

/// The same numbers as in bubble.slint: the window, and the middle of the bubble in it.
const SIZE: (f32, f32) = (560.0, 500.0);
pub const MIDDLE: (f32, f32) = (280.0, 392.0);
/// The lower edge of the bubble, the upper one of the words, and the room around both for shadow and glow.
const FOOT: f32 = 423.0;
const WORDS: f32 = 428.0;
const ROOM: f32 = 26.0;

/// Longer than anything there takes to change its shape.
const CHANGING: Duration = Duration::from_millis(560);
/// Old words are gone by then, and so is the whole line, and the bubble itself.
const MELTED: Duration = Duration::from_millis(240);
const CLOSED: Duration = Duration::from_millis(330);
/// How long a phrase can be read before the next one, and the last of them.
const REST: Duration = Duration::from_millis(480);
const LAST: Duration = Duration::from_millis(60);

/// What is told right now, and what waits.
#[derive(Default)]
pub struct Pod {
    lines: Rc<VecModel<Line>>,
    /// The rest of what it is telling, and what is newer than that.
    phrases: RefCell<VecDeque<String>>,
    waiting: RefCell<Option<String>>,
    next: Timer,
    clear: Timer,
    away: Timer,
    shape: Timer,
    /// It is on the screen, and its window knows what kind of window it is.
    pub there: Cell<bool>,
    made: Cell<bool>,
    /// The parts of the window that exist: the bubble or the box, and the words.
    parts: Cell<[Rect; 2]>,
    /// Which of our windows the system moves right now.
    pub dragged: Cell<Option<Spot>>,
}

fn told(kind: Telling, text: &str) -> Line {
    Line { kind, text: text.into(), ..Line::default() }
}
fn strings(all: &[&str]) -> ModelRc<SharedString> {
    ModelRc::new(VecModel::from(all.iter().map(|a| SharedString::from(*a)).collect::<Vec<_>>()))
}

impl Home {
    pub fn connect_bubble(&self) {
        let b = &self.bubble;
        b.set_lines(ModelRc::from(self.pod.lines.clone()));
        b.on_press(|| on_window(|h| h.press_bubble()));
        b.on_answer(|i| on_window(move |h| h.answer(i as usize)));
        b.on_leave(|| on_window(|h| h.leave_job()));
        b.on_send(|words| on_window(move |h| h.send(&words)));
        b.on_listen(|| on_window(|h| h.listen()));
        b.on_open(|| on_window(|h| h.open()));
        b.on_shut(|| on_window(|h| h.shut_box()));
        b.on_drag(|| on_window(|h| h.drag(Spot::Bubble)));
        b.on_shape_changed(|| on_window(|h| h.reshape()));
        b.on_writes(|key| writes(&key));
        // At once, or the letter that opened it would be lost.
        let window = b.as_weak();
        b.on_begins(move || {
            if let Some(b) = window.upgrade() {
                b.set_box(true)
            }
            on_window(|h| h.open_box(false))
        })
    }
    /// Its window is made once, and there from then on: to show one takes a moment, and the bubble has none to lose.
    /// The system may have it ready only after we run.
    pub fn make_bubble(&self) {
        if self.pod.made.get() {
            return;
        }
        let Some(w) = self.handle(Spot::Bubble) else { return };
        self.pod.made.set(true);
        OURS[1].store(w, SeqCst);
        window::be_a_tool(w);
        window::only(w, self.pod.parts.get());
        if self.pod.there.get() {
            self.place_bubble();
            self.reshape()
        }
    }
    pub fn place_bubble(&self) {
        window::place(self.bubble.window(), SIZE, SIZE.1 - MIDDLE.1, self.settings.borrow().bubble)
    }

    /// On the screen, with what there is to say.
    pub fn show_bubble(&self) {
        self.refresh_bubble();
        self.appear();
        let step = self.step.borrow().clone();
        if self.busy() {
            self.tell_still(&step)
        } else if self.asks.borrow().is_some() {
            self.tell_question()
        } else if self.paused.get() {
            self.tell_stopped()
        } else if self.is_listening() {
            self.tell_heard()
        }
    }
    pub fn appear(&self) {
        self.pod.away.stop();
        if self.pod.there.replace(true) {
            return;
        }
        self.place_bubble();
        self.bubble.set_there(true);
        if let Some(w) = self.handle(Spot::Bubble) {
            window::let_clicks_through(w, false)
        }
        self.reshape()
    }
    /// Off the screen. What goes on goes on.
    pub fn put_away(&self) {
        self.hush();
        self.bubble.set_box(false);
        self.bubble.set_there(false);
        if self.pod.there.replace(false) {
            self.pod.away.start(TimerMode::SingleShot, CLOSED, || on_window(|h| h.show_only(Default::default())))
        }
    }
    /// The person has seen enough of it.
    pub fn dismiss(&self) {
        self.stop_listening();
        self.put_away()
    }

    pub fn refresh_bubble(&self) {
        let (b, busy, hears) = (&self.bubble, self.busy(), self.app.get_listening());
        let thinks = self.step.borrow().ends_with("hinking");
        b.set_stance(match () {
            _ if busy => Stance::Works,
            _ if hears => Stance::Hears,
            _ if self.paused.get() => Stance::Stopped,
            _ => Stance::Resting,
        });
        b.set_mood(match () {
            _ if busy && thinks => Mood::Thinking,
            _ if busy => Mood::Working,
            _ if hears => Mood::Listening,
            _ => Mood::Resting,
        });
        let run = self.run.borrow();
        let someone = !run.name.is_empty() && self.has_job();
        b.set_who(if someone { run.name.as_str().into() } else { "".into() });
        b.set_look(if someone { run.look as i32 } else { -1 });
        drop(run);
        self.refresh_box()
    }
    /// What stands in the small box, open or not.
