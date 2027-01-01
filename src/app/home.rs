//! Puts the parts together: what the person does, and what they see.
use super::agents::Helpers;
use super::answer::parts_of;
use super::apart::Aparts;
use super::board::Teaching;
use super::bubble::Pod;
use super::connect::{Connecting, Health};
use super::drawing;
use super::engine::{Engine, News};
use super::form::Draft;
use super::helping::Helping;
use super::listening::Listening;
use super::over::Over;
use super::own_key::OwnKey;
use super::past::Before;
use super::permissions::are_missing;
use super::schedule::Plans;
use super::settings::{Settings, PLANS};
use super::shape::give_to;
use super::showing::Showing;
use super::star::Star;
use super::telling::{time, took};
use super::updating::Updating;
use super::{App, Beat, Bubble, Message, Page, Still, Tray};
use crate::brain::{program, Kind, Trouble};
use crate::crew::{Outcome, Question, Report};
use crate::hand::person;
use crate::machine::desktop::{use_real_pixels, Window};
use crate::machine::{own_window as window, replace, shortcut, WAKE};
use crate::schedule::How;
use crate::voice;
use slint::{ComponentHandle, ModelRc, Timer, TimerMode, VecModel};
use starfall_answer::{plain, tidy};
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::sync::atomic::{AtomicIsize, Ordering::SeqCst};
use std::sync::Arc;
use std::time::{Duration, Instant};

/// Our windows, for the thread of the hand: its clicks must pass through them.
pub(super) static OURS: [AtomicIsize; 3] = [const { AtomicIsize::new(0) }; 3];
/// The card in app.slint and the room for its shadow.
const SIZE: (f32, f32) = (748.0, 588.0);
/// On a small screen it is smaller, but below this nothing could be read.
const LEAST: (f32, f32) = (560.0, 440.0);
const THINKING: &str = "Thinking";
/// Longer than this and the person wonders.
const LONG: Duration = Duration::from_secs(40);
/// The last job should have let go by now.
const STUCK: Duration = Duration::from_secs(25);

/// Until our window is looked for again.
const SOON: Duration = Duration::from_millis(50);

/// Between two pictures of what sways at rest.
const BEAT: Duration = Duration::from_millis(33);

/// What the AI is told with a job that goes on, or that another one takes the place of.
const GO_ON: &str = "\nTHEY HAD STOPPED YOU in the middle of this job, and now they want it finished. Look first at what is there already, and go on from there: do nothing twice.\n";
const INSTEAD: &str = "\nTHEY HAD STOPPED YOU in the middle of the job before this. What they say now counts: it changes that job, or is a new one.\n";
const STOPPED: &str = "Stopped. What is done so far stays as it is.";

/// The two places one can write in.
#[derive(Clone, Copy, PartialEq)]
pub(super) enum Spot {
    Window,
    Bubble,
}

/// Who is at it, or was. No name is starfall itself.
#[derive(Default)]
pub(super) struct Run {
    pub name: String,
    pub look: usize,
}

