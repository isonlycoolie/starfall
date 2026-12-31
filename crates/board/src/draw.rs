//! A drawing on the board. It is 100 wide, and everything in it is placed by its middle.
use crate::pen::{width, write, Chance, Ink, Rect, Stroke, P};
use crate::read::{Bit, Line};
use crate::shape::{along, arrow, boxed, edge, round, straight, through};
use crate::{graph::reckon, icon};

/// So much of the board is one of the drawing.
pub const UNIT: f32 = 5.2;
const LINE: f32 = 2.8;
const LABEL: f32 = 32.0;
const LEAST: f32 = 23.0;

/// Words that stand somewhere, so that they can be found again.
#[derive(Clone, Debug, PartialEq)]
pub struct Spot {
    pub words: String,
    pub area: Rect,
    pub size: f32,
}

struct Axes {
    area: Rect,
    x: P,
    y: P,
}

pub struct Drawing {
    pub at: P,
    /// What has a name: arrows go from one to the other.
    named: Vec<(String, Rect)>,
    /// Where something is already.
    taken: Vec<Rect>,
    /// Points on lines, which no words should lie on.
    lines: Vec<P>,
    axes: Option<Axes>,
    pub low: f32,
}

pub struct Made {
    pub strokes: Vec<Stroke>,
    pub spots: Vec<Spot>,
}

/// Words apart into lines no wider than this. A word that is wider than a line is cut.
pub fn wrap(s: &str, size: f32, wide: f32) -> Vec<String> {
    let mut lines = vec![];
    for part in s.split('\n') {
        let mut line = String::new();
        for word in part.split(' ') {
            let mut word = word.to_string();
            while width(&word, size) > wide && word.chars().count() > 1 {
                let fits = (1..word.chars().count()).rev();
                let head = |n: usize| word.chars().take(n).collect::<String>();
                let n = fits.into_iter().find(|n| width(&head(*n), size) <= wide).unwrap_or(1);
                if !line.is_empty() {
                    lines.push(std::mem::take(&mut line))
                }
                lines.push(head(n));
                word = word.chars().skip(n).collect()
            }
            let more = if line.is_empty() { word.clone() } else { format!("{line} {word}") };
            if width(&more, size) > wide && !line.is_empty() {
                lines.push(std::mem::replace(&mut line, word))
            } else {
                line = more
            }
        }
        lines.push(line)
    }
    lines
}

