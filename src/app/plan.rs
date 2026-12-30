//! The page of one plan: who does what, when, and what it may do alone. What is written there is a draft until it is
//! saved.
use super::home::{on_window, Home};
use super::over::Act;
use super::{AgentRow, Chosen, Page, PlanForm, RunRow};
use crate::schedule::{self, clock, time_of_day, Days, How, May, Plan, Run, Wall, When};
use slint::{ModelRc, SharedString, VecModel};
use std::cell::{Cell, RefCell};

/// In the order a week has here. The numbers count from Sunday.
const WEEK: [(usize, &str); 7] = [(1, "Mon"), (2, "Tue"), (3, "Wed"), (4, "Thu"), (5, "Fri"), (6, "Sat"), (0, "Sun")];
const EACH: [(i64, &str); 6] =
    [(5, "5 min"), (15, "15 min"), (30, "30 min"), (60, "1 hour"), (120, "2 hours"), (240, "4 hours")];
/// So many days ahead there are to choose from. Whoever means a later one tells starfall.
const AHEAD: i64 = 7;
/// So many of its last runs are shown.
const RUNS: usize = 5;
const DAY: i64 = 24 * 60;

/// The three ways of saying when, each as it was left.
#[derive(Clone, PartialEq)]
struct Times {
    kind: i32,
    day: i64,
    days: Days,
    at: Vec<i64>,
    each: i64,
}
#[derive(Default)]
pub struct PlanDraft {
    was: RefCell<Option<Plan>>,
    agent: Cell<u64>,
    times: RefCell<Option<Times>>,
    asks: Cell<bool>,
    may: Cell<May>,
    tried: Cell<bool>,
}

fn model<T: Clone + 'static>(all: Vec<T>) -> ModelRc<T> {
    ModelRc::new(VecModel::from(all))
}

/// The time that is written, or what is wrong with it.
fn when(t: &Times, once: &str, from: &str, to: &str) -> Result<When, String> {
    let time = |s: &str| time_of_day(s).ok_or("Write a time like 9:30.".to_string());
    if t.kind > 0 && t.days.0 == 0 {
        return Err("Choose a day.".into());
    }
    match t.kind {
        0 => Ok(When::Once(Wall(t.day * DAY + time(once)?))),
        1 if t.at.is_empty() => Err("Add a time, like 9:30.".into()),
        1 => Ok(When::At(t.days, t.at.clone())),
        _ => Ok(When::Every { days: t.days, minutes: t.each, from: time(from)?, to: time(to)? }),
    }
}
fn day_name(day: i64, today: i64) -> String {
    match day - today {
        0 => "Today".into(),
        1 => "Tomorrow".into(),
        _ => Wall(day * DAY).name_of_day()[..3].into(),
    }
}
fn told(r: &Run, now: Wall) -> RunRow {
    let how = match r.how {
        How::Begun => "Did not finish",
        How::Done => "Done",
        How::Asks => "Needs your answer",
        How::Failed => "Failed",
        How::Skipped => "Not started",
        How::Stopped => "You stopped it",
        How::Missed => "The computer was off, locked or busy",
    };
    let said = r.said.lines().next().unwrap_or_default();
    let words = if said.is_empty() { how } else { said };
    let when = schedule::capital(&r.slot.near(now));
    let note = if said.is_empty() { when } else { format!("{when} · {how}") };
    RunRow { words: words.into(), note: note.into(), wrong: matches!(r.how, How::Asks | How::Failed) }
}

