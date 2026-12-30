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

