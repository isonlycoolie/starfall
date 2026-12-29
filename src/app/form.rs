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
        app.on_form_save(|| on_window(|h| {
                h.save_form(true);
            }));
        app.on_form_delete(|| {
            on_window(|h| {
                let title = format!("Delete {}?", h.draft.was.borrow().name);
                let answers: [(&str, Act); 2] =
                    [("Keep it", Box::new(|_| {})), ("Delete", Box::new(|h| h.delete_agent()))];
                h.question(&title, "What it learned goes with it.", answers)
            })
        });
        let ready: Vec<String> = ["Empty"].into_iter().chain(READY.iter().map(|r| r.name)).map(String::from).collect();
        app.set_ready_agents(strings(&ready))
    }

