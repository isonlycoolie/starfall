//! One long sheet: what is written on it line by line, and never wiped away.
use crate::draw::{wrap, Drawing, Spot};
use crate::exam::Exam;
use crate::maths::formula;
use crate::pen::{unknown, width, write, Chance, Ink, Rect, Stroke, P};
use crate::quiz::Question;
use crate::read::{read, Line};
use crate::shape::{boxed, round, straight, through};

/// All of it is laid out for this width, however wide the window is.
pub const WIDE: f32 = 576.0;
pub const LEFT: f32 = 44.0;
pub(crate) const ROOM: f32 = WIDE - 2.0 * LEFT;
const TOP: f32 = 34.0;

/// What is done next, one after the other.
#[derive(Clone, Debug, PartialEq)]
pub enum Does {
    /// Strokes, and how fast the pen goes. 1 is a drawing.
    Ink(Vec<Stroke>, f32),
    /// Told to the person while the pen goes on.
    Say(String),
    /// Something to mark on the page beside the board, in the words the bridge acts with.
    Page(String),
    /// Goes back up to something.
    Look,
    /// From here on a question waits for its answer.
    Open(usize),
    /// Nothing below is written before they begin the exam.
    Gate,
    /// The pen rests for so many milliseconds, for them to look and think.
    Pause(f32),
    /// So many minutes for themselves.
    Rest(f32),
    /// The person is asked where to keep it.
    Save,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Item {
    pub does: Does,
    pub area: Rect,
    /// Not where the writing goes on, but somewhere above.
    pub aside: bool,
}

#[derive(Default)]
pub struct Sheet {
    pub title: String,
    pub items: Vec<Item>,
    pub questions: Vec<Question>,
    pub exam: Option<Exam>,
    /// Everything that made it what it is. Read again, it is the same board.
    pub script: Vec<String>,
    /// For each of those lines: how many items there were before it.
    starts: Vec<usize>,
    pub(crate) spots: Vec<Spot>,
    pub(crate) y: f32,
    pub(crate) chance: Option<Chance>,
    /// With the first item and the first words that belong to it.
    drawing: Option<(Drawing, usize, usize)>,
    /// Columns of the table that is being written.
    columns: Vec<f32>,
    /// What has a name in the drawings before.
    named: Vec<(String, Rect)>,
}

/// A line that only starfall writes begins with this.
pub const OWN: char = '=';

impl Sheet {
    pub fn new() -> Sheet {
        Sheet { y: TOP, chance: Some(Chance(7)), ..Sheet::default() }
    }
    pub(crate) fn c(&mut self) -> &mut Chance {
        self.chance.get_or_insert(Chance(7))
    }
    /// The end of what is laid out.
    pub fn high(&self) -> f32 {
        self.y
    }
    /// So many items stand still. A drawing is moved up when it is whole, so it does not begin before.
    pub fn ready(&self) -> usize {
        self.drawing.as_ref().map_or(self.items.len(), |d| d.1)
    }
    /// Nothing more comes for now.
    pub fn settle(&mut self) {
        if self.drawing.is_some() {
            let _ = self.add("end draw");
        }
    }
    pub(crate) fn put(&mut self, strokes: Vec<Stroke>, pace: f32, area: Rect, aside: bool) {
        self.items.push(Item { does: Does::Ink(strokes, pace), area, aside })
    }
    /// Time for what was made last.
    pub(crate) fn pause(&mut self, ms: f32) {
        let Some((area, aside)) = self.items.last().map(|i| (i.area, i.aside)) else { return };
        self.items.push(Item { does: Does::Pause(ms), area, aside })
    }
    fn plain(&mut self, does: Does) {
        let area = Rect::new(LEFT, self.y, ROOM, 1.0);
        self.items.push(Item { does, area, aside: false })
    }

