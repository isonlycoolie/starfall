//! The board both sides share: the AI writes on it, the window draws it, and the person answers on it.
use crate::history::now as seconds;
use starfall_board::player::{Happens, Player, HUMAN};
use starfall_board::{Exam, Kind, Sheet};
use std::sync::{Condvar, Mutex, MutexGuard};
use std::time::{Duration, Instant};

/// Whatever is not known to be right is asked of the AI.
const WAITS: &str = "a question waits for their answer: write end board, and go on when it is there";
/// Somebody who was away so long had their break already.
const AWAY: Duration = Duration::from_secs(6 * 60);

#[derive(Default)]
pub struct Desk {
    pub sheet: Sheet,
    pub player: Player,
    /// The window with it is there.
    pub open: bool,
    /// Something is to be marked on the page beside it. The pen waits until it is.
    pub page: Option<String>,
    /// A break, and when it is over.
    pub rest: Option<Instant>,
    /// It is over, and the AI has not heard of it.
    back: bool,
    /// Answered, and the AI has not heard of it.
    pub answered: Vec<usize>,
    /// Handed in, and the AI has not heard of it.
    handed_in: bool,
    /// The person is asked first, and nothing goes on before they answered.
    asks: bool,
    /// What they would answer right now, for each question.
    pub drafts: Vec<Vec<String>>,
    /// When the lesson began or went on after a break, and when something last happened.
    began: Option<Instant>,
    last: Option<Instant>,
    /// Lines that are not on the disk yet.
    pub unsaved: bool,
}

static DESK: Mutex<Option<Desk>> = Mutex::new(None);
static BELL: Condvar = Condvar::new();

type Held = MutexGuard<'static, Option<Desk>>;

fn hold() -> Held {
    DESK.lock().unwrap_or_else(|b| b.into_inner())
}
/// Do this with the board. Whoever waits for something on it looks again.
pub fn with<T>(act: impl FnOnce(&mut Desk) -> T) -> T {
    let done = act(hold().get_or_insert_default());
    BELL.notify_all();
    done
}
/// Looks at it again and again until this gives an answer, or `None` when `stop` says so.
pub fn wait<T>(mut look: impl FnMut(&mut Desk) -> Option<T>, stop: impl Fn() -> bool) -> Option<T> {
    let mut held = hold();
    loop {
        if let Some(found) = look(held.get_or_insert_default()) {
            return Some(found);
        }
        if stop() {
            return None;
        }
        held = BELL.wait_timeout(held, Duration::from_millis(60)).unwrap_or_else(|b| b.into_inner()).0
    }
}

impl Desk {
    /// One from before, as it was left.
    pub fn from(script: &[String]) -> Desk {
        let sheet = Sheet::from(script);
        let mut player = Player::default();
        player.skip(&sheet);
        let mut desk = Desk { sheet, player, ..Desk::default() };
        // Time went on while it was away. No exam waits for anybody.
        desk.look_at_clock();
        desk
    }
    pub fn is_empty(&self) -> bool {
        self.sheet.script.is_empty()
    }
    /// A lesson begins here, or goes on.
    pub fn begin(&mut self) {
        self.open = true;
        let now = Instant::now();
        if self.last.is_none_or(|l| now - l > AWAY) {
            self.began = Some(now)
        }
        self.last = Some(now)
    }
    /// Minutes since they last had a break.
    pub fn minutes(&self) -> u64 {
        self.began.map_or(0, |b| b.elapsed().as_secs() / 60)
    }