impl Home {
    pub fn connect_plan(&self) {
        let app = &self.app;
        app.on_new_plan(|| on_window(|h| h.new_plan()));
        app.on_open_plan(|id| {
            on_window(move |h| {
                let plan = h.plans().borrow().book.get(id as u64).cloned();
                if let Some(plan) = plan {
                    h.open_plan(plan)
                }
            })
        });
        app.on_plan_written(|| on_window(|h| h.refresh_plan()));
        app.on_plan_agent(|id| on_window(move |h| h.change_plan(|d| d.agent.set(id as u64))));
        app.on_plan_kind(|i| on_window(move |h| h.change_times(|t| t.kind = i)));
        app.on_plan_day(|i| {
            on_window(move |h| {
                h.change_times(|t| match t.kind {
                    0 => t.day = schedule::now().day() + i as i64,
                    _ => t.days = Days(t.days.0 ^ (1 << WEEK[i as usize % 7].0)),
                })
            })
        });
        app.on_plan_each(|i| on_window(move |h| h.change_times(|t| t.each = EACH[i as usize % EACH.len()].0)));
        app.on_plan_add_time(|words| {
            on_window(move |h| {
                let all: Vec<i64> = words.split([',', ' ']).filter_map(time_of_day).collect();
                let all = time_of_day(&words).map_or(all, |one| vec![one]);
                if all.is_empty() {
                    return;
                }
                h.app.set_plan_time("".into());
                h.change_times(|t| {
                    t.at.extend(all);
                    t.at.sort();
                    t.at.dedup()
                })
            })
        });
        app.on_plan_remove_time(|i| {
            on_window(move |h| {
                h.change_times(|t| {
                    if (i as usize) < t.at.len() {
                        t.at.remove(i as usize);
                    }
                })
            })
        });
        app.on_plan_asks(|on| on_window(move |h| h.change_plan(|d| d.asks.set(on))));
        app.on_plan_send(|send| on_window(move |h| h.change_plan(|d| d.may.set(May { send, ..d.may.get() }))));
        app.on_plan_delete_may(|delete| {
            on_window(move |h| h.change_plan(|d| d.may.set(May { delete, ..d.may.get() })))
        });
        app.on_plan_save(|| {
            on_window(|h| {
                if h.save_plan() {
                    h.app.set_page(Page::Schedule);
                    h.toast("Saved")
                }
            })
        });
        app.on_plan_cancel(|| on_window(|h| h.leave_form(|h| h.app.set_page(Page::Schedule))));
        app.on_plan_run(|| {
            on_window(|h| {
                h.leave_form(|h| {
                    h.app.set_page(Page::Schedule);
                    let id = h.plans.draft.was.borrow().as_ref().map_or(0, |p| p.id);
                    if h.busy() {
                        return h.toast("Something else is being done right now");
                    }
                    h.plans().borrow_mut().book.begin(id, schedule::now());
                    h.app.set_page(Page::Home);
                    h.run_plan(id)
                })
            })
        });
        app.on_plan_delete(|| {
            on_window(|h| {
                let answers: [(&str, Act); 2] = [
                    ("Keep it", Box::new(|_| {})),
                    (
                        "Delete",
                        Box::new(|h| {
                            let id = h.plans.draft.was.borrow().as_ref().map_or(0, |p| p.id);
                            h.plans().borrow_mut().book.all.retain(|p| p.id != id);
                            h.save_plans();
                            h.app.set_page(Page::Schedule)
                        }),
                    ),
                ];
                h.question("Delete this schedule?", "It will not start by itself any more.", answers)
            })
        })
    }

