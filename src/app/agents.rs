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

pub fn row(a: &Agent) -> AgentRow {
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
    fn call(&self) {
        if self.helpers.calling.borrow().is_some() {
            self.take_out_call();
            return self.app.invoke_take_keyboard();
        }
        let (words, at) = self.helpers.written.borrow().clone();
        let words = if self.app.get_words() == words.as_str() { words } else { self.app.get_words().into() };
        let at = if words.is_char_boundary(at) { at.min(words.len()) } else { words.len() };
        let (before, after) = words.split_at(at);
        let sign = if before.chars().next_back().is_none_or(char::is_whitespace) { "@" } else { " @" };
        let (words, at) = (format!("{before}{sign}{after}"), at + sign.len());
        self.app.invoke_put(words.as_str().into(), at as i32);
        self.written(&words, at)
    }
    fn call_take(&self) {
        let call = self.helpers.calling.borrow().as_ref().map(|c| (c.like.get(c.at).copied(), c.name.clone()));
        let Some((agent, name)) = call else { return };
        self.take_out_call();
        match agent {
            Some(id) => {
                self.choose_agent(id);
                self.app.invoke_take_keyboard()
            }
            None => self.new_agent(&name),
        }
    }
    /// The "@" leaves the sentence: the agent has a line of its own.
    fn take_out_call(&self) {
        let Some(c) = self.helpers.calling.take() else { return };
        self.app.set_calling(false);
        let words = self.helpers.written.borrow().0.clone();
        let (Some(before), Some(after)) = (words.get(..c.from), words.get(c.to..)) else { return };
        // Not two spaces where it stood.
        let after = if before.is_empty() || before.ends_with(' ') { after.trim_start_matches(' ') } else { after };
        let words = format!("{before}{after}");
        self.app.invoke_put(words.as_str().into(), before.len() as i32);
        self.written(&words, before.len())
    }

    pub fn choose_agent(&self, id: u64) {
        let h = &self.helpers;
        if h.chosen.replace(id) != id {
            h.begun.set(false);
            h.anew.set(false)
        }
        self.refresh_chosen()
    }
    /// The one a conversation from before belongs to, if it is still there.
    pub fn call_by_name(&self, name: &str) {
        let id = if name.is_empty() {
            None
        } else {
            self.agents().borrow().all.iter().find(|a| a.name == name).map(|a| a.id)
        };
        self.choose_agent(id.unwrap_or(0));
        self.helpers.begun.set(id.is_some())
    }
    pub fn refresh_chosen(&self) {
        let (h, app) = (&self.helpers, &self.app);
        // Nobody is asked to open anything before an agent is wanted.
        let chosen = if h.chosen.get() == 0 { None } else { self.agents().borrow().get(h.chosen.get()).cloned() };
        app.set_agent_name(chosen.as_ref().map(|a| a.name.as_str()).unwrap_or_default().into());
        app.set_agent_look(chosen.as_ref().map_or(0, |a| a.look as i32));
        app.set_agent_anew(h.anew.get());
        app.set_ideas(ModelRc::new(VecModel::from(chosen.as_ref().map(ideas).unwrap_or_default())));
        let rests = chosen.filter(|a| !a.last.is_empty() && !h.begun.get());
        app.set_agent_stopped(rests.map(|a| a.stopped()).unwrap_or_default().into())
    }
    /// Its name and its look, for whoever shows who is at it.
    pub fn chosen_agent(&self) -> (String, usize) {
        let id = self.helpers.chosen.get();
        let found = if id == 0 { None } else { self.agents().borrow().get(id).map(|a| (a.name.clone(), a.look)) };
        found.unwrap_or_default()
    }
    /// Takes "@Name" off the words. None: they only chose somebody.
    pub fn take_call(&self, words: &str) -> Option<String> {
        let begun = words.strip_prefix('@').filter(|_| !self.busy());
        let Some(begun) = begun else { return Some(words.into()) };
        let called = self.agents().borrow().called(words);
        if let Some((id, rest)) = called {
            self.choose_agent(id);
            return Some(rest).filter(|r| !r.is_empty());
        }
        let first = self.agents().borrow().like(begun).first().map(|a| a.id);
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
        let (h, alone) = (&self.helpers, self.plan_may());
        let (cut, looks) = if alone.is_some() { self.plan_state() } else { (false, false) };
        if h.working.get() == 0 {
            // starfall itself, at a set time.
            return alone.map(|_| Role { alone, cut, looks, ..Role::default() });
        }
        let agents = self.agents().borrow();
        let role = agents.get(h.working.get()).map(|a| a.role(!h.anew.get() || h.begun.get()));
        role.map(|r| Role { alone, cut, looks, ..r })
    }
    pub fn working_agent(&self) -> u64 {
        self.helpers.working.get()
    }
    pub fn agent_learned(&self, line: String, notes: Vec<String>) {
        if let Some(a) = self.agents().borrow_mut().get_mut(self.helpers.working.get()) {
            a.notes = notes
        }
        let what = if line.is_empty() { "Forgot a line".into() } else { format!("{KEPT}{line}") };
        self.helpers.learned.borrow_mut().push(what);
        self.save_agents();
        self.show_agents()
    }
    /// They said what was not right. False if it is not there any more.
    pub fn teach_agent(&self, name: &str, line: &str) -> bool {
        let mut agents = self.agents().borrow_mut();
        let Some(a) = agents.all.iter_mut().find(|a| a.name == name) else { return false };
        a.notes.push(line.into());
        drop(agents);
        self.save_agents();
        self.show_agents();
        true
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
        learned.join(" · ")
    }
    /// A new conversation belongs to nobody yet.
    pub fn leave_agent(&self) {
        self.choose_agent(0)
    }

    pub fn save_agents(&self) {
        let saved = self.agents().borrow().save();
        if let Err(e) = saved {
            self.notice(Trouble::new(Kind::Unsaved, e.to_string()))
        }
    }
    /// Their faces beside the words. A Mac may ask before it opens what they learned, and not for this.
    pub fn show_faces(&self) {
        if cfg!(windows) {
            return self.show_agents();
        }
        let ours: Vec<Agent> = READY.iter().map(Agent::from_ready).collect();
        self.app.set_agents(rows(ours.iter().collect()))
    }
    pub fn show_agents(&self) {
        let agents = self.agents().borrow();
        self.app.set_agents(rows(agents.all.iter().collect()))
    }
}

