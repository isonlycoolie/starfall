//! What one conversation has been told so far.
use super::Control;
use crate::machine::desktop::Window;
use std::collections::{HashMap, HashSet};

/// So many partial readings in a row keep what they do not show.
const MOST_UNSURE: usize = 3;

pub struct Known {
    ids: HashMap<Vec<i32>, usize>,
    controls: Vec<Option<Control>>,
    told: Vec<String>,
    met: HashSet<Window>,
    /// Partial readings in a row.
    unsure: usize,
}

impl Default for Known {
    /// Ids start at 1.
    fn default() -> Known {
        Known { ids: HashMap::new(), controls: vec![None], told: vec![String::new()], met: HashSet::new(), unsure: 0 }
    }
}

impl Known {
    pub fn get(&self, id: usize) -> Option<&Control> {
        self.controls.get(id)?.as_ref()
    }
    pub fn has_met(&self, w: Window) -> bool {
        self.met.contains(&w)
    }
    /// True the first time.
    pub(super) fn meet(&mut self, w: Window) -> bool {
        self.met.insert(w)
    }
    pub(super) fn id_of(&self, c: &Control) -> Option<usize> {
        self.ids.get(&c.key).copied().filter(|_| !c.key.is_empty())
    }
    /// The number the AI knows this control by, new if needed.
    pub(super) fn remember(&mut self, c: &Control) -> usize {
        let id = self.id_of(c).unwrap_or_else(|| {
            self.controls.push(None);
            self.told.push(String::new());
            self.controls.len() - 1
        });
        if !c.key.is_empty() {
            self.ids.insert(c.key.clone(), id);
        }
        self.controls[id] = Some(c.clone());
        id
    }
    pub(super) fn told(&self, id: usize) -> &str {
        &self.told[id]
    }
    pub(super) fn tell(&mut self, id: usize, line: String) {
        self.told[id] = line
    }
    /// Whether what is missing from this reading counts as gone. A part that never answers must not keep everything.
    pub(super) fn sure(&mut self, partial: bool) -> bool {
        self.unsure = if partial { self.unsure + 1 } else { 0 };
        self.unsure == 0 || self.unsure > MOST_UNSURE
    }
    /// Forgets everything not alive, and returns the ids the AI had heard of.
    pub(super) fn forget_all_but(&mut self, alive: &HashSet<usize>) -> Vec<usize> {
        let mut gone = vec![];
        for id in 1..self.controls.len() {
            if alive.contains(&id) {
                continue;
            }
            let Some(c) = self.controls[id].take() else { continue };
            self.ids.remove(&c.key);
            let line = std::mem::take(&mut self.told[id]);
            if !line.is_empty() && !line.starts_with("text") {
                gone.push(id)
            }
        }
        gone
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_part_that_did_not_answer_is_not_gone_at_once() {
        let mut k = Known::default();
        assert!(k.sure(false));
        assert!((0..MOST_UNSURE).all(|_| !k.sure(true)));
        assert!(k.sure(true), "it never answers");
        assert!(k.sure(false) && !k.sure(true), "counted anew after a whole reading");
    }
}