    /// Takes one line. What is wrong with it is said in words, and the board stays as it was.
    pub fn add(&mut self, line: &str) -> Result<(), String> {
        let line = line.trim();
        if line.is_empty() || line.starts_with("```") {
            return Ok(());
        }
        let l = read(line);
        let had = self.items.len();
        if line.starts_with(OWN) {
            self.own(&l)?;
        } else {
            if l.words().iter().any(|w| unknown(w)) && !matches!(l.verb.as_str(), "say" | "page") {
                return Err("the pen here writes Latin and Cyrillic letters, numbers, Greek and signs of maths".into());
            }
            self.write_line(&l, line)?;
        }
        if self.items.len() > had || line.starts_with(OWN) || matches!(l.verb.as_str(), "draw" | "end" | "gap") {
            self.script.push(line.into());
            self.starts.push(had)
        }
        Ok(())
    }
    /// The board these lines made, once more. A line it does not know any more is left out.
    pub fn from<S: AsRef<str>>(script: &[S]) -> Sheet {
        let mut sheet = Sheet::new();
        script.iter().for_each(|l| drop(sheet.add(l.as_ref())));
        sheet.settle();
        sheet
    }
    /// Without the lines nobody has begun to draw. They are given back.
    pub fn cut(&mut self, begun: usize) -> Vec<String> {
        let n = self.starts.iter().take_while(|s| **s < begun).count();
        if n == self.script.len() {
            return vec![];
        }
        let gone = self.script.split_off(n);
        *self = Sheet::from(&self.script);
        gone
    }

    fn write_line(&mut self, l: &Line, line: &str) -> Result<(), String> {
        let ink = l.ink().unwrap_or_default();
        let known = matches!(l.verb.as_str(), "say" | "page" | "mark" | "back");
        if self.drawing.is_some() && !known {
            if l.verb == "end" {
                return self.end_drawing();
            }
            // Someone forgot to end it.
            if matches!(l.verb.as_str(), "title" | "head" | "draw" | "choose" | "fill" | "write" | "math" | "table") {
                self.end_drawing()?
            } else {
                return self.draw(l);
            }
        }
        if l.verb != "row" {
            self.columns.clear()
        }
        match l.verb.as_str() {
            "title" => {
                let words = l.first()?.to_string();
                if self.title.is_empty() {
                    self.title = words.clone()
                }
                self.heading(&words, 50.0, 3.2, true)
            }
            "head" => self.heading(&l.first()?.to_string(), 42.0, 2.9, false),
            "text" | "point" => {
                let small = if l.has("small") { 32.0 } else { 38.0 };
                let size = if l.has("big") { 46.0 } else { small };
                let bullet = l.verb == "point";
                let inset = if bullet || l.has("in") { 30.0 } else { 0.0 };
                self.paragraph(&l.first()?.replace("**", ""), size, ink, inset, bullet)
            }
            "math" | "formula" => self.math(&l.first()?.to_string(), ink, l.number("size")),
            "draw" => {
                self.y += 10.0;
                let new = Drawing::new((WIDE - 100.0 * crate::draw::UNIT) / 2.0, self.y);
                self.drawing = Some((new, self.items.len(), self.spots.len()));
                // So much is to be seen of it at once.
                let high = l.numbers().first().copied().unwrap_or(50.0).clamp(10.0, 150.0) * crate::draw::UNIT;
                self.items.push(Item {
                    does: Does::Ink(vec![], 1.0),
                    area: Rect::new(LEFT, self.y, ROOM, high),
                    aside: false,
                })
            }
            "gap" => self.y += 24.0,
            "table" | "row" => self.table(l)?,
            "mark" => self.mark(l)?,
            "back" => {
                let words = l.first()?.to_string();
                let area = self.find(&words).ok_or(format!("{words:?} is not on the board"))?.area;
                self.items.push(Item { does: Does::Look, area, aside: true })
            }
            "say" => self.plain(Does::Say(l.first()?.to_string())),
            "page" => {
                let rest = line.trim_start().strip_prefix("page").unwrap_or("").trim();
                self.plain(Does::Page(rest.into()));
                // They look over to their notes, read it there, and come back.
                self.pause((1600.0 + 45.0 * rest.chars().count() as f32).min(4500.0))
            }
            "choose" | "fill" | "write" => self.ask(l)?,
            "exam" => self.begin_exam(l)?,
            "break" => self.plain(Does::Rest(l.numbers().first().copied().unwrap_or(5.0).clamp(1.0, 30.0))),
            "save" => self.plain(Does::Save),
            "end" => {}
            other => return Err(format!("the board does not know {other:?}")),
        }
        Ok(())
    }

