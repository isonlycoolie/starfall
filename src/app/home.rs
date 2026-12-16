//! Puts the parts together: what the person does, and what they see.
use super::companion::Spoken;
use super::engine::{Engine, News};
use super::settings::Settings;
use super::star::Star;
use super::voice::Voice;
use super::{shortcut, window, App, Companion, Message, Page, Tray};
use crate::crew::{Outcome, Report};
use crate::desktop::{use_real_pixels, Window};
use crate::hand::person;
use slint::{ComponentHandle, ModelRc, SharedString, Timer, TimerMode, VecModel};
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::sync::atomic::{AtomicIsize, Ordering::SeqCst};
use std::sync::Arc;
use std::time::{Duration, Instant};

/// Our windows, for the thread of the hand: its clicks must pass through both.
pub(super) static OURS: [AtomicIsize; 2] = [AtomicIsize::new(0), AtomicIsize::new(0)];
/// The card in app.slint and the room for its shadow.
const SIZE: (f32, f32) = (748.0, 588.0);

/// The two places one can write in.
#[derive(Clone, Copy, PartialEq)]
pub(super) enum Spot {
    Window,
    Companion,
}

pub(super) struct Home {
    pub app: App,
    pub companion: Companion,
    pub engine: Engine,
    pub star: Star,
    pub settings: RefCell<Settings>,
    pub models: RefCell<Vec<String>>,
    pub spoken: Spoken,
    said: Rc<VecModel<Message>>,
    /// The question being worked on: its number and when it began.
    began: RefCell<Option<(usize, Instant)>>,
    asked: Cell<usize>,
    voice: RefCell<Option<(Spot, Voice)>>,
    seen: Cell<bool>,
}

thread_local!(static HOME: RefCell<Option<Rc<Home>>> = const { RefCell::new(None) });

fn home() -> Option<Rc<Home>> {
    HOME.with_borrow(Option::clone)
}
/// From any thread: do this with the window, on its own.
pub(super) fn on_window(act: impl FnOnce(&Rc<Home>) + Send + 'static) {
    let _ = slint::invoke_from_event_loop(move || {
        if let Some(home) = home() {
            act(&home)
        }
    });
}

pub fn run() -> Result<(), slint::PlatformError> {
    use_real_pixels();
    let (app, companion, tray, settings) = (App::new()?, Companion::new()?, Tray::new()?, Settings::load());
    crate::sight::allow(settings.pictures);
    let star = Star::start(settings.star);
    let falls = star.clone();
    let tell = Arc::new(|news: News| on_window(|h| h.hear(news)));
    let engine = Engine::start(settings.choice().clone(), tell, Arc::new(move |from, to| falls.moved(from, to)));
    let said = Rc::new(VecModel::default());
    app.set_messages(ModelRc::from(said.clone()));
    app.set_shortcut(shortcut::NAME.into());
    let home = Rc::new(Home {
        app,
        companion,
        engine,
        star,
        settings: RefCell::new(settings),
        models: Default::default(),
        spoken: Default::default(),
        said,
        began: Default::default(),
        asked: Default::default(),
        voice: Default::default(),
        seen: Default::default(),
    });
    HOME.set(Some(home.clone()));
    home.connect();
    home.connect_companion();
    home.connect_settings();
    home.refresh_settings();
    tray.on_open(|| on_window(|h| h.open()));
    tray.on_quit(|| drop(slint::quit_event_loop()));
    shortcut::listen(|| on_window(|h| h.toggle()));
    person::when_acting(|on| OURS.iter().for_each(|w| window::let_clicks_through(w.load(SeqCst), on)));
    let clock = Timer::default();
    clock.start(TimerMode::Repeated, Duration::from_millis(100), || {
        if let Some(home) = self::home() {
            home.tick()
        }
    });
    if !home.settings.borrow().agreed {
        home.app.set_page(Page::Hello)
    }
    home.open();
    slint::run_event_loop_until_quit()
}

fn seconds(s: f64) -> SharedString {
    if s < 60.0 { format!("{s:.1} s") } else { format!("{:.0} min {:.0} s", (s / 60.0).floor(), s % 60.0) }.into()
}

impl Home {
    fn connect(&self) {
        let app = &self.app;
        app.on_send(|words| on_window(move |h| h.send(&words)));
        app.on_listen(|| on_window(|h| h.listen(Spot::Window)));
        app.on_stop(|| on_window(|h| h.stop()));
        app.on_leave(|| on_window(|h| h.leave()));
        app.on_minimise(|| on_window(|h| h.app.window().set_minimized(true)));
        app.on_drag(|| on_window(|h| h.handle(Spot::Window).into_iter().for_each(window::drag)));
        app.on_agree(|| {
            on_window(|h| {
                h.settings.borrow_mut().agreed = true;
                h.settings.borrow().save();
                h.app.set_page(Page::Home);
                h.app.invoke_take_keyboard()
            })
        });
        app.on_start_over(|| {
            on_window(|h| {
                h.stop();
                h.engine.start_over();
                h.said.clear();
                h.hide_companion();
                h.app.invoke_take_keyboard()
            })
        });
    }

