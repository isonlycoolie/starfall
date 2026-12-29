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