    /// Writes lines of words from here on down.
    pub(crate) fn lines(&mut self, lines: &[String], x: f32, size: f32, ink: Ink, wide: f32) -> Rect {
        let step = size * 1.08;
        let top = self.y;
        let letters: usize = lines.iter().map(|l| l.chars().count()).sum();
        // The more there is to write, the faster a hand gets.
        let pace = 1.25 * (letters as f32 / 22.0).sqrt().clamp(0.88, 2.1);
        for l in lines {
            let base = self.y + size * 0.74;
            let area = Rect::new(x, base - size * 0.58, width(l, size), size * 0.72);
            let strokes = write(l, (x, base), size, ink, wide, self.c());
            self.put(strokes, pace, Rect::new(x, self.y, area.w, step), false);
            self.spots.push(Spot { words: l.clone(), area, size });
            self.y += step
        }
        Rect::new(x, top, lines.iter().map(|l| width(l, size)).fold(0.0, f32::max), self.y - top)
    }
    pub(crate) fn heading(&mut self, words: &str, most: f32, wide: f32, under: bool) {
        if self.y > TOP + 1.0 {
            self.y += 34.0
        }
        let mut size = most;
        while size > most * 0.8 && width(words, size) > ROOM {
            size -= 1.0
        }
        let lines = wrap(words, size, ROOM);
        let area = self.lines(&lines, LEFT, size, Ink::Black, wide);
        if under {
            let y = area.bottom() - 2.0;
            let last = lines.last().map_or(0.0, |l| width(l, size));
            let way = straight((LEFT + 2.0, y), (LEFT + last, y - 3.0), 3.0, self.c());
            self.put(vec![Stroke::free(way, Ink::Blue, 3.2)], 0.9, Rect::new(LEFT, y - 4.0, last, 8.0), false);
            self.y += 12.0
        }
        self.pause(1000.0);
        self.y += 14.0
    }
    fn paragraph(&mut self, words: &str, size: f32, ink: Ink, inset: f32, bullet: bool) {
        if bullet {
            let m = (LEFT + 10.0, self.y + size * 0.52);
            let dot = Stroke::free(round(m, 3.0, 3.0, 0.6, self.c()), Ink::Blue, 4.6);
            self.put(vec![dot], 1.0, Rect::new(LEFT, self.y, 20.0, size), false)
        }
        let lines = wrap(words, size, ROOM - inset);
        self.lines(&lines, LEFT + inset, size, ink, 2.6);
        self.pause((700.0 + 20.0 * words.chars().count() as f32).min(2600.0));
        self.y += 10.0
    }
    fn math(&mut self, words: &str, ink: Ink, size: Option<f32>) {
        let mut size = size.unwrap_or(46.0).clamp(28.0, 70.0);
        let mut laid = formula(words, size);
        while laid.wide > ROOM - 24.0 && size > 24.0 {
            size -= 1.0;
            laid = formula(words, size)
        }
        self.y += 8.0;
        let at = (LEFT + 24.0, self.y + laid.up);
        let area = Rect::new(at.0, self.y, laid.wide, laid.up + laid.down);
        let strokes = laid.ink(at, ink, 2.8, self.c());
        self.put(strokes, 1.15, area, false);
        self.pause(1800.0);
        self.spots.push(Spot { words: words.into(), area, size });
        self.y += area.h + 20.0
    }

