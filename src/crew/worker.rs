//! One worker: its own conversation, its own window, its own eyes.
use super::{
    action::Action, direct::Early, lesson::Piece, long::*, pace::by_hand, plan::Plan, role::Role, team::*, track::*,
    words::in_words,
};
use crate::brain::Brain;
use crate::feed::{cut, in_menus, Known, Reader, Reading, Watch};
use crate::hand::{person, Hand, TAKEN};
use crate::machine::desktop::{exists, front, frozen, open, program_of, title, Window, FROZEN};
pub(super) use crate::machine::until;
use crate::machine::Rect;
use crate::machine::NAME;
use crate::sight::Sight;
use std::collections::{HashSet, VecDeque};
use std::sync::Arc;
use std::time::{Duration, Instant};

const IDLE: &str = "The AI answered, but did nothing. Say it in other words, or choose another model.";

/// Instead of an answer that was given from a window that was not finished.
const MORE: &str =
    "MORE CAME in the window while you wrote, so nothing of that was done. Write it again from what it shows now.\n";

pub struct Worker {
    pub(super) id: usize,
    pub(super) team: Arc<Team>,
    pub(super) reader: Reader,
    pub(super) eye: Watch,
    pub(super) known: Known,
    pub(super) window: Window,
    pub(super) holding: Option<Hand>,
    /// When the action now done began. No action may hold the job longer than `LIMIT`.
    pub(super) began: Instant,
    /// When the last action ended, and the window as it was before it.
    pub(super) acted: Instant,
    pub(super) before: Option<Arc<Reading>>,
    /// Its window is new and had next to nothing in it when it was read.
    pub(super) bare: bool,
    /// A pause that is not spent yet, how long the next name may be looked for, and the last one that was cut.
    pub(super) spare: Option<super::calm::Spare>,
    pub(super) patient: Option<Instant>,
    pub(super) cut: Option<super::calm::Cut>,
    pub(super) typed: Typed,
    /// What is known of what it did.
    pub(super) sure: super::sure::Sure,
    /// How this job is done, for the next time.
    pub(super) path: super::path::Path,
    /// The last picture it was shown.
    pub(super) sight: Option<Sight>,
    pub(super) unsent: bool,
    /// The AI has the last picture in this conversation.
    pub(super) shown: bool,
    /// The last press was on a menu: its window, and where it is.
    pub(super) on_menu: Option<(Window, Rect)>,
    /// It was pressed, and nothing opened.
    pub(super) unopened: bool,
    /// The window of the menu that was pressed and what there was before, while the next press has to be in what opened.
    pub(super) behind: Option<(Window, Vec<(String, Rect)>)>,
    /// Windows there were when a program was asked for that has not shown one yet.
    pub(super) coming: Option<Vec<Window>>,
    /// Windows of the person's it was sent to. What they do there later is read only when the AI asks.
    pub(super) lent: HashSet<Window>,
    /// Doing what the person said word for word, without the AI.
    pub(super) direct: bool,
    /// What was begun while they still speak.
    pub(super) early: Early,
    /// The last thing done that way, to do it again.
    pub(super) last: Option<Action>,
    /// What the AI has to hear first when it is asked next.
    pub(super) meanwhile: String,
    /// A press waits for the person's yes. This is the question.
    pub(super) needs_yes: Option<Question>,
    /// Something is marked on the screen.
    pub(super) marked: bool,
    /// It teaches on the board.
    pub(super) taught: bool,
    /// Marks on their page that could not be made, for the AI to hear of.
    pub(super) unmarked: Vec<String>,
    /// What the AI says the next press costs.
    pub(super) price: Option<String>,
    helpers: usize,
    /// Replies in a row without a single action.
    idle: usize,
    /// It has been told once that it can act.
    pub(super) tried: bool,
    /// What the person asked for, then what they answered along the way.
    pub(super) jobs: Vec<String>,
    pub(super) plan: Plan,
    pub(super) track: Track,
    /// What its window held when it was last read.
    pub(super) screen: u64,
    pub(super) room: Room,
    /// The last lines carried out, for a conversation that takes over.
    pub(super) recent: VecDeque<String>,
    /// A question was sent back once already.
    pub(super) asked_back: bool,
    /// Steps left were pointed out once already.
    pub(super) plan_checked: bool,
    /// Which of the person's agents it is, and if the AI knows that. And which it was before.
    pub(super) role: Option<Role>,
    pub(super) introduced: bool,
    pub(super) was: String,
    /// What had been done when the job began.
    pub(super) before_job: usize,
    pub report: Report,
}

