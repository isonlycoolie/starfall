//! What sends, pays or deletes waits for the person's yes, unless they asked for exactly that. The AI is told to ask by
//! itself; this holds even when it does not.
use super::role::Role;
use crate::voice::is_unsure;
use std::collections::HashSet;

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub(super) enum Risk {
    Pay,
    Delete,
    Send,
    /// Working at a set time, without the person.
    Plan,
}
use Risk::*;

impl Risk {
    /// What they can press when they are asked about it.
    pub fn answers(self) -> &'static [&'static str] {
        match self {
            Pay => &["Don't pay", "Pay"],
            Delete => &["Keep it", "Delete it"],
            Send => &["Don't send", "Send it"],
            Plan => &["Not now", "Set it"],
        }
    }
    /// A reply that is nothing but this agrees to exactly that.
    fn agrees(self) -> &'static [&'static str] {
        match self {
            Pay => &["pay", "pay it", "pay now", "buy it"],
            Delete => &["delete", "delete it", "delete them"],
            Send => &["send", "send it", "send them", "post it", "publish it"],
            Plan => &["set it", "set it up", "cancel it"],
        }
    }
}

/// How the names of such buttons begin. Looked through in this order: "Submit order" pays, "Submit" only sends.
const BUTTONS: [(Risk, &[&str]); 3] = [
    (
        Pay,
        &[
            "pay",
            "buy",
            "purchase now",
            "order now",
            "place order",
            "place your order",
            "place my order",
            "complete order",
            "complete purchase",
            "confirm order",
            "confirm purchase",
            "confirm payment",
            "confirm and pay",
            "submit order",
            "submit payment",
            "book now",
            "subscribe",
            "donate",
            "transfer",
        ],
    ),
    (
        Delete,
        &[
            "delete",
            "permanently delete",
            "erase",
            "discard",
            "uninstall",
            "wipe",
            "empty trash",
            "empty bin",
            "empty recycle bin",
            "move to trash",
            "move to bin",
            "don't save",
            "do not save",
            "factory reset",
        ],
    ),
    (Send, &["send", "post", "publish", "submit", "tweet"]),
];

/// Words of the person, or of a question to them, that mean it.
fn means(risk: Risk) -> &'static [&'static str] {
    match risk {
        Pay => &["pay", "buy", "purchase", "order", "book", "subscribe", "donate", "transfer"],
        Delete => &["delete", "erase", "discard", "uninstall", "remove", "wipe", "trash", "empty"],
        Send => &["send", "post", "publish", "submit", "reply", "forward", "tweet"],
        // `means_a_time` looks closer.
        Plan => &[],
    }
}

const NO: [&str; 9] = ["no", "not", "don't", "dont", "never", "without", "before", "until", "nothing"];
/// A reply that begins like this agrees.
const YES: [&str; 13] = [
    "yes",
    "yeah",
    "yep",
    "yup",
    "ok",
    "okay",
    "sure",
    "confirm",
    "confirmed",
    "go ahead",
    "go on",
    "do it",
    "send it",
];
/// After these a yes is not a plain one.
const BUT: [&str; 6] = ["but", "first", "wait", "change", "instead", "except"];

/// What somebody said, as far as it may allow anything. With one word unsure, "don't" may be that word.
fn surely(said: &str) -> Vec<String> {
    if is_unsure(said) {
        vec![]
    } else {
        words(said)
    }
}
fn words(s: &str) -> Vec<String> {
    let plain = s.to_lowercase().replace('’', "'");
    let inside = |c: char| c.is_alphanumeric() || c == '\'';
    plain.split(|c| !inside(c)).filter(|w| !w.is_empty()).map(String::from).collect()
}

/// What pressing something with this name would do that cannot be taken back.
pub(super) fn risk_of(name: &str) -> Option<Risk> {
    let name = words(name);
    if name.len() > 7 {
        return None; // a sentence that can be pressed, not a button
    }
    let name = name.join(" ");
    BUTTONS.iter().find(|(_, names)| names.iter().any(|n| begins(&name, n))).map(|b| b.0)
}

