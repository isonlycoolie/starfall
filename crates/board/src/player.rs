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
    /// How fast this teacher writes. People may ask for it slower or faster.
    pub tempo: f32,
    phase: Phase,
    gone: f32,
    from: P,
    /// All the time there was, and until when they still read what was said last.
    clock: f32,
    read: f32,
    looks: f32,
    stays: f32,
}

/// The speed of a hand that somebody follows and thinks along with: four or five letters a second.
pub const HUMAN: f32 = 0.5;

/// What they need to read this.
fn reading(words: &str) -> f32 {
    900.0 + 60.0 * words.chars().count() as f32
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

/// Milliseconds until the eye is where it was sent, and how long it stays with what was marked there.
const LOOKS: f32 = 650.0;
const STAYS: f32 = 2000.0;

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
            tempo: HUMAN,
            phase: Phase::Goes,
            gone: 0.0,
            from: (300.0, 120.0),
            clock: 0.0,
            read: 0.0,
            looks: 0.0,
            stays: 0.0,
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
    /// Milliseconds of the pen in one that went by.
    fn rate(&self) -> f32 {
        if self.haste > 1.0 {
            self.haste
        } else {
            self.tempo
        }
    }
    /// Who wants it slower also gets more time to read.
    fn reading(&self, words: &str) -> f32 {
        reading(words) * HUMAN / self.tempo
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
                all / self.rate() + 60.0
            }
            Does::Say(w) => self.reading(w) * 0.3,
            Does::Page(_) => 1200.0,
            Does::Pause(m) if self.haste <= 1.0 => m * HUMAN / self.tempo,
            _ => 0.0,
        };
        let ink: f32 = sheet.items.iter().skip(self.at).enumerate().map(one).sum();
        ink.max(self.read - self.clock)
    }

    /// Goes on for so many milliseconds.
    pub fn advance(&mut self, sheet: &Sheet, ms: f32, happens: &mut dyn FnMut(Happens)) {
        self.clock += ms;
        let mut left = ms * self.rate();
        while !self.held && left > 0.0 {
            let Some(item) = sheet.items[..sheet.ready()].get(self.at) else { return self.writes = false };
            let mut next = |p: &mut Player, what: Option<Happens>| {
                (p.at, p.stroke, p.part, p.gone, p.phase) = (p.at + 1, 0, 0.0, 0.0, Phase::Goes);
                what.into_iter().for_each(&mut *happens)
            };
            match &item.does {
                Does::Ink(..) if self.waits(item) => return self.writes = false,
                Does::Ink(strokes, pace) => match strokes.get(self.stroke) {
                    None => {
                        if item.aside {
                            self.stays = self.clock + STAYS
                        }
                        next(self, None)
                    }
                    Some(s) => left = self.draw(s, *pace, left),
                },
                // The pen rests where it is, and they look at what was made.
                Does::Pause(m) => {
                    let all = if self.haste > 1.0 { 0.0 } else { m * HUMAN };
                    self.gone += left;
                    if self.gone < all {
                        return;
                    }
                    left = self.gone - all;
                    next(self, None)
                }
                // One reads the last words to the end before new ones come.
                Does::Say(_) if self.clock < self.read => return self.writes = false,
                Does::Say(w) => {
                    self.read = self.clock + self.reading(w);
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
                Does::Rest(m) => {
                    self.held = true;
                    next(self, Some(Happens::Rest(*m)))
                }
                Does::Save => next(self, Some(Happens::Save)),
                Does::Open(id) => next(self, Some(Happens::Open(*id))),
                Does::Look => {
                    let at = self.at;
                    self.read = self.read.max(self.clock) + 1100.0;
                    (self.looks, self.stays) = (self.clock + LOOKS, self.clock + LOOKS + STAYS);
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
    /// Who is shown something further up needs a moment to find it there, and another one before it goes on below.
    fn waits(&self, item: &Item) -> bool {
        let begins = self.stroke == 0 && self.gone == 0.0;
        begins && (self.clock < self.looks || !item.aside && self.clock < self.stays)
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
                    (self.from.0 + (first.0 - self.from.0) * t, self.from.1 + (first.1 - self.from.1) * t - lift);
                return 0.0;
            }
            self.gone -= all;
            self.phase = Phase::Draws;
            self.pen = first
        }
        let all = takes(&points, pace);
        let t = (self.gone / all).min(1.0);
        // It begins fast and ends a little slower.
        self.part = (t * (1.35 - 0.35 * t)).min(1.0);
        self.pen = along(&points, self.part);
        if t < 1.0 {
            return 0.0;
        }
        let over = self.gone - all;
        (self.stroke, self.part, self.gone, self.phase, self.from) = (self.stroke + 1, 0.0, 0.0, Phase::Goes, self.pen);
        over
    }
}

/// The point at this share of the way.
pub fn along(points: &[P], part: f32) -> P {
    let mut left = long(points) * part;
    for w in points.windows(2) {
        let one = (w[1].0 - w[0].0).hypot(w[1].1 - w[0].1);
        if left <= one && one > 0.0 {
            let t = left / one;
            return (w[0].0 + (w[1].0 - w[0].0) * t, w[0].1 + (w[1].1 - w[0].1) * t);
        }
        left -= one
    }
    points.last().copied().unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sheet(lines: &[&str]) -> Sheet {
        let mut s = Sheet::new();
        lines.iter().for_each(|l| s.add(l).unwrap());
        s
    }
    /// All that happened, and after how many ms it was over.
    fn play(s: &Sheet, p: &mut Player) -> (Vec<Happens>, f32) {
        let (mut all, mut ms) = (vec![], 0.0);
        while !p.idle(s) && !p.held && ms < 600_000.0 {
            p.advance(s, 16.0, &mut |h| all.push(h));
            ms += 16.0
        }
        (all, ms)
    }

    #[test]
    fn words_and_pen_go_together() {
        let s = sheet(&[r#"say "Think of a restaurant""#, r#"head "Like a restaurant""#, r#"say "You sit down""#]);
        let (all, ms) = play(&s, &mut Player::default());
        assert_eq!(all, [Happens::Say("Think of a restaurant".into()), Happens::Say("You sit down".into())]);
        assert!((3000.0..12000.0).contains(&ms), "{ms}");
    }
    #[test]
    fn long_texts_are_written_faster_for_each_letter() {
        let time = |line: &str| {
            let ms = play(&sheet(&[line]), &mut Player::default()).1;
            ms / (line.len() - 7) as f32
        };
        let long = "An interface lets one program ask another one for something, without knowing how it is made inside";
        let (a, b) = (time(&format!("text \"{long}\"")), time(r#"text "The waiter""#));
        assert!(a < 0.85 * b, "{a} {b}");
    }
    #[test]
    fn what_is_left_is_known_and_can_be_cut() {
        let mut s = sheet(&[r#"text "One""#, r#"text "Two""#]);
        let mut p = Player::default();
        let all = p.left(&s);
        (0..60).for_each(|_| p.advance(&s, 16.0, &mut |_| {}));
        assert!(p.left(&s) < all && !p.idle(&s), "{} {all}", p.left(&s));
        assert_eq!(p.cut(&mut s), [r#"text "Two""#]);
        play(&s, &mut p);
        assert!(p.idle(&s) && p.left(&s) <= 0.0);
    }
    #[test]
    fn it_writes_like_a_hand_and_rests() {
        let words = "You never walk into the kitchen. You tell the waiter, and the food comes to you.";
        let s = sheet(&[&format!("text \"{words}\"")]);
        let time = |mut p: Player| play(&s, &mut p).1 / 1000.0;
        let human = time(Player::default());
        assert!((3.0..5.5).contains(&(words.len() as f32 / human)), "{human}");
        assert!(time(Player { tempo: HUMAN / 2.0, ..Player::default() }) > 1.8 * human);
        // Nobody waits for the paper of an exam.
        assert!(time(Player { haste: 9.0, ..Player::default() }) < human / 9.0);
    }
    #[test]
    fn a_page_holds_the_pen() {
        let s = sheet(&[r#"page "requests" circle red"#, r#"text "After""#]);
        let mut p = Player::default();
        assert_eq!(play(&s, &mut p).0, [Happens::Page("\"requests\" circle red".into())]);
        assert!(p.held);
        p.held = false;
        play(&s, &mut p);
        assert!(p.idle(&s));
    }
}