    /// A line of the AI.
    pub fn write(&mut self, line: &str) -> Result<(), String> {
        let line = line.trim();
        self.last = Some(Instant::now());
        if line.starts_with(starfall_board::OWN) {
            return Err("a line cannot begin with =".into());
        }
        let (verb, rest) = line.split_once(' ').unwrap_or((line, ""));
        if verb == "grade" {
            return self.grade(rest);
        }
        if verb == "pace" {
            return self.pace(rest);
        }
        let asks = matches!(verb, "choose" | "fill" | "write");
        if self.asks && !asks && !matches!(verb, "" | "say") {
            return Err(WAITS.into());
        }
        if self.exam().is_some_and(|e| e.began.is_some()) {
            return Err("the exam is on: nothing is written on the board before they hand it in".into());
        }
        self.sheet.add(line)?;
        self.player.haste = 1.0;
        self.asks |= asks && self.exam().is_none();
        self.unsaved = true;
        Ok(())
    }
    /// They want it slower, or faster.
    fn pace(&mut self, how: &str) -> Result<(), String> {
        let now = self.player.tempo;
        let to = match how.trim() {
            "slower" => now * 0.7,
            "faster" => now * 1.4,
            "normal" => HUMAN,
            _ => return Err("pace is slower, faster or normal".into()),
        };
        self.player.tempo = to.clamp(HUMAN * 0.4, HUMAN * 3.0);
        Ok(())
    }
    /// What the AI thinks of an answer in their own words: its number, the points and why.
    fn grade(&mut self, rest: &str) -> Result<(), String> {
        const HOW: &str = "grade needs the number of the question and the points, such as grade 3 2.5 \"why\"";
        let mut words = rest.splitn(3, ' ');
        let id = words.next().and_then(|w| w.trim_start_matches('Q').parse::<usize>().ok()).ok_or(HOW)?;
        let got = words.next().and_then(|w| w.parse::<f32>().ok()).ok_or(HOW)?;
        let q = id.checked_sub(1).and_then(|i| self.sheet.questions.get(i)).ok_or(format!("there is no Q{id}"))?;
        if q.got.is_some() || q.answer.is_none() {
            return Err(format!("Q{id} has its points already, or no answer"));
        }
        self.own(&format!("=got {} {got} {}", id - 1, words.next().unwrap_or("\"\"")))
    }
    fn own(&mut self, line: &str) -> Result<(), String> {
        self.sheet.add(line)?;
        self.unsaved = true;
        Ok(())
    }

    /// The exam that is not over yet.
    pub fn exam(&self) -> Option<&Exam> {
        self.sheet.exam.as_ref().filter(|e| !e.closed)
    }
    /// Seconds they still have for it.
    pub fn time_left(&self) -> Option<u64> {
        self.exam().and_then(Exam::ends).map(|e| e.saturating_sub(seconds()))
    }
    pub fn start_exam(&mut self) {
        if self.exam().is_some_and(|e| e.began.is_none()) {
            let _ = self.own(&format!("=begin \"{}\"", seconds()));
            // Nobody waits for a paper to be written.
            (self.player.held, self.player.haste) = (false, 9.0)
        }
    }
    /// All of it counts as it stands. There is no more time after the time.
    pub fn hand_in(&mut self) {
        let Some(e) = self.exam().filter(|e| e.began.is_some()).cloned() else { return };
        for id in e.from..e.to {
            let said = self.draft(id).to_vec();
            if said.iter().any(|s| !s.trim().is_empty()) {
                let _ = self.own(&answer(id, &said));
            }
        }
        let _ = self.own("=close");
        self.player.haste = 3.0;
        self.handed_in = true
    }
    /// The time of the exam, and of a break, ends by itself.
    pub fn look_at_clock(&mut self) {
        if self.time_left() == Some(0) {
            self.hand_in()
        }
        if self.rest.is_some_and(|r| r <= Instant::now()) {
            self.end_rest()
        }
    }
    pub fn end_rest(&mut self) {
        if self.rest.take().is_some() {
            (self.player.held, self.back, self.began) = (false, true, Some(Instant::now()))
        }
    }

    pub fn draft(&self, id: usize) -> &[String] {
        self.drafts.get(id).map_or(&[], |d| d)
    }
    pub fn set_draft(&mut self, id: usize, said: Vec<String>) {
        if self.drafts.len() <= id {
            self.drafts.resize(id + 1, vec![])
        }
        self.drafts[id] = said
    }
    /// It can be answered now: it is written, and nobody has done so.
    pub fn is_open(&self, id: usize) -> bool {
        let Some(q) = self.sheet.questions.get(id) else { return false };
        let exam = self.sheet.exam.as_ref().filter(|e| (e.from..e.to).contains(&id));
        q.answer.is_none() && exam.is_none_or(|e| e.began.is_some() && !e.closed)
    }
    /// The answer to a question of a lesson.
    pub fn answer(&mut self, id: usize, said: Vec<String>) {
        if self.is_open(id) && self.exam().is_none() && said.iter().any(|s| !s.trim().is_empty()) {
            self.last = Some(Instant::now());
            let _ = self.own(&answer(id, &said));
            self.answered.push(id);
            self.asks = self.sheet.questions.iter().any(|q| q.answer.is_none());
        }
    }
    /// They said something else instead, so the lesson may go on without an answer.
    pub fn no_answer_needed(&mut self) {
        self.asks = false
    }