    fn new_plan(&self) {
        let first = self.agents().borrow().all.first().map_or(0, |a| a.id);
        let when = When::At(Days::WORK, vec![]);
        self.open_plan(Plan::new(first, "", when, schedule::now()))
    }
    fn open_plan(&self, plan: Plan) {
        let (d, app, now) = (&self.plans.draft, &self.app, schedule::now());
        let mut t = Times { kind: 1, day: now.day(), days: Days::WORK, at: vec![], each: 15 };
        let (mut once, mut hours) = (String::new(), ("9:00".to_string(), "17:00".to_string()));
        match &plan.when {
            When::Once(at) => (t.kind, t.day, once) = (0, at.day(), clock(at.minute())),
            When::At(days, at) => (t.days, t.at) = (*days, at.clone()),
            When::Every { days, minutes, from, to } => {
                (t.kind, t.days, t.each, hours) = (2, *days, *minutes, (clock(*from), clock(*to)))
            }
        }
        d.agent.set(plan.agent);
        d.asks.set(plan.asks);
        d.may.set(plan.may);
        d.tried.set(false);
        *d.times.borrow_mut() = Some(t);
        app.set_plan_job(plan.job.as_str().into());
        app.set_plan_once(once.into());
        app.set_plan_time("".into());
        app.set_plan_from(hours.0.into());
        app.set_plan_to(hours.1.into());
        app.set_plan_runs(model(plan.runs.iter().rev().take(RUNS).map(|r| told(r, now)).collect()));
        let mut all: Vec<AgentRow> = self.agents().borrow().all.iter().map(super::agents::row).collect();
        if plan.agent == 0 {
            all.insert(0, AgentRow { name: "starfall".into(), look: -1, ..AgentRow::default() })
        }
        app.set_plan_agents(model(all));
        *d.was.borrow_mut() = Some(plan);
        self.refresh_plan();
        app.set_page(Page::Plan)
    }
    fn change_plan(&self, how: impl FnOnce(&PlanDraft)) {
        how(&self.plans.draft);
        self.refresh_plan()
    }
    fn change_times(&self, how: impl FnOnce(&mut Times)) {
        if let Some(t) = &mut *self.plans.draft.times.borrow_mut() {
            how(t)
        }
        self.refresh_plan()
    }
    /// The draft as a plan, or what is missing.
    fn plan_draft(&self) -> Result<Plan, String> {
        let (d, app) = (&self.plans.draft, &self.app);
        let (was, times) = (d.was.borrow().clone(), d.times.borrow().clone());
        let (Some(was), Some(t)) = (was, times) else { return Err(String::new()) };
        let job = app.get_plan_job().trim().to_string();
        if job.is_empty() {
            return Err("Say what it should do.".into());
        }
        let when = when(&t, &app.get_plan_once(), &app.get_plan_from(), &app.get_plan_to())?;
        Ok(Plan { agent: d.agent.get(), job, when, asks: d.asks.get(), may: d.may.get(), ..was })
    }
    fn plan_changed(&self) -> bool {
        let was = self.plans.draft.was.borrow().clone();
        match (self.plan_draft(), was) {
            (Ok(new), Some(was)) => new != was,
            // Not whole yet. A new one with nothing in it is nothing to lose.
            (Err(_), Some(was)) => was.id != 0 || !self.app.get_plan_job().trim().is_empty(),
            _ => false,
        }
    }
    fn refresh_plan(&self) {
        let (d, app, now) = (&self.plans.draft, &self.app, schedule::now());
        let Some(t) = d.times.borrow().clone() else { return };
        let chosen = |name: String, on: bool| Chosen { name: name.into(), on };
        let days = if t.kind == 0 {
            let today = now.day();
            let mut all: Vec<Chosen> =
                (today..today + AHEAD).map(|day| chosen(day_name(day, today), day == t.day)).collect();
            if !(today..today + AHEAD).contains(&t.day) {
                let at = Wall(t.day * DAY).near(now);
                all.push(chosen(at.rsplit_once(' ').map_or(at.clone(), |a| schedule::capital(a.0)), true))
            }
            all
        } else {
            WEEK.iter().map(|(i, name)| chosen(name.to_string(), t.days.has(*i))).collect()
        };
        app.set_plan_days(model(days));
        app.set_plan_times(model(t.at.iter().map(|m| SharedString::from(clock(*m))).collect()));
        app.set_plan_every(model(EACH.iter().map(|(m, n)| chosen(n.to_string(), *m == t.each)).collect()));
        let old = d.was.borrow().as_ref().is_some_and(|p| p.id != 0);
        let changed = self.plan_changed();
        let (says, wrong) = match self.plan_draft() {
            Err(why) if d.tried.get() => (why, true),
            Err(_) => (String::new(), false),
            Ok(p) => match p.when.next(now) {
                Some(next) => (format!("Starts {}", next.near(now)), false),
                None => ("That time is over.".into(), true),
            },
        };
        let may = d.may.get();
        app.set_plan_form(PlanForm {
            old,
            agent: d.agent.get() as i32,
            kind: t.kind,
            asks: d.asks.get(),
            send: may.send,
            erase: may.delete,
            says: says.into(),
            wrong,
            changed,
        })
    }
    /// False if something is missing. Then they are told what.
    fn save_plan(&self) -> bool {
        self.plans.draft.tried.set(true);
        self.refresh_plan();
        let now = schedule::now();
        let Ok(mut plan) = self.plan_draft() else { return false };
        if plan.when.next(now).is_none() {
            return false;
        }
        let mut plans = self.plans().borrow_mut();
        // It may have worked meanwhile, and its new times begin now.
        (plan.until, plan.on, plan.again) = (now, true, None);
        match plans.book.get_mut(plan.id) {
            Some(there) => *there = Plan { runs: std::mem::take(&mut there.runs), ..plan },
            None => {
                plans.book.add(plan);
            }
        }
        drop(plans);
        self.save_plans()
    }
    /// Goes on to something else, once it is clear what becomes of the draft.
    pub fn leave_plan(&self, then: impl FnOnce(&Home) + Clone + 'static) {
        if self.app.get_page() != Page::Plan || !self.plan_changed() {
            return then(self);
        }
        let also = then.clone();
        let keep: Act = Box::new(move |h| {
            if h.save_plan() {
                also(h)
            }
        });
        let answers = [("Don't save", Box::new(move |h: &std::rc::Rc<Home>| then(h)) as Act), ("Save", keep)];
        self.question("Save this schedule?", "Otherwise it stays as it was.", answers)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_is_missing_is_said() {
        let t = Times { kind: 1, day: 1, days: Days::WORK, at: vec![], each: 15 };
        let is = |t: &Times, once: &str| when(t, once, "9", "17:00").map(|w| w.to_string());
        assert!(is(&t, "").unwrap_err().starts_with("Add a time"));
        assert_eq!(is(&Times { at: vec![570], ..t.clone() }, "").unwrap(), "weekdays 09:30");
        assert_eq!(is(&Times { kind: 2, ..t.clone() }, "").unwrap(), "weekdays every 15m 09:00-17:00");
        assert_eq!(is(&Times { kind: 0, ..t.clone() }, "9:30").unwrap(), "1970-01-02 09:30");
        assert!(is(&Times { kind: 0, ..t.clone() }, "soon").unwrap_err().starts_with("Write"));
        assert_eq!(is(&Times { days: Days(0), ..t }, "").unwrap_err(), "Choose a day.");
    }
    #[test]
    fn a_run_is_told_by_what_it_said() {
        let run = |how, said: &str| told(&Run { slot: Wall(570), how, said: said.into() }, Wall(600));
        let done = run(How::Done, "Two new orders.\nBoth answered.");
        assert_eq!((done.words.as_str(), done.note.as_str()), ("Two new orders.", "Today 09:30 · Done"));
        assert_eq!(run(How::Skipped, "Nobody answered").note, "Today 09:30 · Not started");
    }
}