pub(super) struct Home {
    pub app: App,
    pub bubble: Bubble,
    pub engine: Engine,
    pub star: Star,
    pub settings: RefCell<Settings>,
    pub models: RefCell<Vec<String>>,
    pub pod: Pod,
    pub over: Over,
    pub before: Before,
    pub aparts: Aparts,
    pub draft: Draft,
    pub plans: Plans,
    pub showing: Showing,
    pub teaching: Teaching,
    pub own_key: OwnKey,
    pub listening: Listening,
    pub updating: Updating,
    pub connecting: Connecting,
    pub helping: Helping,
    pub helpers: Helpers,
    pub said: Rc<VecModel<Message>>,
    /// What they asked last.
    asking: RefCell<String>,
    /// The question being worked on: its number and when it began.
    began: RefCell<Option<(usize, Instant)>>,
    /// The work on it has begun.
    taken: Cell<bool>,
    /// The step of the plan being worked on, as the AI wrote it for the person. While there is one, it is what
    /// they read, rather than each press and key that serves it.
    aim: RefCell<String>,
    asked: Cell<usize>,
    /// What it is at, in words for the person.
    pub step: RefCell<String>,
    /// Steps of the plan that are done, of how many.
    pub how_far: Cell<(usize, usize)>,
    pub run: RefCell<Run>,
    /// It was stopped, and can go on.
    pub paused: Cell<bool>,
    /// What only the person can answer.
    pub asks: RefCell<Option<Question>>,
    /// What it said last.
    pub answered: RefCell<String>,
    /// The window made room for this job already.
    aside: Cell<bool>,
    /// The send button is on its way out.
    pub flying: Cell<bool>,
    beat: Timer,
    /// Where one came from to the agents.
    agents_from: Cell<Option<Page>>,
    seen: Cell<bool>,
    /// How large the screen draws everything, when the window was last made to fit. Another screen may differ.
    scale: Cell<f32>,
    /// The person put it somewhere.
    moved: Cell<bool>,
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

/// One starfall at a time, and with a window on every computer.
pub fn start() {
    let told = |word: &str| std::env::args().any(|a| a == word);
    // The one that runs looks at the clock itself, and nobody asked for its window.
    if told(WAKE) && window::is_running() || window::is_open_already(told(replace::AGAIN)) {
        return;
    }
    drawing::prepare();
    match run(!told(WAKE)) {
        Ok(()) => drawing::works(),
        Err(e) => {
            eprintln!("starfall could not open its window: {e}");
            if let (true, Ok(program)) = (drawing::failed(), std::env::current_exe()) {
                replace::start_again(&program)
            }
        }
    }
}

/// `shown`: somebody wants to see it.
fn run(shown: bool) -> Result<(), slint::PlatformError> {
    use_real_pixels();
    let program = std::env::current_exe();
    let (app, bubble, tray, settings) = (App::new()?, Bubble::new()?, Tray::new()?, Settings::load());
    give_to(&app);
    give_to(&bubble);
    crate::sight::allow(settings.pictures);
    crate::crew::allow_admin(settings.admin);
    crate::crew::keep_out(&settings.kept_out, &settings.sites);
    for (plan, path) in PLANS.iter().zip(&settings.programs) {
        program::use_chosen(*plan, path)
    }
    let teaching = Teaching::new()?;
    let star = Star::start(settings.star, Home::it_flies);
    let falls = star.clone();
    let tell = Arc::new(|news: News| on_window(|h| h.hear(news)));
    let engine = Engine::start(settings.choice().clone(), tell, Arc::new(move |from, to| falls.moved(from, to)));
    let said = Rc::new(VecModel::default());
    app.set_messages(ModelRc::from(said.clone()));
    app.set_shortcut(shortcut::NAME.into());
    let listening = Listening::default();
    app.set_hearing(listening.hearing.model());
    let home = Rc::new(Home {
        app,
        bubble,
        engine,
        star,
        settings: RefCell::new(settings),
        models: Default::default(),
        pod: Default::default(),
        over: Default::default(),
        before: Default::default(),
        aparts: Default::default(),
        draft: Default::default(),
        plans: Default::default(),
        showing: Default::default(),
        teaching,
        own_key: Default::default(),
        listening,
        updating: Default::default(),
        connecting: Default::default(),
        helping: Default::default(),
        helpers: Default::default(),
        said,
        began: Default::default(),
        taken: Default::default(),
        aim: Default::default(),
        asking: Default::default(),
        asked: Default::default(),
        step: Default::default(),
        how_far: Default::default(),
        run: Default::default(),
        paused: Default::default(),
        asks: Default::default(),
        answered: Default::default(),
        aside: Default::default(),
        flying: Default::default(),
        beat: Default::default(),
        agents_from: Default::default(),
        seen: Default::default(),
        scale: Default::default(),
        moved: Default::default(),
    });
    HOME.set(Some(home.clone()));
    window::follow_command(home.app.window());
    window::follow_command(home.bubble.window());
    home.connect();
    home.connect_bubble();
    home.connect_board();
    home.connect_over();
    home.connect_talk();
    home.connect_past();
    home.connect_apart();
    home.connect_settings();
    home.connect_permissions();
    home.connect_updates();
    home.connect_helping();
    home.connect_agents();
    home.connect_schedule();
    home.connect_spending();
    home.connect_listening();
    home.refresh_settings();
    home.show_faces();
    home.keep_still();
    drawing::never_wait(home.app.window());
    drawing::never_wait(home.bubble.window());
    // Before the window, which is to have the keyboard.
    home.bubble.show()?;
    home.make_bubble();
    home.connect_connecting();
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
    if !home.settings.borrow().agreed || are_missing() {
        home.app.set_page(Page::Hello);
        home.refresh_permissions()
    }
    drawing::watch();
    window::when_opened_again(|| {
        on_window(|h| {
            h.open();
            window::answer_opened()
        })
    });
    if shown {
        home.open()
    } else {
        home.keep_still()
    }
    let ended = slint::run_event_loop_until_quit();
    home.quit_plan();
    home.close_board();
    home.end_past();
    // Last of all, so that only one of us is there.
    if let (true, Ok(program)) = (home.updating.again.get(), program) {
        replace::start_again(&program)
    }
    ended
}

impl Home {
    fn connect(&self) {
        let app = &self.app;
        app.on_send(|words| on_window(move |h| h.send(&words)));
        app.on_listen(|| on_window(|h| h.listen()));
        app.on_stop(|| on_window(|h| h.stop()));
        app.on_leave(|| on_window(|h| h.leave()));
        app.on_minimise(|| {
            on_window(|h| {
                h.leave_form(|h| {
                    h.leave_agent_page();
                    h.app.window().set_minimized(true);
                    h.go_on_outside()
                })
            })
        });
        app.on_back(|| on_window(|h| h.back()));
        app.on_drag(|| {
            on_window(|h| {
                h.moved.set(true);
                h.drag(Spot::Window)
            })
        });
        app.on_agree(|| {
            on_window(|h| {
                h.settings.borrow_mut().agreed = true;
                h.save();
                h.begin_allowed();
                h.app.set_page(Page::Home);
                h.app.invoke_take_keyboard()
            })
        });
        app.on_start_over(|| {
            on_window(|h| {
                h.start_over();
                h.app.invoke_take_keyboard()
            })
        });
    }

