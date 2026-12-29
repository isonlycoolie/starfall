//! What one does with an answer: copy it, share it, say if it was right.
use super::home::{on_window, Home};
use super::Message;
use crate::history::title;
use crate::machine::run::{choose_place, show_page};
use slint::{Model, ModelRc, SharedString, Timer, VecModel};
use std::time::Duration;

/// How long it says that it was copied.
const COPIED: Duration = Duration::from_millis(1400);
/// Longer ones would each be a thing of its own on the screen: they stand there at once.
const SOFTLY: usize = 260;
/// A mail program takes only so much from another one.
const MAIL: usize = 1900;

/// The AI is told what the words are about.
const NOT_RIGHT: &str = "\nTHEY SAY YOUR LAST ANSWER WAS NOT RIGHT. This is what was wrong, or what they want instead: do the job again with it.\n";

type Lines = ModelRc<ModelRc<SharedString>>;

/// An answer as its words, line by line, for those that come up one after the other.
pub fn words_of(text: &str) -> (Lines, i32) {
    let count = text.split_whitespace().count();
    if count > SOFTLY {
        return Default::default();
    }
    let line = |l: &str| ModelRc::new(VecModel::from(l.split_whitespace().map(SharedString::from).collect::<Vec<_>>()));
    (ModelRc::new(VecModel::from(text.lines().map(line).collect::<Vec<_>>())), count as i32)
}

/// Letters that mean something else in an address are written as numbers.
fn in_address(text: &str) -> String {
    let one = |b: u8| match b {
        b'a'..=b'z' | b'A'..=b'Z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => (b as char).to_string(),
        b'\n' => "%0D%0A".into(),
        _ => format!("%{b:02X}"),
    };
    text.bytes().map(one).collect()
}
/// A name every system takes for a file.
fn file_name(title: &str) -> String {
    let fits = |c: &char| !c.is_control() && !"\\/:*?\"<>|…".contains(*c);
    let name: String = title.chars().filter(fits).take(60).collect();
    let name = name.trim().trim_end_matches('.');
    if name.is_empty() {
        "starfall".into()
    } else {
        name.into()
    }
}

impl Home {
    pub fn connect_talk(&self) {
        let app = &self.app;
        app.on_copy_message(|i| on_window(move |h| h.copy_message(i as usize)));
        app.on_share(|how| on_window(move |h| h.share(how)));
        app.on_like(|i, n| on_window(move |h| h.like(i as usize, n)));
        app.on_better(|i, words| on_window(move |h| h.better(i as usize, words.trim())));
        app.on_go_on_job(|| on_window(|h| h.go_on()))
    }
    fn change_message(&self, i: usize, how: impl FnOnce(&mut Message)) {
        if let Some(mut m) = self.said.row_data(i) {
            how(&mut m);
            self.said.set_row_data(i, m)
        }
    }

    fn copy_message(&self, i: usize) {
        let Some(m) = self.said.row_data(i) else { return };
        self.app.invoke_copy(m.text);
        self.change_message(i, |m| m.copied = true);
        Timer::single_shot(COPIED, move || on_window(move |h| h.change_message(i, |m| m.copied = false)))
    }
    /// All of it, as one would write it down.
    fn conversation(&self) -> String {
        let one = |m: Message| {
            let who = match m.who.as_str() {
                _ if m.mine => "You",
                "" => "starfall",
                name => name,
            };
            format!("{who}: {}", m.text)
        };
        self.said.iter().filter(|m| !m.text.is_empty()).map(one).collect::<Vec<_>>().join("\n\n")
    }
    fn share(&self, how: i32) {
        let text = self.conversation();
        let first = self.said.iter().find(|m| m.mine).map(|m| title(&m.text)).unwrap_or_default();
        match how {
            0 => {
                self.app.invoke_copy(text.into());
                self.toast("The conversation is copied")
            }
            1 => drop(std::thread::spawn(move || {
                let Some(place) = choose_place(&file_name(&first)) else { return };
                let kept = std::fs::write(place, text.replace('\n', if cfg!(windows) { "\r\n" } else { "\n" }));
                on_window(move |h| {
                    h.toast(if kept.is_ok() { "The file is saved" } else { "It could not be saved there" })
                })
            })),
            _ => {
                let (about, body) = (in_address(&first), in_address(&text));
                if body.len() <= MAIL {
                    return show_page(&format!("mailto:?subject={about}&body={body}"));
                }
                self.app.invoke_copy(text.into());
                show_page(&format!("mailto:?subject={about}"));
                self.toast("It is long, so it is copied. Paste it into the mail.")
            }
        }
    }

    fn like(&self, i: usize, n: i32) {
        self.change_message(i, |m| {
            m.liked = if m.liked == n { 0 } else { n };
            m.asks = m.liked < 0
        });
        self.keep_past()
    }
    /// The agent keeps what they say. Without one it is done again.
    fn better(&self, i: usize, words: &str) {
        let Some(m) = self.said.row_data(i).filter(|_| !words.is_empty()) else { return };
        self.change_message(i, |m| m.asks = false);
        if m.who.is_empty() {
            self.ask(words, NOT_RIGHT)
        } else if self.teach_agent(&m.who, words) {
            self.toast(&format!("{} will remember that", m.who))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_answer_is_its_lines_and_their_words() {
        let (lines, count) = words_of("Your budget\n\nis ready");
        assert_eq!((lines.row_count(), count), (3, 4));
        assert_eq!(lines.row_data(1).unwrap().row_count(), 0);
        assert_eq!(words_of(&"word ".repeat(SOFTLY + 1)).1, 0);
    }
    #[test]
    fn a_text_fits_into_an_address_and_a_title_into_a_name() {
        assert_eq!(in_address("Hi & bye?\né"), "Hi%20%26%20bye%3F%0D%0A%C3%A9");
        assert_eq!(file_name("Budget: 3/4 \"trip\"…"), "Budget 34 trip");
        assert_eq!(file_name("???"), "starfall");
    }
}
