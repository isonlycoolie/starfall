//! The page of one agent. What is written there is a draft: nothing changes before it is saved, and nothing is lost
//! without being asked about.
use super::agents::strings;
use super::home::{on_window, Home};
use super::over::Act;
use super::{Form, Page};
use crate::agents::{Agent, LOOKS, READY};
use slint::Timer;
use std::cell::{Cell, RefCell};
use std::time::Duration;

/// Where many people work.
const PLACES: [&str; 5] = ["Word", "Excel", "Outlook", "WhatsApp", "Chrome"];
/// The longest name that fits under a doll.
const NAME: usize = 24;

#[derive(Default)]
pub struct Draft {
    now: RefCell<Agent>,
    /// As it was when the page was opened.
    was: RefCell<Agent>,
    places: RefCell<Vec<String>>,
    tab: Cell<i32>,
    /// They tried to save it, so they may be told what is missing.
    tried: Cell<bool>,
}

fn parts(places: &str) -> Vec<String> {
    places.split(',').map(str::trim).filter(|p| !p.is_empty()).map(String::from).collect()
}

/// What is wrong with a name, if anything is. One word: "@" finds nothing else. Whoever had two already keeps them.
fn wrong_name(name: &str, was: &str, taken: bool) -> String {
    match () {
        _ if name.is_empty() => "Give it a name.".into(),
        _ if name != was && name.contains(|c: char| c.is_whitespace() || c == '@') => {
            "One word, so that @ can find it.".into()
        }
        _ if taken => format!("You already have an agent called {name}."),
        _ => String::new(),
    }
}

impl Home {
    pub fn connect_form(&self) {
        let app = &self.app;
        app.on_open_agent(|id| {
            on_window(move |h| {
                let agent = h.agents().borrow().get(id as u64).cloned();
                if let Some(agent) = agent {
                    h.open_form(agent)
                }
            })
        });
        app.on_add_agent(|| on_window(|h| h.new_agent("")));
        app.on_form_written(|| on_window(|h| h.refresh_form()));
        app.on_form_from(|i| on_window(move |h| h.form_from(i as usize)));
        app.on_form_look(|i| on_window(move |h| h.change_form(|a| a.look = i as usize % LOOKS)));
        app.on_form_asks(|on| on_window(move |h| h.change_form(|a| a.asks = on)));
        app.on_form_tab(|i| {
            on_window(move |h| {
                h.draft.tab.set(i);
                h.refresh_form()
            })
        });
        app.on_form_ends_place(|words| words.contains(','));
        app.on_form_add_place(|words| on_window(move |h| h.add_places(&words)));
        app.on_form_remove_place(|i| {
            on_window(move |h| {
                let mut places = h.draft.places.borrow_mut();
                if (i as usize) < places.len() {
                    places.remove(i as usize);
                }
                drop(places);
                h.show_places()
            })
        });
        // The line itself stays as it is, or one could not go on writing in it.
        app.on_form_change_note(|i, line| {
            on_window(move |h| {
                h.change_form(|a| {
                    if let Some(n) = a.notes.get_mut(i as usize) {
                        *n = line.into()
                    }
                })
            })
        });
        app.on_form_forget_note(|i| {
            on_window(move |h| {
                h.change_form(|a| {
                    if (i as usize) < a.notes.len() {
                        a.notes.remove(i as usize);
                    }
                });
                h.show_notes()
            })
        });
        app.on_form_add_note(|| {
            on_window(|h| {
                h.change_form(|a| a.notes.push(String::new()));
                h.show_notes()
            })
        });
        app.on_form_forget_last(|| on_window(|h| h.change_form(|a| a.last.clear())));
        app.on_form_cancel(|| {
            on_window(|h| {
                let was = h.draft.was.borrow().clone();
                if was.id == 0 {
                    h.leave_form(|h| h.app.set_page(Page::Agents))
                } else {
                    let tab = h.draft.tab.get();
                    h.open_form(was);
                    h.draft.tab.set(tab);
                    h.refresh_form()
                }
            })
        });
        app.on_form_save(|| {
            on_window(|h| {
                h.save_form(true);
            })
        });
        app.on_form_delete(|| {
            on_window(|h| {
                let title = format!("Delete {}?", h.draft.was.borrow().name);
                let answers: [(&str, Act); 2] =
                    [("Keep it", Box::new(|_| {})), ("Delete", Box::new(|h| h.delete_agent()))];
                h.question(&title, "What it learned and its schedule go with it.", answers)
            })
        });
        let ready: Vec<String> = ["Empty"].into_iter().chain(READY.iter().map(|r| r.name)).map(String::from).collect();
        app.set_ready_agents(strings(&ready))
    }