    pub fn handle(&self, spot: Spot) -> Option<Window> {
        match spot {
            Spot::Window => window::handle(self.app.window()),
            Spot::Bubble => window::handle(self.bubble.window()),
        }
    }
    /// Tells the person if their choices do not last.
    pub fn save(&self) {
        if let Err(e) = self.settings.borrow().save() {
            self.notice(Trouble::new(Kind::Unsaved, e.to_string()))
        }
    }
    pub fn restart(&self) {
        self.updating.again.set(true);
        let _ = slint::quit_event_loop();
    }
    /// Nothing of the conversation that was open is left.
    pub fn begin_anew(&self) {
        self.said.clear();
        self.turn_board(0);
        self.before.open.set(0);
        self.leave_plan_run();
        self.paused.set(false);
        self.asks.take();
        self.answered.take();
        self.run.take();
        self.leave_agent();
        self.forget_trouble();
        self.put_away();
        self.show_state()
    }
    pub fn start_over(&self) {
        self.stop();
        self.begin_anew();
        self.engine.start_over();
        self.show_past()
    }
    fn back(&self) {
        match self.app.get_page() {
            Page::Agent => self.leave_form(|h| h.app.set_page(Page::Agents)),
            Page::Apart | Page::Spending => self.app.set_page(Page::Settings),
            Page::Works => self.app.set_page(self.plans.works_from.take().unwrap_or(Page::Schedule)),
            Page::Schedule => self.app.set_page(self.plans.from.take().unwrap_or(Page::Settings)),
            Page::Agents => self.app.set_page(self.agents_from.take().unwrap_or(Page::Home)),
            Page::Settings => self.app.invoke_leave_settings(),
            _ => self.app.set_page(Page::Home),
        }
    }
    pub fn open_agents(&self) {
        self.agents_from.set(Some(self.app.get_page()).filter(|p| *p == Page::Settings));
        self.app.set_page(Page::Agents)
    }
    /// It is not kept open behind the person's back: what was written there is saved or given up by now.
    fn leave_agent_page(&self) {
        if self.app.get_page() == Page::Agent {
            self.app.set_page(Page::Agents)
        }
    }
    /// The person may have asked their computer to keep still. Without a graphics card everything that moves costs a lot.
    fn keep_still(&self) {
        let calm = window::calm() || drawing::is_plain();
        self.app.global::<Still>().set_on(calm);
        self.bubble.global::<Still>().set_on(calm)
    }
    pub fn window_open(&self) -> bool {
        let w = self.app.window();
        w.is_visible() && !w.is_minimized() && !self.flying.get()
    }

