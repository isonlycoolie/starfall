//! Looking something up in a window that is too long to tell in full.
use super::{describe::cut, describe::describe, Control, Kind, Known, Reading};
use crate::machine::Rect;

fn mentions(c: &Control, words: &[String]) -> bool {
    let (name, value) = (c.name.to_lowercase(), c.value.to_lowercase());
    words.iter().any(|w| name.contains(w) || (c.kind != Kind::Link && value.contains(w)))
}

/// "a|b" means either.
pub fn alternatives(words: &str) -> Vec<String> {
    words.to_lowercase().split('|').map(|w| w.trim().to_string()).filter(|w| !w.is_empty()).collect()
}

/// Everything that contains the words, each with what follows it.
pub(super) fn matches_for(words: &str, r: &Reading, known: &Known) -> String {
    let (wanted, all) = (alternatives(words), &r.controls);
    let mut found = vec![];
    for (i, c) in all.iter().enumerate().filter(|(_, c)| mentions(c, &wanted)).take(40) {
        let id = known.id_of(c).map(|id| id.to_string()).unwrap_or_default();
        let mut line = format!("{id} {} {}", c.kind.word(), cut(&c.name, 600));
        if c.kind != Kind::Link && !c.value.is_empty() {
            line += &format!(" = {}", cut(&c.value, 600))
        }
        // A short label says little alone: what it labels comes next.
        if c.name.len() < 60 {
            let says = |n: &&Control| {
                matches!(n.kind, Kind::Text | Kind::Link) && !n.name.trim().is_empty() && !c.name.contains(&n.name)
            };
            let after: Vec<String> = all[i + 1..].iter().filter(says).take(4).map(|n| cut(&n.name, 80)).collect();
            if !after.is_empty() {
                line += &format!("  → {}", after.join(" | "))
            }
        }
        found.push(line)
    }
    for passage in r.passages(&wanted, 15) {
        found.push(format!("in the page: … {} …", cut(&passage, 400)))
    }
    let found = if found.is_empty() { "nothing".into() } else { found.join("\n") };
    format!("FOUND for {words:?}:\n{found}")
}

/// What these menus hold under those words. Each carries the way to it as its name.
pub fn in_menus(all: &[Control], words: &str) -> String {
    let wanted = alternatives(words);
    let found: Vec<String> =
        all.iter().filter(|c| mentions(c, &wanted)).take(30).map(|c| describe(c, Rect::default())).collect();
    if found.is_empty() {
        return String::new();
    }
    format!("IN THE CLOSED MENUS, press one by all of its name:\n{}\n", found.join("\n"))
}
