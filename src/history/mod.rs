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
