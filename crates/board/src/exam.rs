//! Questions as they stand on the board, their answers, and the paper that is made of many of them.
use crate::draw::{wrap, Spot};
use crate::pen::{width, write, Ink, Rect, Stroke, P};
use crate::quiz::{points, Kind, Question};
use crate::read::Line;
use crate::shape::{round, straight};
use crate::sheet::{tick, Does, Item, Sheet, LEFT, LINE, ROOM};

#[derive(Clone, Debug, PartialEq, Default)]
pub struct Exam {
    pub title: String,
    pub minutes: f32,
    /// The questions that belong to it, from and to.
    pub from: usize,
    pub to: usize,
    /// When they began, in seconds since 1970.
    pub began: Option<u64>,
    /// Nothing can be answered any more.
    pub closed: bool,
    pub total: bool,
}

/// Of a gap in the words.
const GAP: &str = "___";
/// A pencil mark for the points, and room for them.
const MARGIN: f32 = 64.0;

impl Exam {
    pub fn ends(&self) -> Option<u64> {
        self.began.map(|b| b + (self.minutes * 60.0) as u64)
    }
}

impl Sheet {
    pub(crate) fn begin_exam(&mut self, l: &Line) -> Result<(), String> {
        if self.exam.as_ref().is_some_and(|e| !e.closed) {
            return Err("there is an exam on the board already: let them finish it first".into());
        }
        let minutes = l.numbers().first().copied().ok_or("exam needs its minutes, such as exam \"Networks\" 30")?;
        let (title, from) = (l.first()?.to_string(), self.questions.len());
        self.exam = Some(Exam { title, minutes: minutes.clamp(0.2, 600.0), from, to: from, ..Exam::default() });
        self.items.push(Item { does: Does::Gate, area: Rect::new(LEFT, self.y, ROOM, 40.0), aside: false });
        Ok(())
    }
    /// So many questions and points there are in it.
    pub fn size_of_exam(&self) -> (usize, f32) {
        let Some(e) = &self.exam else { return (0, 0.0) };
        let all = &self.questions[e.from..e.to];
        (all.len(), all.iter().filter_map(|q| q.worth).sum())
    }

    pub(crate) fn ask(&mut self, l: &Line) -> Result<(), String> {
        let in_exam = self.exam.as_ref().is_some_and(|e| !e.closed);
        let words = l.words();
        let prompt = l.first()?.to_string();
        let worth = in_exam.then(|| l.leading().unwrap_or(1.0).clamp(0.5, 100.0));
        let kind = match l.verb.as_str() {
            "choose" => {
                let all: Vec<String> = words[1..].iter().map(|w| w.trim().to_string()).collect();
                if all.len() < 2 {
                    return Err("choose needs two answers or more, with * before the right one".into());
                }
                let right = (0..all.len()).filter(|i| all[*i].starts_with('*')).collect();
                let all = all.iter().map(|a| a.strip_prefix('*').unwrap_or(a).trim().to_string()).collect();
                Kind::Choose(all, right)
            }
            "fill" => {
                let gaps = prompt.split(GAP).count() - 1;
                let forms = |w: &&str| w.split('|').map(|f| f.trim().to_string()).collect::<Vec<_>>();
                let right: Vec<Vec<String>> = words[1..].iter().map(forms).collect();
                if gaps == 0 || right.len() != gaps {
                    return Err("fill needs ___ in its words, and what is right for each of them, in quotes".into());
                }
                Kind::Fill(right)
            }
            _ => {
                let lines = l.number("lines").unwrap_or(3.0).clamp(1.0, 12.0) as usize;
                Kind::Write(lines, words.get(1).unwrap_or(&"").to_string())
            }
        };
        if in_exam && matches!(&kind, Kind::Choose(_, right) if right.is_empty()) {
            return Err("in an exam one answer of choose has to be right: put * before it".into());
        }
        self.y += 18.0;
        let top = self.y;
        let id = self.questions.len();
        let number = self.exam.as_ref().filter(|_| in_exam).map(|e| id - e.from + 1);
        let x = LEFT + if number.is_some() { 36.0 } else { 0.0 };
        if let Some(n) = number {
            let strokes = write(&format!("{n}."), (LEFT, self.y + 27.0), 36.0, Ink::Blue, 2.8, self.c());
            self.put(strokes, 1.25, Rect::new(LEFT, self.y, 30.0, 40.0), false)
        }
        let margin = (LEFT + ROOM - MARGIN + 34.0, self.y + 27.0);
        if let Some(n) = worth {
            let strokes = write(&format!("/{}", points(n)), margin, 30.0, Ink::Black, 2.2, self.c());
            self.put(strokes, 1.25, Rect::new(margin.0, self.y, 30.0, 40.0), false)
        }
        let room = LEFT + ROOM - x - if worth.is_some() { MARGIN } else { 0.0 };
        let mut size = 34.0;
        let mut places = vec![];
        match &kind {
            Kind::Choose(all, _) => {
                self.lines(&wrap(&prompt, 36.0, room), x, 36.0, Ink::Black, 2.6);
                self.y += 6.0;
                for a in all {
                    let (from, m) = (self.y, (x + 16.0, self.y + 20.0));
                    let ring = Stroke::free(round(m, 10.0, 10.0, 0.1, self.c()), Ink::Black, 2.2);
                    self.put(vec![ring], 1.4, Rect::new(x, from, 34.0, 40.0), false);
                    self.lines(&wrap(a, 34.0, room - 40.0), x + 40.0, 34.0, Ink::Black, 2.5);
                    self.y = self.y.max(from + 40.0) + 4.0;
                    places.push(Rect::new(x, from, room, self.y - from - 2.0))
                }
            }
            Kind::Fill(right) => {
                size = 36.0;
                places = self.with_gaps(&prompt, right, x, room)
            }
            Kind::Write(lines, _) => {
                self.lines(&wrap(&prompt, 36.0, room), x, 36.0, Ink::Black, 2.6);
                let from = self.y + 2.0;
                let step = 40.0;
                let end = LEFT + ROOM;
                for i in 1..=*lines {
                    let y = from + step * i as f32;
                    let rule = Stroke::free(straight((x, y), (end, y), 0.0, self.c()), Ink::Black, 0.9);
                    self.put(vec![rule], 3.0, Rect::new(x, y - step, end - x, step), false)
                }
                places.push(Rect::new(x, from, end - x, step * *lines as f32 + 4.0));
                // Room for what is said about it.
                self.y = from + step * *lines as f32 + if in_exam { 74.0 } else { 12.0 }
            }
        }
        self.y += 8.0;
        let area = Rect::new(LEFT, top, ROOM, self.y - top);
        self.questions.push(Question {
            kind,
            words: prompt,
            area,
            places,
            size,
            worth,
            margin,
            answer: None,
            got: None,
        });
        self.items.push(Item { does: Does::Open(id), area, aside: false });
        if let Some(e) = self.exam.as_mut().filter(|_| in_exam) {
            e.to = id + 1
        }
        Ok(())
    }

