//! What one piece means, if it is something that needs no thinking. Anything in doubt means nothing here: then the AI
//! gets it, which is slower but understands.
use super::pieces::{after, before};
use super::Around;
use crate::crew::action::{Action, Target};
use crate::machine::keys;

/// Lines: usually, a little, a lot, a page, and as far as it goes.
const USUAL: i32 = 5;
const LITTLE: i32 = 2;
const LOT: i32 = 15;
const PAGE: i32 = 10;
const FAR: i32 = 300;

pub(super) fn step(said: &str, last: Option<&Action>, around: &Around) -> Option<Action> {
    again(said, last)
        .or_else(|| scroll(said))
        .or_else(|| pause(said))
        .or_else(|| keys(said))
        .or_else(|| press(said))
        .or_else(|| write(said))
        .or_else(|| go(said, around))
}

pub(super) fn number(word: &str) -> Option<i32> {
    const WORDS: [&str; 11] = ["zero", "one", "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten"];
    let named = WORDS.iter().position(|w| *w == word).map(|n| n as i32);
    named.or_else(|| word.parse().ok()).filter(|n| (1..=100).contains(n))
}

fn again(said: &str, last: Option<&Action>) -> Option<Action> {
    let said = said.to_lowercase();
    let more = ["more", "a bit more", "a little more", "keep going", "keep scrolling", "scroll more", "scroll again"];
    let same = ["again", "once more", "one more time", "do it again", "do that again", "same again"];
    let last = last?;
    let fits = match last {
        Action::Scroll(_) => more.contains(&said.as_str()) || same.contains(&said.as_str()),
        Action::Key(_) | Action::Press(_) => same.contains(&said.as_str()),
        _ => false,
    };
    fits.then(|| last.clone())
}

fn scroll(said: &str) -> Option<Action> {
    let scrolls = after(said, &["scroll"]);
    let rest = scrolls.or_else(|| after(said, &["go", "page"]))?.to_lowercase();
    let (mut way, mut far, mut lines, mut many, mut unit) = (0, 0, USUAL, None, USUAL);
    for word in rest.split_whitespace() {
        match word {
            "down" | "downwards" => way = -1,
            "up" | "upwards" => way = 1,
            "top" => far = FAR,
            "bottom" | "end" => far = -FAR,
            "bit" | "little" | "slightly" => lines = LITTLE,
            "lot" | "lots" => lines = LOT,
            "line" | "lines" => unit = 1,
            "pages" | "screens" => unit = PAGE,
            "time" | "times" | "page" | "a" | "the" | "this" | "it" | "by" | "to" | "all" | "way" | "now" | "more"
            | "further" | "of" => {}
            // Any other word names a place, and that has to be looked for.
            other => many = Some(number(other)?),
        }
    }
    if far != 0 {
        return Some(Action::Scroll(far));
    }
    if way == 0 {
        scrolls?;
        way = -1
    }
    Some(Action::Scroll(way * many.map_or(lines, |n| n * unit).min(FAR)))
}

fn pause(said: &str) -> Option<Action> {
    let rest = after(said, &["wait for", "wait", "pause for", "pause"])?.to_lowercase();
    if let [many, "second" | "seconds" | "sec" | "secs" | "moment"] = rest.split_whitespace().collect::<Vec<_>>()[..] {
        let many = if many == "a" { 1 } else { number(many)? };
        return Some(Action::Pause(many.min(30) as u64 * 1000));
    }
    let comes = ["to appear", "to open", "to load", "to show up", "appears", "opens", "loads", "shows up", "is there"];
    let what = before(after(said, &["wait for", "wait until", "wait till"])?, &comes)?;
    name(what).map(|w| Action::Wait(w, None))
}

fn short(key: &str) -> &str {
    match key {
        "control" => "ctrl",
        "command" => "cmd",
        "windows" => "win",
        "escape" => "esc",
        "return" => "enter",
        key => key,
    }
}