    pub fn open(&self) {
        self.stay();
        self.put_away();
        self.keep_still();
        self.app.window().set_minimized(false);
        let _ = self.app.show();
        self.fit(!self.seen.replace(true));
        self.come_forward()
    }
    /// In front, with the keyboard where one writes. The system makes our window only once we run, so the first time
    /// it is not there yet.
    fn come_forward(&self) {
        let Some(w) = self.handle(Spot::Window) else {
            return Timer::single_shot(SOON, || {
                on_window(|h| {
                    if h.app.window().is_visible() {
                        h.come_forward()
                    }
                })
            });
        };
        if OURS[0].swap(w, SeqCst) != w {
            window::stay_clear(w);
            window::show_icon(w)
        }
        window::bring_forward(w);
        if self.app.get_page() != Page::Home {
            return;
        }
        self.app.invoke_take_keyboard();
        // What they began to write on the bar goes on here.
        let begun = self.bubble.get_words();
        if !begun.is_empty() {
            self.bubble.set_words("".into());
            self.app.set_words(format!("{}{begun}", self.app.get_words()).into());
            self.app.invoke_go_on()
        }
    }
    /// Whole on the screen, however small that is. `anew`: it has no place yet.
    fn fit(&self, anew: bool) {
        let w = self.app.window();
        let room = window::room(w, anew);
        let (wide, tall) = (room.0.min(SIZE.0).max(LEAST.0), room.1.min(SIZE.1).max(LEAST.1));
        self.app.set_wide(wide);
        self.app.set_tall(tall);
        window::stand(w, wide, tall, anew, !self.moved.get());
        self.scale.set(w.scale_factor())
    }
    fn toggle(&self) {
        if self.window_open() {
            self.leave()
        } else {
            self.open()
        }
    }
    /// Closing the window ends nothing: what goes on goes on in the bubble.
    fn leave(&self) {
        self.leave_form(|h| {
            h.leave_agent_page();
            let _ = h.app.hide();
            h.go_on_outside()
        })
    }
    fn go_on_outside(&self) {
        if self.busy() || self.paused.get() || self.is_listening() {
            self.show_bubble()
        }
    }
    pub fn busy(&self) -> bool {
        self.began.borrow().is_some()
    }
    /// There is something the person can go on with.
    pub fn has_job(&self) -> bool {
        self.busy() || self.paused.get() || self.asks.borrow().is_some() || !self.answered.borrow().is_empty()
    }
    /// What the window shows of the job. While it clears away it stays as it was.
    pub fn show_state(&self) {
        if self.flying.get() {
            return;
        }
        let (app, step, run) = (&self.app, self.step.borrow(), self.run.borrow());
        app.set_busy(self.busy());
        app.set_stopped(self.paused.get());
        app.set_run_who(run.name.as_str().into());
        app.set_run_look(run.look as i32);
        if app.get_step() != step.as_str() {
            app.set_step_time(if thinks(&step) { 0 } else { time(&step).as_millis() as i64 });
            app.set_step(step.as_str().into())
        }
    }
    /// What it is at now. Thinking is no news: it only stands there.
    pub fn set_step(&self, step: &str) {
        *self.step.borrow_mut() = step.into();
        self.show_state();
        self.refresh_bubble();
        if !self.pod.there.get() || self.bubble.get_box() {
            return;
        }
        if thinks(step) {
            self.tell_still(step)
        } else if !step.is_empty() {
            self.tell_step(step)
        }
    }

