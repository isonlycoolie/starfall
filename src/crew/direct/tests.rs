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
        [Open("Word".into()), Wait("Blank document".into(), None), press("Blank document")]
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
}
#[test]
fn keys_are_not_taken_for_buttons() {
    assert_eq!(all("press ctrl+shift+n"), [key("ctrl+shift+n")]);
    assert_eq!(all("hit control s"), [key("ctrl+s")]);
    assert_eq!(all("press the down arrow"), [key("down")]);
    assert_eq!(all("press the Home key"), [key("home")]);
    assert_eq!(all("press Home"), [press("Home")]);
    assert_eq!(all("copy that and paste it"), [key(&format!("{MAIN}+c")), key(&format!("{MAIN}+v"))]);
}
#[test]
fn text_is_typed_only_when_it_is_surely_the_text() {
    assert_eq!(all(r#"type "salt and pepper, please""#), [Type("salt and pepper, please".into())]);
    assert_eq!(all("type Hello then press enter"), [Type("Hello".into()), key("enter")]);
}
#[test]
fn names_keep_their_own_words() {
    assert_eq!(all("double click on the Report"), [Double(Name("Report".into()))]);
    assert_eq!(all("right-click Sales 2026"), [Right(Name("Sales 2026".into()))]);
    assert_eq!(all(r#"click "Save and close""#), [press("Save and close")]);
    assert_eq!(all("click Order now"), [press("Order now")]);
}
#[test]
fn programs_and_windows_are_found_by_what_people_call_them() {
    assert_eq!(all("open chrome"), [Open("Google Chrome".into())]);
    assert_eq!(all("Open the Word app"), [Open("Word".into())]);
    assert_eq!(all("open paint"), [Open("Paint".into())]);
    assert_eq!(all("switch to Word"), [Use("Report - Word".into())]);
    assert!(all("open the door").is_empty());
}
#[test]
fn of_a_longer_wish_only_the_harmless_beginning_is_done() {
    let begun = |words| after(None, words);
    let word = || vec![Open("Word".into())];
    assert_eq!(begun("open Word and write a short story"), Said { steps: word(), all: false });
    assert_eq!(begun("open Word, click Blank document, write a story"), Said { steps: word(), all: false });
    assert_eq!(begun("click Send and write a story"), Said { steps: vec![], all: false });
    // It may not be meant after all.
    assert_eq!(begun("open Word, no, I mean the other one"), Said { steps: vec![], all: false });
    assert_eq!(begun("open Word if it is not open yet"), Said { steps: vec![], all: false });
}
#[test]
fn again_repeats_what_was_done_last() {
    assert_eq!(after(Some(&Scroll(15)), "more").steps, [Scroll(15)]);
    assert_eq!(after(Some(&key("enter")), "Again!").steps, [key("enter")]);
    assert!(after(Some(&key("enter")), "more").steps.is_empty());
    assert!(after(None, "again").steps.is_empty());
}
