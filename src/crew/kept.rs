//! Programs the person asked starfall to stay out of. It asks nothing by default: naming a program to work in is
//! their yes. This list is for the few it must never touch, such as a bank or a password manager.
use crate::machine::desktop::{program_of, title, Window};
use std::sync::Mutex;

static OUT: Mutex<Vec<String>> = Mutex::new(Vec::new());

/// The person's list, from settings.
pub fn keep_out(names: &[String]) {
    *OUT.lock().unwrap() = names.iter().map(|n| n.trim().to_lowercase()).filter(|n| !n.is_empty()).collect()
}

/// The name on the list these words are about, if any.
pub(super) fn listed(words: &str) -> Option<String> {
    let words = words.to_lowercase();
    OUT.lock().unwrap().iter().find(|n| words.contains(n.as_str())).cloned()
}

/// The name on the list this window belongs to, by its program or its title.
pub(super) fn window_listed(w: Window) -> Option<String> {
    if w == 0 {
        return None;
    }
    listed(program_of(w).trim_end_matches(".exe")).or_else(|| listed(&title(w)))
}

/// What the AI is told when it reaches for one.
pub(super) fn refusal(name: &str) -> String {
    format!(
        "the person asked starfall to stay out of {name}. Do not use it or find a way around it: tell them in done, and \
         that they can take it off the list in Settings"
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_listed_name_is_found_in_any_case() {
        keep_out(&["  Bank ".into(), "".into(), "1Password".into()]);
        assert_eq!(listed("Open my BANK app"), Some("bank".into()));
        assert_eq!(listed("1password"), Some("1password".into()));
        assert_eq!(listed("Excel"), None);
    }
}
