//! Agents that begin by themselves: a look at the clock, a word to the person, and then the work.
use super::home::{on_window, Home, Run as Who};
use super::over::Act;
use super::{Hand, Line, Message, Page, PlanRow, Rights, Telling};
use crate::brain::{Kind, Trouble};
use crate::feed::cut;
use crate::hand::person;
use crate::history::title;
use crate::machine::alarm;
use crate::schedule::{self, Due, How, May, Plan, Schedule, Wall, When, GUARD};
use slint::{ModelRc, VecModel};
use starfall_answer::plain;
use std::cell::{Cell, OnceCell, RefCell};
use std::time::{Duration, Instant};

const LOOK: Duration = Duration::from_secs(1);
/// Time to say no, before it begins.
const SAID: Duration = Duration::from_secs(10);
/// Nobody is there to say yes.
const ASKED: Duration = Duration::from_secs(300);
/// Someone at the computer still means to go on with what they stopped.
const STAYS: u64 = 10 * 60 * 1000;
/// In minutes.
const LATER: i64 = 30;
pub const NOT_NOW: &str = "You said not now";
/// More of a name does not fit beside the answers.
const NAME: usize = 14;
/// What is kept of an answer, and what a row shows of it.
const LETTERS: usize = 300;
const SHOWN: usize = 140;
/// While one works, the system is asked again and again to look after it a little later.
const AFTER_IT: Duration = Duration::from_secs(GUARD as u64 * 60 / 2);

/// One that is about to begin. The person sees it and can say no.
struct Turn {
    due: Due,
    asks: bool,
    who: Who,
    /// Since the answers are there to press.
    since: Option<Instant>,
}

#[derive(Default)]
pub struct Plans {
    /// Opened only once there is something in it.
    kept: OnceCell<RefCell<Schedule>>,
    looked: Cell<Option<Instant>>,
    turn: RefCell<Option<Turn>>,
    /// The one that works now, or 0.
    running: Cell<u64>,
    /// Nobody has said anything to it since it began.
    alone: Cell<bool>,
    /// It goes on after everything went off, so it may have done some of it already.
    cut: Cell<bool>,
    guarded: Cell<Option<Instant>>,
    /// Those whose time has come while something else is being done.
    waiting: RefCell<Vec<u64>>,
    /// What was set or cancelled in this job, for the person to read.
    changed: RefCell<Vec<String>>,
    /// Whose works are open.
    shown: Cell<u64>,
    /// Where one came from.
    pub from: Cell<Option<Page>>,
    pub works_from: Cell<Option<Page>>,
}

/// How the last run went, if that is worth a word. True if it needs the person.
fn went(p: &Plan, now: Wall) -> Option<(String, bool)> {
    let last = p.runs.last()?;
    let at = last.slot.near(now);
    let with = |how: String| if last.said.is_empty() { how } else { format!("{how}: {}", cut(&last.said, SHOWN)) };
    Some(match last.how {
        _ if p.only_fails() && !p.on => ("Rests, it failed 3 times".into(), true),
        How::Asks => (with(format!("Needs your answer, {at}")), true),
        How::Failed => (with(format!("Failed {at}")), true),
        How::Missed => (format!("Missed {at}"), false),
        How::Cut if p.again.is_some() => ("Goes on in a moment".into(), false),
        How::Cut => (format!("Did not finish {at}, the computer went off"), !matches!(p.when, When::Every { .. })),
        How::Begun => ("Working now".into(), false),
        _ => return None,
    })
}
/// What needs the person stands alone: beside the times it would be too long.
fn note(p: &Plan, now: Wall, waits: bool) -> (String, bool) {
    if waits {
        return ("Starts when the work before it is finished".into(), false);
    }
    let when = schedule::words(&p.when);
    let next = p.next(now).filter(|n| p.on && p.when != When::Once(*n));
    let more = match (went(p, now), next) {
        (Some((went, true)), _) => return (went, true),
        (Some((went, _)), _) if p.runs.last().is_some_and(|r| r.how == How::Begun) => went,
        (_, Some(next)) => format!("next {}", next.near(now)),
        (Some((went, _)), _) => went,
        _ => return (when, false),
    };
    (format!("{when} · {more}"), false)
}
/// One line for all that somebody does: what needs the person, or else when they work next.
fn sum(plans: &[&Plan], now: Wall) -> (String, bool) {
    let state = |how: How| plans.iter().any(|p| p.runs.last().is_some_and(|r| r.how == how));
    if state(How::Begun) {
        return ("Working now".into(), false);
    }
    let bad = plans.iter().filter_map(|p| went(p, now)).find(|w| w.1);
    if let Some((words, _)) = bad {
        return (words.split(": ").next().unwrap_or_default().into(), true);
    }
    match plans.iter().filter_map(|p| p.next(now)).min() {
        Some(next) => (format!("Next {}", next.near(now)), false),
        None if plans.iter().any(|p| p.on) => ("Nothing ahead".into(), false),
        None => ("Switched off".into(), false),
    }
}