impl Drawing {
    pub fn new(x: f32, y: f32) -> Drawing {
        Drawing { at: (x, y), named: vec![], taken: vec![], lines: vec![], axes: None, low: y }
    }
    fn on(&self, p: P) -> P {
        (self.at.0 + p.0.clamp(0.0, 100.0) * UNIT, self.at.1 + p.1.max(0.0) * UNIT)
    }
    pub fn named(self) -> Vec<(String, Rect)> {
        self.named
    }
    pub fn place_of(&self, name: &str) -> Option<Rect> {
        let low = name.trim().to_lowercase();
        self.named.iter().rev().find(|n| n.0 == low).map(|n| n.1)
    }
    fn takes(&mut self, r: Rect) {
        self.low = self.low.max(r.bottom());
        self.taken.push(r)
    }
    fn passes(&mut self, way: &[P]) {
        self.lines.extend(way.iter().step_by(3))
    }
    /// Everything goes up by so much.
    pub fn lift(&mut self, by: f32) {
        self.named.iter_mut().for_each(|n| n.1.y -= by);
        self.low -= by
    }
    fn crowded(&self, r: &Rect) -> f32 {
        let right = self.at.0 + 100.0 * UNIT;
        let out = (self.at.0 - r.x).max(0.0) + (r.right() - right).max(0.0) + (self.at.1 - r.y).max(0.0);
        let crossed = self.lines.iter().filter(|p| r.wider(2.0).holds(p)).count() as f32;
        self.taken.iter().map(|t| t.shared(r)).sum::<f32>() + out * 60.0 + crossed * 130.0
    }
    /// Lines of words around a middle.
    fn centred(&mut self, lines: &[String], m: P, size: f32, ink: Ink, made: &mut Made, c: &mut Chance) -> Rect {
        let step = size * 0.92;
        let top = m.1 - step * lines.len() as f32 / 2.0;
        let mut all: Option<Rect> = None;
        for (i, l) in lines.iter().enumerate() {
            let (w, y) = (width(l, size), top + step * (i as f32 + 0.76));
            let area = Rect::new(m.0 - w / 2.0, y - size * 0.58, w, size * 0.7);
            made.strokes.extend(write(l, (area.x, y), size, ink, 2.6, c));
            made.spots.push(Spot { words: l.clone(), area, size });
            all = Some(all.map_or(area, |a| a.with(&area)))
        }
        let all = all.unwrap_or(Rect::new(m.0, m.1, 0.0, 0.0));
        self.takes(all);
        all
    }
    /// Words near something, where there is the most room for them.
    fn beside(&mut self, words: &str, size: f32, ink: Ink, where_: &[P], made: &mut Made, c: &mut Chance) -> Rect {
        let lines = wrap(words, size, 40.0 * UNIT);
        let wide = lines.iter().map(|l| width(l, size)).fold(0.0, f32::max);
        let high = size * 0.92 * lines.len() as f32;
        let area = |m: &P| Rect::new(m.0 - wide / 2.0, m.1 - high / 2.0, wide, high);
        let cost = |m: &P| self.crowded(&area(m));
        let best = where_.iter().copied().reduce(|a, b| if cost(&b) + 1.0 < cost(&a) { b } else { a });
        // Not beyond the edges of the board.
        let mut m = best.unwrap_or(self.at);
        m.0 = m
            .0
            .clamp(self.at.0 + wide / 2.0 - 12.0, (self.at.0 + 100.0 * UNIT - wide / 2.0 + 12.0).max(m.0.min(300.0)));
        m.1 = m.1.max(self.at.1 + high / 2.0 - 10.0);
        self.centred(&lines, m, size, ink, made, c)
    }
    fn name(&mut self, l: &Line, area: Rect) {
        let bare = l.bits.iter().filter_map(|b| if let Bit::Word(w) = b { Some(w.clone()) } else { None });
        let own: Vec<String> = bare.filter(|w| !["full", "size", "bow"].contains(&w.as_str())).collect();
        let said = l.words().into_iter().map(|w| w.trim().to_lowercase());
        let kind = std::iter::once(l.verb.clone());
        self.named.extend(kind.chain(said).chain(own).map(|n| (n, area)))
    }

