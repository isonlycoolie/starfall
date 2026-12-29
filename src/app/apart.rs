//! What starfall stays out of: the page with the list, and the small window that adds to it.
use super::home::{on_window, Home};
use super::{Apart, Page};
use crate::crew::site_of;
use crate::machine::desktop::programs;
use crate::machine::run::choose_program;
use slint::{ModelRc, VecModel};
use std::cell::RefCell;

/// More than one looks through. The rest is found by writing.
const MOST: usize = 120;
const OFTEN: [&str; 3] = ["1Password", "Banking", "Photos"];

/// How it is drawn: a place in `Kinds.icons` of apart.slint, and words that names of the kind have in them.
const APP: i32 = 0;
const WEB: i32 = 1;
const KINDS: [(i32, &[&str]); 8] = [
    (2, &["password", "bitwarden", "lastpass", "keepass", "keychain", "authenticator"]),
    (3, &["bank", "pay", "wallet", "money"]),
    (4, &["excel", "sheets", "numbers", "calc"]),
    (5, &["outlook", "mail", "thunderbird"]),
    (6, &["photo", "picture", "image", "gallery"]),
    (7, &["whatsapp", "telegram", "signal", "messenger", "messages", "chat", "slack", "teams", "discord"]),
    (WEB, &["chrome", "edge", "firefox", "safari", "opera", "brave", "browser"]),
    (8, &["word", "note", "docs", "pages"]),
];

#[derive(Default)]
pub struct Aparts {
    /// What is installed here, once it was looked for.
    programs: RefCell<Vec<String>>,
    written: RefCell<String>,
}

fn kind(name: &str) -> i32 {
    let name = name.to_lowercase();
    KINDS.iter().find(|(_, words)| words.iter().any(|w| name.contains(w))).map_or(APP, |(k, _)| *k)
}
fn has(all: &[String], name: &str) -> bool {
    all.iter().any(|n| n.eq_ignore_ascii_case(name))
}
fn model(all: Vec<Apart>) -> ModelRc<Apart> {
    ModelRc::new(VecModel::from(all))
}

/// What the small window offers for these words: a website, or programs by a part of their name.
fn found(words: &str, programs: &[String], out: &[String], sites: &[String]) -> Vec<Apart> {
    let words = words.trim();
    let site = site_of(words);
    if !site.is_empty() {
        let (out, note) = (has(sites, &site), "Website, with all its pages".into());
        return vec![Apart { name: site.into(), kind: WEB, note, out }];
    }
    // Their own ones first, then what is installed.
    let own = out.iter().rev().filter(|n| !has(programs, n));
    let part = words.to_lowercase();
    let all = own.chain(programs).filter(|n| n.to_lowercase().contains(&part));
    let one = |n: &String| Apart { name: n.into(), kind: kind(n), out: has(out, n), ..Apart::default() };
    let mut found: Vec<Apart> = all.take(MOST).map(one).collect();
    if !words.is_empty() && !found.iter().any(|a| a.name.eq_ignore_ascii_case(words)) {
        found.push(Apart { name: words.into(), note: "Add it by this name".into(), ..Apart::default() })
    }
    found
}

impl Home {
