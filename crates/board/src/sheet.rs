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