    pub fn add(&mut self, l: &Line, c: &mut Chance) -> Result<Made, String> {
        let mut made = Made { strokes: vec![], spots: vec![] };
        let ink = l.ink().unwrap_or_default();
        let at = || l.spots().first().copied().ok_or(format!("{} needs its place, such as 50,20", l.verb));
        let label = l.words().first().copied().unwrap_or("").to_string();
        let size = l.number("size").map(|s| (s * UNIT).clamp(LEAST, 90.0));
        match l.verb.as_str() {
            "box" | "rect" | "square" | "round" | "circle" | "ellipse" | "oval" => {
                let m = self.on(at()?);
                let mut z = size.unwrap_or(LABEL);
                let room = l.size().map(|s| (s.0 * UNIT, s.1 * UNIT));
                let is_round = !matches!(l.verb.as_str(), "box" | "rect" | "square");
                let inner = if is_round { 0.78 } else { 0.92 };
                let most = room.map_or(34.0 * UNIT, |r| r.0 * inner);
                let mut lines = wrap(&label, z, most);
                let fits = |lines: &[String], z: f32| {
                    let cut = lines.join("").chars().filter(|c| *c != ' ').count()
                        != label.chars().filter(|c| !c.is_whitespace()).count();
                    let whole = label.split_whitespace().all(|w| width(w, z) <= most);
                    !cut && whole && room.is_none_or(|r| lines.len() as f32 * z * 0.92 <= r.1 * 0.96)
                };
                while z > LEAST && !fits(&lines, z) {
                    z -= 1.5;
                    lines = wrap(&label, z, most)
                }
                let wide = lines.iter().map(|l| width(l, z)).fold(0.0, f32::max);
                let high = lines.len() as f32 * z * 0.92;
                let (w, h) = room.unwrap_or((wide + 34.0, high + 22.0));
                let (w, h) = (w.max(wide / inner), h.max(if label.is_empty() { 4.0 } else { high * 1.04 }));
                let area = Rect::new(m.0 - w / 2.0, m.1 - h / 2.0, w, h);
                let way = if is_round { round(m, w / 2.0, h / 2.0, 0.1, c) } else { boxed(&area, c) };
                made.strokes.push(Stroke::free(way, ink, LINE));
                if l.has("full") {
                    made.strokes.extend(shade(&area, is_round, ink, c))
                }
                self.takes(area);
                if !label.is_empty() {
                    self.centred(&lines, m, z, if l.has("full") { Ink::Black } else { ink }, &mut made, c);
                }
                self.name(l, area)
            }
            "words" | "text" | "label" => {
                let (m, z) = (self.on(at()?), size.unwrap_or(LABEL));
                let near = [m, (m.0, m.1 - z * 0.5), (m.0, m.1 + z * 0.5)];
                let area = self.beside(l.first()?, z, ink, &near, &mut made, c);
                self.name(l, area)
            }
            "arrow" | "line" | "curve" => self.join(l, ink, size, &mut made, c)?,
            "dot" | "point" => {
                let m = self.data(at()?);
                made.strokes.push(Stroke::free(round(m, 3.4, 3.4, 0.6, c), ink, 5.0));
                let area = Rect::new(m.0 - 7.0, m.1 - 7.0, 14.0, 14.0);
                self.takes(area);
                self.name(l, area);
                if !label.is_empty() {
                    let z = size.unwrap_or(28.0);
                    let half = width(&label, z) / 2.0 + 14.0;
                    let near = [(m.0 + half, m.1 - 4.0), (m.0 - half, m.1 - 4.0), (m.0, m.1 - 24.0), (m.0, m.1 + 24.0)];
                    self.beside(&label, z, ink, &near, &mut made, c);
                }
            }
            "axes" => self.axes(l, &mut made, c)?,
            "plot" | "trace" => self.plot(l, &mut made, c)?,
            "bars" => self.bars(l, &mut made, c)?,
            name if icon::is(name) => {
                let m = self.on(at()?);
                let z = l.number("size").unwrap_or(18.0).clamp(5.0, 70.0) * UNIT;
                let area = Rect::new(m.0 - z / 2.0, m.1 - z / 2.0, z, z);
                made.strokes = icon::draw(name, &area, l.ink(), LINE.min(1.2 + z / 45.0), c);
                self.takes(area);
                self.name(l, area);
                if !label.is_empty() {
                    let below = area.bottom() + 20.0;
                    let near = [(m.0, below), (m.0, below + 12.0), (m.0, area.y - 18.0)];
                    self.beside(&label, LABEL, ink, &near, &mut made, c);
                }
            }
            other => return Err(format!("there is no {other} to draw")),
        }
        for s in &made.strokes {
            self.low = self.low.max(s.area().bottom())
        }
        Ok(made)
    }

    /// One end of an arrow: a place, or the name of something.
    fn end(&self, bits: &[Bit]) -> Option<(P, Option<Rect>)> {
        let named = |n: &str| self.place_of(n).map(|r| (r.middle(), Some(r)));
        bits.iter().find_map(|b| match b {
            Bit::Spot(p) => Some((self.data(*p), None)),
            Bit::Quoted(w) | Bit::Word(w) => named(w),
            _ => None,
        })
    }
    fn join(&mut self, l: &Line, ink: Ink, size: Option<f32>, made: &mut Made, c: &mut Chance) -> Result<(), String> {
        let cut = l.bits.iter().position(|b| *b == Bit::To);
