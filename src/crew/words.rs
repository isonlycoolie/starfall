//! An action the way one person would tell it to another: what it brings them, never the machinery behind it.
use super::action::{Action, Target};
use crate::feed::{cut, Known};

const SHORT: usize = 42;

fn named(t: &Target, known: &Known) -> Option<String> {
    let name = match t {
        Target::Name(n) => n.clone(),
        Target::Id(id) => known.get(*id).map(|c| c.name.clone()).filter(|n| !n.trim().is_empty())?,
        Target::At(..) | Target::Seen(..) => return None,
    };
    Some(cut(&name, SHORT))
}

pub(super) fn in_words(a: &Action, known: &Known) -> String {
    let on = |verb: &str, t: &Target, or: &str| format!("{verb} {}", named(t, known).unwrap_or(or.into()));
    match a {
        Action::Open(name) => format!("Opening {}", cut(name, SHORT)),
        Action::Use(name) => format!("Going to {}", cut(name, SHORT)),
        Action::Press(t) | Action::Double(t) | Action::Right(t) => on("Pressing", t, "a spot"),
        Action::Hover(t) => on("Pointing at", t, "a spot"),
        Action::Set(t, _) => on("Filling in", t, "a field"),
        Action::Check(t, true) => on("Turning on", t, "a switch"),
        Action::Check(t, false) => on("Turning off", t, "a switch"),
        Action::Pick(_, option) => format!("Choosing {}", cut(option, SHORT)),
        Action::Stream(..) => "Watching how it moves".into(),
        Action::Watch(_) => "Watching for you".into(),
        Action::Type(text) => format!("Typing {}", cut(&text.replace(['\t', '\n'], " "), SHORT)),
        Action::Key(_) => "On it".into(),
        Action::Drag(_) => "Drawing it in".into(),
        Action::Hold(..) | Action::LetGo(_) | Action::Move(..) | Action::Play(_) => "At the controls".into(),
        Action::Scroll(_) | Action::ScrollTo(..) => "Scrolling".into(),
        Action::Select(..) => "Marking the words".into(),
        Action::Read(..) => "Reading it through".into(),
        Action::Pause(_) | Action::Exactly(_) => "Letting it settle".into(),
        Action::Wait(words, _) => format!("Waiting for {}", cut(words.split('|').next().unwrap_or(""), SHORT)),
        Action::Gone(..) => "Letting it finish".into(),
        Action::Expect(..) => "Making sure it came out right".into(),
        Action::Find(words) => format!("Looking for {}", cut(words.split('|').next().unwrap_or(""), SHORT)),
        Action::Look => "Taking a look".into(),
        Action::See(_) => "Taking a closer look".into(),
        Action::Also(_) => "Getting a second pair of hands".into(),
        Action::Plan(_) => "Working out the best way".into(),
        Action::Step(_, None) => "That part is done".into(),
        Action::Step(_, Some(_)) => "Changing course a little".into(),
        Action::Remember(..) => "Keeping that in mind".into(),
        Action::Price(_) => "Checking the price".into(),
        Action::Schedule(..) => "Setting the time".into(),
        Action::Schedules => "Looking at the schedule".into(),
        Action::Unschedule(_) => "Clearing the schedule".into(),
        Action::Again(_) => "Setting the next look".into(),
        Action::Show(Some(m)) if !m.words.is_empty() => m.words.clone(),
        Action::Show(_) => "Showing you".into(),
        Action::Yours(what) => what.clone(),
        Action::Lesson(..) => "Getting the board ready".into(),
        Action::Reflex(_) => "Ready to act the moment it happens".into(),
        Action::Board => "Watching you think".into(),
        Action::Join => "Bringing it all together".into(),
        Action::Ask(..) => "Asking you".into(),
        Action::Done(_) => "Putting on the finishing touches".into(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn steps_read_like_sentences() {
        let say = |line: &str| in_words(&Action::read(line).unwrap().unwrap(), &Known::default());
        assert_eq!(say(r#"open "Excel""#), "Opening Excel");
        assert_eq!(say(r#"check "Dark mode" on"#), "Turning on Dark mode");
        assert_eq!(say(r#"type "Fruit\tPrice\n""#), "Typing Fruit Price");
        assert_eq!(say(r#"wait "Saved|Done""#), "Waiting for Saved");
        assert_eq!(say("press 99"), "Pressing a spot");
    }
}
