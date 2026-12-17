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
    name(what).map(Action::Wait)
}