impl Home {
    pub fn plans(&self) -> &RefCell<Schedule> {
        self.plans.kept.get_or_init(|| RefCell::new(Schedule::load()))
    }
    pub fn save_plans(&self) -> bool {
        self.plans().borrow_mut().book.forget_what_is_over();
        let saved = self.plans().borrow().save();
        self.plans.guarded.set(Some(Instant::now()));
        self.show_plans();
        if let Err(e) = &saved {
            self.notice(Trouble::new(Kind::Unsaved, e.to_string()))
        }
        saved.is_ok()
    }
    pub fn connect_schedule(&self) {
        let app = &self.app;
        app.on_open_schedule(|| on_window(|h| h.open_schedule()));
        app.on_flip_plan(|id| {
            on_window(move |h| {
                let now = schedule::now();
                if let Some(p) = h.plans().borrow_mut().book.get_mut(id as u64) {
                    p.on = !p.on;
                    // What passed while it rested is not made up for.
                    p.until = p.until.max(now);
                    p.again = None;
                }
                h.save_plans();
            })
        });
        app.on_open_works(|id| on_window(move |h| h.open_works(id as u64)));
        app.on_tell_hand(|| on_window(|h| h.tell_hand()));
        app.on_forget_plan(|id| {
            on_window(move |h| {
                let job = h.plans().borrow().book.get(id as u64).map(|p| title(&p.job));
                let Some(job) = job else { return };
                let gone: Act = Box::new(move |h| {
                    h.forget_plan(id as u64);
                });
                h.question("Delete this schedule?", &job, [("Keep it", Box::new(|_| {})), ("Delete", gone)])
            })
        });
        app.on_allow_works(|r: Rights| {
            on_window(move |h| {
                let (whose, may) = (h.plans.shown.get(), May { send: r.send, delete: r.erase });
                for p in h.plans().borrow_mut().book.all.iter_mut().filter(|p| p.agent == whose) {
                    (p.asks, p.may) = (r.asks, may)
                }
                h.save_plans();
            })
        });
        // Another copy of starfall may have been put in the place of the one the alarm knows. And whatever was at work
        // when everything went off goes on.
        if Schedule::is_there() {
            self.plans().borrow_mut().book.recover(schedule::now());
            self.save_plans();
        }
    }
    pub fn open_schedule(&self) {
        let from = self.app.get_page();
        self.leave_form(move |h| {
            h.plans.from.set(Some(from));
            h.show_plans();
            h.app.set_page(Page::Schedule)
        })
    }
    /// All that one of them does by itself.
    fn open_works(&self, agent: u64) {
        let from = self.app.get_page();
        self.leave_form(move |h| {
            h.plans.works_from.set(Some(if from == Page::Agent { Page::Agents } else { Page::Schedule }));
            h.plans.shown.set(agent);
            h.show_plans();
            h.app.set_page(Page::Works)
        })
    }
    /// Times are set and changed in the conversation.
    fn tell_hand(&self) {
        let whose = self.app.get_page() == Page::Works;
        if whose && !self.busy() {
            self.start_over();
            self.choose_agent(self.plans.shown.get())
        }
        self.app.set_page(Page::Home);
        self.app.invoke_take_keyboard()
    }
    /// None if there is no such one any more. Otherwise when it was for.
    fn forget_plan(&self, id: u64) -> Option<String> {
        let mut plans = self.plans().borrow_mut();
        let when = plans.book.get(id).map(|p| schedule::words(&p.when));
        plans.book.all.retain(|p| p.id != id);
        drop(plans);
        self.save_plans();
        if self.app.get_page() == Page::Works && self.app.get_hand().works == 0 {
            self.app.set_page(self.plans.works_from.take().unwrap_or(Page::Schedule))
        }
        when
    }
    pub fn face_of(&self, agent: u64) -> Who {
        let found = if agent == 0 { None } else { self.agents().borrow().get(agent).cloned() };
        found.map_or(Who { name: "starfall".into(), look: 0 }, |a| Who { name: a.name, look: a.look })
    }
    pub fn show_plans(&self) {
        let (now, plans) = (schedule::now(), self.plans().borrow());
        let all = &plans.book.all;
        schedule::list(&plans.book, now, |agent| self.face_of(agent).name);
        // Whoever works next stands first.
        let mut whose: Vec<u64> = all.iter().map(|p| p.agent).collect();
        whose.sort();
        whose.dedup();
        let of = |agent: u64| all.iter().filter(|p| p.agent == agent).collect::<Vec<_>>();
        whose.sort_by_key(|a| of(*a).iter().filter_map(|p| p.next(now)).min().map_or(i64::MAX, |n| n.0));
        let hand = |agent: u64| {
            let (who, works) = (self.face_of(agent), of(agent));
            let (note, wrong) = sum(&works, now);
            let (on, works) = (works.iter().any(|p| p.on), works.len() as i32);
            Hand { id: agent as i32, name: who.name.into(), look: who.look as i32, note: note.into(), wrong, works, on }
        };
        let waiting = self.plans.waiting.borrow();
        let row = |p: &&Plan| {
            let (note, wrong) = note(p, now, waiting.contains(&p.id));
            PlanRow { id: p.id as i32, job: p.job.as_str().into(), note: note.into(), wrong, on: p.on }
        };
        let shown = self.plans.shown.get();
        let works = of(shown);
        // They are the same for all it does. Should they ever differ, the careful one counts.
        let rights = Rights {
            asks: works.iter().any(|p| p.asks),
            send: works.iter().all(|p| p.may.send),
            erase: works.iter().all(|p| p.may.delete),
        };
        let app = &self.app;
        app.set_hands(ModelRc::new(VecModel::from(whose.into_iter().map(hand).collect::<Vec<_>>())));
        app.set_hand(hand(shown));
        app.set_rights(rights);
        app.set_plans(ModelRc::new(VecModel::from(works.iter().map(row).collect::<Vec<_>>())));
        app.set_plans_on(all.iter().filter(|p| p.on).count() as i32)
    }
    pub fn works_of(&self, agent: u64) -> usize {
        if self.plans.kept.get().is_none() && !Schedule::is_there() {
            return 0;
        }
        self.plans().borrow().book.all.iter().filter(|p| p.agent == agent).count()
    }