    fn end_drawing(&mut self) -> Result<(), String> {
        let Some((mut d, item, spot)) = self.drawing.take() else { return Ok(()) };
        // Nobody leaves half a board empty above a drawing.
        // What was marked further up meanwhile stays where it is.
        let from = d.at.1 - 30.0;
        let its = move |i: &Item| {
            let moves = match &i.does {
                Does::Ink(s, _) => !s.is_empty(),
                other => matches!(other, Does::Pause(_)),
            };
            moves && i.area.bottom() > from
        };
        let inked = self.items[item + 1..].iter().filter(|i| its(i));
        let top = inked.map(|i| i.area.y).fold(f32::MAX, f32::min);
        let by = if top == f32::MAX { 0.0 } else { (top - d.at.1 - 4.0).max(0.0) };
        d.lift(by);
        self.spots[spot..].iter_mut().for_each(|s| s.area.y -= by);
        for i in self.items[item + 1..].iter_mut().filter(|i| its(i)) {
            i.area.y -= by;
            if let Does::Ink(all, _) = &mut i.does {
                all.iter_mut().for_each(|s| s.lift(by))
            }
        }
        self.items[item].area.h = d.low - d.at.1;
        // A drawing is understood as a whole.
        self.pause(2600.0);
        // With room for a new name under the lowest one.
        self.y = d.low + 54.0;
        self.named.extend(d.named());
        Ok(())
    }
    fn draw(&mut self, l: &Line) -> Result<(), String> {
        let Some((mut d, item, spot)) = self.drawing.take() else { return Ok(()) };
        let made = d.add(l, self.c());
        let top = d.at.1;
        self.y = self.y.max(d.low);
        self.drawing = Some((d, item, spot));
        let made = made?;
        let area = made.strokes.iter().map(Stroke::area).reduce(|a, b| a.with(&b)).unwrap_or_default();
        self.spots.extend(made.spots);
        self.put(made.strokes, 1.1, Rect { y: area.y.max(top), ..area }, false);
        self.pause(350.0);
        Ok(())
    }

    fn table(&mut self, l: &Line) -> Result<(), String> {
        let cells: Vec<String> = l.words().iter().map(|w| w.to_string()).collect();
        if cells.is_empty() {
            return Err("a row needs its cells in quotes".into());
        }
        let head = l.verb == "table" || self.columns.is_empty();
        if head {
            self.y += 6.0;
            // A column is as wide as its share of the letters, but none is lost.
            let share: Vec<f32> = cells.iter().map(|c| (c.chars().count() as f32).clamp(7.0, 16.0)).collect();
            let all: f32 = share.iter().sum();
            self.columns = share.iter().map(|s| s / all * ROOM).collect()
        }
        let (top, mut low, mut x) = (self.y, self.y, LEFT);
        for (cell, wide) in cells.iter().zip(self.columns.clone()) {
            self.y = top + 6.0;
            let (size, ink) = if head { (32.0, Ink::Blue) } else { (29.0, Ink::Black) };
            let lines = wrap(cell, size, wide - 14.0);
            self.lines(&lines, x + 2.0, size, ink, 2.5);
            low = low.max(self.y + 6.0);
            x += wide
        }
        self.y = low;
        let way = straight((LEFT, low), (LEFT + ROOM, low - 1.0), 0.0, self.c());
        let line = Stroke::free(way, Ink::Black, if head { 2.6 } else { 1.2 });
        self.put(vec![line], 1.8, Rect::new(LEFT, low - 2.0, ROOM, 4.0), false);
        self.pause(900.0);
        self.y += 4.0;
        Ok(())
    }