#[derive(Default)]
pub(super) struct Typed {
    pub last: String,
    /// It ended with Enter, so something should come of it.
    pub sent: bool,
    /// Typed since the last reading, and not yet seen in any control.
    pub unseen: Vec<String>,
}

/// What came of one reply of the AI.
#[derive(Default)]
struct Turn {
    heard: String,
    /// What it said besides actions.
    prose: String,
    acted: bool,
    /// Every line that was carried out.
    acts: Vec<String>,
    /// A step of the plan was finished.
    ticked: bool,
    /// The last line that was carried out, and those the person's words came before.
    last: String,
    undone: Vec<String>,
    end: Option<Action>,
    failed: Option<String>,
    /// The lines of a program so far, between play and end play.
    program: Option<String>,
    /// The rules of a reflex, between reflex and end reflex.
    rules: Option<String>,
    /// What goes on the board, between board and end board.
    piece: Option<Piece>,
    /// It answered from a window that was not finished: none of it is done, and this is told again.
    late: Option<Action>,
    /// Only what the turn before asked to see, once more.
    repeats: bool,
}

/// What the person said in the middle of it, and where that left the work.
fn interrupted(said: &[String], turn: &Turn) -> String {
    let mut told: String = said.iter().map(|w| format!("THE PERSON SAYS NOW {w}\n")).collect();
    if !turn.last.is_empty() {
        told += &format!("LAST DONE {}\n", cut(&turn.last, 120))
    }
    if !turn.undone.is_empty() {
        let lines: Vec<String> = turn.undone.iter().take(20).map(|l| cut(l, 200)).collect();
        told += &format!("LEFT UNDONE\n{}\n", lines.join("\n"))
    }
    told
}

/// Longer than this, an action is cut: what it waits for is not coming, and the AI must look again.
pub(super) const LIMIT: Duration = Duration::from_secs(15);

pub(super) fn nap(ms: u64) {
    std::thread::sleep(Duration::from_millis(ms))
}

impl Worker {
    pub fn new(id: usize, team: Arc<Team>) -> Result<Worker, String> {
        let reader =
            Reader::new().map_err(|e| format!("{NAME} does not let starfall see what is in your windows: {e}"))?;
        Ok(Worker {
            id,
            team,
            reader,
            eye: Watch::start(),
            known: Known::default(),
            window: 0,
            holding: None,
            began: Instant::now(),
            acted: Instant::now(),
            before: None,
            bare: false,
            spare: None,
            patient: None,
            cut: None,
            typed: Typed::default(),
            sure: Default::default(),
            path: Default::default(),
            on_menu: None,
            unopened: false,
            behind: None,
            coming: None,
            lent: HashSet::new(),
            direct: false,
            early: Early::default(),
            last: None,
            meanwhile: String::new(),
            needs_yes: None,
            marked: false,
            taught: false,
            unmarked: vec![],
            price: None,
            helpers: 0,
            idle: 0,
            sight: None,
            unsent: false,
            shown: false,
            tried: false,
            jobs: vec![],
            plan: Plan::default(),
            track: Track::default(),
            screen: 0,
            room: Room::default(),
            recent: VecDeque::new(),
            asked_back: false,
            plan_checked: false,
            role: None,
            introduced: true,
            was: String::new(),
            before_job: 0,
            report: Report::default(),
        })
    }
    pub(super) fn note(&self, text: String) {
        (self.team.tell)(Event::Note { worker: self.id, text })
    }

