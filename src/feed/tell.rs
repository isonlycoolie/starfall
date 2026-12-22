//! Writes down only what the conversation does not know yet.
use super::describe::{cut, describe};
use super::{find::matches_for, Control, Kind, Known, Reading};
use crate::machine::desktop::{frame, program_of, title};
use std::collections::HashSet;

/// Out of view is still real, but a whole library would drown the conversation.
const MOST_OUT_OF_VIEW: usize = 260;

#[derive(Default)]
struct Page {
    lines: Vec<String>,
    words: Vec<String>,
    out_of_view: Vec<String>,
    left_out: usize,
}

impl Page {
    /// Plain words run together on one line.
    fn word(&mut self, s: String) {
        self.words.push(s);
        if self.words.len() >= 12 {
            self.flush()
        }
    }
    fn flush(&mut self) {
        if !self.words.is_empty() {
            self.lines.push(format!("\"{}\"", self.words.join(" | ")));
            self.words.clear()
        }
    }
}

/// A row that only wraps a link or button, and a label that only repeats what was just said, are one thing to a person.
fn repeats(c: &Control, next: Option<&Control>, said: &[String]) -> bool {
    let holds = |n: &Control| matches!(n.kind, Kind::Link | Kind::Button | Kind::Check | Kind::Radio);
    let wraps = matches!(c.kind, Kind::Item | Kind::Row)
        && next.is_some_and(|n| !n.name.is_empty() && holds(n) && c.name.contains(&n.name));
    let echoes = matches!(c.kind, Kind::Text | Kind::Image | Kind::Area)
        && c.value.is_empty()
        && said.iter().any(|s| s.contains(&c.name));
    wraps || echoes
}

impl Known {
    /// The state of a window for the AI: all of it the first time, then only the differences.
    pub fn state(&mut self, r: &Reading, find: Option<&str>) -> String {
        let (f, first) = (frame(r.window), self.meet(r.window));
        let (mut page, mut alive, mut said) = (Page::default(), HashSet::new(), [const { String::new() }; 3]);
        for (i, c) in r.controls.iter().enumerate() {
            let repeated = repeats(c, r.controls.get(i + 1), &said);
            if !c.name.is_empty() && !repeated {
                said.rotate_left(1);
                said[2] = c.name.clone()
            }
            if repeated {
                alive.extend(self.id_of(c));
                continue;
            }
            let id = self.remember(c);
            alive.insert(id);
            self.difference(id, c, describe(c, f), first, &mut page)
        }
        page.flush();
        let gone = if self.sure(r.partial) { self.forget_all_but(&alive) } else { vec![] };
        match gone.len() {
            0 => {}
            1..=60 => page.lines.push(format!("- {}", gone.iter().map(usize::to_string).collect::<Vec<_>>().join(" "))),
            n => page.lines.push(format!("- most of what was shown before ({n} things)")),
        }
        if !page.out_of_view.is_empty() {
            page.lines.push("OUT OF VIEW:".into());
            page.lines.append(&mut page.out_of_view)
        }
        if page.left_out > 0 {
            page.lines.push(format!("and {} more further on: find \"words\" to get at them", page.left_out))
        }
        if first && find.is_none() {
            let more = r.text().chars().count();
            if more > 6000 {
                page.lines.push(format!("This page goes on: {more} characters in all. What is out of view is not listed, but find \"words\" searches all of it and press \"its words\" reaches it"))
            }
        }
        page.lines.extend(find.map(|words| matches_for(words, r, self)));
        if r.partial {
            page.lines.push("Not all of this window could be read: what is missing here may still be there".into())
        }
        if page.lines.is_empty() {
            page.lines.push("nothing changed".into())
        }
        let (name, program) = (cut(&title(r.window), 120), program_of(r.window));
        format!("STATE of {name:?} ({program}) {}x{}\n{}\n", f.right - f.left, f.bottom - f.top, page.lines.join("\n"))
    }

    fn difference(&mut self, id: usize, c: &Control, line: String, first: bool, page: &mut Page) {
        if self.told(id) == line {
            return;
        }
        if c.out_of_view && page.out_of_view.len() >= MOST_OUT_OF_VIEW {
            page.left_out += 1;
            return;
        }
        let mark = match (first, self.told(id).is_empty()) {
            (true, _) => "",
            (_, true) => "+ ",
            _ => "~ ",
        };
        match (c.kind == Kind::Text, c.out_of_view) {
            (true, false) => page.word(cut(&c.name, 200)),
            (true, true) => page.out_of_view.push(format!("\"{}\"", cut(&c.name, 200))),
            (false, true) => page.out_of_view.push(format!("{mark}{id} {line}")),
            (false, false) => {
                page.flush();
                page.lines.push(format!("{mark}{id} {line}"))
            }
        }
        self.tell(id, line)
    }
}