    /// Where these words were written last.
    pub fn find(&self, words: &str) -> Option<Spot> {
        let low = words.trim().to_lowercase();
        let part = |s: &Spot| {
            let at = s.words.to_lowercase().find(&low)?;
            let (before, it) = (s.words.get(..at)?, s.words.get(at..at + low.len()).unwrap_or(&s.words));
            let area = Rect { x: s.area.x + width(before, s.size), w: width(it, s.size), ..s.area };
            Some(Spot { words: it.into(), area, size: s.size })
        };
        // What is called exactly that, such as a thing in a drawing, before a sentence that only says it.
        let exact = self.spots.iter().rev().filter(|s| s.words.trim().to_lowercase() == low).find_map(part);
        let written = exact.or_else(|| self.spots.iter().rev().filter(|_| !low.is_empty()).find_map(part));
        let drawn = || {
            let now = self.drawing.as_ref().and_then(|d| d.0.place_of(&low));
            now.or_else(|| self.named.iter().rev().find(|n| n.0 == low).map(|n| n.1))
        };
        written.or_else(|| drawn().map(|area| Spot { words: words.into(), area, size: 32.0 }))
    }
    fn mark(&mut self, l: &Line) -> Result<(), String> {
        let on = l.first()?.to_string();
        let spot = self.find(&on).ok_or(format!("{on:?} is not on the board, so it cannot be marked"))?;
        let (a, m) = (spot.area, spot.area.middle());
        let has = |w: &str| l.has(w);
        let red = l.ink().unwrap_or(Ink::Red);
        let (strokes, pace) = if has("underline") || has("under") {
            let y = a.bottom() + 1.0;
            let way = straight((a.x - 2.0, y), (a.right() + 3.0, y - 1.0), 2.5, self.c());
            (vec![Stroke::free(way, l.ink().unwrap_or(Ink::Blue), 3.0)], 0.8)
        } else if has("highlight") {
            let way = straight((a.x + 3.0, m.1 + 1.0), (a.right() - 3.0, m.1), 0.0, self.c());
            (vec![Stroke::free(way, Ink::Marker, a.h * 0.95)], 0.7)
        } else if has("strike") || has("cross") {
            let way = straight((a.x - 6.0, m.1 + 3.0), (a.right() + 6.0, m.1 - 3.0), 2.0, self.c());
            (vec![Stroke::free(way, red, 3.0)], 0.9)
        } else if has("tick") {
            (vec![tick((a.right() + 12.0, m.1 + 6.0), 30.0)], 0.8)
        } else if has("box") {
            let way = boxed(&a.wider(8.0), self.c());
            (vec![Stroke::free(way, red, LINE)], 0.95)
        } else {
            let way = round(m, a.w / 2.0 + 13.0, a.h / 2.0 + 8.0, 0.12, self.c());
            (vec![Stroke::free(way, red, LINE)], 0.95)
        };
        let area = strokes.iter().map(Stroke::area).reduce(|a, b| a.with(&b)).unwrap_or(a);
        self.put(strokes, pace, area, true);
        if let Some(new) = l.words().get(1) {
            // The real name goes under the old one, or next to it.
            let (wide, size) = (width(new, 36.0), 36.0);
            let near = [(m.0, a.bottom() + 22.0), (a.right() + wide / 2.0 + 14.0, m.1), (m.0, a.y - 20.0)];
            let place = |p: &P| Rect::new(p.0 - wide / 2.0, p.1 - 14.0, wide, 28.0);
            let cost = |p: &P| {
                let r = place(p);
                let out = (r.right() - WIDE + 6.0).max(0.0) + (6.0 - r.x).max(0.0);
                self.spots.iter().map(|s| s.area.shared(&r)).sum::<f32>() + out * 50.0
            };
            let best = near.iter().copied().reduce(|a, b| if cost(&b) + 1.0 < cost(&a) { b } else { a }).unwrap_or(m);
            let area = place(&best);
            let strokes = write(new, (area.x, best.1 + 9.0), size, red, 3.0, self.c());
            self.spots.push(Spot { words: new.to_string(), area, size });
            self.put(strokes, 1.25, area, true);
            if self.drawing.is_none() {
                self.y = self.y.max(area.bottom() + 24.0)
            }
        }
        Ok(())
    }

    /// Something of what is on the board as an AI is told of it, the oldest part only by its headings.
    pub fn told(&self, letters: usize) -> String {
        let shown = |l: &&String| !["say ", "page ", "back "].iter().any(|v| l.starts_with(v));
        let lines: Vec<&String> = self.script.iter().filter(shown).collect();
        let mut from = lines.len();
        let mut size = 0;
        while from > 0 && size + lines[from - 1].len() < letters {
            from -= 1;
            size += lines[from].len() + 1
        }
        let headings = lines[..from].iter().filter(|l| ["title", "head", "exam"].iter().any(|v| l.starts_with(v)));
        let old: String = headings.map(|l| format!("{l}\n")).collect();
        let more = if from > 0 { "...\n" } else { "" };
        old + more + &lines[from..].iter().map(|l| format!("{l}\n")).collect::<String>()
    }
}

pub(crate) const LINE: f32 = 2.8;

pub(crate) fn tick(at: P, size: f32) -> Stroke {
    let z = size / 34.0;
    let p = |x: f32, y: f32| (at.0 + x * z, at.1 + y * z);
    Stroke::free(through(&[p(0.0, -13.0), p(6.0, -6.0), p(10.0, 0.0), p(17.0, -19.0), p(31.0, -34.0)]), Ink::Green, 3.6)
}
