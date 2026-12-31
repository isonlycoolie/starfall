//! Ripple: where one picture differs from the one before, found without looking at every pixel twice. Rows that are the
//! same are passed over as a whole, and what is left is gathered into a few boxes.
use super::Picture;

/// A box this wide and high is the least that is told.
const TILE: usize = 16;
/// Colours this far apart in all are the same to the eye: a film's noise, a letter drawn anew.
const NOISE: u32 = 36;
/// So many boxes at most. More of them are told as fewer larger ones.
const MOST: usize = 4;

/// From the upper left corner to the lower right one, in pixels of the picture.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Wave {
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
}

impl Wave {
    pub fn with(&self, o: &Wave) -> Wave {
        Wave {
            left: self.left.min(o.left),
            top: self.top.min(o.top),
            right: self.right.max(o.right),
            bottom: self.bottom.max(o.bottom),
        }
    }
    pub fn size(&self) -> i64 {
        (self.right - self.left) as i64 * (self.bottom - self.top) as i64
    }
    /// They lie on each other, or next to each other.
    fn meets(&self, o: &Wave) -> bool {
        let near = TILE as i32;
        self.left <= o.right + near
            && o.left <= self.right + near
            && self.top <= o.bottom + near
            && o.top <= self.bottom + near
    }
}

/// Two of them that belong together become one, until none do and there are few.
fn gather(mut all: Vec<Wave>) -> Vec<Wave> {
    'again: loop {
        for i in 0..all.len() {
            for j in i + 1..all.len() {
                if all[i].meets(&all[j]) {
                    let other = all.swap_remove(j);
                    all[i] = all[i].with(&other);
                    continue 'again;
                }
            }
        }
        if all.len() <= MOST {
            return all;
        }
        // The two that waste the least when they are one.
        let mut best = (i64::MAX, 0, 1);
        for i in 0..all.len() {
            for j in i + 1..all.len() {
                let more = all[i].with(&all[j]).size() - all[i].size() - all[j].size();
                best = best.min((more, i, j))
            }
        }
        let other = all.swap_remove(best.2);
        all[best.1] = all[best.1].with(&other)
    }
}

/// Everything that changed, `None` if the two cannot be compared.
pub fn ripple(before: &Picture, now: &Picture) -> Option<Vec<Wave>> {
    if (before.width, before.height) != (now.width, now.height) || before.pixels.len() != now.pixels.len() {
        return None;
    }
