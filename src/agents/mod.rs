//! The person's own agents: someone for one kind of work, who learns how they like it and goes on where it stopped.
//! Kept on this computer, locked, and told only to the AI of the person, when that agent works.
mod ready;

pub use ready::{Idea, Ready, READY};

use crate::crew::Role;
use crate::feed::cut;
use crate::locked::{Found, Locked};
use crate::machine::secret;
use serde_json::{json, Value};
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

/// What was asked and answered last, so many times back, and so many letters of each.
const RECENT: usize = 6;
const LETTERS: usize = 300;
/// So many dolls there are to choose from.
pub const LOOKS: usize = 8;

const FILE: Locked = Locked { name: "agents", lock: secret::lock_all, unlock: secret::unlock_all };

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
    /// Which of the dolls it is.
    pub look: usize,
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
        let look = READY.iter().position(|o| o.key == r.key).unwrap_or(0);
        Agent { name: r.name.into(), asks: true, ready: r.key.into(), look, ..Agent::default() }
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
            alone: None,
            cut: false,
            looks: false,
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

#[derive(Default)]
pub struct Agents {
    pub all: Vec<Agent>,
    /// They are there, but the person did not let us open them. Then nothing may be written over them.
    closed: bool,
}

impl Agents {
    /// Ours are there from the start.
    fn first() -> Agents {
        let mut all = Agents::default();
        for r in &READY {
            all.add(Agent::from_ready(r));
        }
        all
    }
    pub fn load() -> Agents {
        FILE.file().map_or_else(Agents::first, |f| Agents::read(&f))
    }
    fn read(file: &Path) -> Agents {
        match FILE.read(file) {
            Found::Open(v) => Agents::from(&v),
            Found::Nothing => Agents::first(),
            Found::Closed => Agents { closed: true, ..Agents::first() },
        }
    }
    pub fn save(&self) -> std::io::Result<()> {
        self.write(&FILE.file().ok_or(std::io::ErrorKind::NotFound)?)
    }
    fn write(&self, file: &Path) -> std::io::Result<()> {
        if self.closed {
            return Err(std::io::ErrorKind::PermissionDenied.into());
        }
        FILE.write(file, &self.to_json())
    }
    pub fn add(&mut self, mut agent: Agent) -> u64 {
        agent.id = self.all.iter().map(|a| a.id).max().unwrap_or(0) + 1;
        agent.name = self.free_name(&agent.name, agent.id);
        self.all.push(agent);
        self.all.last().map_or(0, |a| a.id)
    }
    /// Two of one name could not be told apart by it.
    fn free_name(&self, name: &str, id: u64) -> String {
        let other = |n: usize| if n < 2 { name.to_string() } else { format!("{name} {n}") };
        (1..).map(other).find(|n| !self.is_taken(n, id)).unwrap_or_default()
    }
    /// Another one than this has the name.
    pub fn is_taken(&self, name: &str, id: u64) -> bool {
        self.all.iter().any(|a| a.id != id && a.name.to_lowercase() == name.to_lowercase())
    }
    /// The first doll that none of them is yet.
    pub fn free_look(&self) -> usize {
        (0..LOOKS).find(|l| self.all.iter().all(|a| a.look != *l)).unwrap_or(LOOKS - 1)
    }
    pub fn get(&self, id: u64) -> Option<&Agent> {
        self.all.iter().find(|a| a.id == id)
    }
    pub fn get_mut(&mut self, id: u64) -> Option<&mut Agent> {
        self.all.iter_mut().find(|a| a.id == id)
    }
    /// Who "@Name do this" is for, and what to do. The longest name counts: there may be a Bank and a Bank 2.
    pub fn called(&self, words: &str) -> Option<(u64, String)> {
        let said = words.trim_start().strip_prefix('@')?;
        let after = |a: &Agent| {
            let (name, rest) = (said.get(..a.name.len())?, &said[a.name.len()..]);
            let ends = rest.chars().next().is_none_or(|c| !c.is_alphanumeric());
            (name.eq_ignore_ascii_case(&a.name) && ends).then_some(rest)
        };
        let all = self.all.iter().filter_map(|a| Some((a, after(a)?)));
        let (agent, rest) = all.max_by_key(|(a, _)| a.name.len())?;
        Some((agent.id, rest.trim_start_matches([',', ':', ' ']).trim().into()))
    }
    /// Those that "@re" may become: a word of the name begins so.
    pub fn like(&self, begun: &str) -> Vec<&Agent> {
        let begun = begun.to_lowercase();
        let fits = |a: &&Agent| a.name.to_lowercase().split_whitespace().any(|w| w.starts_with(&begun));
        self.all.iter().filter(fits).collect()
    }
    fn to_json(&self) -> Value {
        let one = |a: &Agent| {
            json!({
                "id": a.id, "name": a.name, "does": a.does, "places": a.places, "asks": a.asks,
                "notes": a.notes, "last": a.last, "day": a.day, "ready": a.ready, "look": a.look,
            })
        };
        self.all.iter().map(one).collect()
    }
}

impl From<&Value> for Agents {
    fn from(v: &Value) -> Agents {
        let one = |v: &Value| {
            let text = |key: &str| v[key].as_str().unwrap_or_default().to_string();
            Agent {
                id: v["id"].as_u64().unwrap_or(0),
                name: text("name"),
                does: text("does"),
                places: text("places"),
                asks: v["asks"] != false,
                notes: serde_json::from_value(v["notes"].clone()).unwrap_or_default(),
                last: serde_json::from_value(v["last"].clone()).unwrap_or_default(),
                day: v["day"].as_u64().unwrap_or(0),
                ready: text("ready"),
                look: v["look"].as_u64().map_or(LOOKS, |l| l as usize),
            }
        };
        let mut all = Agents { all: v.as_array().into_iter().flatten().map(one).collect(), closed: false };
        // Those from before 0.2 have none yet. Ours get theirs first.
        for i in 0..all.all.len() {
            let ours = READY.iter().position(|r| r.key == all.all[i].ready);
            if let Some(look) = ours.filter(|_| all.all[i].look >= LOOKS) {
                all.all[i].look = look
            }
        }
        for i in 0..all.all.len() {
            if all.all[i].look >= LOOKS {
                all.all[i].look = all.free_look()
            }
        }
        all
    }
}

#[cfg(test)]
mod tests;