    /// Works on a job, or goes on with the conversation, until there is an answer.
    pub fn run(&mut self, brain: &mut Box<dyn Brain>, job: &str) -> Outcome {
        let outcome = self.converse(brain, job);
        // The pen is put down at once. What it had not come to is known when they say go on.
        if self.taught && matches!(outcome, Outcome::Stopped) {
            let left = super::lesson::not_drawn();
            self.meanwhile += &left
        }
        self.release();
        outcome
    }

    /// As long as it takes: it ends when it is done, stopped, or going round in circles.
    fn converse(&mut self, brain: &mut Box<dyn Brain>, job: &str) -> Outcome {
        if self.jobs.is_empty() {
            self.jobs.push(job.into())
        }
        let mut text = self.brief(job, self.report.turns == 0);
        self.last = None; // "again" would now mean what the AI does
        loop {
            if self.room.is_full() {
                self.shown = false;
                let last = std::mem::take(&mut text);
                text = match self.hand_over(brain) {
                    Ok(fresh) => fresh + &*self.lesson_so_far(&last),
                    Err(outcome) => return outcome,
                };
            }
            self.room.turns += 1;
            self.room.size += text.len();
            let (start, mut first, mut size) = (Instant::now(), None, 0);
            let mut turn = Turn::default();
            let unsent = std::mem::take(&mut self.unsent);
            let picture = self.sight.as_ref().filter(|_| unsent).map(|s| s.png.clone());
            self.shown |= picture.is_some();
            let said = brain.ask(&text, picture.as_deref(), &mut |words| {
                first.get_or_insert_with(|| start.elapsed());
                size += words.len();
                turn.hear(words, self)
            });
            turn.hear("\n", self);
            self.cut = None;
            // Someone forgot to end it.
            if turn.piece.is_some() && turn.end.is_none() {
                turn.end = Some(Action::Board)
            }
            self.report.turns += 1;
            self.room.size += size;
            if person::gave_up() {
                return Outcome::Stopped;
            }
            if let Err(e) = said {
                return Outcome::Failed(e);
            }
            let reading = Instant::now();
            let again = turn.late.take().map(|wanted| Turn {
                end: Some(wanted),
                repeats: true,
                acted: true,
                ..Turn::default()
            });
            let more = if again.is_some() { MORE } else { "" };
            text = match self.after(again.unwrap_or(turn)) {
                Ok(next) => more.to_string() + &*next,
                Err(outcome) => return outcome,
            };
            let thought = first.unwrap_or_default();
            let told = text.clone();
            (self.team.tell)(Event::Turn { worker: self.id, told, thought, read: reading.elapsed() });
        }
    }

    pub(super) fn brief(&mut self, job: &str, first: bool) -> String {
        let list = |v: Vec<String>| v.iter().map(|x| cut(x, 60)).collect::<Vec<_>>().join(" | ");
        let windows = list(open().iter().map(|w| format!("{} ({})", title(*w), program_of(*w))).collect());
        let done = std::mem::take(&mut self.meanwhile);
        let now = crate::schedule::now();
        let now = format!("NOW {} {now}", now.name_of_day());
        // A program that was opened ahead of the AI. It is as new to the person.
        let opened = !done.is_empty() && !self.team.theirs.lock().unwrap().contains(&self.window);
        let state = self.news(opened);
        if !first {
            return format!("{now}\nOPEN WINDOWS, front first: {windows}\n{state}{done}THE PERSON SAYS {job}");
        }
        let programs = list(self.team.programs.iter().map(|p| p.name.clone()).collect());
        let planned = self.planned();
        format!("{now}\nPROGRAMS {programs}\nOPEN WINDOWS, front first: {windows}\n{planned}{state}{done}JOB {job}")
    }

