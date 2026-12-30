//! What the AI wants in the end, done at once instead of click by click.
use super::{action::Target, worker::*};
use crate::feed::{Control, Kind};
use crate::machine::desktop::frame;

/// The wheel, as far as it goes.
const FAR: i32 = 300;
/// The most of a text that is told at once.
const MOST: usize = 12_000;

/// So much of a text, from these words on, and where to go on reading.
fn portion(text: &str, from: &str) -> Result<String, String> {
    let start = if from.is_empty() { Some(0) } else { text.find(from) };
    let rest = &text[start.ok_or(format!("{from:?} is not in it exactly like that"))?..];
    let Some((end, _)) = rest.char_indices().nth(MOST) else { return Ok(rest.into()) };
    let end = rest[..end].rfind(char::is_whitespace).unwrap_or(end);
    let last: Vec<&str> = rest[..end].split('\n').next_back().unwrap_or_default().split(' ').rev().take(6).collect();
    let last = last.into_iter().rev().collect::<Vec<_>>().join(" ");
    let more = rest[end..].chars().count();
    Ok(format!("{}\n({more} letters more: read again from {last:?})", &rest[..end]))
}

impl Worker {
    pub(super) fn scroll_to(&mut self, t: Option<&Target>, share: u8) -> Result<(), String> {
        let c = t.map(|t| self.control(t)).transpose()?;
        if self.reader.scroll_to(self.window, c.as_ref(), share as f64) {
            return Ok(());
        }
        let lines = match share {
            0 => FAR,
            100 => -FAR,
            _ => return Err("this cannot be sent to a share of itself: use scroll with lines, then look".into()),
        };
        let at = match &c {
            Some(c) => self.spot(c)?,
            None => crate::feed::middle(frame(self.window)),
        };
        let w = self.window;
        self.hand()?.scroll(at, lines, w)
    }

    pub(super) fn select(&mut self, t: Option<&Target>, from: &str, to: Option<&str>) -> Result<(), String> {
        let c = match t {
            Some(t) => self.control(t)?,
            None => self.holding(from).ok_or(format!("no text here has {from:?} in it exactly like that"))?,
        };
        // Keys go to what has the keyboard, and marking alone does not give it.
        if c.writable() && !c.el.has_keyboard() {
            let at = self.spot(&c)?;
            self.hand()?.click(at, c.window)?;
            until(300, || c.el.has_keyboard());
        }
        c.el.select(from, to)
    }
    /// The text with these words: the one being written in before any other.
    pub(super) fn holding(&self, words: &str) -> Option<Control> {
        let r = self.eye.latest().filter(|r| r.window == self.window)?;
        let mut all: Vec<&Control> = r.controls.iter().filter(|c| matches!(c.kind, Kind::Doc | Kind::Field)).collect();
        all.sort_by_key(|c| (!c.focused, c.out_of_view));
        all.into_iter().find(|c| c.value.contains(words) || c.el.all_text().contains(words)).cloned()
    }

    /// Every word of the page, or of what is being written where there is no page.
    fn all_shown(&self) -> String {
        let Some(r) = self.eye.latest().filter(|r| r.window == self.window) else { return String::new() };
        if !r.text().trim().is_empty() {
            return r.text().into();
        }
        let fields = || r.controls.iter().filter(|c| c.kind == Kind::Field && !c.out_of_view);
        let longest = fields().max_by_key(|c| (c.focused, c.value.len()));
        longest.map(|c| c.value.clone()).unwrap_or_default()
    }

    /// Runs when the turn has ended, on what the window shows then.
    pub(super) fn read(&mut self, t: Option<&Target>, from: &str) -> String {
        let shown = self.all_shown();
        // Words alone are where to begin, unless something is called that.
        let (t, from) = match t {
            Some(Target::Name(n)) if from.is_empty() && !self.shows(n) && shown.contains(n.as_str()) => (None, &**n),
            _ => (t, from),
        };
        let text = match t.map(|t| self.control(t)).transpose() {
            Err(e) => return format!("Nothing read: {e}.\n"),
            Ok(None) => shown,
            Ok(Some(c)) if c.kind == Kind::Doc => c.el.all_text(),
            // As it was read before, so that what is in a password field stays unread.
            Ok(Some(c)) => [c.value, c.name].into_iter().find(|s| !s.is_empty()).unwrap_or_default(),
        };
        match portion(text.trim(), from) {
            Ok(s) if s.is_empty() => "There is no text in it.\n".into(),
            Ok(s) => format!("TEXT\n{s}\nEND OF TEXT\n"),
            Err(e) => format!("Nothing read: {e}.\n"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_long_text_comes_in_portions_that_follow_each_other() {
        let text: String = (0..4000).map(|n| format!("word{n} ")).collect();
        let first = portion(&text, "").unwrap();
        assert!(first.chars().count() < MOST + 200);
        let from = first.rsplit("from \"").next().unwrap().trim_end_matches("\")");
        let next = portion(&text, from).unwrap();
        assert!(next.starts_with(from) && next.contains("word2000"), "{from}");
    }

    #[test]
    fn a_short_text_comes_whole_or_from_the_words_asked_for() {
        assert_eq!(portion("one two three", "").unwrap(), "one two three");
        assert_eq!(portion("one two three", "two").unwrap(), "two three");
        assert!(portion("one two three", "four").is_err());
    }
}
