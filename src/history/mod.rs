//! What the person asked before, with the answers. Locked, on this computer only, and gone when they say so.
mod day;

pub use day::{now, when};

use crate::feed::cut;
use crate::locked::{Found, Locked};
use crate::machine::secret;
use serde_json::{json, Value};
use std::path::Path;

/// So many conversations, so much of each, and so many letters of one answer.
const MOST: usize = 300;
const LINES: usize = 200;
const LETTERS: usize = 12_000;
/// All of them together, in letters. The oldest go first.
const ROOM: usize = 4_000_000;
/// A title is as long as one reads at a glance.
const TITLE: usize = 58;

const FILE: Locked = Locked { name: "history", lock: secret::seal, unlock: secret::unseal };

/// One of the two said something.
#[derive(Clone, Default, PartialEq, Debug)]
pub struct Said {
    pub mine: bool,
    pub text: String,
    pub note: String,
    /// The agent that answered, and its look.
    pub who: String,
    pub look: usize,
    /// 1 was right, -1 was not.
    pub liked: i32,
}

#[derive(Clone, Default, PartialEq, Debug)]
pub struct Past {
    pub id: u64,
    pub title: String,
    pub agent: String,
    /// Seconds since 1970, when something was last said.
    pub at: u64,
    pub said: Vec<Said>,
}

impl Past {
    fn size(&self) -> usize {
        self.said.iter().map(|s| s.text.len() + s.note.len()).sum()
    }
    fn holds(&self, words: &str) -> bool {
        let has = |s: &str| s.to_lowercase().contains(words);
        has(&self.title) || has(&self.agent) || self.said.iter().any(|s| has(&s.text))
    }
    /// What they asked, each with its answer, as an AI is told of it.
    pub fn told(&self) -> Vec<(String, String)> {
        let mut all: Vec<(String, String)> = vec![];
        for s in &self.said {
            match all.last_mut() {
                _ if s.mine => all.push((s.text.clone(), String::new())),
                Some((_, answer)) if answer.is_empty() => *answer = s.text.clone(),
                Some((_, answer)) => *answer += &format!("\n{}", s.text),
                None => {}
            }
        }
        all
    }
}

/// The first words of it, without who they were for.
pub fn title(words: &str) -> String {
    let words = words.split_whitespace().collect::<Vec<_>>().join(" ");
    let words = match words.split_once(' ') {
        Some((first, rest)) if first.starts_with('@') => rest.to_string(),
        _ => words,
    };
    if words.chars().count() <= TITLE + 2 {
        return words;
    }
    let end = words.char_indices().nth(TITLE).map_or(words.len(), |(i, _)| i);
    format!("{}…", words[..end].trim_end())
}

#[derive(Clone, Default)]
pub struct History {
    /// The newest first.
    pub all: Vec<Past>,
    closed: bool,
}

impl History {
    pub fn load() -> History {
        FILE.file().map_or_else(History::default, |f| History::read(&f))
    }
    fn read(file: &Path) -> History {
        match FILE.read(file) {
            Found::Open(v) => History::from(&v),
            Found::Nothing => History::default(),
            Found::Closed => History { closed: true, ..History::default() },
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
    /// What is on the disk could be opened, so this is all there is.
    pub fn can_be_kept(&self) -> bool {
        !self.closed
    }
    /// One that begins now.
    pub fn begin(&mut self, words: &str, agent: &str) -> u64 {
        let id = self.all.iter().map(|p| p.id).max().unwrap_or(0) + 1;
        self.all.insert(0, Past { id, title: title(words), agent: agent.into(), at: now(), said: vec![] });
        id
    }
    pub fn get(&self, id: u64) -> Option<&Past> {
        self.all.iter().find(|p| p.id == id)
    }
    /// What was said in it by now. Something new brings it to the top.
    pub fn keep(&mut self, id: u64, mut said: Vec<Said>) {
        let Some(at) = self.all.iter().position(|p| p.id == id) else { return };
        said.drain(..said.len().saturating_sub(LINES));
        said.iter_mut().for_each(|s| s.text = cut(&s.text, LETTERS));
        if said.len() > self.all[at].said.len() {
            self.all[at].at = now();
            let newest = self.all.remove(at);
            self.all.insert(0, newest)
        }
        if let Some(p) = self.all.iter_mut().find(|p| p.id == id) {
            p.said = said
        }
        let mut room = ROOM;
        let fits = |p: &&Past| {
            let fits = p.size() <= room;
            room = room.saturating_sub(p.size());
            fits
        };
        let many = self.all.iter().take_while(fits).count();
        self.all.truncate(many.clamp(1, MOST))
    }
    /// Those with these words in them.
    pub fn with(&self, words: &str) -> Vec<&Past> {
        let words = words.trim().to_lowercase();
        self.all.iter().filter(|p| words.is_empty() || p.holds(&words)).collect()
    }
    fn to_json(&self) -> Value {
        let line = |s: &Said| json!({ "mine": s.mine, "text": s.text, "note": s.note, "who": s.who, "look": s.look, "liked": s.liked });
        let one = |p: &Past| {
            let said: Vec<Value> = p.said.iter().map(line).collect();
            json!({ "id": p.id, "title": p.title, "agent": p.agent, "at": p.at, "said": said })
        };
        self.all.iter().map(one).collect()
    }
}

impl From<&Value> for History {
    fn from(v: &Value) -> History {
        let text = |v: &Value, key: &str| v[key].as_str().unwrap_or_default().to_string();
        let list = |v: &Value| v.as_array().cloned().unwrap_or_default();
        let line = |v: &Value| Said {
            mine: v["mine"] == true,
            text: text(v, "text"),
            note: text(v, "note"),
            who: text(v, "who"),
            look: v["look"].as_u64().unwrap_or(0) as usize,
            liked: v["liked"].as_i64().unwrap_or(0) as i32,
        };
        let one = |v: &Value| Past {
            id: v["id"].as_u64().unwrap_or(0),
            title: text(v, "title"),
            agent: text(v, "agent"),
            at: v["at"].as_u64().unwrap_or(0),
            said: list(&v["said"]).iter().map(line).collect(),
        };
        History { all: list(v).iter().map(one).collect(), closed: false }
    }
}

#[cfg(test)]
mod tests;