/// What one could ask it: ours know some, the others offer what they did last.
fn ideas(a: &Agent) -> Vec<Example> {
    let one = |kind: Idea, text: String| Example { kind: kind as i32, text: text.into() };
    match (READY.iter().find(|r| r.key == a.ready), a.last.last()) {
        (Some(r), _) => r.ideas.iter().map(|(kind, text)| one(*kind, text.to_string())).collect(),
        (None, Some((asked, _))) => vec![one(Idea::Again, format!("{}, once more", crate::history::title(asked)))],
        _ => vec![],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_agent_is_called_anywhere_in_the_sentence() {
        assert_eq!(call_at("@", 1), Some((0, "")));
        assert_eq!(call_at("tell @wri about it", 9), Some((5, "wri")));
        assert_eq!(call_at("é @wri", 7), Some((3, "wri")));
        for (words, at) in [("mail to asha@bank.co.tz", 23), ("@Writer tell", 12), ("tell", 4), ("@wri", 0), ("é", 1)]
        {
            assert_eq!(call_at(words, at), None, "{words}");
        }
        assert_eq!([capital("orders"), capital("éva"), capital("")], ["Orders", "Éva", ""]);
    }
    #[test]
    fn one_offers_what_it_knows_or_did_last() {
        assert_eq!(ideas(&Agent::from_ready(&READY[1])).len(), 3);
        let mut own = Agent { name: "Orders".into(), ..Agent::default() };
        assert!(ideas(&own).is_empty());
        own.ended("@Orders look up number 12", "done", false);
        assert_eq!(ideas(&own)[0].text, "look up number 12, once more");
    }
}
