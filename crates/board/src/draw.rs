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
        let spots = l.spots();
        let Some(cut) = cut else {
            if spots.len() < 2 {
                return Err(format!("{} needs two ends, such as {} client > server \"asks\"", l.verb, l.verb));
            }
            let on: Vec<P> = spots.iter().map(|p| self.data(*p)).collect();
            let way = if l.verb == "line" { along(&on, c) } else { through(&on) };
            if l.verb == "arrow" {
                let (last, before) = (way[way.len() - 1], way[way.len().saturating_sub(6)]);
                made.strokes.push(Stroke::free(arrow(before, last, 0.0)[1].clone(), ink, LINE))
            }
            made.strokes.insert(0, Stroke::free(way, ink, LINE));
            if let Some(words) = l.words().first() {
                let m = on[on.len() / 2];
                let half = width(words, 28.0) / 2.0 + 10.0;
                let near = [(m.0, m.1 - 22.0), (m.0, m.1 + 22.0), (m.0 + half, m.1), (m.0 - half, m.1)];
                self.beside(words, size.unwrap_or(28.0), ink, &near, made, c);
            }
            return Ok(());
        };
        let missing = |side: &str| format!("the {side} end of this {} is not on the board yet: draw it first", l.verb);
        let (from, from_area) = self.end(&l.bits[..cut]).ok_or_else(|| missing("first"))?;
        // The words of the arrow come after its ends, and may be the name of something else.
        let (to, to_area) = self.end(&l.bits[cut + 1..]).ok_or_else(|| missing("other"))?;
        let used = usize::from(matches!(l.bits.first(), Some(Bit::Quoted(_))))
            + usize::from(matches!(l.bits.get(cut + 1), Some(Bit::Quoted(_))));
        let label = l.words().get(used).map(|w| w.to_string());
        if from_area.is_some() && from_area == to_area {
            return Err("both ends are the same thing".into());
        }
        let a = from_area.map_or(from, |r| edge(&r, to, 8.0));
        let b = to_area.map_or(to, |r| edge(&r, from, 9.0));
        let long = (b.0 - a.0).hypot(b.1 - a.1);
        let bow = l.number("bow").map_or((long * 0.13).min(34.0), |b| b * UNIT);
        if l.verb == "line" {
            made.strokes.push(Stroke::free(straight(a, b, 0.0, c), ink, LINE))
        } else {
            made.strokes.extend(arrow(a, b, bow).map(|w| Stroke::free(w, ink, LINE)))
        }
        made.strokes.iter().map(Stroke::points).for_each(|w| self.passes(&w));
        if let Some(words) = label.filter(|w| !w.trim().is_empty()) {
            let z = size.unwrap_or(30.0);
            let side = ((b.1 - a.1) / long.max(0.1), -(b.0 - a.0) / long.max(0.1));
            let m = ((a.0 + b.0) / 2.0, (a.1 + b.1) / 2.0);
            let wide = wrap(&words, z, 40.0 * UNIT).iter().map(|l| width(l, z)).fold(0.0, f32::max);
            // Far enough that no letter touches the line, however it leans.
            let reach = |far: f32| (side.0.abs() * wide / 2.0 + side.1.abs() * z * 0.5 + 6.0) * far;
            let bent = if l.verb == "line" { 0.0 } else { bow };
            let at = |s: f32, far: f32| {
                let off = bent + s * reach(far);
                (m.0 + side.0 * off, m.1 + side.1 * off)
            };
            self.beside(
                &words,
                z,
                ink,
                &[at(1.0, 1.0), at(-1.0, 1.0), at(1.0, 1.7), at(1.0, 2.6), at(-1.0, 1.7), at(1.0, 3.6)],
                made,
                c,
            );
        }
        Ok(())
    }

    /// A place among the axes if there are some, else in the drawing.
    fn data(&self, p: P) -> P {
        match &self.axes {
            Some(a) => {
                let share = |v: f32, s: P| (v - s.0) / (s.1 - s.0);
                (a.area.x + share(p.0, a.x) * a.area.w, a.area.bottom() - share(p.1, a.y) * a.area.h)
            }
            None => self.on(p),
        }
    }
    fn axes(&mut self, l: &Line, made: &mut Made, c: &mut Chance) -> Result<(), String> {
        let m = self.on(l.spots().first().copied().unwrap_or((52.0, 24.0)));
        let (w, h) = l.size().map_or((76.0 * UNIT, 40.0 * UNIT), |s| (s.0 * UNIT, s.1 * UNIT));
        let area = Rect::new(m.0 - w / 2.0, m.1 - h / 2.0, w, h);
        let real = |s: P| if s.1 > s.0 { s } else { (s.0, s.0 + 1.0) };
        let (x, y) = (real(l.span("x").unwrap_or((0.0, 10.0))), real(l.span("y").unwrap_or((0.0, 10.0))));
        self.axes = Some(Axes { area, x, y });
        // Where nothing is, or at the edge if that is not to be seen.
        let zero = self.data((0f32.clamp(x.0, x.1), 0f32.clamp(y.0, y.1)));
        let up = arrow((zero.0, area.bottom() + 5.0), (zero.0, area.y - 10.0), 0.0);
        let along = arrow((area.x - 5.0, zero.1), (area.right() + 10.0, zero.1), 0.0);
        made.strokes.extend(up.into_iter().chain(along).map(|w| Stroke::free(w, Ink::Black, LINE)));
        let words: Vec<String> = l.words().iter().map(|w| w.to_string()).collect();
        if let Some(w) = words.first().filter(|w| !w.is_empty()) {
            let half = width(w, 28.0) / 2.0;
            self.beside(w, 28.0, Ink::Black, &[(area.right() - half, zero.1 + 22.0)], made, c);
        }
        if let Some(w) = words.get(1).filter(|w| !w.is_empty()) {
            let half = width(w, 28.0) / 2.0;
            self.beside(w, 28.0, Ink::Black, &[(zero.0 + half + 14.0, area.y - 6.0)], made, c);
        }
        self.low = self.low.max(area.bottom() + 8.0);
        Ok(())
    }
    fn plot(&mut self, l: &Line, made: &mut Made, c: &mut Chance) -> Result<(), String> {
        let Some(axes) = &self.axes else { return Err("draw axes first".into()) };
        let (range, high, ink) = (axes.x, axes.y, l.ink().unwrap_or(Ink::Blue));
        let mut words = l.words().into_iter();
        let mut parts: Vec<Vec<P>> = vec![vec![]];
        if l.verb == "trace" {
            parts[0] = l.spots()
        } else {
            let what = words.next().ok_or("plot needs what it shows, such as plot \"x^2\"")?;
            let (from, to) = l.span("from").or(l.span("x")).unwrap_or(range);
            for i in 0..=90 {
                let x = from + (to - from) * i as f32 / 90.0;
                let y = reckon(what, x as f64).ok_or(format!("{what:?} does not read as a formula of x"))? as f32;
                let slack = (high.1 - high.0) * 0.03;
                if y.is_finite() && y >= high.0 - slack && y <= high.1 + slack {
                    parts.last_mut().unwrap().push((x, y))
                } else if !parts.last().unwrap().is_empty() {
                    parts.push(vec![])
                }
            }
        }
        let last = parts.iter().rev().find(|p| p.len() > 1).and_then(|p| p.last().copied());
        let last = last.ok_or("nothing of it lies between the axes: choose other ranges")?;
        for p in parts.iter().filter(|p| p.len() > 1) {
            let on: Vec<P> = p.iter().map(|p| self.data(*p)).collect();
            made.strokes.push(Stroke::free(through(&on), ink, 3.2));
            self.passes(&through(&on))
        }
        if let Some(name) = words.next() {
            let (m, half) = (self.data(last), width(name, 28.0) / 2.0);
            let near = [(m.0 - half, m.1 - 24.0), (m.0 - half - 12.0, m.1 + 24.0), (m.0 + half + 12.0, m.1)];
            self.beside(name, 28.0, ink, &near, made, c);
        }
        Ok(())
    }
    /// Names with their numbers: "Mon" 3 "Tue" 5.
    fn bars(&mut self, l: &Line, made: &mut Made, c: &mut Chance) -> Result<(), String> {
        let mut all: Vec<(String, f32)> = vec![];
        let mut name = None;
        for b in &l.bits {
            match b {
                Bit::Quoted(w) => name = Some(w.clone()),
                Bit::Number(n) => all.extend(name.take().map(|w| (w, *n))),
                _ => {}
            }
        }
        let most = all.iter().map(|b| b.1).fold(0.0, f32::max);
        if all.is_empty() || most <= 0.0 {
            return Err("bars needs names with numbers, such as bars \"Mon\" 3 \"Tue\" 5".into());
        }
        let (w, h) = l.size().map_or((84.0 * UNIT, 34.0 * UNIT), |s| (s.0 * UNIT, s.1 * UNIT));
        let m = self.on(l.spots().first().copied().unwrap_or((50.0, h / UNIT / 2.0 + 8.0)));
        let (left, floor, step) = (m.0 - w / 2.0, m.1 + h / 2.0, w / all.len() as f32);
        made.strokes.push(Stroke::free(
            straight((left - 6.0, floor), (left + w + 6.0, floor), 0.0, c),
            Ink::Black,
            LINE,
        ));
        let ink = l.ink().unwrap_or(Ink::Blue);
        for (i, (name, n)) in all.iter().enumerate() {
            let (high, wide) = ((n / most * h).max(3.0), (step * 0.58).min(70.0));
            let area = Rect::new(left + step * (i as f32 + 0.5) - wide / 2.0, floor - high, wide, high);
            made.strokes.push(Stroke::free(boxed(&area, c), ink, LINE));
            made.strokes.extend(shade(&area, false, ink, c));
            let mut z = 28.0;
            while z > 18.0 && width(name, z) > step * 0.96 {
                z -= 1.0
            }
            let m = area.middle().0;
            self.centred(&[name.clone()], (m, floor + 18.0), z, Ink::Black, made, c);
            self.centred(&[crate::quiz::points(*n)], (m, area.y - 16.0), 28.0, ink, made, c);
        }
        Ok(())
    }
}

/// Lines across, the way a pen fills something.
fn shade(r: &Rect, is_round: bool, ink: Ink, c: &mut Chance) -> Vec<Stroke> {
    let (mut all, mut at) = (vec![], 11.0);
    let m = r.middle();
    while at < r.w + r.h {
        let one = ((r.x + at).min(r.right()), r.y + (at - r.w).max(0.0));
        let other = (r.x + (at - r.h).max(0.0), (r.y + at).min(r.bottom()));
        let way = straight(one, other, 0.0, c);
        let inside =
            |p: &P| !is_round || ((p.0 - m.0) / (r.w / 2.0)).powi(2) + ((p.1 - m.1) / (r.h / 2.0)).powi(2) < 0.95;
        let way: Vec<P> = way.into_iter().filter(inside).collect();
        if way.len() > 1 {
            all.push(Stroke::free(way, ink, 1.3))
        }
        at += 12.0
    }
    all
}
