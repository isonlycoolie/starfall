//! An action the way one person would tell it to another.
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
        Action::Watch(_) => "Watching for you".into(),
        Action::Type(text) => format!("Typing {}", cut(&text.replace(['\t', '\n'], " "), SHORT)),
        Action::Key(_) => "Pressing a shortcut".into(),
        Action::Drag(_) => "Drawing".into(),
        Action::Scroll(_) => "Scrolling".into(),
        Action::Pause(_) => "Giving it a moment".into(),
        Action::Wait(words) => format!("Waiting for {}", cut(words.split('|').next().unwrap_or(""), SHORT)),
        Action::Expect(..) => "Making sure".into(),
        Action::Find(words) => format!("Looking for {}", cut(words.split('|').next().unwrap_or(""), SHORT)),
        Action::Look => "Looking".into(),
        Action::See(_) => "Looking at a picture of it".into(),
        Action::Also(_) => "Starting a second worker".into(),
        Action::Plan(steps) => format!("Planning {} steps", steps.len()),
        Action::Step(n, None) => format!("Step {n} is done"),
        Action::Step(n, Some(_)) => format!("Changing step {n}"),
        Action::Join => "Waiting for the other worker".into(),
        Action::Ask(_) => "Asking you".into(),
        Action::Done(_) => "Finishing".into(),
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