/// Titles of new work that is not saved yet, such as a project the job itself started.
const NEW_WORK: [&str; 4] = ["untitled", "document1", "book1", "presentation1"];

/// Is this window new, unsaved work? Removing parts of it is editing it, not deleting the person's things.
pub(super) fn is_new_work(title: &str) -> bool {
    let title = words(title);
    title.iter().any(|w| NEW_WORK.contains(&w.as_str()))
}

fn begins(said: &str, with: &str) -> bool {
    said.strip_prefix(with).is_some_and(|rest| rest.is_empty() || rest.starts_with(' '))
}

/// They speak of something for later, or of what is set already.
const TIMES: [&str; 14] = [
    "schedule",
    "schedules",
    "scheduled",
    "unschedule",
    "cancel",
    "remind",
    "reminder",
    "daily",
    "hourly",
    "weekly",
    "weekdays",
    "tomorrow",
    "tonight",
    "nightly",
];
/// After "every": "every weekday", "every 15 minutes". "Every mail" is no time.
const OFTEN: [&str; 21] = [
    "minute",
    "minutes",
    "hour",
    "hours",
    "day",
    "days",
    "morning",
    "noon",
    "afternoon",
    "evening",
    "night",
    "weekday",
    "week",
    "month",
    "monday",
    "tuesday",
    "wednesday",
    "thursday",
    "friday",
    "saturday",
    "sunday",
];
/// Enough to cancel what is scheduled, but never to set something.
const DROPS: [&str; 7] = ["drop", "forget", "remove", "delete", "stop", "skip", "end"];
/// The same, and it is set anew at another time.
const MOVES: [&str; 5] = ["move", "change", "shift", "postpone", "push"];
fn means_a_time(said: &[String], i: usize) -> bool {
    let often = || said.iter().skip(i + 1).take(2).any(|w| OFTEN.contains(&w.as_str()));
    TIMES.contains(&said[i].as_str()) || (said[i] == "every" && often())
}

/// Did they say so, and nowhere that it should not be?
fn asked_for(said: &[String], risk: Risk) -> bool {
    says(said, |i| match risk {
        Plan => means_a_time(said, i),
        _ => means(risk).contains(&said[i].as_str()),
    })
}
fn says(said: &[String], is_it: impl Fn(usize) -> bool) -> bool {
    let places: Vec<usize> = (0..said.len()).filter(|i| is_it(*i)).collect();
    let denied = |i: &usize| said[i.saturating_sub(4)..*i].iter().any(|w| NO.contains(&w.as_str()));
    !places.is_empty() && !places.iter().any(denied)
}

fn is_yes(said: &[String]) -> bool {
    let has = |list: &[&str]| said.iter().any(|w| list.contains(&w.as_str()));
    let all = said.join(" ");
    YES.iter().any(|y| begins(&all, y)) && !has(&NO) && !has(&BUT)
}

/// What the person has agreed to in the job at hand.
#[derive(Default)]
pub(super) struct Consent {
    said: Vec<String>,
    granted: HashSet<Risk>,
    /// What the question they were asked last is about.
    asked: Vec<Risk>,
    /// Every single thing that goes out or away needs a yes of its own.
    strict: bool,
    /// The agent whose job it is, also for its helpers. It has a limit for what it pays.
    pub agent: Option<String>,
    /// It works at a set time, and nobody may be there.
    pub alone: bool,
    /// It was cut off in the middle of this job, so what it is about to do may be done already.
    pub careful: bool,
    /// What the person allowed for good, for this one plan.
    stands: Vec<Risk>,
    /// They want it at another time, and the old one is cancelled already.
    moving: bool,
    /// The time and the job they were asked about.
    pub waits: String,
}

