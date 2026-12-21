//! Step 3: changed pixels that touch are one thing.
use crate::frame::Area;

#[derive(Clone, Debug)]
pub struct Thing {
    pub area: Area,
    pub pixels: usize,
}

impl Thing {
    pub fn centre(&self) -> (f64, f64) {
        self.area.centre()
    }
}

/// The parts of `mask` (`width` x `height`) that touch, eight ways, each with at least `least` pixels.
pub fn things(mask: &[bool], width: usize, height: usize, least: usize) -> Vec<Thing> {
    let (mut seen, mut found, mut stack) = (vec![false; mask.len()], vec![], vec![]);
    for start in 0..mask.len() {
        if !mask[start] || seen[start] {
            continue;
        }
        seen[start] = true;
        stack.push(start);
        let mut a = Area { left: usize::MAX, top: usize::MAX, right: 0, bottom: 0 };
        let mut n = 0;
        while let Some(i) = stack.pop() {
            let (x, y) = (i % width, i / width);
            n += 1;
            (a.left, a.top) = (a.left.min(x), a.top.min(y));
            (a.right, a.bottom) = (a.right.max(x + 1), a.bottom.max(y + 1));
            for v in y.saturating_sub(1)..(y + 2).min(height) {
                for u in x.saturating_sub(1)..(x + 2).min(width) {
                    let j = v * width + u;
                    if mask[j] && !seen[j] {
                        seen[j] = true;
                        stack.push(j)
                    }
                }
            }
        }
        if n >= least {
            found.push(Thing { area: a, pixels: n })
        }
    }
    found
}
