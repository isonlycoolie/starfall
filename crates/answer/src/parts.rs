//! An answer as its parts. Each has its words with only those marks left that are drawn: bold, italic, code, links.
use pulldown_cmark::{Event, Options, Parser, Tag, TagEnd, TextMergeStream};

#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
pub enum Kind {
    #[default]
    Text,
    Title,
    Code,
}

#[derive(Clone, Default, PartialEq, Debug)]
pub struct Part {
    pub kind: Kind,
    /// What stands before a point: "•", or "2." for a step. Empty for a paragraph.
    pub mark: String,
    /// So many lists it is inside of, counted from 0.
    pub depth: usize,
    /// As it is drawn. Everything that is no mark is escaped, so the marks are always whole.
    pub styled: String,
    /// The words alone.
    pub plain: String,
}

/// Letters that would be a mark, or part of one.
fn escaped(text: &str) -> String {
    text.chars().flat_map(|c| c.is_ascii_punctuation().then_some('\\').into_iter().chain([c])).collect()
}
/// Marks that were not understood, such as those right beside a letter, and what the drawing keeps for itself.
fn clean(text: &str) -> String {
    text.replace("**", "").replace("~~", "").replace('\u{e541}', "")
}

#[derive(Default)]
struct Reader {
    done: Vec<Part>,
    now: Part,
    /// The number of the next point of each list one is in, if it has numbers.
    lists: Vec<Option<u64>>,
    address: String,
    /// The names of the columns, and the cell one is in.
    head: Vec<String>,
    cell: usize,
    in_head: bool,
}

impl Reader {
    fn end(&mut self) {
        let mut part = std::mem::take(&mut self.now);
        part.plain = part.plain.trim().into();
        part.styled = part.styled.trim().into();
        if !part.plain.is_empty() {
            self.done.push(part)
        }
        self.now.depth = self.lists.len().saturating_sub(1)
    }
    /// A new paragraph. Inside a point it is the point itself, if nothing was said there yet.
    fn paragraph(&mut self) {
        if !self.now.plain.is_empty() {
            self.end()
        }
    }
    fn say(&mut self, words: &str) {
        if self.in_head {
            if let Some(name) = self.head.last_mut() {
                name.push_str(words)
            }
            return;
        }
        let words = clean(words);
        self.now.plain += &words;
        self.now.styled += &if self.now.kind == Kind::Code { words } else { escaped(&words) }
    }
    fn mark(&mut self, mark: &str) {
        if !self.in_head && self.now.kind != Kind::Title {
            self.now.styled += mark
        }
    }
    fn code(&mut self, words: &str) {
        if self.in_head || self.now.kind == Kind::Title || words.contains('`') {
            return self.say(words);
        }
        self.now.plain += words;
        self.now.styled += &format!("`{words}`")
    }
    fn hear(&mut self, event: Event) {
        match event {
            Event::Start(tag) => self.start(tag),
            Event::End(tag) => self.stop(tag),
            Event::Text(t) | Event::Html(t) | Event::InlineHtml(t) => self.say(&t),
            Event::Code(t) => self.code(&t),
            Event::SoftBreak | Event::HardBreak => {
                self.now.plain.push('\n');
                self.now.styled.push('\n')
            }
            _ => {}
        }
    }