/// Shortcuts that are the same in every program.
fn keys(said: &str) -> Option<Action> {
    let plain = before(said, &["it", "this", "that"]).unwrap_or(said).to_lowercase();
    let letter = match plain.as_str() {
        "copy" => Some('c'),
        "paste" => Some('v'),
        "cut" => Some('x'),
        "select all" | "select everything" => Some('a'),
        "save" => Some('s'),
        _ => None,
    };
    if let Some(letter) = letter {
        return Some(Action::Key(format!("{}+{letter}", keys::MAIN)));
    }
    let rest = after(said, &["press", "hit", "push"])?.to_lowercase().replace('+', " ");
    let rest = rest.replace("page up", "pageup").replace("page down", "pagedown").replace("space bar", "space");
    let is_key = |w: &&str| matches!(*w, "key" | "keys" | "arrow");
    let sure = rest.split_whitespace().any(|w| is_key(&w));
    let all: Vec<&str> = rest.split_whitespace().filter(|w| *w != "the" && !is_key(w)).map(short).collect();
    let held = |w: &&str| matches!(*w, "ctrl" | "cmd" | "alt" | "option" | "shift" | "win");
    let (key, with) = all.split_last()?;
    // Letters are keys on every keyboard, so what was said means the same before its layout is known.
    let letter = |k: &str| k.len() == 1 && k.as_bytes()[0].is_ascii_alphanumeric();
    let known = |k: &&str| letter(k) || keys::named(k).is_some();
    // "Press home" may as well be a tab called Home.
    let clear = sure || !with.is_empty() || matches!(*key, "enter" | "esc" | "tab" | "backspace");
    let right = clear && !held(key) && with.iter().all(held) && all.iter().all(known);
    right.then(|| Action::Key(all.join("+")))
}

fn press(said: &str) -> Option<Action> {
    type Make = fn(Target) -> Action;
    let ways: [(&[&str], Make); 3] = [
        (&["double click", "double-click"], Action::Double),
        (&["right click", "right-click"], Action::Right),
        (&["click", "press", "tap", "hit", "push"], Action::Press),
    ];
    let (rest, make) = ways.iter().find_map(|(verbs, make)| after(said, verbs).map(|rest| (rest, make)))?;
    let rest = after(rest, &["on"]).unwrap_or(rest);
    name(rest).map(|n| make(Target::Name(n)))
}

/// Only what is surely meant letter by letter: "type a poem" is a wish, not a text.
fn write(said: &str) -> Option<Action> {
    let rest = after(said, &["type"])?;
    if let Some(text) = rest.strip_prefix('"').and_then(|r| r.strip_suffix('"')) {
        return (!text.is_empty() && !text.contains('"')).then(|| Action::Type(text.into()));
    }
    (!rest.contains(' ')).then(|| name(rest))?.map(Action::Type)
}

fn go(said: &str, around: &Around) -> Option<Action> {
    if let Some(window) = after(said, &["switch to", "go back to"]) {
        return (around.window)(&name(window)?).map(Action::Use);
    }
    let rest = name(after(said, &["open up", "open", "launch", "start"])?)?;
    let rest = after(&rest, &["app", "program"]).unwrap_or(&rest);
    let rest = before(rest, &["app", "application", "program"]).unwrap_or(rest);
    (around.program)(rest).map(Action::Open)
}

/// What something is called, if these words are a name at all and do not only point at it.
fn name(said: &str) -> Option<String> {
    let said = said.trim();
    if let Some(quoted) = said.strip_prefix('"').and_then(|r| r.strip_suffix('"')) {
        return (!quoted.trim().is_empty() && !quoted.contains('"')).then(|| quoted.trim().into());
    }
    let said = after(said, &["the"]).unwrap_or(said);
    let first = said.split_whitespace().next()?.to_lowercase();
    let points = [
        "it",
        "this",
        "that",
        "these",
        "those",
        "there",
        "here",
        "them",
        "him",
        "her",
        "first",
        "second",
        "third",
        "last",
        "another",
        "any",
        "each",
        "every",
        "both",
        "my",
        "your",
        "his",
        "their",
        "our",
        "what",
        "whatever",
        "where",
        "something",
        "everything",
        "a",
        "an",
        "some",
        "one",
    ];
    let is_name = !points.contains(&first.as_str()) && said.split_whitespace().count() <= 6 && !said.contains('"');
    is_name.then(|| said.into())
}

/// The one among these that is meant: called exactly that, or the only one with those words in it.
pub(super) fn one_of(all: impl Iterator<Item = String>, said: &str) -> Option<String> {
    let low = said.to_lowercase();
    let mut all: Vec<String> = all.collect();
    if let Some(exact) = all.iter().find(|a| a.to_lowercase() == low) {
        return Some(exact.clone());
    }
    let apart =
        |a: &str| format!(" {} ", a.to_lowercase().split(|c: char| !c.is_alphanumeric()).collect::<Vec<_>>().join(" "));
    all.retain(|a| apart(a).contains(&format!(" {low} ")));
    all.sort();
    all.dedup();
    if all.len() == 1 {
        all.pop()
    } else {
        None
    }
}
