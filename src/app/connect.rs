//! Connecting an AI: finding what is on this computer, signing in, and letting the person show us a program.
use super::home::{on_window, Home};
use super::settings::{Settings, API, PLANS};
use super::{Connection, Page};
use crate::brain::{program, Choice, Fix, Kind, Plan, Trouble};
use crate::crew::{Outcome, Report};
use crate::machine::run::choose_program;
use slint::{ComponentHandle, ModelRc, SharedString, VecModel};
use std::cell::{Cell, RefCell};
use std::panic::catch_unwind;
use std::sync::atomic::{AtomicBool, Ordering::SeqCst};
use std::sync::Arc;
use std::time::{Duration, Instant};

/// While nothing works yet, starfall notices by itself what the person installs or signs in to.
const LOOK: Duration = Duration::from_secs(12);
/// Nobody signs in for longer than this.
const SIGNING: Duration = Duration::from_secs(600);

#[derive(Clone, PartialEq, Default)]
pub enum Health {
    #[default]
    Looking,
    Fine,
    Wrong(Trouble),
}

#[derive(Default)]
pub struct Connecting {
    /// Of each AI in `PLANS`.
    health: RefCell<[Health; 3]>,
    /// Which look is the newest: an older one may still be on its way.
    round: Cell<usize>,
    looked: Cell<Option<Instant>>,
    /// How many have not answered yet.
    waits: Cell<usize>,
    /// It is not yet known what this computer has.
    looking: Cell<bool>,
    /// They asked before that was known, and nothing they chose is missing. It is asked once it is.
    early: Cell<bool>,
    /// The person signs in to this one right now, for as long as this is true.
    signing: RefCell<Option<(usize, Arc<AtomicBool>)>>,
    choosing: Cell<bool>,
}

/// When no plan works, for someone who has not chosen: a local model, or else what is nearest to working.
fn best(health: &[Health; 3]) -> Option<Choice> {
    let wrong = |kind: Kind| {
        let first = (0..API).find(|i| matches!(&health[*i], Health::Wrong(t) if t.kind == kind));
        first.map(|i| Choice::of(PLANS[i]))
    };
    Choice::find_local().or_else(|| wrong(Kind::SignedOut)).or_else(|| wrong(Kind::Broken))
}

fn place(plan: Plan) -> usize {
    PLANS.iter().position(|p| *p == plan).unwrap_or(API)
}

impl Home {
    pub fn connect_connecting(&self) {
        let app = &self.app;
        app.on_connection_action(|i, n| on_window(move |h| h.connection_action(i as usize, n as usize)));
        app.on_go_connect(|i| on_window(move |h| h.show_settings(i as usize)));
        app.on_page_changed(|| {
            on_window(|h| {
                let page = h.app.get_page();
                if page == Page::Home {
                    h.refresh_chosen();
                    h.app.invoke_take_keyboard()
                }
                if matches!(page, Page::Settings | Page::Agents) {
                    h.show_agents()
                }
                if page == Page::Settings {
                    h.show_past();
                    h.look_for_ai(false);
                    h.check_voice()
                }
            })
        });
        self.look_for_ai(false)
    }

    pub fn health(&self) -> Health {
        self.connecting.health.borrow()[self.settings.borrow().plan].clone()
    }
    /// It certainly cannot think now.
    pub fn is_unconnected(&self) -> bool {
        use Kind::*;
        matches!(self.health(), Health::Wrong(t) if matches!(t.kind, Unset | Missing | Broken | SignedOut | LocalOff))
    }