    pub fn send(&self, words: &str) {
        self.ask(words, if self.paused.get() { INSTEAD } else { "" })
    }
    /// `about` is for the AI alone.
    pub fn ask(&self, words: &str, about: &str) {
        let words = words.trim();
        if words.is_empty() {
            return;
        }
        let job = self.take_call(words);
        self.bubble.set_words("".into());
        let Some(job) = job else { return self.app.set_words("".into()) };
        if !self.busy() {
            let (name, look) = self.chosen_agent();
            *self.run.borrow_mut() = Run { name, look }
        }
        // Someone who wants everything to keep still sees the bubble at once.
        let leaves = self.window_open() && self.app.get_page() == Page::Home && !self.busy() && !self.is_unconnected();
        if leaves && !self.app.global::<Still>().get_on() {
            self.send_off()
        } else {
            self.app.set_words("".into())
        }
        self.said.push(Message { mine: true, text: voice::plain(words).into(), ..Default::default() });
        self.keep_past();
        self.begin(&job, about)
    }
    pub fn begin(&self, words: &str, about: &str) {
        self.paused.set(false);
        self.asks.take();
        self.answered.take();
        if self.busy() {
            self.engine.add(words.into())
        } else {
            self.asked.set(self.asked.get() + 1);
            self.engine.left();
            self.forget_trouble();
            let about = format!("{about}{}", self.about_board());
            self.engine.ask(self.asked.get(), words.into(), &about, self.agent_begins());
            *self.began.borrow_mut() = Some((self.asked.get(), Instant::now()));
            *self.asking.borrow_mut() = words.into();
            self.wipe_marks();
            self.taken.set(false);
            self.aside.set(false);
            self.how_far.take();
            self.aim.take();
            self.set_step(THINKING)
        }
        // Without an AI they will have to do something here. Simple things still work, and then it goes.
        if !self.is_unconnected() {
            self.step_aside()
        }
    }
    /// Out of the way: the person watches the work itself.
    fn step_aside(&self) {
        self.aside.set(true);
        if !self.flying.get() {
            let _ = self.app.hide();
        }
        self.bubble.set_box(false);
        self.show_bubble();
        if let Some(w) = self.handle(Spot::Bubble) {
            window::take_over(w)
        }
    }
    /// It comes to rest where it is, and can go on from there.
    pub fn stop(&self) {
        if self.began.borrow_mut().take().is_none() {
            return;
        }
        person::stop();
        self.engine.forget();
        self.engine.left();
        self.forget_early();
        // The step it was on is where the next time begins.
        self.agent_ended(&self.asking.borrow(), &format!("(stopped before the end) {}", self.aim.borrow()));
        self.plan_ended(How::Stopped, "");
        self.wipe_marks();
        self.paused.set(true);
        self.set_step("");
        if self.window_open() {
            return;
        }
        self.bubble.set_box(false);
        self.show_bubble()
    }
    pub fn go_on(&self) {
        if self.paused.get() {
            let job = self.asking.borrow().clone();
            self.begin(&job, GO_ON)
        }
    }
    /// They do not want it to go on.
    pub fn leave_job(&self) {
        if self.paused.replace(false) {
            self.answer_with(STOPPED, String::new());
            self.show_state();
            self.dismiss()
        }
    }
    /// The same question again, for an AI that was found meanwhile. Not if they stopped it.
    pub fn ask_now(&self) {
        let Some((_, began)) = *self.began.borrow() else { return };
        self.asked.set(self.asked.get() + 1);
        *self.began.borrow_mut() = Some((self.asked.get(), began));
        self.taken.set(true);
        self.set_step(THINKING);
        self.engine.ask(self.asked.get(), self.asking.borrow().clone(), "", self.agent_role())
    }
    fn hear(&self, news: News) {
        // Word of a question that was stopped may still come while the next one runs.
        let now = self.began.borrow().map(|b| b.0);
        match news {
            News::Begun(of) if now == Some(of) => self.taken.set(true),
            News::Plan(of, done, all, aim) if now == Some(of) => {
                self.how_far.set((done, all));
                if !aim.is_empty() {
                    self.set_step(&aim);
                    self.plan_reached(&aim)
                }
                *self.aim.borrow_mut() = aim
            }
            News::Step(of, words) if now == Some(of) => {
                if !self.aside.get() {
                    self.step_aside()
                }
                // While it teaches, only what it says to them is told.
                if self.aim.borrow().is_empty() && !crate::desk::with(|d| d.open) {
                    self.set_step(&words)
                }
            }
            News::Learned(of, line, notes) if now == Some(of) => {
                self.set_step("I'll remember that");
                self.agent_learned(line, notes)
            }
            News::Scheduled(when, job) => {
                self.set_step("It is set");
                self.set_plan(when, &job)
            }
            News::Unscheduled(id) => {
                self.set_step("It is cancelled");
                self.unset_plan(id)
            }
            News::Again(at) => self.look_again(at),
            News::Board(beside) => self.open_board(beside),
            News::Show(shown) if now.is_some() => self.show_mark(shown),
            // Said twice, it would only blink.
            News::Aside(of, words) if now == Some(of) && *self.step.borrow() != words => self.set_step(&words),
            News::Ended(of, Outcome::Failed(t), _) if now == Some(of) && self.is_early(&t) => {
                self.set_step("Looking for your AI");
                if !self.is_looking() {
                    self.forget_early();
                    self.ask_now()
                }
            }
            News::Ended(of, outcome, report) if now == Some(of) => self.ended(outcome, report),
            _ => {}
        }
    }
    pub fn ended(&self, outcome: Outcome, report: Report) {
        // They took the mouse and kept it, which is the same as pressing stop.
        if matches!(outcome, Outcome::Stopped) {
            return self.stop();
        }
        // Stop was pressed: the person has already seen the end.
        let Some((_, began)) = self.began.borrow_mut().take() else { return };
        let late = self.engine.left();
        self.finished(outcome, report, began.elapsed());
        // Said while it ended. It is not lost: it is the next thing to do.
        if !late.is_empty() {
            self.begin(&late.join("\n"), "")
        }
    }
    fn finished(&self, outcome: Outcome, report: Report, time: Duration) {
        if report.turns > 0 && !matches!(outcome, Outcome::Failed(_)) {
            self.learned(Health::Fine)
        }
        self.set_step("");
        self.marks_end();
        let said = match &outcome {
            Outcome::Done(x) => x.clone(),
            Outcome::Asks(q) => q.text.clone(),
            Outcome::Stopped | Outcome::Failed(_) => format!("(stopped before the end) {}", self.aim.borrow()),
        };
        let kept = self.agent_ended(&self.asking.borrow(), &said);
        match &outcome {
            Outcome::Done(x) => self.plan_ended(How::Done, x),
            Outcome::Asks(q) => self.plan_ended(How::Asks, &q.text),
            Outcome::Failed(t) => self.plan_ended(How::Failed, &t.sentence()),
            Outcome::Stopped => self.plan_ended(How::Stopped, ""),
        }
        let (text, asks) = match outcome {
            Outcome::Done(x) => (tidy(&x), None),
            Outcome::Asks(q) => (q.text.clone(), Some(q)),
            Outcome::Stopped => return,
            Outcome::Failed(t) => return self.failed(t),
        };
        if text.trim().is_empty() {
            // Words that were not meant for us.
            return match () {
                _ if self.window_open() => {}
                _ if self.is_listening() => self.show_bubble(),
                _ => self.put_away(),
            };
        }
        let took = if asks.is_some() { String::new() } else { took(time) };
        let note =
            [took, kept, self.plans_changed()].into_iter().filter(|s| !s.is_empty()).collect::<Vec<_>>().join(" · ");
        *self.asks.borrow_mut() = asks;
        self.answer_with(&text, note);
        self.tuck_away(text.chars().count());
        self.show_state();
        if self.window_open() {
            self.refresh_bubble()
        } else {
            self.tell_end(&plain(&text))
        }
    }
    /// It joins the conversation, and its words come up softly where it is read first.
    fn answer_with(&self, text: &str, note: String) {
        let run = self.run.borrow();
        let answers = self.asks.borrow().as_ref().map(|q| super::agents::strings(&q.answers)).unwrap_or_default();
        self.said.push(Message {
            text: text.into(),
            parts: parts_of(text),
            fresh: true,
            note: note.into(),
            fixes: answers,
            who: run.name.as_str().into(),
            look: run.look as i32,
            ..Default::default()
        });
        drop(run);
        *self.answered.borrow_mut() = text.trim().into();
        self.keep_past()
    }