    pub fn handle(&self, spot: Spot) -> Option<Window> {
        match spot {
            Spot::Window => window::handle(self.app.window()),
            Spot::Companion => window::handle(self.companion.window()),
        }
    }
    pub fn open(&self) {
        self.app.window().set_minimized(false);
        let _ = self.app.show();
        if !self.seen.replace(true) {
            window::centre(self.app.window(), SIZE.0, SIZE.1)
        }
        let Some(w) = self.handle(Spot::Window) else { return };
        OURS[0].store(w, SeqCst);
        window::bring_forward(w);
        if self.app.get_page() == Page::Home {
            self.app.invoke_take_keyboard()
        }
    }
    fn toggle(&self) {
        let w = self.app.window();
        if w.is_visible() && !w.is_minimized() {
            self.leave()
        } else {
            self.open()
        }
    }
    fn leave(&self) {
        self.stop_listening();
        let _ = self.app.hide();
    }
    pub fn busy(&self) -> bool {
        self.began.borrow().is_some()
    }
    fn set_busy(&self, on: bool) {
        self.app.set_busy(on);
        self.companion.set_busy(on)
    }
    fn set_step(&self, step: SharedString) {
        self.app.set_step(step.clone());
        self.companion.set_step(step);
        self.refresh_mood()
    }
    fn set_time(&self, time: SharedString) {
        self.app.set_time(time.clone());
        self.companion.set_time(time)
    }

    pub fn send(&self, words: &str) {
        let words = words.trim();
        if words.is_empty() {
            return;
        }
        self.stop_listening();
        self.said.push(Message { mine: true, text: words.into(), ..Default::default() });
        self.app.set_words("".into());
        self.companion.set_words("".into());
        self.set_step("Thinking".into());
        if self.busy() {
            self.engine.add(words.into())
        } else {
            self.asked.set(self.asked.get() + 1);
            self.engine.ask(self.asked.get(), words.into());
            *self.began.borrow_mut() = Some((self.asked.get(), Instant::now()));
            self.set_time("".into());
            self.set_busy(true)
        }
        // Out of the way: the person watches the work itself.
        let _ = self.app.hide();
        self.show_companion()
    }
    pub fn stop(&self) {
        if self.busy() {
            person::stop();
            self.ended(Outcome::Stopped, Report::default())
        }
    }
    fn hear(&self, news: News) {
        // Word of a question that was stopped may still come while the next one runs.
        let now = self.began.borrow().map(|b| b.0);
        match news {
            News::Step(of, words) if now == Some(of) => self.set_step(words.into()),
            News::Ended(of, outcome, report) if now == Some(of) => self.ended(outcome, report),
            _ => {}
        }
    }
    fn ended(&self, outcome: Outcome, report: Report) {
        // Stop was pressed: the person has already seen the end.
        let Some((_, began)) = self.began.borrow_mut().take() else { return };
        let (asks, failed) = (matches!(outcome, Outcome::Asks(_)), matches!(outcome, Outcome::Failed(_)));
        let text = match outcome {
            Outcome::Done(x) | Outcome::Asks(x) | Outcome::Failed(x) => x,
            Outcome::Stopped => "Stopped.".into(),
        };
        let spent = if report.seconds > 0.0 { report.seconds } else { began.elapsed().as_secs_f64() };
        self.said.push(Message { mine: false, failed, text: text.clone().into(), note: seconds(spent) });
        self.set_busy(false);
        self.set_step("".into());
        self.say(text, asks)
    }

    pub fn listen(&self, spot: Spot) {
        if self.voice.borrow().is_some() {
            return self.stop_listening();
        }
        self.app.set_listening(true);
        self.companion.set_listening(true);
        self.refresh_mood();
        *self.voice.borrow_mut() = Some((spot, Voice::start(&self.words(spot))))
    }
    pub fn stop_listening(&self) {
        self.app.set_listening(false);
        self.companion.set_listening(false);
        if let Some((_, v)) = self.voice.borrow_mut().take() {
            v.stop()
        }
        self.refresh_mood()
    }
    fn words(&self, spot: Spot) -> SharedString {
        if spot == Spot::Window {
            self.app.get_words()
        } else {
            self.companion.get_words()
        }
    }
    fn tick(&self) {
        if let Some((_, began)) = *self.began.borrow() {
            self.set_time(format!("{} s", began.elapsed().as_secs()).into())
        }
        self.follow_drag();
        let spot = self.voice.borrow().as_ref().map(|v| v.0);
        let Some(words) = spot.map(|s| self.words(s)) else { return };
        if self.voice.borrow_mut().as_mut().is_some_and(|v| v.1.finished(&words)) {
            self.send(&words)
        }
    }
}
