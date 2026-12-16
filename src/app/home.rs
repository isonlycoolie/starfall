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

