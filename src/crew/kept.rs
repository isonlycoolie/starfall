//! Programs and websites the person asked starfall to stay out of. It asks nothing by default: naming a program to work in is
//! their yes. This list is for the few it must never touch, such as a bank or a password manager.
use crate::feed::{Control, Kind};
use crate::machine::desktop::{program_of, title, Window};
use std::sync::Mutex;

#[derive(Default)]
struct Out {
    programs: Vec<String>,
    sites: Vec<String>,
}
static OUT: Mutex<Out> = Mutex::new(Out { programs: Vec::new(), sites: Vec::new() });

/// The person's lists, from settings.
pub fn keep_out(programs: &[String], sites: &[String]) {
    let clean = |all: &[String]| all.iter().map(|n| n.trim().to_lowercase()).filter(|n| !n.is_empty()).collect();
    *OUT.lock().unwrap() = Out { programs: clean(programs), sites: clean(sites) }
}

/// The website these words are the address of, without what stands before and after its name. "" if they are none.
pub fn site_of(words: &str) -> String {
    let words = words.trim().to_lowercase();
    let from = ["https://", "http://"].iter().find_map(|p| words.strip_prefix(p)).unwrap_or(&words);
    let name = from.split(['/', '?', '#', ':']).next().unwrap_or_default();
    let name = name.strip_prefix("www.").unwrap_or(name);
    let part = |p: &str| !p.is_empty() && p.chars().all(|c| c.is_alphanumeric() || c == '-');
    let fits = name.contains('.') && name.split('.').all(part) && name.chars().any(char::is_alphabetic);
    if fits {
        name.into()
    } else {
        String::new()
    }
}

/// The website on the list this address belongs to: itself, or a part of it such as mail.example.com.
pub(super) fn address_listed(address: &str) -> Option<String> {
    let there = site_of(address);
    let belongs = |s: &&String| there == **s || there.strip_suffix(s.as_str()).is_some_and(|r| r.ends_with('.'));
    OUT.lock().unwrap().sites.iter().find(belongs).cloned()
}

/// The website on the list that is open here. A page tells its address as its value.
pub(super) fn page_listed(all: &[Control]) -> Option<String> {
    if OUT.lock().unwrap().sites.is_empty() {
        return None;
    }
    all.iter().filter(|c| c.kind == Kind::Doc && c.value.starts_with("http")).find_map(|c| address_listed(&c.value))
}

/// The name on the list these words are about, if any.
pub(super) fn listed(words: &str) -> Option<String> {
    let low = words.to_lowercase();
    let named = OUT.lock().unwrap().programs.iter().find(|n| low.contains(n.as_str())).cloned();
    named.or_else(|| low.split_whitespace().find_map(address_listed))
}

/// The name on the list this window belongs to, by its program or its title.
pub(super) fn window_listed(w: Window) -> Option<String> {
    if w == 0 {
        return None;
    }
    let (program, title) = (program_of(w).to_lowercase(), title(w).to_lowercase());
    let program = program.trim_end_matches(".exe");
    OUT.lock().unwrap().programs.iter().find(|n| is_it(n, program, &title)).cloned()
}

/// "Google Chrome" is the program chrome, and "Microsoft Word" says only Word in its title.
fn is_it(name: &str, program: &str, title: &str) -> bool {
    let without_maker = name.split_once(' ').filter(|(maker, _)| MAKERS.contains(maker)).map(|(_, rest)| rest);
    program.contains(name)
        || title.contains(name)
        || name.split_whitespace().any(|w| w.len() > 3 && w == program)
        || without_maker.is_some_and(|n| title.ends_with(n))
}
const MAKERS: [&str; 4] = ["microsoft", "google", "adobe", "mozilla"];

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
        let _one = ONE.lock().unwrap();
        keep_out(&["  Bank ".into(), "".into(), "1Password".into()], &["example.com".into()]);
        assert_eq!(listed("Open my BANK app"), Some("bank".into()));
        assert_eq!(listed("1password"), Some("1password".into()));
        assert_eq!(listed("https://www.Example.com/home"), Some("example.com".into()));
        assert_eq!(listed("Excel"), None);
        keep_out(&[], &[])
    }
    #[test]
    fn a_website_is_known_by_its_address() {
        for same in ["example.com", "https://www.example.com/a?b", " HTTP://Example.com:80/ "] {
            assert_eq!(site_of(same), "example.com", "{same}");
        }
        for none in ["", "Word", "two words.com", "3.5", "a..b", "my notes. then more"] {
            assert_eq!(site_of(none), "", "{none}");
        }
        let _one = ONE.lock().unwrap();
        keep_out(&[], &["bank.co.tz".into()]);
        assert_eq!(address_listed("https://online.bank.co.tz/login"), Some("bank.co.tz".into()));
        assert_eq!(address_listed("https://mybank.co.tz"), None);
        assert_eq!(address_listed("Write to them about bank.co.tz"), None);
        keep_out(&[], &[])
    }
    #[test]
    fn a_program_is_known_by_its_window() {
        assert!(is_it("google chrome", "chrome", "news - google chrome"));
        assert!(is_it("google chrome", "chrome", ""));
        assert!(is_it("microsoft word", "winword", "letter - word"));
        assert!(!is_it("microsoft word", "excel", "word list - excel"));
        assert!(!is_it("photos", "mspaint", "tree - paint"));
    }
    static ONE: Mutex<()> = Mutex::new(());
}
