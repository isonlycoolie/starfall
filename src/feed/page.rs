//! Pages and documents as text: all of it in one call, however long, in view or not.
use super::{Control, Kind, Reader, Reading};

impl Reading {
    fn pages(&self) -> impl Iterator<Item = &Control> {
        self.controls.iter().filter(|c| c.kind == Kind::Doc && !c.out_of_view)
    }
    /// Every word of the pages in view. Asked for only when needed, and only once per reading.
    pub fn text(&self) -> &str {
        self.text.get_or_init(|| {
            // Pictures and buttons stand in the text as one odd character.
            self.pages().map(|p| p.el.all_text()).collect::<Vec<_>>().join("\n").replace('\u{fffc}', " ")
        })
    }
    /// Each place the words are found, with what stands around them.
    pub(super) fn passages(&self, words: &[String], most: usize) -> Vec<String> {
        let text: Vec<char> = self.text().chars().collect();
        // Lowercasing one character at a time keeps the places the same.
        let low: String = text.iter().map(|c| c.to_lowercase().next().unwrap_or(*c)).collect();
        let mut places: Vec<usize> = words.iter().flat_map(|w| low.match_indices(w.as_str())).map(|m| m.0).collect();
        places.sort();
        let (mut passages, mut end) = (vec![], 0);
        for at in places.into_iter().map(|byte| low[..byte].chars().count()) {
            if at < end {
                continue;
            }
            end = (at + 260).min(text.len());
            passages.push(text[at.saturating_sub(90)..end].iter().collect());
            if passages.len() == most {
                break;
            }
        }
        passages
    }
}

impl Reader {
    /// Something on a page that carries these words, in view or not. Much faster than looking through its controls.
    pub fn on_page(&self, r: &Reading, words: &str) -> Vec<Control> {
        r.pages().filter_map(|p| self.usable_at(p, words)).collect()
    }
}