    /// What changed in its window since it last looked costs a few words, and a whole turn if it has to ask.
    fn news(&mut self, opened: bool) -> String {
        let w = self.window;
        if opened && w == 0 && self.coming.is_some() {
            return self.state(None, false);
        }
        let ours = (opened || self.known.has_met(w)) && !self.lent.contains(&w);
        if w != 0 && ours && exists(w) && !frozen(w) {
            self.state(None, false)
        } else {
            String::new()
        }
    }

    /// What to tell the AI next, or how it ended.
    fn after(&mut self, mut turn: Turn) -> Result<String, Outcome> {
        // What the person says meanwhile comes before anything the AI meant to do.
        let said = if self.id == 1 { self.team.mail.take() } else { vec![] };
        if said.is_empty() && turn.failed.is_none() {
            self.rest_to_look(turn.end.as_ref())
        }
        (self.spare, self.patient) = (None, None);
        if !said.is_empty() {
            (turn.end, turn.failed, self.needs_yes) = (None, None, None);
            self.end_stage(false);
            self.team.consent.lock().unwrap().hear(&said.join("\n"));
            if self.taught {
                return Ok(interrupted(&said, &turn) + &*super::lesson::not_drawn());
            }
            return Ok(interrupted(&said, &turn) + &*self.state(None, false));
        }
        if let Some(question) = self.needs_yes.take() {
            let left: Vec<String> = turn.undone.iter().take(20).map(|l| cut(l, 200)).collect();
            self.meanwhile = format!(
                "STOPPED before a press that needs their yes. They were asked: {}\nLEFT UNDONE\n{}\n",
                question.text,
                left.join("\n")
            );
            return Err(Outcome::Asks(question));
        }
        // Some give up before they have tried anything. Once, they are told that they can.
        let gave_up = matches!(&turn.end, Some(Action::Done(x) | Action::Ask(x, _)) if !x.is_empty());
        let clarifies = matches!(&turn.end, Some(Action::Ask(..))) && self.may_clarify();
        // Keeping what they said may be all there was to do.
        let kept = turn
            .acts
            .iter()
            .any(|l| ["remember ", "schedule ", "unschedule ", "again "].iter().any(|v| l.starts_with(v)));
        if gave_up && !self.taught && !clarifies && !kept && !self.tried && self.report.actions == 0 {
            self.tried = true;
            return Ok("You have not done anything yet, and you can: your lines move the real pointer and keys. Start with use \"window title\" or open \"App\". Only if the job needs nothing on the computer, say the same again.\n".into());
        }
        if self.taught && matches!(turn.end, Some(Action::Done(_))) {
            self.let_it_dry();
        }
        if let (Some(Action::Board), None) = (&turn.end, &turn.failed) {
            self.idle = 0;
            let heard = self.at_board(&turn.piece.take().unwrap_or_default()).ok_or_else(|| self.they_went())?;
            // They said something, which comes first, or pressed stop.
            if !heard.is_empty() {
                return Ok(heard);
            }
            if person::gave_up() {
                return Err(Outcome::Stopped);
            }
            let said = self.team.mail.take();
            return Ok(interrupted(&said, &turn) + &*super::lesson::not_drawn());
        }
        let silent = !turn.acted && turn.end.is_none() && turn.failed.is_none();
        self.idle = if silent { self.idle + 1 } else { 0 };
        if self.idle > 2 {
            let said = cut(&turn.prose, 300);
            return Err(Outcome::Failed(if said.is_empty() { IDLE.into() } else { said.into() }));
        }
        if silent {
            return Ok("No action was in that. Reply only with actions: they are carried out.\n".into());
        }
        if !turn.repeats {
            self.remember_done(&turn.acts);
            let plainly = matches!(turn.end, None | Some(Action::Look | Action::Done(_))) && turn.failed.is_none();
            self.end_stage(plainly)
        }
        if matches!(&turn.end, Some(Action::Ask(..))) && !clarifies && turn.failed.is_none() {
            if let Some(back) = self.sends_back() {
                return Ok(back + &*self.plan.header());
            }
        }
        if matches!(&turn.end, Some(Action::Done(_))) && turn.failed.is_none() && self.helpers == 0 {
            if let Some(left) = self.steps_left() {
                return Ok(left + &*self.plan.header() + &*self.state(None, false));
            }
        }
        let (mut join, mut find, mut read, mut see, mut watch, mut stream) = (false, None, None, None, None, None);
        let mut news = String::new();
        match turn.end {
            Some(Action::Ask(text, answers)) => {
                self.team.consent.lock().unwrap().question(&text);
                return Err(Outcome::Asks(Question { text, answers }));
            }
            // "Done" counts only if everything before it held and what was typed is really there.
            Some(Action::Done(answer)) if self.helpers == 0 && turn.failed.is_none() => {
                if let Some(first) = self.unproved() {
                    news = first
                } else if self.typed.unseen.is_empty() || self.settled().is_some_and(|r| self.all_landed(&r)) {
                    self.keep_path();
                    return Err(Outcome::Done(answer));
                }
            }
            Some(Action::Done(_) | Action::Join) => join = true,
            Some(Action::Find(words)) => find = Some(words),
            Some(Action::Read(t, from)) => read = Some((t, from)),
            Some(Action::See(part)) => see = Some(part),
            Some(Action::Watch(plan)) => watch = Some(plan),
            Some(Action::Stream(seconds, part)) => stream = Some((seconds, part)),
            Some(Action::Schedules) => news = self.schedules(),
            Some(Action::Lesson(title, notes)) if turn.failed.is_none() => return Ok(self.lesson(&title, notes)),
            Some(Action::Reflex(rules)) if turn.failed.is_none() => news = self.reflex(&rules)?,
            Some(Action::Yours(what)) if turn.failed.is_none() => news = self.their_turn(&what),
            _ => {}
        }
        let mut text = news + &*self.state(find.as_deref(), join);
        if let Some((t, from)) = read.filter(|_| turn.failed.is_none() && self.window != 0) {
            text += &self.read(t.as_ref(), &from)
        }
        if let Some(part) = see.filter(|_| turn.failed.is_none() && self.window != 0) {
            text += &self.see(&part)
        }
        if let Some((seconds, part)) = stream.filter(|_| turn.failed.is_none()) {
            text += &self.stream(seconds, &part)
        }
        if let Some(plan) = watch.filter(|_| turn.failed.is_none()) {
            text += &self.watch(&plan)
        }
        if join {
            self.release();
            text += &self.team.answers(std::mem::take(&mut self.helpers))
        }
        let mark =
            Mark { acts: turn.acts.join("\n"), screen: self.screen, failed: turn.failed.clone(), ticked: turn.ticked };
        text += &self.heading(mark)?;
        if let Some(why) = turn.failed {
            text += &format!("STOPPED at {why}\nNothing after it ran. Go on from here.\n")
        }
        Ok(self.plan.header() + &*text)
    }

