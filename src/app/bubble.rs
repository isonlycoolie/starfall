//! The bubble that stays on the screen while starfall works or listens: where it stands, what is told under it, when
//! it opens into its small box, and when it can be clicked.
use super::answer::parts_of;
use super::home::{on_window, Home, Spot, OURS};
use super::telling::{fits, fits_with, phrases, time, writes};
use super::{Line, Mood, Stance, Telling};
use crate::crew::Question;
use crate::hand::person;
use crate::machine::{own_window as window, run::show_page, Rect};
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
        b.on_leave(|| on_window(|h| if h.has_turn() { h.skip_turn(super::schedule::NOT_NOW) } else { h.leave_job() }));
        b.on_send(|words| on_window(move |h| h.send(&words)));
        b.on_listen(|| on_window(|h| h.listen()));
        b.on_open_page(|page| show_page(&page));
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
        window::stay_clear(w);
        window::only(w, self.pod.parts.get());
        if self.pod.there.get() {
            self.place_bubble();
            self.reshape()
        }
    }
    pub fn place_bubble(&self) {
        let w = self.bubble.window();
        // Under the page that stands beside a board, not over the board.
        let under = self.under_page().map(|r| {
            let real = |v: f32| (v * window::spot(w, 0.0, 0.0).1) as i32;
            ((r.left + r.right - real(SIZE.0)) / 2, r.bottom - real(SIZE.1))
        });
        window::place(w, SIZE, SIZE.1 - MIDDLE.1, under.or(self.settings.borrow().bubble))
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
        if let Some((name, look)) = self.turn_of() {
            b.set_who(name.into());
            b.set_look(look);
            return self.refresh_box();
        }
        let run = self.run.borrow();
        let someone = !run.name.is_empty() && self.has_job();
        b.set_who(if someone { run.name.as_str().into() } else { "".into() });
        b.set_look(if someone { run.look as i32 } else { -1 });
        drop(run);
        self.refresh_box()
    }
    /// What stands in the small box, open or not.
    fn refresh_box(&self) {
        let b = &self.bubble;
        let asks = self.asks.borrow().clone();
        let note = self.app.get_voice_note();
        let answered = self.answered.borrow();
        let (said, quote) = match &asks {
            Some(q) => q.text.trim().split_once('\n').unwrap_or((q.text.trim(), "")),
            None if self.busy() || self.paused.get() => ("", ""),
            None => (answered.as_str(), ""),
        };
        if b.get_said() != said {
            b.set_said_parts(parts_of(said));
            b.set_said(said.into())
        }
        b.set_quote(quote.trim().into());
        let answers: Vec<SharedString> = asks.iter().flat_map(|q| &q.answers).map(SharedString::from).collect();
        if b.get_answers().iter().ne(answers.iter().cloned()) {
            b.set_answers(ModelRc::new(VecModel::from(answers)))
        }
        b.set_hint(match () {
            _ if !note.is_empty() => note,
            _ if asks.as_ref().is_some_and(|q| !q.answers.is_empty()) => "Or say what to change".into(),
            _ if self.paused.get() => "What should it do instead?".into(),
            _ if self.busy() || !said.is_empty() => "Tell it more".into(),
            _ => "What should we do?".into(),
        })
    }

    fn press_bubble(&self) {
        if self.has_turn() {
            self.offer_turn()
        } else if self.busy() {
            self.stop()
        } else if self.is_listening() {
            self.stop_listening();
            if self.paused.get() {
                self.show_bubble()
            } else {
                self.open_box(true)
            }
        } else if self.paused.get() {
            self.go_on()
        } else {
            self.open_box(true)
        }
    }
    /// The answers beside the words, and those in the box.
    fn answer(&self, i: usize) {
        if self.has_turn() {
            return self.answer_turn(i);
        }
        if self.paused.get() {
            return if i == 0 { self.open_box(true) } else { self.go_on() };
        }
        self.answer_question(i)
    }
    pub fn answer_question(&self, i: usize) {
        let answer = self.asks.borrow().as_ref().and_then(|q| q.answers.get(i).cloned());
        if let Some(answer) = answer {
            self.send(&answer)
        }
    }
    /// `forward`: with the keyboard, also if the window did not have it.
    pub fn open_box(&self, forward: bool) {
        self.hush();
        self.refresh_bubble();
        self.appear();
        self.bubble.set_box(true);
        if let Some(w) = self.handle(Spot::Bubble).filter(|_| forward) {
            window::bring_forward(w)
        }
        // It can be written in only once it is open.
        Timer::single_shot(Duration::from_millis(1), || {
            on_window(|h| {
                if h.bubble.get_box() {
                    h.bubble.invoke_take_keyboard()
                }
            })
        })
    }
    fn shut_box(&self) {
        self.bubble.set_box(false);
        let short = self.asks.borrow().as_ref().map(|q| fits_with(&q.text, &q.answers));
        if self.busy() || self.paused.get() || self.is_listening() || short == Some(true) {
            self.show_bubble()
        } else {
            self.put_away()
        }
    }

    /// One line of words, from the start of a job to its end. It never closes in between: the old words melt into the
    /// new, and the line grows and shrinks with them.
    pub fn tell(&self, line: Line) {
        let (b, all) = (&self.bubble, &self.pod.lines);
        let first = !b.get_told();
        if first {
            all.set_vec(vec![])
        }
        for (i, old) in all.iter().enumerate().filter(|(_, l)| !l.gone).collect::<Vec<_>>() {
            if old.kind == line.kind && old.text == line.text && old.answers.iter().eq(line.answers.iter()) {
                return;
            }
            all.set_row_data(i, Line { gone: true, ..old })
        }
        b.set_yours(line.kind == Telling::Hears);
        all.push(Line { first, gone: false, ..line });
        b.set_told(true);
        self.pod.clear.start(TimerMode::SingleShot, MELTED, || on_window(|h| h.sweep()))
    }
    fn sweep(&self) {
        let all = &self.pod.lines;
        if !self.bubble.get_told() {
            return all.set_vec(vec![]);
        }
        for i in (0..all.row_count()).rev() {
            if all.row_data(i).is_some_and(|l| l.gone) {
                all.remove(i);
            }
        }
    }
    fn hush(&self) {
        self.be_quiet();
        self.bubble.set_told(false);
        self.pod.clear.start(TimerMode::SingleShot, CLOSED, || on_window(|h| h.sweep()))
    }
    /// Nothing more of what it was telling.
    fn be_quiet(&self) {
        self.pod.next.stop();
        self.pod.phrases.borrow_mut().clear();
        self.pod.waiting.take();
    }

    /// What it is at, with the quiet shine, until there is something new to say.
    pub fn tell_still(&self, words: &str) {
        self.be_quiet();
        self.tell(told(Telling::Still, words))
    }
    /// It has not said everything yet.
    pub fn is_telling(&self) -> bool {
        self.pod.next.running()
    }
    /// Something new, written a phrase at a time. What it is telling can be read first; of what comes meanwhile only
    /// the newest counts.
    pub fn tell_step(&self, words: &str) {
        if self.bubble.get_box() || self.is_hearing() {
            return;
        }
        if self.pod.next.running() {
            *self.pod.waiting.borrow_mut() = Some(words.into())
        } else {
            *self.pod.phrases.borrow_mut() = phrases(words).into();
            self.next_phrase()
        }
    }
    fn next_phrase(&self) {
        let p = &self.pod;
        if p.phrases.borrow().is_empty() {
            let Some(newer) = p.waiting.take() else { return };
            *p.phrases.borrow_mut() = phrases(&newer).into()
        }
        let Some(phrase) = p.phrases.borrow_mut().pop_front() else { return };
        let (writes, last) = (time(&phrase), p.phrases.borrow().is_empty());
        self.tell(Line { time: writes.as_millis() as i64, ..told(Telling::Tells, &phrase) });
        p.next.start(TimerMode::SingleShot, writes + if last { LAST } else { REST }, || on_window(|h| h.next_phrase()))
    }
    /// They speak. What is heard is not shown: it is sent once they are done.
    pub fn tell_heard(&self) {
        self.tell_hearing("Listening")
    }
    pub fn tell_hearing(&self, words: &str) {
        if self.pod.there.get() && !self.bubble.get_box() {
            self.be_quiet();
            self.tell(told(Telling::Hears, words))
        }
    }
    pub fn tell_stopped(&self) {
        self.be_quiet();
        let (done, all) = self.how_far.get();
        let text = if all > 1 { format!("Stopped at step {} of {all}", (done + 1).min(all)) } else { "Stopped".into() };
        let answers = strings(&["Change", "Go on"]);
        self.tell(Line { answers, leaves: true, ..told(Telling::Asks, &text) })
    }
    fn tell_question(&self) {
        let Some(Question { text, answers }) = self.asks.borrow().clone() else { return };
        self.be_quiet();
        if fits_with(&text, &answers) {
            let answers: Vec<&str> = answers.iter().map(String::as_str).collect();
            let time = time(&text).as_millis() as i64;
            return self.tell(Line { time, answers: strings(&answers), ..told(Telling::Asks, text.trim()) });
        }
        self.read_in_box();
        // Never takes the keyboard from someone who is typing elsewhere.
        if !person::active_within(1200) {
            self.open_box(true)
        }
    }
    /// How it ended: in the line if it fits, or else in the box, where one can read it.
    pub fn tell_end(&self, text: &str) {
        self.refresh_bubble();
        self.appear();
        if self.asks.borrow().is_some() {
            return self.tell_question();
        }
        self.be_quiet();
        if fits(text) {
            let time = time(text).as_millis() as i64;
            self.tell(Line { time, ..told(Telling::Ends, text.trim()) })
        } else {
            self.read_in_box()
        }
    }
    fn read_in_box(&self) {
        self.hush();
        self.bubble.set_box(true)
    }

    /// Growing needs the room at once; shrinking gives it up when everything has arrived.
    fn reshape(&self) {
        if !self.pod.there.get() {
            return;
        }
        let (was, next) = (self.pod.parts.get(), self.parts());
        let both = |a: Rect, b: Rect| match () {
            _ if a == Rect::default() => b,
            _ if b == Rect::default() => a,
            _ => Rect {
                left: a.left.min(b.left),
                top: a.top.min(b.top),
                right: a.right.max(b.right),
                bottom: a.bottom.max(b.bottom),
            },
        };
        self.show_only([both(was[0], next[0]), both(was[1], next[1])]);
        self.pod.shape.start(TimerMode::SingleShot, CHANGING, || {
            on_window(|h| {
                if h.pod.there.get() {
                    h.show_only(h.parts())
                }
            })
        })
    }
    fn show_only(&self, parts: [Rect; 2]) {
        if self.pod.parts.replace(parts) == parts {
            return;
        }
        if let Some(w) = self.handle(Spot::Bubble).filter(|_| self.pod.made.get()) {
            window::only(w, parts)
        }
    }
    /// Where the bubble or its box is in the window, and where the words are.
    fn parts(&self) -> [Rect; 2] {
        let b = &self.bubble;
        let real = |v: f32| (v * b.window().scale_factor()).round() as i32;
        let around = |wide: f32, top: f32, foot: f32| Rect {
            left: real(MIDDLE.0 - wide / 2.0 - ROOM),
            top: real(top - ROOM),
            right: real(MIDDLE.0 + wide / 2.0 + ROOM),
            bottom: real((foot + ROOM).min(SIZE.1)),
        };
        let pod = around(b.get_pod_width(), FOOT - b.get_pod_height(), FOOT);
        let words = match b.get_line_width() {
            0.0 => Rect::default(),
            // Not over the bubble: that part is its own.
            wide => Rect { top: real(WORDS - 8.0), ..around(wide, WORDS, WORDS + b.get_line_height()) },
        };
        [pod, words]
    }

    pub fn drag(&self, spot: Spot) {
        if let Some(w) = self.handle(spot) {
            window::drag(w);
            self.pod.dragged.set(Some(spot))
        }
    }
    /// The system moves the window, and keeps the end of it to itself. Until a window hears that the button is up,
    /// everything that is pressed in it goes to the part it was dragged by, and nothing answers.
    pub fn follow_drag(&self) {
        let Some(spot) = self.pod.dragged.get() else { return };
        let Some(w) = self.handle(spot) else { return self.pod.dragged.set(None) };
        if !window::drag_is_over(w) {
            return;
        }
        self.pod.dragged.set(None);
        let up = WindowEvent::PointerReleased { position: Default::default(), button: PointerEventButton::Left };
        match spot {
            Spot::Window => self.app.window().dispatch_event(up),
            Spot::Bubble => {
                self.bubble.window().dispatch_event(up);
                self.settings.borrow_mut().bubble = Some(window::corner(w));
                self.save()
            }
        }
    }
}