    fn failed(&self, t: Trouble) {
        if matches!(t.kind, Kind::Missing | Kind::Broken | Kind::SignedOut | Kind::Unset | Kind::LocalOff) {
            self.learned(Health::Wrong(t.clone()))
        }
        // They never chose this one, so it is not what they miss.
        let t = if t.kind == Kind::Missing && !self.settings.borrow().picked {
            Trouble::new(Kind::Unset, t.detail)
        } else {
            t
        };
        let (text, helps) = (t.sentence(), !t.fixes().is_empty());
        self.show_trouble(t, self.asking.borrow().clone());
        if !helps {
            self.tuck_away(text.chars().count());
            *self.answered.borrow_mut() = text.clone();
            self.show_state();
            return if self.window_open() { self.refresh_bubble() } else { self.tell_end(&text) };
        }
        // The buttons that help are in the window.
        self.show_state();
        if self.app.get_page() != Page::Hello {
            self.app.set_page(Page::Home)
        }
        self.open()
    }

    /// What sways at rest does so only as long as somebody can see it.
    fn keep_beating(&self) {
        if self.beat.running() || self.app.global::<Still>().get_on() {
            return;
        }
        self.beat.start(TimerMode::Repeated, BEAT, || {
            on_window(|h| {
                let (open, there) = (h.app.window().is_visible() && !h.app.window().is_minimized(), h.pod.there.get());
                if open {
                    h.app.global::<Beat>().invoke_strike()
                }
                if there {
                    h.bubble.global::<Beat>().invoke_strike()
                }
                if !open && !there {
                    h.beat.stop()
                }
            })
        })
    }

    fn tick(&self) {
        let began = self.began.borrow().map(|b| b.1.elapsed());
        if let Some(time) = began {
            if time > LONG && *self.step.borrow() == THINKING {
                self.set_step("Still thinking")
            }
            if time > STUCK && !self.taken.get() {
                // The one before is still being ended. This one must not begin later, when nobody expects it.
                self.engine.forget();
                self.ended(Outcome::Failed(Trouble::new(Kind::Stuck, "")), Report::default())
            }
        }
        self.make_bubble();
        self.keep_beating();
        // They took the window up again from the taskbar.
        if self.pod.there.get() && self.window_open() && !self.has_turn() {
            self.put_away()
        }
        let w = self.app.window();
        if w.is_visible() && w.scale_factor() != self.scale.get() && self.pod.dragged.get().is_none() {
            self.fit(false)
        }
        self.watch_clock();
        self.watch_marks();
        self.look_from_time_to_time();
        self.refresh_permissions();
        self.follow_drag()
    }
}

fn thinks(step: &str) -> bool {
    step.ends_with("hinking")
}
