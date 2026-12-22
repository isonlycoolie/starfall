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

const KEPT: &str = "Remembered: ";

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
    pub fn connect_agents(&self) {
        let app = &self.app;
        app.on_written(|words| on_window(move |h| h.suggest(&words)));
        app.on_choose_agent(|id| {
            on_window(move |h| {
                h.choose_agent(id as u64);
                h.app.set_words("".into());
                h.app.invoke_take_keyboard()
            })
        });
        app.on_set_agent_anew(|anew| on_window(move |h| h.helpers.anew.set(anew)));
        app.on_open_agent(|id| on_window(move |h| h.show_agent(id as u64)));
        app.on_add_agent(|ready| on_window(move |h| h.add_agent(ready as usize)));
        app.on_agent_changed(|| on_window(|h| h.take_fields()));
        app.on_set_agent_asks(|on| on_window(move |h| h.change_agent(|a| a.asks = on)));
        app.on_change_note(|i, line| {
            on_window(move |h| {
                h.change_agent(|a| {
                    if let Some(n) = a.notes.get_mut(i as usize) {
                        *n = line.trim().into()
                    }
                })
            })
        });
        app.on_forget_note(|i| {
            on_window(move |h| {
                h.change_agent(|a| {
                    if (i as usize) < a.notes.len() {
                        a.notes.remove(i as usize);
                    }
                });
                h.show_agent(h.helpers.shown.get())
            })
        });
        app.on_forget_last(|| {
            on_window(|h| {
                h.change_agent(|a| a.last.clear());
                h.show_agent(h.helpers.shown.get())
            })
        });
        app.on_delete_agent(|| on_window(|h| h.delete_agent()));
        let ready: Vec<String> =
            std::iter::once("Empty").chain(READY.iter().map(|r| r.name)).map(String::from).collect();
        app.set_ready_agents(strings(&ready))
    }

    /// "@re" shows who that may be.
    fn suggest(&self, words: &str) {
        let list = if words.starts_with('@') && !self.busy() {
            rows(self.agents().borrow().like(words))
        } else {
            Default::default()
        };
        self.app.set_suggested(list)
    }
    pub fn choose_agent(&self, id: u64) {
        let h = &self.helpers;
        if h.chosen.replace(id) != id {
            h.begun.set(false);
            h.anew.set(false)
        }
        self.refresh_chosen()
    }
    fn refresh_chosen(&self) {
        let (h, app) = (&self.helpers, &self.app);
        // Nobody is asked to open anything before an agent is wanted.
        let chosen = if h.chosen.get() == 0 { None } else { self.agents().borrow().get(h.chosen.get()).cloned() };
        app.set_agent_name(chosen.as_ref().map(|a| a.name.as_str()).unwrap_or_default().into());
        app.set_agent_anew(h.anew.get());
        let rests = chosen.filter(|a| !a.last.is_empty() && !h.begun.get());
        app.set_agent_stopped(rests.map(|a| a.stopped()).unwrap_or_default().into());
        self.suggest("")
    }
    /// Takes "@Name" off the words. None: they only chose somebody.
    pub fn take_call(&self, words: &str) -> Option<String> {
        if !words.starts_with('@') || self.busy() {
            return Some(words.into());
        }
        let called = self.agents().borrow().called(words);
        if let Some((id, rest)) = called {
            self.choose_agent(id);
            return Some(rest).filter(|r| !r.is_empty());
        }
        let first = self.agents().borrow().like(words).first().map(|a| a.id);
        match first {
            Some(id) => self.choose_agent(id),
            None => return Some(words.into()),
        }
        None
    }
    /// Who does the job that begins now.
    pub fn agent_begins(&self) -> Option<Role> {
        let h = &self.helpers;
        h.learned.take();
        h.working.set(h.chosen.get());
        self.agent_role()
    }
    pub fn agent_role(&self) -> Option<Role> {
        let h = &self.helpers;
        if h.working.get() == 0 {
            return None;
        }
        let agents = self.agents().borrow();
        agents.get(h.working.get()).map(|a| a.role(!h.anew.get() || h.begun.get()))
    }
    pub fn agent_learned(&self, line: String, notes: Vec<String>) {
        if let Some(a) = self.agents().borrow_mut().get_mut(self.helpers.working.get()) {
            a.notes = notes
        }
        let what = if line.is_empty() { "Forgot a line".into() } else { format!("{KEPT}{line}") };
        self.helpers.learned.borrow_mut().push(what);
        self.save_agents()
    }
    /// Where it stopped, for the next time. Returns what it kept, for the person to read.
    pub fn agent_ended(&self, asked: &str, said: &str) -> String {
        let h = &self.helpers;
        let id = h.working.take();
        let mut learned = h.learned.take();
        if id != 0 && !learned.is_empty() {
            // A line that was put better in the same job is said once.
            let notes = self.agents().borrow().get(id).map(|a| a.notes.clone()).unwrap_or_default();
            learned.retain(|l| l.strip_prefix(KEPT).is_none_or(|l| notes.iter().any(|n| n == l)))
        }
        if id != 0 && !said.is_empty() {
            let anew = h.anew.get() && !h.begun.replace(true);
            if let Some(a) = self.agents().borrow_mut().get_mut(id) {
                a.ended(asked, said, anew)
            }
            h.begun.set(true);
            self.save_agents();
            self.refresh_chosen()
        }
        learned.join("\n")
    }
    /// A new conversation belongs to nobody yet.
    pub fn leave_agent(&self) {
        self.choose_agent(0)
    }

    fn save_agents(&self) {
        let saved = self.agents().borrow().save();
        if let Err(e) = saved {
            self.notice(Trouble::new(Kind::Unsaved, e.to_string()))
        }
    }
    pub fn show_agents(&self) {
        let agents = self.agents().borrow();
        self.app.set_agents(rows(agents.all.iter().collect()))
    }
    fn show_agent(&self, id: u64) {
        let Some(a) = self.agents().borrow().get(id).cloned() else { return };
        self.helpers.shown.set(id);
        let app = &self.app;
        app.set_edit_name(a.name.as_str().into());
        app.set_edit_does(a.does.as_str().into());
        app.set_edit_places(a.places.as_str().into());
        app.set_edit_asks(a.asks);
        app.set_edit_craft(a.craft().map(|r| r.about).unwrap_or_default().into());
        app.set_edit_notes(strings(&a.notes));
        let stopped = a.last.last().map(|(they, _)| format!("{}: {they}", a.stopped()));
        app.set_edit_last(stopped.unwrap_or_default().into());
        app.set_page(Page::Agent)
    }
    /// 0 is an empty one, then ours in their order.
    fn add_agent(&self, ready: usize) {
        let new = match ready.checked_sub(1).and_then(|i| READY.get(i)) {
            Some(r) => Agent::from_ready(r),
            None => Agent { name: "New agent".into(), asks: true, ..Agent::default() },
        };
        let id = self.agents().borrow_mut().add(new);
        self.save_agents();
        self.show_agent(id)
    }
    fn change_agent(&self, how: impl FnOnce(&mut Agent)) {
        if let Some(a) = self.agents().borrow_mut().get_mut(self.helpers.shown.get()) {
            how(a)
        }
        self.helpers.saving.start(TimerMode::SingleShot, PAUSE, || on_window(|h| h.save_agents()))
    }
    /// What stands in the fields of its page.
    fn take_fields(&self) {
        let app = &self.app;
        let (name, does, places) = (app.get_edit_name(), app.get_edit_does(), app.get_edit_places());
        let name = self.agents().borrow().free_name(&name, self.helpers.shown.get());
        self.change_agent(|a| (a.name, a.does, a.places) = (name, does.trim().into(), places.trim().into()))
    }
    fn delete_agent(&self) {
        let id = self.helpers.shown.take();
        self.agents().borrow_mut().all.retain(|a| a.id != id);
        if self.helpers.chosen.get() == id {
            self.leave_agent()
        }
        self.save_agents();
        self.app.set_page(Page::Settings)
    }
    /// Another page was opened: what was written is kept, and shown there.
    pub fn agents_page_changed(&self, page: Page) {
        if self.helpers.saving.running() {
            self.helpers.saving.stop();
            self.save_agents()
        }
        if page == Page::Settings {
            self.show_agents()
        }
        if page == Page::Home {
            self.refresh_chosen()
        }
    }
}