    pub(super) fn state(&mut self, find: Option<&str>, join: bool) -> String {
        if self.window == 0 && self.coming.is_some() {
            until(8000, || {
                self.follow();
                self.window != 0 || person::stopped()
            });
        }
        let answered = self.let_them_answer().err().unwrap_or_default();
        if self.window == 0 {
            self.nothing_to_prove();
            return answered + "You have no window. Open a program or use an open window.\n";
        }
        if let Some(why) = self.reach_high() {
            return answered + &*why;
        }
        // A frozen program cannot be read. Give it a moment, then say so instead of repeating what it last showed.
        until(4000, || !frozen(self.window) || person::stopped());
        if frozen(self.window) {
            self.release();
            return answered
                + &*format!("{:?}: {FROZEN}. wait, or work elsewhere, or ask the person.\n", title(self.window));
        }
        let Some(r) = self.settled() else { return answered + "This window does not say what is in it.\n" };
        if let Some(out) = super::kept::page_listed(&r.controls) {
            // Nothing of it is told, and nothing can be done in it.
            self.release();
            self.window = 0;
            return format!("{answered}{}. You have no window now.\n", super::kept::refusal(&out));
        }
        self.screen = screen_of(&r);
        self.path.told = Some(super::path::says(&r));
        let mut notes = answered + &*self.has_seen(&r) + &*self.led_elsewhere();
        // An open menu closes if another window comes forward, so keep the hand until it is used.
        if r.popups == 0 || join {
            self.release()
        }
        if self.team.belongs_to_another(r.window, self.id) {
            notes += "THIS WINDOW BELONGS TO ANOTHER WORKER. Do nothing in it except make a new window of your own from it (the program's new-window command), then go on there.\n"
        } else if !self.known.has_met(r.window) && self.team.theirs.lock().unwrap().contains(&r.window) {
            self.lent.insert(r.window);
            notes += "This window was open before the job and may hold the person's own work: do not change that unless the job is about it. open \"App\" gives a fresh window.\n"
        }
        if std::mem::take(&mut self.bare) {
            notes += "There is next to nothing in this window so far. If it is still loading, wait for words you expect in it; if it is drawn as one picture, see it.\n"
        }
        let lost = self.lost(&r);
        let menus = find.map(|words| in_menus(&self.reader.menus(r.window), words)).unwrap_or_default();
        notes + &*self.known.state(&r, find) + &*menus + &*lost
    }