    /// Looks at all of them. `again`: what was known before does not count.
    pub fn look_for_ai(&self, again: bool) {
        let c = &self.connecting;
        c.round.set(c.round.get() + 1);
        if again {
            *c.health.borrow_mut() = Default::default();
            self.refresh_connections()
        }
        let round = c.round.get();
        c.waits.set(PLANS.len());
        c.looking.set(true);
        if again {
            // Before any of them asks, or it would hear what was known.
            [Plan::Claude, Plan::ChatGpt].into_iter().for_each(program::look_again)
        }
        for (i, choice) in self.settings.borrow().choices.clone().into_iter().enumerate() {
            std::thread::spawn(move || {
                let health = match catch_unwind(|| choice.check()) {
                    Ok(Ok(())) => Health::Fine,
                    Ok(Err(t)) => Health::Wrong(t),
                    Err(_) => Health::Wrong(Trouble::new(Kind::Crashed, "look")),
                };
                on_window(move |h| h.looked(round, i, health))
            });
        }
    }
    /// One of them answered. A slow one does not keep the others waiting.
    fn looked(&self, round: usize, i: usize, health: Health) {
        let c = &self.connecting;
        if round != c.round.get() {
            return;
        }
        c.waits.set(c.waits.get() - 1);
        let before = self.health();
        c.health.borrow_mut()[i] = health;
        let (picked, plan) = (self.settings.borrow().picked, self.settings.borrow().plan);
        if self.health() == Health::Fine {
            if i == plan && matches!(before, Health::Wrong(_)) {
                self.engine.renew(self.settings.borrow().choice().clone());
                self.refresh_settings()
            }
        } else if !picked && c.health.borrow()[i] == Health::Fine {
            // Whoever has chosen gets what they chose. Everyone else gets what is there.
            self.take_up(Choice::of(PLANS[i]))
        } else if !picked && c.waits.get() == 0 {
            let health = c.health.borrow().clone();
            std::thread::spawn(move || {
                let found = best(&health);
                on_window(move |h| {
                    if round != h.connecting.round.get() {
                        return;
                    }
                    if let Some(choice) = found.filter(|_| !h.settings.borrow().picked) {
                        h.take_up(choice)
                    }
                    h.know()
                })
            });
            return self.refresh_connections();
        }
        self.refresh_connections();
        if self.health() == Health::Fine || c.waits.get() == 0 {
            self.know()
        }
    }
    /// What there is to know about this computer is known.
    fn know(&self) {
        self.connecting.looking.set(false);
        self.connecting.looked.set(Some(Instant::now()));
        if !self.connecting.early.take() {
            return;
        }
        match self.health() {
            // Asking again would only take longer to say the same.
            Health::Wrong(t) if self.busy() && self.is_unconnected() => {
                self.ended(Outcome::Failed(t), Report::default())
            }
            _ => self.ask_now(),
        }
    }
    /// Is this failure only there because they asked sooner than we knew what this computer has?
    pub fn is_early(&self, t: &Trouble) -> bool {
        let s = self.settings.borrow();
        let other = t.plan.is_some_and(|p| p != PLANS[s.plan]);
        let early = t.kind == Kind::Missing && !s.picked && (self.connecting.looking.get() || other);
        self.connecting.early.set(early);
        early
    }
    pub fn is_looking(&self) -> bool {
        self.connecting.looking.get()
    }
    pub fn forget_early(&self) {
        self.connecting.early.set(false)
    }
    fn take_up(&self, choice: Choice) {
        let i = place(choice.plan);
        if i == API {
            self.connecting.health.borrow_mut()[API] = Health::Fine
        }
        let effort = self.settings.borrow().choice().effort.clone();
        self.change(|s| {
            s.plan = i;
            if i == API {
                s.choices[API] = Choice { effort, ..choice }
            }
        });
        if i == API {
            self.show_own_key()
        }
    }
    /// What a question told about the AI that answered it.
    pub fn learned(&self, health: Health) {
        let plan = self.settings.borrow().plan;
        self.connecting.health.borrow_mut()[plan] = health;
        self.refresh_connections()
    }
    /// From time to time, as long as the person sees that something is missing.
    pub fn look_from_time_to_time(&self) {
        let c = &self.connecting;
        let long_ago = c.looked.get().is_none_or(|l| l.elapsed() > LOOK);
        if long_ago
            && !c.looking.get()
            && c.signing.borrow().is_none()
            && self.app.window().is_visible()
            && self.is_unconnected()
        {
            self.look_for_ai(false)
        }
    }

    pub fn refresh_connections(&self) {
        let (health, s) = (self.connecting.health.borrow().clone(), self.settings.borrow().clone());
        let signing = self.connecting.signing.borrow().as_ref().map(|(i, _)| *i);
        let rows: Vec<Connection> = (0..3).map(|i| connection(&s, i, &health[i], signing == Some(i))).collect();
        let now = &health[s.plan];
        let app = &self.app;
        app.set_ai(if *now == Health::Fine { rows[s.plan].name.clone() } else { "".into() });
        app.set_ai_note(match now {
            Health::Looking => "Looking for your AI".into(),
            Health::Fine => format!("{} is ready. {}", rows[s.plan].name, rows[s.plan].note).into(),
            Health::Wrong(_) => "No AI is connected yet. You can do that next.".into(),
        });
        app.set_connections(ModelRc::new(VecModel::from(rows)));
        app.set_unconnected(self.is_unconnected());
        if *now == Health::Fine {
            self.offer_again()
        }
    }

    fn connection_action(&self, i: usize, n: usize) {
        if self.connecting.signing.borrow().as_ref().is_some_and(|(s, _)| *s == i) {
            return self.stop_signing();
        }
        let Health::Wrong(t) = self.connecting.health.borrow()[i.min(API)].clone() else { return };
        match actions(&t).get(n) {
            Some(Fix::Again) => self.look_for_ai(true),
            Some(fix) => self.help(*fix, &t),
            None => {}
        }
    }
    /// The settings, with this AI unfolded.
    pub fn show_settings(&self, i: usize) {
        if i < PLANS.len() && i != self.settings.borrow().plan {
            self.change(|s| (s.plan, s.picked) = (i, true))
        }
        self.app.invoke_show_settings()
    }