    /// Nothing of theirs is in the way.
    fn is_free(&self) -> bool {
        let page = self.app.get_page();
        let fills_in = self.window_open()
            && person::active_within(20_000)
            && (page == Page::Agent || !self.app.get_words().is_empty());
        let goes_on = (self.paused.get() || self.asks.borrow().is_some()) && person::active_within(STAYS);
        let in_use = self.busy() || self.is_listening() || self.is_writing() || fills_in || goes_on;
        !in_use && page != Page::Hello
    }
    pub fn watch_clock(&self) {
        let p = &self.plans;
        if p.looked.get().is_some_and(|t| t.elapsed() < LOOK) {
            return;
        }
        p.looked.set(Some(Instant::now()));
        self.app.set_plans_wake(schedule::wakes());
        if p.kept.get().is_none() && !Schedule::is_there() {
            return;
        }
        if p.turn.borrow().is_some() {
            return self.watch_turn();
        }
        let (busy, running) = (self.busy(), p.running.get());
        if busy && running != 0 && p.guarded.get().is_none_or(|t| t.elapsed() > AFTER_IT) {
            self.save_plans();
        }
        let look = self.plans().borrow_mut().book.look(schedule::now(), busy);
        let waiting: Vec<u64> = look.due.iter().map(|d| d.id).filter(|id| busy && *id != running).collect();
        let news = waiting != *p.waiting.borrow();
        *p.waiting.borrow_mut() = waiting;
        if !look.missed.is_empty() {
            self.save_plans();
        } else if news {
            self.show_plans()
        }
        if let Some(due) = look.due.first().filter(|_| self.is_free() && !alarm::is_locked()) {
            self.announce(*due)
        }
    }
    fn watch_turn(&self) {
        if !self.is_free() || alarm::is_locked() {
            // It is still due, and is said again when there is time.
            return self.end_turn();
        }
        let state = self.plans.turn.borrow().as_ref().map(|t| (t.asks, t.since));
        match state {
            Some((_, None)) if !self.is_telling() => self.offer_turn(),
            Some((true, Some(since))) if since.elapsed() > ASKED => self.skip_turn("Nobody answered"),
            Some((false, Some(since))) if since.elapsed() > SAID => self.begin_turn(),
            _ => {}
        }
    }
    /// Who is about to begin, for the bubble.
    pub fn turn_of(&self) -> Option<(String, i32)> {
        let turn = self.plans.turn.borrow();
        turn.as_ref().map(|t| (t.who.name.clone(), if t.due_to_agent(self) { t.who.look as i32 } else { -1 }))
    }
    pub fn has_turn(&self) -> bool {
        self.plans.turn.borrow().is_some()
    }

