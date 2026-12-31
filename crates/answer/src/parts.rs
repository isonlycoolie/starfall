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
    fn start(&mut self, tag: Tag) {
        match tag {
            Tag::Paragraph => self.paragraph(),
            Tag::Heading { .. } => {
                self.end();
                self.now.kind = Kind::Title;
                self.now.styled = "**".into()
            }
            Tag::CodeBlock(_) => {
                self.end();
                self.now.kind = Kind::Code
            }
            Tag::List(first) => {
                self.paragraph();
                self.lists.push(first)
            }
            Tag::Item => {
                self.end();
                self.now.mark = match self.lists.last_mut() {
                    Some(Some(n)) => {
                        *n += 1;
                        format!("{}.", *n - 1)
                    }
                    _ => "•".into(),
                }
            }
            Tag::Strong => self.mark("**"),
            Tag::Emphasis => self.mark("*"),
            Tag::Link { dest_url, .. } => {
                self.address = dest_url.to_string();
                if self.is_link() {
                    self.mark("[")
                }
            }
            Tag::Table(_) => self.head.clear(),
            Tag::TableHead => self.in_head = true,
            Tag::TableRow => {
                self.end();
                (self.now.mark, self.cell) = ("•".into(), 0)
            }
            Tag::TableCell if self.in_head => self.head.push(String::new()),
            // "EURUSD: Price 1.0608, Score 6"
            Tag::TableCell if self.cell == 0 => self.mark("**"),
            Tag::TableCell => {
                let name = self.head.get(self.cell).filter(|n| !n.trim().is_empty()).cloned();
                let first = if self.cell == 1 { ": " } else { ", " };
                self.say(first);
                if let Some(name) = name {
                    self.say(&format!("{} ", name.trim()))
                }
            }
            _ => {}
        }
    }
    fn stop(&mut self, tag: TagEnd) {
        match tag {
            TagEnd::Paragraph | TagEnd::Item | TagEnd::CodeBlock | TagEnd::TableRow => self.end(),
            TagEnd::Heading(_) => {
                self.now.styled = format!("{}**", self.now.styled.trim_end());
                self.end()
            }
            TagEnd::List(_) => {
                self.lists.pop();
                self.end()
            }
            TagEnd::Strong => self.mark("**"),
            TagEnd::Emphasis => self.mark("*"),
            TagEnd::Link if self.is_link() => {
                let end = format!("](<{}>)", self.address);
                self.mark(&end)
            }
            TagEnd::TableHead => self.in_head = false,
            TagEnd::TableCell => {
                if !self.in_head && self.cell == 0 {
                    self.mark("**")
                }
                self.cell += 1
            }
            _ => {}
        }
    }
    /// Only pages are opened from an answer, never files or programs.
    fn is_link(&self) -> bool {
        let a = &self.address;
        (a.starts_with("https://") || a.starts_with("http://")) && !a.contains(['<', '>', '\n', ' '])
    }
}

/// Some write points with the point itself.
fn with_points(text: &str) -> String {
    let line = |l: &str| {
        let words = l.trim_start();
        let point = words.strip_prefix(['•', '●', '▪', '◦']).filter(|_| !words.is_empty());
        point.map_or(l.to_string(), |rest| format!("{}- {}", &l[..l.len() - words.len()], rest.trim_start()))
    };
    text.lines().map(line).collect::<Vec<_>>().join("\n")
}

pub fn parts(text: &str) -> Vec<Part> {
    let text = with_points(text.trim());
    let mut reader = Reader::default();
    for event in TextMergeStream::new(Parser::new_ext(&text, Options::ENABLE_TABLES)) {
        reader.hear(event)
    }
    reader.end();
    reader.done
}

/// The words without any marks, for places that show one line or take plain text.
pub fn plain(text: &str) -> String {
    let mut all = String::new();
    let mut last: Option<Part> = None;
    for p in parts(text) {
        // Points stand together, paragraphs apart.
        let close = last.as_ref().is_some_and(|l| !l.mark.is_empty() && !p.mark.is_empty() || l.kind == Kind::Title);
        all += match last {
            None => "",
            _ if close => "\n",
            _ => "\n\n",
        };
        all += &"  ".repeat(p.depth);
        all += &if p.mark.is_empty() { p.plain.clone() } else { format!("{} {}", p.mark, p.plain) };
        last = Some(p)
    }
    all
}