    /// Words with a line where something is missing.
    fn with_gaps(&mut self, prompt: &str, right: &[Vec<String>], x: f32, room: f32) -> Vec<Rect> {
        let size = 36.0;
        let (mut at, mut places, mut line) = (x, vec![], String::new());
        let (space, mut from) = (width(" ", size), x);
        let mut gaps = right.iter();
        let ends: Vec<String> = prompt.replace(GAP, " ___ ").split_whitespace().map(String::from).collect();
        let flush = |s: &mut Sheet, line: &mut String, from: f32| {
            if !line.is_empty() {
                let y = s.y;
                s.lines(&[std::mem::take(line)], from, size, Ink::Black, 2.6);
                s.y = y
            }
        };
        let step = size * 1.32;
        for word in ends {
            let gap = word == GAP;
            let forms = if gap { gaps.next() } else { None };
            let longest = forms.map(|f| f.iter().map(|f| width(f, size)).fold(0.0, f32::max));
            let wide = longest.map_or(width(&word, size), |w| (w * 1.25 + 36.0).clamp(96.0, room));
            let point = !gap && word.chars().all(|c| ".,;:?!)".contains(c));
            if at + wide > x + room && at > x && !point {
                flush(self, &mut line, from);
                self.y += step;
                (at, from) = (x, x)
            }
            if gap {
                flush(self, &mut line, from);
                let y = self.y + size * 0.82;
                let under = Stroke::free(straight((at, y), (at + wide, y - 1.0), 0.0, self.c()), Ink::Blue, 2.4);
                let area = Rect::new(at, self.y - 4.0, wide, size * 1.1);
                self.put(vec![under], 1.0, area, false);
                places.push(area);
                at += wide + space;
                from = at
            } else {
                let glue = if line.is_empty() || point { "" } else { " " };
                if point && line.is_empty() {
                    from -= space * 0.7
                }
                line += &format!("{glue}{word}");
                at += wide + if point { 0.0 } else { space }
            }
        }
        flush(self, &mut line, from);
        self.y += step;
        places
    }

    /// Lines of ours: what the person did, and what came of it.
    pub(crate) fn own(&mut self, l: &Line) -> Result<(), String> {
        let words: Vec<String> = l.words().iter().map(|w| w.to_string()).collect();
        let n = l.numbers();
        let id = || n.first().map(|n| *n as usize).filter(|i| *i < self.questions.len());
        match l.verb.as_str() {
            "=answer" => {
                let id = id().ok_or("there is no such question")?;
                self.answered(id, words)
            }
            "=got" => {
                let id = id().ok_or("there is no such question")?;
                let got = n.get(1).copied().unwrap_or(0.0);
                self.marked(id, got, words.first().map_or("", |w| w))
            }
            "=begin" => {
                let at = words.first().and_then(|w| w.parse().ok()).ok_or("no time")?;
                self.exam.iter_mut().for_each(|e| e.began = Some(at))
            }
            "=close" => self.close(),
            other => return Err(format!("{other} is not known")),
        }
        Ok(())
    }