    /// An action may bring forward a window the person already had open. Its content is not read unasked.
    fn led_elsewhere(&self) -> String {
        let f = front();
        if self.holding.is_none() || f == 0 || f == self.window || !self.team.theirs.lock().unwrap().contains(&f) {
            return String::new();
        }
        format!("{:?}, open since before the job, came to the front. If the job goes on there: use it.\n", title(f))
    }

    /// Between two actions nothing is half done, so this is where to wait while the person speaks.
    fn hear_out(&mut self) {
        let start = Instant::now();
        while person::is_speaking() && start.elapsed() < Duration::from_secs(30) {
            self.release();
            nap(15)
        }
        self.report.polite += start.elapsed().as_secs_f64()
    }

    /// Does one action, giving way to the person as often as they need.
    pub(super) fn perform(&mut self, line: &str, a: &Action) -> Result<(), String> {
        if matches!(a, Action::Plan(_) | Action::Step(..)) {
            return self.keep_plan(a);
        }
        if matches!(a, Action::Remember(..)) {
            return self.learn(a);
        }
        if let Action::Price(price) = a {
            self.price = Some(price.clone());
            return Ok(());
        }
        if let Action::Schedule(when, job) = a {
            return self.schedule(when, job);
        }
        if let Action::Unschedule(id) = a {
            return self.unschedule(*id);
        }
        if let Action::Again(when) = a {
            return self.look_again(when);
        }
        if let Action::Also(job) = a {
            if self.id != 1 {
                return Err("only the first worker can start others".into());
            }
            self.helpers += 1;
            self.team.start_helper(job.clone());
            return Ok(());
        }
        if !self.early.now {
            self.hear_out()
        }
        if person::stopped() {
            return Err("stopped".into());
        }
        self.report.by_hand += by_hand(a);
        self.report.actions += 1;
        for _ in 0..5 {
            self.began = Instant::now();
            match self.act(a) {
                Err(e) if e == TAKEN && !person::stopped() && !matches!(a, Action::Drag(_)) => {
                    self.note(format!("{line}: waiting while you use the mouse"));
                    self.release()
                }
                // What was waited for so long is not coming. Going on blind would make it worse.
                _ if self.began.elapsed() > LIMIT && !person::stopped() => {
                    let s = self.began.elapsed().as_secs();
                    return Err(format!("this took {s} s and was cut. Look again (see) and choose another way"));
                }
                done => {
                    if done.is_ok() {
                        // What is done without the AI has no line.
                        let line = if line.is_empty() { &in_words(a, &self.known) } else { line };
                        self.has_done(line, a)
                    }
                    return done;
                }
            }
        }
        Err(TAKEN.into())
    }
}

