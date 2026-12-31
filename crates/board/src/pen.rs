//! What a pen leaves on the board: strokes, in the order and the direction a hand makes them.
use std::collections::HashMap;
use std::sync::LazyLock;

pub type P = (f32, f32);

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Ink {
    #[default]
    Black,
    Blue,
    Red,
    Green,
    /// Lies under everything else.
    Marker,
}

#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct Rect {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

impl Rect {
    pub fn new(x: f32, y: f32, w: f32, h: f32) -> Rect {
        Rect { x, y, w, h }
    }
    pub fn right(&self) -> f32 {
        self.x + self.w
    }
    pub fn bottom(&self) -> f32 {
        self.y + self.h
    }
    pub fn middle(&self) -> P {
        (self.x + self.w / 2.0, self.y + self.h / 2.0)
    }
    pub fn wider(&self, by: f32) -> Rect {
        Rect::new(self.x - by, self.y - by, self.w + 2.0 * by, self.h + 2.0 * by)
    }
    pub fn with(&self, o: &Rect) -> Rect {
        let (x, y) = (self.x.min(o.x), self.y.min(o.y));
        Rect::new(x, y, self.right().max(o.right()) - x, self.bottom().max(o.bottom()) - y)
    }
    pub fn holds(&self, p: &P) -> bool {
        p.0 >= self.x && p.0 <= self.right() && p.1 >= self.y && p.1 <= self.bottom()
    }
    /// How much of the two lies over each other.
    pub fn shared(&self, o: &Rect) -> f32 {
        let w = self.right().min(o.right()) - self.x.max(o.x);
        let h = self.bottom().min(o.bottom()) - self.y.max(o.y);
        w.max(0.0) * h.max(0.0)
    }
    pub fn around(points: &[P]) -> Rect {
        let far = |f: fn(f32, f32) -> f32, i: fn(&P) -> f32| points.iter().map(i).reduce(f).unwrap_or(0.0);
        let (x, y) = (far(f32::min, |p| p.0), far(f32::min, |p| p.1));
        Rect::new(x, y, far(f32::max, |p| p.0) - x, far(f32::max, |p| p.1) - y)
    }
}

/// A letter: how far it goes, and its strokes as the points a curve is led by. In hundredths of its size.
struct Letter {
    wide: f32,
    strokes: Vec<Vec<P>>,
}

/// The strokes of Caveat, an open handwriting font (its licence lies beside the file), and signs drawn to match.
static LETTERS: LazyLock<HashMap<char, Letter>> = LazyLock::new(|| read(include_bytes!("../assets/letters.pen")));

fn read(from: &[u8]) -> HashMap<char, Letter> {
    let mut bytes = from.iter().copied();
    let mut byte = move || bytes.next().unwrap_or(0) as i32;
    let two = |b: &mut dyn FnMut() -> i32| b() | b() << 8;
    let step = |b: &mut dyn FnMut() -> i32| {
        let (mut n, mut by) = (0, 0);
        loop {
            let v = b();
            n |= (v & 127) << by;
            by += 7;
            if v < 128 {
                return (n >> 1) ^ -(n & 1);
            }
        }
    };
    let mut all = HashMap::new();
    for _ in 0..two(&mut byte) {
        let c = char::from_u32(two(&mut byte) as u32).unwrap_or(' ');
        let wide = two(&mut byte) as f32 / 10.0;
        let strokes = (0..byte()).map(|_| {
            let (n, mut x, mut y) = (byte(), 0, 0);
            let next = |_| {
                x += step(&mut byte);
                y += step(&mut byte);
                (x as f32 / 10.0, y as f32 / 10.0)
            };
            (0..n).map(next).collect()
        });
        let strokes = strokes.collect();
        all.insert(c, Letter { wide, strokes });
    }
    all
}

/// The same letter in signs the pen knows.
fn known(c: char) -> char {
    match c {
        c if LETTERS.contains_key(&c) => c,
        '‐' | '‑' | '—' | '―' => '–',
        '⋅' => '·',
        '✔' => '✓',
        '′' => '\'',
        c if c.is_whitespace() => ' ',
        _ => '?',
    }
}
/// Signs no pen here can write.
pub fn unknown(s: &str) -> bool {
    s.chars().any(|c| c != '?' && known(c) == '?')
}

pub fn width(s: &str, size: f32) -> f32 {
    s.chars().filter_map(|c| LETTERS.get(&known(c))).map(|l| l.wide).sum::<f32>() * size / 100.0
}

