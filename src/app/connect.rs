//! Connecting an AI: finding what is on this computer, signing in, and letting the person show us a program.
use super::home::{on_window, Home};
use super::settings::{Settings, API, PLANS};
use super::{Connection, Page};
use crate::brain::{program, Choice, Fix, Kind, Plan, Trouble};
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
                if h.app.get_page() == Page::Settings {
                    h.look_for_ai(false)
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
        c.looked.set(Some(Instant::now()));
        if again {
            *c.health.borrow_mut() = Default::default();
            self.refresh_connections()
        }
        let round = c.round.get();
        c.waits.set(PLANS.len());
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
                let Some(choice) = best(&health) else { return };
                on_window(move |h| {
                    if round == h.connecting.round.get() && !h.settings.borrow().picked {
                        h.take_up(choice)
                    }
                })
            });
        }
        self.refresh_connections()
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
            && c.waits.get() == 0
            && c.signing.borrow().is_none()
            && self.app.window().is_visible()
            && self.is_unconnected()
        {
            self.look_for_ai(false)
        }
    }

