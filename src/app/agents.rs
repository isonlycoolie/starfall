//! The person's agents at work: called with @, chosen for the next words, and what they keep and learn.
use super::home::{on_window, Home};
use super::{AgentRow, Example};
use crate::agents::{Agent, Agents, Idea, READY};
use crate::brain::{Kind, Trouble};
use crate::crew::Role;
use slint::{ModelRc, SharedString, VecModel};
use std::cell::{Cell, OnceCell, RefCell};

/// The one line that comes back with the answer.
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
    calling: RefCell<Option<Calling>>,
    /// What stands in the composer, and where one writes in it.
    written: RefCell<(String, usize)>,
}

/// "@re" is being written: who that may be, and which of them the arrows are at.
struct Calling {
    from: usize,
    to: usize,
    /// One past the last is a new one.
    like: Vec<u64>,
    /// The name it would have.
    name: String,
    at: usize,
}

pub fn strings(all: &[String]) -> ModelRc<SharedString> {
    ModelRc::new(VecModel::from(all.iter().map(SharedString::from).collect::<Vec<_>>()))
}

fn row(a: &Agent) -> AgentRow {
    AgentRow { id: a.id as i32, name: a.name.as_str().into(), look: a.look as i32, learned: a.notes.len() as i32 }
}
fn rows(all: Vec<&Agent>) -> ModelRc<AgentRow> {
    ModelRc::new(VecModel::from(all.into_iter().map(row).collect::<Vec<_>>()))
}

/// The "@re" that ends where one writes: where it begins, and what stands after the "@".
fn call_at(words: &str, at: usize) -> Option<(usize, &str)> {
    let before = words.get(..at)?;
    let from = before.rfind('@')?;
    let name = &before[from + 1..];
    let begins = before[..from].chars().next_back().is_none_or(char::is_whitespace);
    (begins && !name.contains(char::is_whitespace)).then_some((from, name))
}
fn capital(name: &str) -> String {
    let mut letters = name.chars();
    letters.next().map(|c| c.to_uppercase().chain(letters).collect()).unwrap_or_default()
}

impl Home {
    pub fn agents(&self) -> &RefCell<Agents> {
        self.helpers.kept.get_or_init(|| RefCell::new(Agents::load()))
    }
    pub fn connect_agents(&self) {
        let app = &self.app;
        app.on_written(|words, at| on_window(move |h| h.written(&words, at as usize)));
        app.on_call(|| on_window(|h| h.call()));
        app.on_call_move(|by| {
            on_window(move |h| {
                if let Some(c) = &mut *h.helpers.calling.borrow_mut() {
                    let all = c.like.len() as i32 + 1;
                    c.at = (c.at as i32 + by).rem_euclid(all) as usize;
                    h.app.set_cast_at(c.at as i32)
                }
            })
        });
        app.on_call_over(|i| {
            on_window(move |h| {
                if let Some(c) = &mut *h.helpers.calling.borrow_mut() {
                    c.at = i as usize;
                    h.app.set_cast_at(i)
                }
            })
        });
        app.on_call_take(|| on_window(|h| h.call_take()));
        app.on_call_drop(|| on_window(|h| h.call_drop()));
        app.on_choose_agent(|id| {
            on_window(move |h| {
                h.take_out_call();
                h.choose_agent(id as u64);
                h.app.invoke_take_keyboard()
            })
        });
        app.on_set_agent_anew(|anew| {
            on_window(move |h| {
                h.helpers.anew.set(anew);
                h.app.set_agent_anew(anew);
                h.app.invoke_take_keyboard()
            })
        });
        app.on_show_agents(|| on_window(|h| h.open_agents()));
        self.connect_form()
    }

    /// Something else stands in the composer now.
    fn written(&self, words: &str, at: usize) {
        *self.helpers.written.borrow_mut() = (words.into(), at);
        self.suggest()
    }
    fn suggest(&self) {
        let h = &self.helpers;
        let written = h.written.borrow().clone();
        let call = call_at(&written.0, written.1).filter(|_| !self.busy() && !self.flying.get());
        let Some((from, name)) = call else { return self.call_drop() };
        let agents = self.agents().borrow();
        let like = agents.like(name);
        let ids: Vec<u64> = like.iter().map(|a| a.id).collect();
        let mut calling = h.calling.borrow_mut();
        // The arrows stay where they are while nothing changes.
        let at = calling.as_ref().filter(|c| c.like == ids && c.to - c.from == name.len() + 1).map_or(0, |c| c.at);
        let new = if ids.is_empty() { capital(name) } else { String::new() };
        self.app.set_cast_new(if new.is_empty() { "New agent".into() } else { format!("Create {new}").into() });
        self.app.set_cast(rows(like));
        self.app.set_cast_at(at as i32);
        self.app.set_calling(true);
        *calling = Some(Calling { from, to: written.1, like: ids, name: new, at })
    }
    fn call_drop(&self) {
        self.helpers.calling.take();
        self.app.set_calling(false)
    }
    /// The button does what "@" does, and takes it away again.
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