    /// The pen goes on. What the window has to do is handed to it, and a break and a page are kept here.
    pub fn advance(&mut self, ms: f32) -> Vec<Happens> {
        let mut all = vec![];
        self.player.advance(&self.sheet, ms, &mut |h| all.push(h));
        for h in &all {
            match h {
                Happens::Page(w) => self.page = Some(w.clone()),
                Happens::Rest(m) => self.rest = Some(Instant::now() + Duration::from_secs_f32(m * 60.0)),
                _ => {}
            }
        }
        all
    }
    /// The pen lies still, and there is nothing left that the AI meant to draw.
    pub fn rests(&self) -> bool {
        self.player.idle(&self.sheet) && !self.player.held && self.rest.is_none()
    }
    /// What they said comes first: the pen stops, and what was not drawn is given back.
    pub fn stop(&mut self) -> Vec<String> {
        self.page = None;
        self.end_rest();
        if self.exam().is_some() {
            return vec![];
        }
        self.player.held = false;
        self.asks = false;
        self.unsaved = true;
        self.player.cut(&mut self.sheet)
    }

    /// What the AI hears next, once there is something to hear.
    pub fn news(&mut self) -> Option<String> {
        self.look_at_clock();
        if self.handed_in {
            // The marks that can be given here are on the board, or on their way.
            self.handed_in = false;
            self.last = Some(Instant::now());
            return Some(self.paper());
        }
        if self.exam().is_some() || self.rest.is_some() || self.page.is_some() {
            return None;
        }
        if !self.answered.is_empty() && !self.asks {
            self.last = Some(Instant::now());
            let ids = std::mem::take(&mut self.answered);
            return Some(ids.into_iter().map(|id| self.told(id)).collect());
        }
        // What comes after a break is not thought about before it.
        let breaks = |i: &starfall_board::Item| matches!(i.does, starfall_board::Does::Rest(_));
        if self.asks
            || self.player.left(&self.sheet) >= AHEAD
            || self.sheet.items.iter().skip(self.player.at).any(breaks)
        {
            return None;
        }
        let back = if std::mem::take(&mut self.back) { "THE BREAK IS OVER, they are back. " } else { "" };
        Some(format!("{back}{}DRAWN. Go on.\n", self.ungraded()))
    }
    /// An exam has no result before every answer has its points.
    fn ungraded(&self) -> String {
        let Some(e) = self.sheet.exam.as_ref().filter(|e| e.closed) else { return String::new() };
        let open = |id: &usize| self.sheet.questions[*id].answer.is_some() && self.sheet.questions[*id].got.is_none();
        let all: Vec<String> = (e.from..e.to).filter(open).map(|id| format!("Q{}", id + 1)).collect();
        match all.is_empty() {
            true => String::new(),
            false => format!("STILL TO GRADE, or the exam has no result: {}. ", all.join(", ")),
        }
    }
    /// The same, when no AI is at work: only what they did, never that a pen is ready.
    pub fn answer_for_nobody(&mut self) -> Option<String> {
        if self.handed_in || !self.answered.is_empty() && !self.asks {
            self.news()
        } else {
            None
        }
    }
    fn told(&self, id: usize) -> String {
        let Some(q) = self.sheet.questions.get(id) else { return String::new() };
        let said = q.answer.clone().unwrap_or_default().join(" | ");
        let said = if said.is_empty() { "nothing".into() } else { format!("{said:?}") };
        let head = format!("Q{} {:?} THEIR ANSWER {said}", id + 1, q.words);
        let of = q.worth.map(|w| format!(" of {}", starfall_board::points(w))).unwrap_or_default();
        let right = match &q.kind {
            Kind::Choose(_, right) if right.is_empty() => return head + "\n",
            Kind::Choose(all, right) => right.iter().map(|i| all[*i].as_str()).collect::<Vec<_>>().join(" | "),
            Kind::Fill(gaps) => gaps.iter().map(|g| g.join(" or ")).collect::<Vec<_>>().join(" | "),
            Kind::Write(_, full) => full.clone(),
        };
        match (q.got, q.worth) {
            (Some(got), Some(_)) => format!("{head} got {}{of}, right is {right:?}\n", starfall_board::points(got)),
            (Some(got), None) if got >= 0.99 => format!("{head} RIGHT\n"),
            (Some(_), None) => format!("{head} WRONG, right is {right:?}\n"),
            (None, _) => format!("{head} GRADE IT{of}, a full answer is {right:?}\n"),
        }
    }
    fn paper(&self) -> String {
        let Some(e) = &self.sheet.exam else { return String::new() };
        let all: String = (e.from..e.to).map(|id| self.told(id)).collect();
        format!("THE EXAM IS OVER. It is closed and nothing in it can change.\n{all}")
    }
}

