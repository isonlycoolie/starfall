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
