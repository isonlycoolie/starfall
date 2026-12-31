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