/// The AI begins to think about what comes next while so many milliseconds are left to draw.
const AHEAD: f32 = 9000.0;

fn answer(id: usize, said: &[String]) -> String {
    let quoted: Vec<String> = said.iter().map(|s| serde_json::json!(s).to_string()).collect();
    format!("=answer {id} {}", quoted.join(" "))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn written(lines: &[&str]) -> Desk {
        let mut d = Desk::default();
        lines.iter().for_each(|l| d.write(l).unwrap());
        d
    }
    fn drawn(d: &mut Desk) {
        for _ in 0..20_000 {
            d.advance(50.0);
        }
    }

    #[test]
    fn they_may_want_it_slower() {
        let mut d = written(&["pace slower"]);
        assert!(d.player.tempo < HUMAN && d.is_empty());
        assert!((0..20).all(|_| d.write("pace slower").is_ok()) && d.player.tempo > 0.1);
        d.write("pace normal").unwrap();
        assert!(d.player.tempo == HUMAN && d.write("pace quick").is_err());
    }
    #[test]
    fn a_question_is_waited_for() {
        let mut d = written(&[r#"text "One and one""#, r#"fill "1 + 1 = ___" "2|two""#]);
        assert!(d.write(r#"text "So it goes on""#).is_err() && d.news().is_none());
        drawn(&mut d);
        assert!(d.news().is_none() && d.is_open(0));
        d.answer(0, vec!["3".into()]);
        assert_eq!(d.news().unwrap(), "Q1 \"1 + 1 = ___\" THEIR ANSWER \"3\" WRONG, right is \"2 or two\"\n");
        assert!(!d.is_open(0) && d.write(r#"text "Once more""#).is_ok());
    }
    #[test]
    fn an_exam_ends_when_its_time_is_over() {
        let mut d = written(&[r#"exam "Sums" 10"#, r#"fill 2 "1 + 1 = ___" "2""#, r#"write 3 "Why?" "Because""#]);
        drawn(&mut d);
        assert!(d.player.held && !d.is_open(0) && d.news().is_none());
        d.start_exam();
        drawn(&mut d);
        assert!(d.is_open(0) && d.write(r#"text "A hint""#).is_err());
        d.set_draft(0, vec!["2".into()]);
        d.set_draft(1, vec!["So it is".into()]);
        assert!(d.news().is_none() && d.time_left().unwrap() > 590);
        // The clock goes on, whatever happens to the window.
        let script: Vec<String> = d
            .sheet
            .script
            .iter()
            .map(|l| if l.starts_with("=begin") { "=begin \"1000\"".into() } else { l.clone() })
            .collect();
        let late = Desk::from(&script);
        assert!(late.exam().is_none() && !late.is_open(0));
        d.hand_in();
        let told = d.news().unwrap();
        drawn(&mut d);
        assert!(d.news().unwrap().starts_with("STILL TO GRADE, or the exam has no result: Q2. "));
        assert!(told.contains("got 2 of 2") && told.contains("GRADE IT of 3"), "{told}");
        d.write(r#"grade 2 1.5 "Half of it""#).unwrap();
        assert!(d.sheet.find("3.5 out of 5").is_some() && d.write(r#"grade 2 3"#).is_err());
    }
    #[test]
    fn nothing_is_drawn_or_asked_for_in_a_break() {
        let mut d = written(&[r#"text "One""#, "break 5"]);
        assert!(d.news().is_none());
        drawn(&mut d);
        assert!(d.rest.is_some() && d.player.held && d.news().is_none() && !d.rests());
        d.end_rest();
        assert!(!d.player.held && d.news().unwrap().starts_with("THE BREAK IS OVER"));
        assert_eq!(d.news().unwrap(), "DRAWN. Go on.\n");
    }
    #[test]
    fn what_was_not_drawn_is_told() {
        let mut d = written(&[r#"text "One""#, r#"text "Two""#, "draw", r#"box a 20,20 "A""#]);
        d.advance(800.0);
        assert_eq!(d.stop().len(), 4);
        assert_eq!(d.sheet.script, [r#"text "One""#]);
        drawn(&mut d);
        assert!(d.rests());
    }
}
