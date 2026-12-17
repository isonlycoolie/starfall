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
