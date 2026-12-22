//! The person's agents in the window: called with @, chosen, shown and changed in settings.
use super::home::{on_window, Home};
use super::{AgentRow, Page};
use crate::agents::{Agent, Agents, READY};
use crate::brain::{Kind, Trouble};
use crate::crew::Role;
use slint::{ModelRc, SharedString, Timer, TimerMode, VecModel};
use std::cell::{Cell, OnceCell, RefCell};
use std::time::Duration;

/// Someone who writes is not saved letter by letter.
const PAUSE: Duration = Duration::from_millis(600);

#[derive(Default)]
pub struct Helpers {
    /// Opened only when they are needed: a Mac may ask the person first.
    kept: OnceCell<RefCell<Agents>>,
    /// Who the next words are for, and if it goes on where it stopped. 0 is starfall itself.
    chosen: Cell<u64>,
    anew: Cell<bool>,
    /// It has worked in this conversation already, so there is nothing to go on from.
    begun: Cell<bool>,
    /// Who works right now.
    working: Cell<u64>,
    /// What was kept during the job, to say so with the answer.
    learned: RefCell<Vec<String>>,
    /// The one whose page is open.
    shown: Cell<u64>,
    saving: Timer,
}

fn strings(all: &[String]) -> ModelRc<SharedString> {
    ModelRc::new(VecModel::from(all.iter().map(SharedString::from).collect::<Vec<_>>()))
}

/// What there is to say about it in one line.
fn about(a: &Agent) -> String {
    let own = a.does.lines().next().unwrap_or_default().trim();
    let line = a.craft().map_or(own, |r| r.about);
    let knows = match a.notes.len() {
        0 => String::new(),
        1 => "learned 1 thing".into(),
        n => format!("learned {n} things"),
    };
    [line, &knows].into_iter().filter(|s| !s.is_empty()).collect::<Vec<_>>().join(" · ")
}

fn row(a: &Agent) -> AgentRow {
    let first = a.name.chars().next().unwrap_or('A').to_uppercase().to_string();
    AgentRow { id: a.id as i32, name: a.name.as_str().into(), first: first.into(), about: about(a).into() }
}

fn rows(all: Vec<&Agent>) -> ModelRc<AgentRow> {
    ModelRc::new(VecModel::from(all.into_iter().map(row).collect::<Vec<_>>()))
}

impl Home {
    fn agents(&self) -> &RefCell<Agents> {
        self.helpers.kept.get_or_init(|| RefCell::new(Agents::load()))
    }
