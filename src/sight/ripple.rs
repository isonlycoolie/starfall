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
    let (wide, high) = (now.width as usize, now.height as usize);
    let row = wide * 3;
    let mut found: Vec<Wave> = vec![];
    for top in (0..high).step_by(TILE) {
        let bottom = (top + TILE).min(high);
        let mut hit = vec![false; wide.div_ceil(TILE)];
        for y in top..bottom {
            let (a, b) = (&before.pixels[y * row..(y + 1) * row], &now.pixels[y * row..(y + 1) * row]);
            // Most rows of most pictures.
            if a == b {
                continue;
            }
            for (t, (a, b)) in a.chunks(TILE * 3).zip(b.chunks(TILE * 3)).enumerate() {
                let far = |(a, b): (&[u8], &[u8])| a.iter().zip(b).map(|(a, b)| a.abs_diff(*b) as u32).sum::<u32>();
                hit[t] = hit[t] || a != b && a.chunks_exact(3).zip(b.chunks_exact(3)).any(|p| far(p) > NOISE)
            }
        }
        let mut from = None;
        for t in 0..=hit.len() {
            match (hit.get(t).copied().unwrap_or(false), from) {
                (true, None) => from = Some(t),
                (false, Some(f)) => {
                    from = None;
                    let wave = Wave {
                        left: (f * TILE) as i32,
                        top: top as i32,
                        right: (t * TILE).min(wide) as i32,
                        bottom: bottom as i32,
                    };
                    // The same thing goes on from the row of tiles above.
                    match found
                        .iter_mut()
                        .rev()
                        .find(|w| w.bottom == wave.top && w.left == wave.left && w.right == wave.right)
                    {
                        Some(w) => w.bottom = wave.bottom,
                        None => found.push(wave),
                    }
                }
                _ => {}
            }
        }
    }
    // A picture that is new everywhere needs no list.
    if found.len() > 400 {
        found = vec![found.into_iter().reduce(|a, b| a.with(&b))?]
    }
    Some(gather(found))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn blank(w: i32, h: i32) -> Picture {
        Picture { width: w, height: h, pixels: vec![200; (w * h * 3) as usize] }
    }
    fn paint(p: &mut Picture, (x, y, w, h): (i32, i32, i32, i32), v: u8) {
        for y in y..y + h {
            let i = ((y * p.width + x) * 3) as usize;
            p.pixels[i..i + (w * 3) as usize].fill(v)
        }
    }

    #[test]
    fn what_changed_is_boxed_and_the_rest_is_not() {
        let (a, mut b) = (blank(640, 400), blank(640, 400));
        assert_eq!(ripple(&a, &b), Some(vec![]));
        paint(&mut b, (100, 50, 40, 20), 0);
        paint(&mut b, (500, 300, 10, 10), 0);
        let all = ripple(&a, &b).unwrap();
        assert_eq!(all.len(), 2);
        assert!(all.contains(&Wave { left: 96, top: 48, right: 144, bottom: 80 }), "{all:?}");
        // Noise that nobody sees is none.
        let mut c = blank(640, 400);
        paint(&mut c, (0, 0, 640, 400), 205);
        assert_eq!(ripple(&a, &c), Some(vec![]));
        assert_eq!(ripple(&a, &blank(10, 10)), None);
    }
    #[test]
    fn many_changes_are_told_as_few() {
        let (a, mut b) = (blank(640, 640), blank(640, 640));
        (0..9).for_each(|i| paint(&mut b, ((i % 3) * 200 + 20, (i / 3) * 200 + 20, 8, 8), 0));
        let all = ripple(&a, &b).unwrap();
        assert!(all.len() <= MOST && all.iter().map(Wave::size).sum::<i64>() < 640 * 640);
    }
}