    /// First it says who and what, then come the answers.
    fn announce(&self, due: Due) {
        let Some(plan) = self.plans().borrow().book.get(due.id).cloned() else { return };
        let who = self.face_of(plan.agent);
        let goes_on = plan.runs.last().is_some_and(|r| r.how == How::Cut);
        let what = if goes_on { "goes on where it stopped" } else { "is about to start" };
        let words = format!("{} {what}. {}", who.name, title(&plan.job));
        *self.plans.turn.borrow_mut() = Some(Turn { due, asks: plan.asks, who, since: None });
        self.bubble.set_box(false);
        self.refresh_bubble();
        self.appear();
        self.tell_step(&words)
    }
    pub fn offer_turn(&self) {
        let mut turn = self.plans.turn.borrow_mut();
        let Some(t) = turn.as_mut() else { return };
        t.since.get_or_insert_with(Instant::now);
        let name = cut(&t.who.name, NAME);
        let (text, answers) = if t.asks {
            (format!("Shall {name} start?"), ["Not now", "Start"])
        } else {
            (format!("{name} starts in a moment"), ["Later", "Start now"])
        };
        drop(turn);
        let answers = super::agents::strings(&answers.map(String::from));
        self.tell(Line { kind: Telling::Asks, text: text.into(), answers, leaves: true, ..Line::default() })
    }
    pub fn answer_turn(&self, i: usize) {
        let asks = self.plans.turn.borrow().as_ref().is_some_and(|t| t.asks);
        match (i, asks) {
            (0, true) => self.skip_turn(NOT_NOW),
            (0, false) => {
                if let Some(t) = self.plans.turn.take() {
                    let to = Wall(schedule::now().0 + LATER);
                    self.plans().borrow_mut().book.later(t.due, to);
                    self.save_plans();
                }
                self.end_turn()
            }
            _ => self.begin_turn(),
        }
    }
    pub fn skip_turn(&self, why: &str) {
        if let Some(t) = self.plans.turn.take() {
            let mut plans = self.plans().borrow_mut();
            plans.book.skip(t.due);
            if let Some(p) = plans.book.get_mut(t.due.id) {
                p.ended(How::Skipped, why);
            }
            drop(plans);
            self.save_plans();
        }
        self.end_turn()
    }
    /// The bubble goes back to what it was.
    fn end_turn(&self) {
        self.plans.turn.take();
        if self.busy() || self.paused.get() || self.is_listening() || self.asks.borrow().is_some() {
            self.show_bubble()
        } else if !self.is_writing() {
            self.put_away()
        }
    }
    fn begin_turn(&self) {
        let Some(t) = self.plans.turn.take() else { return };
        if !self.plans().borrow_mut().book.take(t.due) {
            return self.end_turn();
        }
        self.run_plan(t.due.id)
    }
    /// It is written down before it begins. If that fails it does not work: it could do the same thing twice.
    pub fn run_plan(&self, id: u64) {
        let Some(plan) = self.plans().borrow().book.get(id).cloned() else { return };
        self.start_over();
        let about = plan.after_cut().map(after_cut).unwrap_or_default();
        self.plans.running.set(id);
        self.plans.alone.set(true);
        self.plans.cut.set(!about.is_empty());
        if !self.save_plans() {
            return self.plan_ended(How::Failed, "It could not be written down.");
        }
        alarm::stay_awake(true);
        self.choose_agent(plan.agent);
        *self.run.borrow_mut() = if plan.agent == 0 { Who::default() } else { self.face_of(plan.agent) };
        self.said.push(Message { mine: true, text: plan.job.as_str().into(), ..Default::default() });
        self.keep_past();
        self.begin(&plan.job, &about)
    }
    /// What it may do without a yes, if it works by itself now.
    pub fn plan_may(&self) -> Option<May> {
        if !self.plans.alone.get() {
            return None;
        }
        // What it sent before everything went off may have arrived: nothing goes out twice unseen.
        if self.plans.cut.get() {
            return Some(May::default());
        }
        self.plans().borrow().book.get(self.plans.running.get()).map(|p| p.may)
    }
    /// It was cut off, and it may set another look for itself.
    pub fn plan_state(&self) -> (bool, bool) {
        let looks = self.plans().borrow().book.get(self.plans.running.get()).is_some_and(|p| p.may_look_again());
        (self.plans.cut.get(), looks)
    }
    /// The step it is on is written down, so that it can go on from there if everything goes off.
    pub fn plan_reached(&self, step: &str) {
        let id = self.plans.running.get();
        if id == 0 {
            return;
        }
        let mut plans = self.plans().borrow_mut();
        if plans.book.reached(id, step) {
            // The next step is written again, so this once does not matter.
            let _ = plans.write_down();
        }
    }
    /// If it asked something, the answer still belongs to it.
    pub fn plan_ended(&self, how: How, said: &str) {
        let id = self.plans.running.get();
        if id == 0 {
            return;
        }
        // Whoever answers is there, and can be asked like always.
        self.plans.alone.set(false);
        if how != How::Asks {
            self.plans.running.set(0)
        }
        alarm::stay_awake(false);
        if let Some(p) = self.plans().borrow_mut().book.get_mut(id) {
            p.ended(how, &cut(&plain(said), LETTERS));
        }
        self.save_plans();
    }
    /// Another conversation begins.
    pub fn leave_plan_run(&self) {
        self.plans.running.set(0);
        self.plans.alone.set(false);
        self.plans.cut.set(false);
        self.plans.changed.take();
    }
    /// starfall is being closed in the middle of it, by somebody who is there.
    pub fn quit_plan(&self) {
        if self.busy() {
            self.plan_ended(How::Stopped, "")
        }
    }
    /// What was set or cancelled, for the line under the answer.
    pub fn plans_changed(&self) -> String {
        self.plans.changed.take().join(" · ")
    }
    fn plan_changed(&self, how: String) {
        self.plans.changed.borrow_mut().push(how)
    }
    /// The person agreed to it in a conversation.
    pub fn set_plan(&self, when: When, job: &str) {
        let words = schedule::words(&when);
        let mut plan = Plan::new(self.working_agent(), job, when, schedule::now());
        let mut plans = self.plans().borrow_mut();
        // What it may do alone holds for all it does.
        if let Some(p) = plans.book.all.iter().find(|p| p.agent == plan.agent) {
            (plan.asks, plan.may) = (p.asks, p.may)
        }
        plans.book.add(plan);
        drop(plans);
        if self.save_plans() {
            self.plan_changed(format!("Set: {words}"))
        }
    }
    pub fn unset_plan(&self, id: u64) {
        if let Some(when) = self.forget_plan(id) {
            self.plan_changed(format!("Cancelled: {when}"))
        }
    }
    /// The one at work wants to look at the same thing once more.
    pub fn look_again(&self, at: Wall) {
        let may = self.plans().borrow_mut().book.look_again(self.plans.running.get(), at);
        if may && self.save_plans() {
            self.plan_changed(format!("Looks again {}", at.near(schedule::now())))
        }
    }
    pub fn forget_plans_of(&self, agent: u64) {
        if self.plans.kept.get().is_some() || Schedule::is_there() {
            self.plans().borrow_mut().book.forget_agent(agent);
            self.save_plans();
        }
    }
}