    /// Its own program opens the page to sign in. We only wait.
    pub fn sign_in(&self, plan: Plan) {
        self.stop_signing();
        let (i, waits) = (place(plan), Arc::new(AtomicBool::new(true)));
        let wanted = self.settings.borrow().choices[i].account.clone();
        *self.connecting.signing.borrow_mut() = Some((i, waits.clone()));
        self.show_settings(i);
        self.refresh_connections();
        std::thread::spawn(move || {
            let began = Instant::now();
            if let Ok(mut child) = program::sign_in(plan, &wanted) {
                while waits.load(SeqCst) && began.elapsed() < SIGNING && matches!(child.try_wait(), Ok(None)) {
                    std::thread::sleep(Duration::from_millis(250))
                }
                let _ = child.kill();
                let _ = child.wait();
            }
            // Another one may have begun meanwhile.
            if waits.load(SeqCst) {
                on_window(|h| {
                    *h.connecting.signing.borrow_mut() = None;
                    h.look_for_ai(true)
                })
            }
        });
    }
    fn stop_signing(&self) {
        if let Some((_, waits)) = self.connecting.signing.borrow_mut().take() {
            waits.store(false, SeqCst)
        }
        self.refresh_connections()
    }

    /// The person knows where it is. The program itself has to say that it is one of the two.
    pub fn choose_program(&self) {
        if self.connecting.choosing.replace(true) {
            return;
        }
        self.close_notice();
        std::thread::spawn(|| {
            let chosen = choose_program("Choose Claude Code or Codex").map(|p| program::choose(&p));
            on_window(move |h| {
                h.connecting.choosing.set(false);
                match chosen {
                    Some(Ok((plan, program))) => {
                        let i = place(plan);
                        h.change(|s| {
                            s.programs[i] = program.to_string_lossy().into();
                            (s.plan, s.picked) = (i, true)
                        });
                        h.engine.renew(h.settings.borrow().choice().clone());
                        h.look_for_ai(true)
                    }
                    Some(Err(e)) => h.notice(Trouble { detail: format!("{NEITHER}\n{e}"), ..NEITHER.into() }),
                    None => {}
                }
            })
        });
    }
}

const NEITHER: &str = "That program is neither Claude Code nor Codex.";

/// What the person can do about it on the settings page.
fn actions(t: &Trouble) -> Vec<Fix> {
    let mut all: Vec<Fix> = t.fixes().iter().copied().filter(|f| !matches!(f, Fix::Settings | Fix::Details)).collect();
    all.retain(|f| *f != Fix::Again);
    all.push(Fix::Again);
    all
}

fn connection(s: &Settings, i: usize, health: &Health, signing: bool) -> Connection {
    let (plan, choice) = (PLANS[i], &s.choices[i]);
    let program = program::name(plan);
    let name = match plan {
        Plan::Claude => "Claude".into(),
        Plan::ChatGpt => "ChatGPT".into(),
        Plan::Api if choice.server.address.is_empty() => "Your own key".into(),
        Plan::Api => choice.server.name(),
    };
    let note = match (health, plan) {
        _ if signing => "Finish signing in in your browser".into(),
        (Health::Looking, _) => "Looking".into(),
        (Health::Fine, Plan::Api) => crate::brain::label(&choice.model),
        (Health::Fine, _) => format!("Through {program} on this computer"),
        (Health::Wrong(t), Plan::Api) => match t.kind {
            Kind::Unset => "OpenAI, Google, OpenRouter, a local model and more".into(),
            Kind::LocalOff => "It is not open on this computer".into(),
            _ => "It does not answer".into(),
        },
        (Health::Wrong(t), _) => match t.kind {
            Kind::Missing => format!("{program} was not found on this computer"),
            Kind::SignedOut => format!("{program} is here, but signed out"),
            _ => format!("{program} is here, but it does not start"),
        },
    };
    let buttons: Vec<SharedString> = match health {
        _ if signing => vec!["Stop waiting".into()],
        Health::Wrong(t) if t.kind != Kind::Unset => {
            let label = |f| if f == Fix::Again { "Look again".into() } else { t.label(f) };
            actions(t).into_iter().map(|f| label(f).into()).collect()
        }
        _ => vec![],
    };
    Connection {
        name: name.into(),
        note: note.into(),
        ready: *health == Health::Fine && !signing,
        looking: *health == Health::Looking || signing,
        actions: ModelRc::new(VecModel::from(buttons)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use slint::Model;

    #[test]
    fn what_is_there_but_signed_out_is_nearer_than_what_is_not() {
        let wrong = |plan, kind| Health::Wrong(Trouble::of(plan, kind, ""));
        let health = [wrong(Plan::Claude, Kind::Missing), wrong(Plan::ChatGpt, Kind::SignedOut), Health::Looking];
        // A local model that runs on this computer comes before both.
        assert!(best(&health).is_some_and(|c| c.plan != Plan::Claude));
    }
    #[test]
    fn every_state_of_an_ai_says_what_it_is_and_what_to_do() {
        let s = Settings::default();
        for kind in [Kind::Missing, Kind::Broken, Kind::SignedOut] {
            let c = connection(&s, 1, &Health::Wrong(Trouble::of(Plan::ChatGpt, kind, "x")), false);
            assert!(c.actions.row_count() > 1 && !c.ready && c.note.contains("Codex"), "{kind:?}");
        }
        let c = connection(&s, 1, &Health::Fine, true);
        assert!(!c.ready && c.actions.row_count() == 1);
    }
}