#[derive(Clone, Debug, PartialEq)]
enum Way {
    /// A stroke of a letter, by its number. Written out only when it is needed: a long lesson has a great many.
    Letter(char, usize, P, f32),
    Free(Vec<P>),
}

#[derive(Clone, Debug, PartialEq)]
pub struct Stroke {
    way: Way,
    pub ink: Ink,
    pub wide: f32,
}

/// A curve that is led by these points and goes through the middles between them.
pub fn curve(q: &[P]) -> Vec<P> {
    if q.len() < 3 {
        return q.to_vec();
    }
    let mut out = vec![q[0]];
    let mut from = q[0];
    for w in q.windows(2).skip(1) {
        let (lead, to) = (w[0], ((w[0].0 + w[1].0) / 2.0, (w[0].1 + w[1].1) / 2.0));
        let long = (lead.0 - from.0).hypot(lead.1 - from.1) + (to.0 - lead.0).hypot(to.1 - lead.1);
        let n = (long / 2.5).ceil().clamp(1.0, 24.0) as i32;
        for i in 1..=n {
            let t = i as f32 / n as f32;
            let u = 1.0 - t;
            let at = |a: f32, b: f32, c: f32| u * u * a + 2.0 * u * t * b + t * t * c;
            out.push((at(from.0, lead.0, to.0), at(from.1, lead.1, to.1)))
        }
        from = to
    }
    out.push(q[q.len() - 1]);
    out
}

impl Stroke {
    pub fn free(points: Vec<P>, ink: Ink, wide: f32) -> Stroke {
        Stroke { way: Way::Free(points), ink, wide }
    }
    pub fn points(&self) -> Vec<P> {
        match &self.way {
            Way::Free(p) => p.clone(),
            Way::Letter(c, nth, at, size) => {
                let z = size / 100.0;
                let led = LETTERS.get(c).and_then(|l| l.strokes.get(*nth));
                let led = led.map(|s| s.iter().map(|p| (at.0 + p.0 * z, at.1 + p.1 * z)).collect::<Vec<_>>());
                curve(&led.unwrap_or_default())
            }
        }
    }
    pub(crate) fn lift(&mut self, by: f32) {
        match &mut self.way {
            Way::Free(all) => all.iter_mut().for_each(|p| p.1 -= by),
            Way::Letter(_, _, at, _) => at.1 -= by,
        }
    }
    pub fn area(&self) -> Rect {
        Rect::around(&self.points()).wider(self.wide / 2.0)
    }
}

pub fn long(points: &[P]) -> f32 {
    points.windows(2).map(|w| (w[1].0 - w[0].0).hypot(w[1].1 - w[0].1)).sum()
}

/// Words on a line, which begins at `at`. Each letter stands a little higher or lower than the one before.
pub fn write(s: &str, at: P, size: f32, ink: Ink, wide: f32, chance: &mut Chance) -> Vec<Stroke> {
    let (mut x, mut all) = (at.0, vec![]);
    for c in s.chars().map(known) {
        let Some(letter) = LETTERS.get(&c) else { continue };
        let y = at.1 + chance.next() * size * 0.03;
        all.extend((0..letter.strokes.len()).map(|n| Stroke { way: Way::Letter(c, n, (x, y), size), ink, wide }));
        x += letter.wide * size / 100.0
    }
    all
}

/// The small unevenness of a hand, from -0.5 to 0.5. The same board always comes out the same.
#[derive(Clone, Debug)]
pub struct Chance(pub u64);

impl Chance {
    pub fn next(&mut self) -> f32 {
        self.0 = self.0 * 16807 % 2147483647;
        self.0 as f32 / 2147483647.0 - 0.5
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn letters_have_their_strokes() {
        assert!(LETTERS.len() > 400);
        assert!((width("API", 100.0) - 50.4).abs() < 90.0 && width("  ", 40.0) > 1.0);
        let ink = write("Hi ∑√π", (10.0, 50.0), 40.0, Ink::Blue, 2.6, &mut Chance(7));
        assert!(ink.len() > 8);
        let area = ink.iter().map(Stroke::area).reduce(|a, b| a.with(&b)).unwrap();
        assert!(area.x > 5.0 && area.y > 10.0 && area.bottom() < 65.0, "{area:?}");
        assert!(!unknown("Café, π ≤ 4 → x²") && unknown("日本"));
    }
}
