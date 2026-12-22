//! The person's own agents: someone for one kind of work, who learns how they like it and goes on where it stopped.
//! Kept on this computer, locked, and told only to the AI of the person, when that agent works.
mod ready;

pub use ready::{Ready, READY};

use crate::crew::Role;
use crate::feed::cut;
use crate::machine::{run::keeps, secret};
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

/// What was asked and answered last, so many times back, and so many letters of each.
const RECENT: usize = 6;
const LETTERS: usize = 300;

#[derive(Clone, Default, PartialEq, Debug)]
pub struct Agent {
    pub id: u64,
    pub name: String,
    /// In the person's words.
    pub does: String,
    pub places: String,
    /// Before each thing it sends.
    pub asks: bool,
    pub notes: Vec<String>,
    /// Where it stopped: what they asked and what it said.
    pub last: Vec<(String, String)>,
    /// Days since 1970.
    pub day: u64,
    /// The one of ours it was made from. Its craft comes with starfall and gets better with it.
    pub ready: String,
}

fn today() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs() / 86_400)
}

/// How long ago, as one says it.
fn ago(days: u64) -> String {
    match days {
        0 => "today".into(),
        1 => "yesterday".into(),
        n => format!("{n} days ago"),
    }
}

impl Agent {
    pub fn from_ready(r: &Ready) -> Agent {
        Agent { name: r.name.into(), does: String::new(), asks: true, ready: r.key.into(), ..Agent::default() }
    }
    pub fn craft(&self) -> Option<&'static Ready> {
        READY.iter().find(|r| r.key == self.ready)
    }
    /// `goes_on` from where it stopped, or begins anew. It knows the person either way.
    pub fn role(&self, goes_on: bool) -> Role {
        let craft = self.craft().map(|r| r.craft).unwrap_or_default();
        let said = |(they, it): &(String, String)| format!("they: {they}\nyou: {it}\n");
        let last: String = self.last.iter().filter(|_| goes_on).map(said).collect();
        Role {
            name: self.name.clone(),
            how: format!("{craft}{}", self.does),
            places: self.places.clone(),
            asks: self.asks,
            notes: self.notes.clone(),
            last: if last.is_empty() { last } else { format!("({}) {last}", self.stopped()) },
        }
    }
    pub fn stopped(&self) -> String {
        ago(today().saturating_sub(self.day))
    }
    /// A job ended. `anew`: what was before belongs to something else.
    pub fn ended(&mut self, asked: &str, said: &str, anew: bool) {
        if anew {
            self.last.clear()
        }
        self.last.push((cut(asked, LETTERS), cut(said, LETTERS)));
        let over = self.last.len().saturating_sub(RECENT);
        self.last.drain(..over);
        self.day = today()
    }
}