impl Consent {
    /// A new job: what was agreed to before counts no more.
    pub fn begin(&mut self, job: &str, strict: bool) {
        *self = Consent { said: surely(job), strict, ..Default::default() }
    }
    /// One of the person's agents does this job.
    pub fn works_as(&mut self, role: &Role) {
        self.agent = Some(role.called().into());
        self.careful = role.cut;
        if let Some(may) = role.alone {
            // Then the switches of the plan count, and not how it was put.
            (self.alone, self.strict) = (true, true);
            self.stands = [(Send, may.send), (Delete, may.delete)].iter().filter(|r| r.1).map(|r| r.0).collect()
        }
    }
    /// They said more.
    pub fn hear(&mut self, more: &str) {
        self.said.push("|".into());
        self.said.extend(surely(more))
    }
    /// They answered the last question.
    pub fn answer(&mut self, reply: &str) {
        let (mut about, said) = (std::mem::take(&mut self.asked), surely(reply));
        if !is_yes(&said) {
            about.retain(|risk| risk.agrees().contains(&said.join(" ").as_str()))
        }
        self.granted.extend(about);
        self.hear(reply)
    }
    /// The AI asks them something in its own words.
    pub fn question(&mut self, words_of_it: &str) {
        let said = words(words_of_it);
        let about = |r: &Risk| said.iter().any(|w| means(*r).contains(&w.as_str()));
        self.asked = [Pay, Delete, Send].into_iter().filter(about).collect()
    }
    /// They are asked about exactly this.
    pub fn ask_about(&mut self, risk: Risk) {
        self.asked = vec![risk]
    }
    /// Their own words ask for it, however careful the agent is.
    pub fn wanted(&self, risk: Risk) -> bool {
        asked_for(&self.said, risk)
    }
    /// Their words cancel something that is scheduled. If they move it, the new time is theirs too.
    pub fn cancels(&mut self) -> bool {
        let has = |list: &[&str]| says(&self.said, |i| list.contains(&self.said[i].as_str()));
        let moving = has(&MOVES);
        self.moving |= moving;
        moving || has(&DROPS) || self.wanted(Plan)
    }
    pub fn moved(&mut self) -> bool {
        std::mem::take(&mut self.moving)
    }
    /// Money needs a yes of its own every time, however the job was put.
    pub fn allows(&self, risk: Risk) -> bool {
        self.stands.contains(&risk)
            || self.granted.contains(&risk)
            || (!matches!(risk, Pay | Plan) && !self.strict && self.wanted(risk))
    }
    pub fn used(&mut self, risk: Risk) {
        if matches!(risk, Pay | Plan) || self.strict {
            self.granted.remove(&risk);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn job(words: &str) -> Consent {
        let mut c = Consent::default();
        c.begin(words, false);
        c
    }

    #[test]
    fn new_work_is_known_by_its_title() {
        assert!(is_new_work("Untitled* - LMMS 1.2.2"));
        assert!(is_new_work("Document1 - Word"));
        assert!(!is_new_work("beat.mmp - LMMS 1.2.2"));
        assert!(!is_new_work("Inbox - Outlook"));
    }

    #[test]
    fn buttons_are_known_by_how_they_begin() {
        assert_eq!(risk_of("Send"), Some(Send));
        assert_eq!(risk_of("Send message (Ctrl+Enter)"), Some(Send));
        assert_eq!(risk_of("Submit order"), Some(Pay));
        assert_eq!(risk_of("Pay $20.00"), Some(Pay));
        assert_eq!(risk_of("Don’t Save"), Some(Delete));
        for harmless in ["Sender", "Payment methods", "Posts", "Deleted items", "Save", "Resend code", "", "Format"] {
            assert_eq!(risk_of(harmless), None, "{harmless}");
        }
    }
    #[test]
    fn asking_for_it_is_enough_to_send_or_delete() {
        assert!(job("Write to Asha that I am late and send it").allows(Send));
        assert!(job("delete the second file").allows(Delete));
        assert!(!job("Write a mail to Asha").allows(Send));
        assert!(!job("delete the second file").allows(Send));
    }
    #[test]
    fn being_told_not_to_is_not_asking_for_it() {
        assert!(!job("Write a mail but don't send it").allows(Send));
        assert!(!job("Show me the mail before you send it").allows(Send));
        assert!(!job("Send it to Asha. Do not send it to Juma").allows(Send));
    }
    #[test]
    fn money_needs_a_yes_every_time() {
        let mut c = job("buy the blue one and pay");
        assert!(!c.allows(Pay));
        c.ask_about(Pay);
        c.answer("Yes, go ahead.");
        assert!(c.allows(Pay));
        c.used(Pay);
        assert!(!c.allows(Pay));
    }
    #[test]
    fn a_yes_counts_for_what_was_asked() {
        let mut c = job("write to Asha");
        c.question("Shall I send this to Asha?");
        c.answer("yes please");
        assert!(c.allows(Send) && !c.allows(Delete) && !c.allows(Pay));
    }
    #[test]
    fn the_buttons_say_yes_or_no_to_exactly_that() {
        for risk in [Pay, Delete, Send, Plan] {
            for (yes, answer) in risk.answers().iter().enumerate() {
                let mut c = Consent::default();
                c.begin("look after my things", true);
                c.ask_about(risk);
                c.answer(answer);
                assert_eq!(c.allows(risk), yes == 1, "{answer}");
            }
        }
        let mut c = job("tidy up");
        c.ask_about(Pay);
        c.answer("Delete it");
        assert!(!c.allows(Pay));
    }
    #[test]
    fn a_time_they_asked_for_is_set_without_another_question() {
        assert!(job("check the orders every weekday at nine").wanted(Plan));
        assert!(job("look every 15 minutes").wanted(Plan) && job("cancel the one at nine").wanted(Plan));
        assert!(!job("read every mail").wanted(Plan) && !job("don't schedule anything").wanted(Plan));
        assert!(!job("check the orders every day").allows(Plan));
    }
    #[test]
    fn plain_words_cancel_but_set_nothing() {
        for said in ["ok drop the friday one", "forget it", "stop the weekly thing"] {
            let mut c = job(said);
            assert!(c.cancels() && !c.moved(), "{said}");
        }
        let mut c = job("move it to ten");
        assert!(!c.moved() && c.cancels() && c.moved() && !c.moved());
        assert!(!job("don't drop it").cancels() && !job("read my mail").cancels());
    }
    #[test]
    fn half_a_yes_is_none() {
        for reply in ["No", "yes but change the title first", "not yet", "who is it for?", "ok wait", "go back"] {
            let mut c = job("write to Asha");
            c.ask_about(Send);
            c.answer(reply);
            assert!(!c.allows(Send), "{reply}");
        }
    }
    #[test]
    fn what_was_not_surely_heard_allows_nothing() {
        let mut c = Consent::default();
        c.begin("Don't(?) send it to Asha", false);
        assert!(!c.allows(Send));
        c.ask_about(Send);
        c.answer("yes(?)");
        assert!(!c.allows(Send));
        c.ask_about(Send);
        c.answer("yes");
        assert!(c.allows(Send))
    }
    #[test]
    fn a_new_job_starts_without_any_consent() {
        let mut c = job("send it");
        c.begin("write another one", false);
        assert!(!c.allows(Send));
    }
    #[test]
    fn alone_it_may_only_what_its_plan_allows() {
        let mut c = job("send the report and delete the old one");
        let alone = Some(crate::schedule::May { send: true, delete: false });
        c.works_as(&Role { alone, ..Role::default() });
        assert!(c.allows(Send) && !c.allows(Delete) && !c.allows(Pay) && !c.allows(Plan));
        c.used(Send);
        assert!(c.allows(Send));
        c.begin("the next job", false);
        assert!(!c.allows(Send) && !c.alone);
    }
    #[test]
    fn a_strict_agent_asks_before_each_one() {
        let mut c = Consent::default();
        c.begin("answer the mail and send it", true);
        assert!(!c.allows(Send));
        c.ask_about(Send);
        c.answer("yes");
        assert!(c.allows(Send));
        c.used(Send);
        assert!(!c.allows(Send));
    }
}