    fn open_form(&self, agent: Agent) {
        let (d, app) = (&self.draft, &self.app);
        d.tab.set(0);
        d.tried.set(false);
        *d.places.borrow_mut() = parts(&agent.places);
        app.set_form_name(agent.name.as_str().into());
        app.set_form_does(agent.does.as_str().into());
        app.set_form_place("".into());
        let agent = Agent { places: d.places.borrow().join(", "), ..agent };
        *d.was.borrow_mut() = agent.clone();
        *d.now.borrow_mut() = agent;
        self.show_notes();
        self.show_places();
        app.set_page(Page::Agent)
    }
    /// One that is not there yet, called by this name.
    pub fn new_agent(&self, name: &str) {
        let look = self.agents().borrow().free_look();
        self.open_form(Agent { name: name.into(), asks: true, look, ..Agent::default() });
        // The page is there in a moment.
        let named = !name.is_empty();
        Timer::single_shot(Duration::from_millis(30), move || {
            on_window(move |h| if named { h.app.invoke_to_form_does() } else { h.app.invoke_to_form_name() })
        })
    }
    /// 0 is an empty one, then ours in their order.
    fn form_from(&self, i: usize) {
        let ready = i.checked_sub(1).and_then(|i| Some((i, READY.get(i)?)));
        let name = self.app.get_form_name();
        // What they wrote themselves stays.
        if name.trim().is_empty() || READY.iter().any(|r| name == r.name) {
            let new = ready.map_or("", |(_, r)| r.name);
            let taken = self.agents().borrow().is_taken(new, 0);
            self.app.set_form_name(if taken { "" } else { new }.into())
        }
        self.draft.tried.set(false);
        self.change_form(|a| {
            a.ready = ready.map(|(_, r)| r.key).unwrap_or_default().into();
            if let Some((look, _)) = ready {
                a.look = look
            }
        });
        self.app.invoke_to_form_name()
    }
    fn change_form(&self, how: impl FnOnce(&mut Agent)) {
        how(&mut self.draft.now.borrow_mut());
        self.refresh_form()
    }
    fn show_notes(&self) {
        self.app.set_form_notes(strings(&self.draft.now.borrow().notes))
    }
    fn add_places(&self, words: &str) {
        let mut places = self.draft.places.borrow_mut();
        for p in parts(words) {
            if !places.iter().any(|x| x.to_lowercase() == p.to_lowercase()) {
                places.push(p)
            }
        }
        drop(places);
        self.app.set_form_place("".into());
        self.show_places()
    }
    fn show_places(&self) {
        let places = self.draft.places.borrow().clone();
        let offers = PLACES.iter().filter(|p| !places.iter().any(|x| x == *p)).map(|p| p.to_string());
        self.app.set_form_offers(strings(&offers.collect::<Vec<_>>()));
        self.app.set_form_places(strings(&places));
        self.change_form(|a| a.places = places.join(", "))
    }