impl Turn {
    /// Runs each line the moment it is complete.
    fn hear(&mut self, words: &str, w: &mut Worker) {
        self.heard += words;
        while let Some(end) = self.heard.find('\n') {
            let line: String = self.heard.drain(..=end).collect();
            if !line.trim().is_empty() && w.cut.is_some() {
                self.late = w.came_late()
            }
            if self.late.is_none() {
                self.line(line.trim(), w)
            }
        }
    }
    fn line(&mut self, line: &str, w: &mut Worker) {
        // An answer may run over several lines.
        if let Some(Action::Done(x) | Action::Ask(x, _)) = &mut self.end {
            *x = format!("{x}\n{}", line.trim_end_matches('"')).trim_end().to_string();
            return;
        }
        if line == "board" && self.piece.is_none() && self.program.is_none() {
            self.piece = Some(Piece::default());
            return;
        }
        let ends = line == "end board" || ["done ", "ask ", "lesson "].iter().any(|v| line.starts_with(v));
        if let Some(piece) = self.piece.as_mut().filter(|_| self.end.is_none() && !ends) {
            if !line.is_empty() && !person::stopped() {
                self.acted = true;
                w.chalk(piece, line)
            }
            return;
        }
        if line == "reflex" && self.rules.is_none() && self.program.is_none() {
            self.rules = Some(String::new());
            return;
        }
        if let Some(rules) = self.rules.as_mut().filter(|_| line != "end reflex") {
            return *rules += &format!("{line}\n");
        }
        if let Some(code) = &mut self.program {
            if line != "end play" {
                return *code += &format!("{line}\n");
            }
        } else if line == "play" {
            self.program = Some(String::new());
            return;
        }
        if line.is_empty() || line.starts_with("```") || self.end.is_some() || self.failed.is_some() {
            return;
        }
        if person::stopped() || w.needs_yes.is_some() {
            return self.undone.push(line.into());
        }
        let read = match (self.program.take(), self.rules.take()) {
            (Some(code), _) => Ok(Some(Action::Play(Some(code)))),
            (_, Some(rules)) => Ok(Some(Action::Reflex(rules))),
            _ => Action::read(line),
        };
        let result = match read {
            Ok(None) => return self.prose += line,
            Ok(Some(a)) => {
                (w.team.tell)(Event::Step { worker: w.id, line: line.into(), words: in_words(&a, &w.known) });
                if a.ends_turn() {
                    self.end = Some(a);
                    return;
                }
                self.acted = true;
                self.acts.push(line.into());
                let step = w.step_of_path(line, &a);
                let done = w.perform(line, &a);
                w.add_step(step.filter(|_| done.is_ok()));
                self.ticked |= done.is_ok() && matches!(a, Action::Step(_, None));
                if done.is_err() && (person::stopped() || w.needs_yes.is_some()) {
                    return self.undone.push(line.into());
                }
                self.last = line.into();
                done
            }
            Err(e) => Err(e),
        };
        if let Err(e) = result {
            w.note(format!("stopped: {e}"));
            self.failed = Some(format!("{line}: {e}"))
        }
    }
}

impl Drop for Worker {
    fn drop(&mut self) {
        // Nothing stays held once the job is over.
        super::fast::stop();
        crate::hand::held::let_go(&[]);
        self.release()
    }
}
