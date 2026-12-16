//! Puts the parts together: what the person does, and what they see.
use super::engine::{Engine, News};
use super::settings::Settings;
use super::star::Star;
use super::voice::Voice;
use super::window::{self, Place};
use super::{shortcut, App, Mode, Tray};
use crate::crew::{Outcome, Report};
use crate::desktop::use_real_pixels;
use crate::hand::person;
use slint::{ComponentHandle, SharedString, Timer, TimerMode};
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::sync::atomic::{AtomicIsize, Ordering::SeqCst};
use std::sync::Arc;
use std::time::{Duration, Instant};

/// The window's handle, for the thread of the hand.
static OURS: AtomicIsize = AtomicIsize::new(0);

pub(super) struct Home {
    pub app: App,
    pub engine: Engine,
    pub star: Star,
    pub settings: RefCell<Settings>,
    pub models: RefCell<Vec<String>>,
    /// The question being worked on: its number and when it began.
    began: RefCell<Option<(usize, Instant)>>,
    asked: Cell<usize>,
    voice: RefCell<Option<Voice>>,
    /// Where Back leads from settings.
    pub before: RefCell<Mode>,
}

thread_local!(static HOME: RefCell<Option<Rc<Home>>> = const { RefCell::new(None) });

/// From any thread: do this with the window, on its own.
pub(super) fn on_window(act: impl FnOnce(&Rc<Home>) + Send + 'static) {
    let _ = slint::invoke_from_event_loop(move || {
        if let Some(home) = HOME.with_borrow(Option::clone) {
            act(&home)
        }
    });
}

pub fn run() -> Result<(), slint::PlatformError> {
    use_real_pixels();
    let (app, tray, settings) = (App::new()?, Tray::new()?, Settings::load());
    let star = Star::start(settings.star);
    let falls = star.clone();
    let tell = Arc::new(|news: News| on_window(|h| h.hear(news)));
    let engine = Engine::start(settings.choice.clone(), tell, Arc::new(move |from, to| falls.moved(from, to)));
    let home = Rc::new(Home {
        app,
        engine,
        star,
        settings: RefCell::new(settings),
        models: Default::default(),
        began: Default::default(),
        asked: Default::default(),
        voice: Default::default(),
        before: RefCell::new(Mode::Ready),
    });
    HOME.set(Some(home.clone()));
    home.connect();
    home.connect_settings();
    home.refresh_settings();
    home.app.set_shortcut(shortcut::NAME.into());
    tray.on_open(|| on_window(|h| h.open()));
    tray.on_quit(|| drop(slint::quit_event_loop()));
    shortcut::listen(|| on_window(|h| h.toggle()));
    person::when_acting(|on| window::let_clicks_through(OURS.load(SeqCst), on));
    let clock = Timer::default();
    clock.start(TimerMode::Repeated, Duration::from_millis(100), || {
        if let Some(home) = HOME.with_borrow(Option::clone) {
            home.tick()
        }
    });
    home.show(if home.settings.borrow().agreed { Mode::Ready } else { Mode::Hello });
    slint::run_event_loop_until_quit()
}

fn seconds(s: f64) -> SharedString {
    if s < 60.0 { format!("{s:.1} s") } else { format!("{:.0} min {:.0} s", (s / 60.0).floor(), s % 60.0) }.into()
}

impl Home {
    fn connect(self: &Rc<Home>) {
        let app = &self.app;
        app.on_send(|words| on_window(move |h| h.send(&words)));
        app.on_listen(|| on_window(|h| h.listen()));
        app.on_leave(|| on_window(|h| h.leave()));
        app.on_stop(|| {
            person::stop();
            on_window(|h| h.ended(Outcome::Stopped, Report::default()))
        });
        app.on_agree(|| {
            on_window(|h| {
                h.settings.borrow_mut().agreed = true;
                h.settings.borrow().save();
                h.show(Mode::Ready)
            })
        });
        app.on_start_over(|| {
            on_window(|h| {
                h.engine.start_over();
                h.app.set_words("".into());
                h.show(Mode::Ready)
            })
        });
    }

    pub fn show(&self, mode: Mode) {
        self.app.set_mode(mode);
        let _ = self.app.show();
        let small = mode == Mode::Working;
        let place = if small { Place::Edge } else { Place::Centre };
        // The same numbers as in app.slint: the card and the room for its shadow.
        window::put(&self.app, place, if small { 452.0 } else { 692.0 }, 98.0);
        let Some(w) = window::handle(self.app.window()) else { return };
        OURS.store(w, SeqCst);
        window::be_a_tool(w);
        if !small {
            window::let_clicks_through(w, false);
            // Never takes the keyboard from someone who is typing elsewhere.
            if !person::active_within(1200) || mode == Mode::Ready || mode == Mode::Settings {
                window::bring_forward(w);
                self.app.invoke_take_keyboard()
            }
        }
    }
    fn open(&self) {
        let mode = self.app.get_mode();
        self.show(mode)
    }
    fn toggle(&self) {
        if self.app.get_mode() == Mode::Working {
            return;
        }
        if self.app.window().is_visible() {
            self.leave()
        } else {
            self.open()
        }
    }
    fn leave(&self) {
        self.stop_listening();
        let _ = self.app.hide();
    }