/// What the AI is told when it takes up a job that was cut off.
fn after_cut(step: &str) -> String {
    let at = if step.is_empty() { String::new() } else { format!(" You were at: {step}.") };
    format!("\nTHE COMPUTER WENT OFF in the middle of this very job.{at} Look first at what is there already, and go on from there: do nothing twice, above all nothing that is sent or paid.\n")
}

impl Turn {
    fn due_to_agent(&self, h: &Home) -> bool {
        h.plans().borrow().book.get(self.due.id).is_some_and(|p| p.agent != 0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::schedule::{Book, Days};

    #[test]
    fn a_row_says_what_matters_most() {
        let day = 24 * 60;
        let mut book = Book::default();
        let id = book.add(Plan::new(0, "Read the orders", When::At(Days::ALL, vec![570]), Wall(day)));
        let now = Wall(day + 600);
        let of = |b: &Book| note(b.get(id).unwrap(), now, false);
        assert_eq!(of(&book), ("Every day at 09:30 · next tomorrow 09:30".into(), false));
        assert!(book.take(Due { id, slot: Wall(day + 570) }));
        book.get_mut(id).unwrap().ended(How::Asks, "Which sheet?");
        assert_eq!(of(&book), ("Needs your answer, today 09:30: Which sheet?".into(), true));
        assert_eq!(sum(&[book.get(id).unwrap()], now), ("Needs your answer, today 09:30".into(), true));
        book.get_mut(id).unwrap().on = false;
        book.get_mut(id).unwrap().ended(How::Done, "");
        assert_eq!(of(&book), ("Every day at 09:30".into(), false));
        assert_eq!(sum(&[book.get(id).unwrap()], now).0, "Switched off");
    }
    #[test]
    fn a_job_that_was_cut_off_says_that_it_goes_on() {
        let day = 24 * 60;
        let mut book = Book::default();
        let id = book.add(Plan::new(0, "Read the orders", When::At(Days::ALL, vec![570]), Wall(day)));
        assert!(book.take(Due { id, slot: Wall(day + 570) }) && book.reached(id, "Filling in the sheet"));
        let now = Wall(day + 580);
        assert_eq!(sum(&[book.get(id).unwrap()], now).0, "Working now");
        assert!(book.recover(now));
        let (words, wrong) = note(book.get(id).unwrap(), now, false);
        assert!(words.ends_with("next today 09:40") && !wrong, "{words}");
        assert!(book.take(Due { id, slot: now }));
        let told = after_cut(book.get(id).unwrap().after_cut().unwrap());
        assert!(told.contains("You were at: Filling in the sheet."));
    }
}