    /// The draft with what stands in the fields.
    fn draft(&self) -> Agent {
        let mut a = self.draft.now.borrow().clone();
        a.name = self.app.get_form_name().trim().chars().take(NAME).collect();
        a.does = self.app.get_form_does().trim().into();
        a
    }
    fn is_changed(&self) -> bool {
        let was = self.draft.was.borrow();
        self.draft() != Agent { does: was.does.trim().into(), ..was.clone() }
    }
    fn wrong_name(&self, a: &Agent) -> String {
        wrong_name(&a.name, &self.draft.was.borrow().name, self.agents().borrow().is_taken(&a.name, a.id))
    }
    /// What the page says about the draft.
    fn refresh_form(&self) {
        let (a, was, changed) = (self.draft(), self.draft.was.borrow().clone(), self.is_changed());
        let (old, tried, wrong) = (a.id != 0, self.draft.tried.get(), self.wrong_name(&a));
        let bad = !wrong.is_empty() && (tried || !a.name.is_empty());
        let missing = if wrong.is_empty() { missing(&a) } else { wrong.clone() };
        let name_says = match () {
            _ if bad => wrong,
            _ if a.name.is_empty() => "One word, to call it with @".into(),
            _ => format!("You will call it with @{}", a.name),
        };
        let says = match () {
            _ if tried && !missing.is_empty() => missing,
            _ if old && changed => "Not saved yet".into(),
            _ if old => "Everything is saved".into(),
            _ => String::new(),
        };
        self.app.set_form(Form {
            old,
            id: was.id as i32,
            works: if old { self.works_of(was.id) as i32 } else { 0 },
            title: was.name.into(),
            from: READY.iter().position(|r| r.key == a.ready).map_or(0, |i| i as i32 + 1),
            look: a.look as i32,
            asks: a.asks,
            tab: self.draft.tab.get(),
            last: a.last.last().map(|(they, _)| crate::history::title(they)).unwrap_or_default().into(),
            day: a.stopped().into(),
            says: says.into(),
            name_says: name_says.into(),
            name_bad: bad,
            changed,
        })
    }
    /// False if something is missing. Then they are told what, and brought there.
    fn save_form(&self, tells: bool) -> bool {
        self.draft.tried.set(true);
        let mut a = self.draft();
        let wrong = !self.wrong_name(&a).is_empty();
        if wrong || !missing(&a).is_empty() {
            self.draft.tab.set(0);
            self.refresh_form();
            if wrong {
                self.app.invoke_to_form_name()
            } else {
                self.app.invoke_to_form_does()
            }
            return false;
        }
        a.notes.iter_mut().for_each(|n| *n = n.trim().into());
        a.notes.retain(|n| !n.is_empty());
        let (new, name) = (a.id == 0, a.name.clone());
        let mut agents = self.agents().borrow_mut();
        let id = if new {
            agents.add(a)
        } else {
            let id = a.id;
            // It may have worked meanwhile: where it stopped is not on this page, unless they forgot it here.
            if let Some(there) = agents.get_mut(id) {
                let (last, day) = if a.last.is_empty() { (vec![], a.day) } else { (there.last.clone(), there.day) };
                *there = Agent { last, day, ..a }
            }
            id
        };
        let saved = agents.get(id).cloned();
        drop(agents);
        self.save_agents();
        self.show_agents();
        self.refresh_chosen();
        if !tells {
            return true;
        }
        if new {
            self.app.set_page(Page::Agents)
        } else if let Some(saved) = saved {
            let tab = self.draft.tab.get();
            self.open_form(saved);
            self.draft.tab.set(tab);
            self.refresh_form()
        }
        let says = if new { format!("{name} is ready") } else { "Saved".into() };
        self.toast_with(&says, "Try it", move |h| {
            if h.busy() {
                return h.app.set_page(Page::Home);
            }
            h.start_over();
            h.choose_agent(id);
            h.app.set_page(Page::Home)
        });
        true
    }
    fn delete_agent(&self) {
        let id = self.draft.was.borrow().id;
        self.agents().borrow_mut().all.retain(|a| a.id != id);
        self.forget_plans_of(id);
        self.refresh_chosen();
        self.save_agents();
        self.show_agents();
        self.app.set_page(Page::Agents)
    }
    /// Goes on to something else, once it is clear what becomes of the draft.
    pub fn leave_form(&self, then: impl FnOnce(&Home) + Clone + 'static) {
        if self.app.get_page() != Page::Agent || !self.is_changed() {
            return then(self);
        }
        let was = self.draft.was.borrow().clone();
        let (title, text) = if was.id == 0 {
            ("Keep this new agent?".to_string(), "It is not saved yet.")
        } else {
            (format!("Save the changes to {}?", was.name), "Otherwise it stays as it was.")
        };
        let also = then.clone();
        let keep: Act = Box::new(move |h| {
            if h.save_form(false) {
                also(h)
            }
        });
        self.question(&title, text, [("Don't save", Box::new(move |h| then(h))), ("Save", keep)])
    }
}

fn missing(a: &Agent) -> String {
    if a.ready.is_empty() && a.does.is_empty() {
        "Say what it does.".into()
    } else {
        String::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_name_is_one_word_that_nobody_has() {
        assert_eq!(wrong_name("Orders", "", false), "");
        assert!(wrong_name("", "", false).starts_with("Give"));
        assert!(wrong_name("My orders", "", false).starts_with("One word"));
        assert_eq!(wrong_name("Bank 2", "Bank 2", false), "");
        assert!(wrong_name("Writer", "", true).contains("called Writer"));
    }
    #[test]
    fn places_are_told_apart_by_commas() {
        assert_eq!(parts(" Word, ,example.com,"), ["Word", "example.com"]);
        assert!(missing(&Agent::default()).starts_with("Say") && missing(&Agent::from_ready(&READY[0])).is_empty());
    }
}
