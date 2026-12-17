use super::steps::one_of;
use super::*;
use crate::crew::action::{Action::*, Target::Name};
use crate::machine::keys::MAIN;

const PROGRAMS: [&str; 5] = ["Word", "Google Chrome", "Excel", "Paint", "Paint 3D"];
const WINDOWS: [&str; 2] = ["Report - Word", "Inbox - Mail"];

fn after(last: Option<&Action>, words: &str) -> Said {
    let find = |all: &[&str], said: &str| one_of(all.iter().map(|s| s.to_string()), said);
    read(words, last, &Around { program: &|n| find(&PROGRAMS, n), window: &|n| find(&WINDOWS, n) })
}
/// All of it, or nothing if the AI is needed.
fn all(words: &str) -> Vec<Action> {
    let said = after(None, words);
    if said.all {
        said.steps
    } else {
        vec![]
    }
}
fn press(name: &str) -> Action {
    Press(Name(name.into()))
}
fn key(combo: &str) -> Action {
    Key(combo.into())
}

#[test]
fn scrolling_in_every_way_people_say_it() {
    for (words, lines) in [
        ("scroll down", -5),
        ("Scroll up.", 5),
        ("scroll", -5),
        ("Can you please scroll down a bit?", -2),
        ("scroll down a lot", -15),
        ("scroll up three times", 15),
        ("scroll down 12 lines", -12),
        ("scroll down two pages", -20),
        ("scroll to the top", 300),
        ("go all the way to the bottom", -300),
        ("page down", -5),
    ] {
        assert_eq!(all(words), [Scroll(lines)], "{words}");
    }
}
#[test]
fn several_things_in_one_sentence() {
    assert_eq!(
        all("wait, click Save, then press enter and then scroll down"),
        [press("Save"), key("enter"), Scroll(-5)]
    );
    assert_eq!(all("Wait click Next and scroll down"), [press("Next"), Scroll(-5)]);
    assert_eq!(all("scroll down, wait two seconds, scroll up"), [Scroll(-5), Pause(2000), Scroll(5)]);
    assert_eq!(
        all("open Word. Wait for Blank document to appear. Click Blank document."),
        [Open("Word".into()), Wait("Blank document".into()), press("Blank document")]
    );
    assert_eq!(all("scroll down and again"), [Scroll(-5), Scroll(-5)]);
}
#[test]
fn one_unclear_part_leaves_all_of_it_to_the_ai() {
    for words in [
        "click Save and tell me what it says",
        "scroll down to the comments",
        "click it",
        "click the second link",
        "click Save and close",
        "click copy and paste",
        "type a poem about cats",
        "type my name",
        "undo that",
        "go back",
        "what is on the screen?",
        "wait",
        "",
        "no, click Cancel",
    ] {
        assert!(all(words).is_empty(), "{words}");
    }
