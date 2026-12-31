//! When the pen is where. It is told how much time went by, and says what is to be shown.
use crate::pen::{long, Stroke, P};
use crate::sheet::{Does, Item, Sheet};

/// Something for whoever shows the board.
#[derive(Clone, Debug, PartialEq)]
pub enum Happens {
    Say(String),
    /// The pen waits until it is told to go on.
    Page(String),
    Open(usize),
    /// The exam stands ready to begin. The pen waits.
    Gate,
    Rest(f32),
    Save,
    Look(usize),
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Phase {
    /// The pen is lifted and goes to where the next stroke begins.
    Goes,
    Draws,
}

/// Where the pen is in all there is to do.
pub struct Player {
    /// The item, the stroke in it, and how much of that is drawn, from 0 to 1.
    pub at: usize,
    pub stroke: usize,
    pub part: f32,
    pub pen: P,
    /// The pen is on its way or writes.
    pub writes: bool,
    /// Something else has to happen first.
    pub held: bool,
    /// Much faster, as for the questions of an exam.
    pub haste: f32,
    phase: Phase,
    gone: f32,
    from: P,
    /// All the time there was, and until when they still read what was said last.
    clock: f32,
    read: f32,
}

/// What they need to read this.
fn reading(words: &str) -> f32 {
    680.0 + 44.0 * words.chars().count() as f32
}
fn takes(points: &[P], pace: f32) -> f32 {
    30.0 + long(points) / (1.05 * pace)
}
fn travels(far: f32) -> f32 {
    if far < 26.0 {
        24.0
    } else {
        (90.0 + far * 0.55).min(420.0)
    }
}
/// Slow, fast, slow.
fn both(t: f32) -> f32 {
    if t < 0.5 {
        4.0 * t * t * t
    } else {
        1.0 - (2.0 - 2.0 * t).powi(3) / 2.0
    }
}

impl Default for Player {
    fn default() -> Player {
        Player {
            at: 0,
            stroke: 0,
            part: 0.0,
            pen: (300.0, 120.0),
            writes: false,
            held: false,
            haste: 1.0,
            phase: Phase::Goes,
            gone: 0.0,
            from: (300.0, 120.0),
            clock: 0.0,
            read: 0.0,
        }
    }
}

impl Player {
    /// Everything there is stands there already, as when a board is opened again.
    pub fn skip(&mut self, sheet: &Sheet) {
        (self.at, self.stroke, self.part, self.gone) = (sheet.items.len(), 0, 0.0, 0.0);
        self.writes = false
    }
    /// Nothing more is drawn after the line it is at. Gives back the lines that are left out.
    pub fn cut(&mut self, sheet: &mut Sheet) -> Vec<String> {
        sheet.settle();
        sheet.cut(self.at + usize::from(self.stroke > 0 || self.part > 0.0))
    }
    pub fn idle(&self, sheet: &Sheet) -> bool {
        self.at >= sheet.ready()
    }
    /// Milliseconds until all is drawn and read.
    pub fn left(&self, sheet: &Sheet) -> f32 {
        let one = |(n, i): (usize, &Item)| match &i.does {
            Does::Ink(s, pace) => {
                let done = if n == 0 { self.stroke } else { 0 };
                let all: f32 = s.iter().skip(done).map(|s| takes(&s.points(), *pace) + 40.0).sum();
                all / self.haste + 60.0
            }
            Does::Say(w) => reading(w) * 0.3,
            Does::Page(_) => 1200.0,
            _ => 0.0,
        };
        let ink: f32 = sheet.items.iter().skip(self.at).enumerate().map(one).sum();
        ink.max(self.read - self.clock)
    }

    /// Goes on for so many milliseconds.
    pub fn advance(&mut self, sheet: &Sheet, ms: f32, happens: &mut dyn FnMut(Happens)) {
        self.clock += ms;
        let mut left = ms * self.haste;
        while !self.held && left > 0.0 {
            let Some(item) = sheet.items[..sheet.ready()].get(self.at) else { return self.writes = false };
            let mut next = |p: &mut Player, what: Option<Happens>| {
                (p.at, p.stroke, p.part, p.gone, p.phase) = (p.at + 1, 0, 0.0, 0.0, Phase::Goes);
                what.into_iter().for_each(&mut *happens)
            };
            match &item.does {
                Does::Ink(strokes, pace) => match strokes.get(self.stroke) {
                    None => next(self, None),
                    Some(s) => left = self.draw(s, *pace, left),
                },
                // One reads the last words to the end before new ones come.
                Does::Say(_) if self.clock < self.read => return self.writes = false,
                Does::Say(w) => {
                    self.read = self.clock + reading(w);
                    next(self, Some(Happens::Say(w.clone())))
                }
                // What stands beside the board is looked at once the words about it are read.
                Does::Page(_) | Does::Gate | Does::Rest(_) | Does::Save if self.clock < self.read => {
                    return self.writes = false
                }
                Does::Page(w) => {
                    self.held = true;
                    next(self, Some(Happens::Page(w.clone())))
                }
                Does::Gate => {
                    self.held = true;
                    next(self, Some(Happens::Gate))
                }
                Does::Rest(m) => next(self, Some(Happens::Rest(*m))),
                Does::Save => next(self, Some(Happens::Save)),
                Does::Open(id) => next(self, Some(Happens::Open(*id))),
                Does::Look => {
                    let at = self.at;
                    self.read = self.read.max(self.clock) + 1100.0;
                    next(self, Some(Happens::Look(at)));
                    // The eye needs its time to get there.
                    return;
                }
            }
        }
        if self.held {
            self.writes = false
        }
    }
    /// So much of the time is left after it.
    fn draw(&mut self, s: &Stroke, pace: f32, ms: f32) -> f32 {
        self.writes = true;
        let points = s.points();
        let first = points.first().copied().unwrap_or(self.pen);
        self.gone += ms;
        if self.phase == Phase::Goes {
            let far = (first.0 - self.from.0).hypot(first.1 - self.from.1);
            // To somewhere far up or down it does not fly across everything.
            let all = travels(far);
            if self.gone < all {
                let t = both(self.gone / all);
                let lift = (t * std::f32::consts::PI).sin() * (far * 0.06).min(16.0);
                self.pen =
