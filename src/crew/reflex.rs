//! Reflex: what the AI decided beforehand, done the moment it is due. The AI writes once what is to happen when a price,
//! a word or a state in the window is so, and it is watched and done here, without asking it again. A thought of the AI
//! takes seconds; this takes about as long as the window needs to say that something changed.
use super::{action::Action, consent::risk_of, pay::ask_first, team::*, worker::*};
use crate::feed::{Control, Kind, Reading};
use crate::hand::person;
use crate::machine::desktop::{exists, pid};
use std::sync::Arc;
use std::time::{Duration, Instant};

const USUAL: Duration = Duration::from_secs(600);
const LONGEST: Duration = Duration::from_secs(3 * 3600);
/// A window that announces nothing is read this often anyway.
const ANYWAY: Duration = Duration::from_millis(400);
/// What the rules watch is looked at this often even if nothing is announced: it is only a small part of the window.
const SOON: u64 = 30;
/// A part of a window this far above what is watched, and no larger than this.
const UP: usize = 6;
const FEW: usize = 40;
/// If there is no such part, it is looked for again only after this.
const LATER: Duration = Duration::from_secs(5);
/// One that is to act again and again does so at most this often.
const REST: Duration = Duration::from_millis(500);
const HOW: &str = "a line of reflex is such as when \"Price\" > 105.5 press \"Sell\", with > < is has changes appears \
                   gone after the name";

#[derive(Debug, Clone, PartialEq)]
enum Test {
    Above(f64),
    Below(f64),
    Is(String),
    Has(String),
    Changes,
    Appears,
    Gone,
}

#[derive(Debug, Clone, PartialEq)]
struct Rule {
    line: String,
    name: String,
    test: Test,
    /// Nothing means: end here and let the AI look.
    acts: Vec<(String, Action)>,
    again: bool,
}

/// The first number in it, however it is written: 1,234.50 or 1.234,50 or −3.
pub(super) fn number(s: &str) -> Option<f64> {
    let s = s.replace(['−', '–'], "-");
    let from = s.find(|c: char| c.is_ascii_digit())?;
    let negative = s[..from].trim_end_matches(|c: char| !c.is_alphanumeric() && c != '-').ends_with('-');
    let run: String = s[from..].chars().take_while(|c| c.is_ascii_digit() || matches!(c, '.' | ',')).collect();
    let run = run.trim_end_matches(['.', ',']);
    let last = run.rfind(['.', ',']);
    let plain = match last {
        None => run.to_string(),
        Some(at) => {
            let (sign, after) = (&run[at..at + 1], run.len() - at - 1);
            let both = run.contains('.') && run.contains(',');
            // 1,234 is more than a thousand, 1.234 is not, and 1.234.567 is again.
            let groups = !both && (run.matches(sign).count() > 1 || sign == "," && after == 3);
            let digits = |s: &str| s.replace(['.', ','], "");
            if groups {
                digits(run)
            } else {
                format!("{}.{}", digits(&run[..at]), &run[at + 1..])
            }
        }
    };
    plain.parse::<f64>().ok().map(|n| if negative { -n } else { n })
}

fn quoted(s: &str) -> Option<(String, &str)> {
    let (words, rest) = s.trim_start().strip_prefix('"')?.split_once('"')?;
    Some((words.into(), rest.trim_start()))
}

fn rule(line: &str) -> Result<Rule, String> {
    let bad = || format!("{line:?}: {HOW}");
    let (again, rest) = match (line.strip_prefix("whenever "), line.strip_prefix("when ")) {
        (Some(r), _) => (true, r),
        (_, Some(r)) => (false, r),
        _ => return Err(bad()),
    };
    let (name, rest) = quoted(rest).ok_or_else(bad)?;
    let (verb, rest) = rest.split_once(' ').unwrap_or((rest, ""));
    let value = || -> Result<(f64, &str), String> {
        let (n, more) = rest.trim_start().split_once(' ').unwrap_or((rest.trim(), ""));
        Ok((number(n).ok_or_else(bad)?, more))
    };
    let words = || quoted(rest).ok_or_else(bad);
    let (test, acts) = match verb {
        ">" | "above" | "over" => value().map(|(n, r)| (Test::Above(n), r))?,
        "<" | "below" | "under" => value().map(|(n, r)| (Test::Below(n), r))?,
        "is" | "=" => words().map(|(w, r)| (Test::Is(w.to_lowercase()), r))?,
        "has" => words().map(|(w, r)| (Test::Has(w.to_lowercase()), r))?,
        "changes" => (Test::Changes, rest),
        "appears" => (Test::Appears, rest),
        "gone" => (Test::Gone, rest),
        _ => return Err(bad()),
    };
    let mut all = vec![];
    for one in acts.split(" ; ").map(str::trim).filter(|a| !a.is_empty() && *a != "stop") {
        match Action::read(one)? {
            Some(a) if !a.ends_turn() && !matches!(a, Action::Also(_) | Action::Play(_)) => all.push((one.into(), a)),
            _ => return Err(format!("{one:?} cannot be done in reflex")),
        }
    }
    Ok(Rule { line: line.into(), name, test, acts: all, again })
}

/// All of its lines, and how long it lasts.
fn read(text: &str) -> Result<(Vec<Rule>, Duration), String> {
    let (mut rules, mut time) = (vec![], USUAL);
    for line in text.lines().map(str::trim).filter(|l| !l.is_empty()) {
        if let Some(t) = line.strip_prefix("until ") {
            let (n, unit) = t.trim().split_at(t.trim().find(|c: char| c.is_alphabetic()).unwrap_or(t.trim().len()));
            let n: f64 = n.trim().parse().map_err(|_| format!("{line:?} is no time, such as until 10m"))?;
            let seconds = n * if unit.starts_with('h') {
                3600.0
            } else if unit.starts_with('m') {
                60.0
            } else {
                1.0
            };
            time = Duration::from_secs_f64(seconds.clamp(1.0, LONGEST.as_secs_f64()))
        } else {
            rules.push(rule(line)?)
        }
    }
    if rules.is_empty() {
        return Err(HOW.into());
    }
    Ok((rules, time))
}

/// The control this name stands for.
fn whose(all: &[Control], name: &str) -> Option<usize> {
    let low = name.trim().to_lowercase();
    let is = |c: &Control| c.name.trim().trim_end_matches(':').to_lowercase() == low;
    let begins = |c: &Control| c.name.to_lowercase().starts_with(&low);
    all.iter().position(is).or_else(|| all.iter().position(begins))
}

/// Do both say the same kind of thing? A number may have moved on between two looks.
fn alike(a: &Option<String>, b: &Option<String>) -> bool {
    let n = |s: &Option<String>| s.as_deref().and_then(number).is_some();
    a == b || n(a) && n(b)
}

/// What the window says under this name: its value, what follows the name, or what stands behind the label.
fn said(all: &[Control], name: &str) -> Option<String> {
    let low = name.trim().to_lowercase();
    let is = |c: &&Control| c.name.trim().trim_end_matches(':').to_lowercase() == low;
    if let Some(c) = all.iter().find(|c| is(c) && !c.value.trim().is_empty()) {
        return Some(c.value.clone());
    }
    if let Some(at) = all.iter().position(|c| is(&c)) {
        // A label, with its number in one of the next two.
        let near = all[at + 1..].iter().take(2).filter(|c| matches!(c.kind, Kind::Text | Kind::Field | Kind::Area));
        let text = |c: &Control| if c.value.trim().is_empty() { c.name.clone() } else { c.value.clone() };
        let with_number = near.map(text).find(|t| number(t).is_some());
        return with_number.or_else(|| Some(all[at].name.clone()));
    }
    let begins = |c: &&Control| c.name.to_lowercase().starts_with(&low);
    all.iter().find(begins).map(|c| c.name[c.name.len().min(low.len())..].trim().to_string())
}

/// What a rule knows from the last time.
#[derive(Default, Clone)]
struct Mind {
    was: Option<Option<String>>,
    /// It is so, and was acted on. Only when it is no longer so can it be due again.
    held: bool,
    last: Option<Instant>,
    done: bool,
}

/// Is it so now?
fn due(rule: &Rule, now: &Option<String>, was: &Option<Option<String>>) -> bool {
    let n = || now.as_deref().and_then(number);
    match &rule.test {
        Test::Above(v) => n().is_some_and(|n| n > *v),
        Test::Below(v) => n().is_some_and(|n| n < *v),
        Test::Is(w) => now.as_ref().is_some_and(|n| n.trim().to_lowercase() == *w),
        Test::Has(w) => now.as_ref().is_some_and(|n| n.to_lowercase().contains(w)),
        Test::Changes => was.as_ref().is_some_and(|w| w != now),
        Test::Appears => now.is_some(),
        Test::Gone => now.is_none(),
    }
}

/// What a rule watches, and how far above it the part of the window begins that holds all of it.
type Part = (Control, usize);

impl Worker {
    /// The small parts of the window that say all the rules need. None if one of them needs the whole window.
    fn parts(&self, rules: &[Rule], r: &Reading) -> Option<Vec<Part>> {
        let part = |rule: &Rule| {
            if matches!(rule.test, Test::Appears | Test::Gone) {
                return None;
            }
            let (c, whole) = (&r.controls[whose(&r.controls, &rule.name)?], said(&r.controls, &rule.name));
            let fits = |up: &usize| {
                let near = self.reader.near(c, *up, FEW);
                near.is_some_and(|all| alike(&said(&all, &rule.name), &whole))
            };
            (1..=UP).find(fits).map(|up| (c.clone(), up))
        };
        rules.iter().map(part).collect()
    }
    /// What each rule watches says now. None if a part is no longer what it was.
    fn look_near(&self, rules: &[Rule], parts: &[Part]) -> Option<Vec<Option<String>>> {
        let one = |(rule, (c, up)): (&Rule, &Part)| {
            let now = said(&self.reader.near(c, *up, FEW)?, &rule.name);
            now.is_some().then_some(now)
        };
        rules.iter().zip(parts).map(one).collect()
    }

    /// Watches and acts until one says stop, all are done, or the time is up. Tells what happened.
    pub(super) fn reflex(&mut self, text: &str) -> Result<String, Outcome> {
        let (rules, time) = match read(text) {
            Ok(r) => r,
            Err(e) => return Ok(format!("The reflex does not read: {e}.\n")),
        };
        if self.window == 0 {
            return Ok("You have no window. Open or use one first.\n".into());
        }
        // At the moment itself there is no time for a question. It is asked now.
        for (_, a) in rules.iter().flat_map(|r| &r.acts) {
            let (Action::Press(t) | Action::Double(t)) = a else { continue };
            let name = match t {
                super::action::Target::Name(n) => Some(n.clone()),
                other => self.control(other).ok().map(|c| c.name),
            };
            let Some((name, risk)) = name.and_then(|n| risk_of(&n).map(|r| (n, r))) else { continue };
            if !self.team.consent.lock().unwrap().allows(risk) {
                self.meanwhile = format!("STOPPED before a reflex that needs their yes, for {name:?}.\nLEFT UNDONE\nreflex\n{text}end reflex\n");
                return Err(Outcome::Asks(ask_first(self, &name, risk, &rules_told(&rules))));
            }
        }
        self.release();
        let (start, mut minds) = (Instant::now(), vec![Mind::default(); rules.len()]);
        let (mut told, mut last): (Vec<String>, Option<Arc<Reading>>) = (vec![], None);
        let (mut looks, mut parts, mut tried): (_, Option<Vec<Part>>, Option<Instant>) = (0, None, None);
        self.sure.agreed = true;
        let ended = 'all: loop {
            if person::stopped() {
                break "the person came first".to_string();
            }
            if start.elapsed() > time {
                break "its time is over".into();
            }
            if !exists(self.window) {
                break "the window closed".into();
            }
            let (program, began) = (pid(self.window), Instant::now());
            let heard = person::changes(program);
            let near = parts.as_ref().and_then(|p| self.look_near(&rules, p));
            if near.is_none() {
                parts = None
            }
            let old = last.as_ref().is_none_or(|r| r.at.elapsed() > ANYWAY);
            let (all, read) = if let Some(all) = near {
                (all, began)
            } else {
                let now = if old { self.eye.since(self.window, Instant::now()) } else { self.eye.latest() };
                let Some(r) = now.filter(|r| r.window == self.window) else {
                    nap(20);
                    continue;
                };
                if last.as_ref().is_some_and(|l| Arc::ptr_eq(l, &r)) {
                    nap(2);
                    continue;
                }
                if tried.is_none_or(|t| t.elapsed() > LATER) {
                    parts = self.parts(&rules, &r);
                    tried = Some(Instant::now()).filter(|_| parts.is_none())
                }
                if parts.is_some() {
                    self.eye.rest()
                }
                last = Some(r.clone());
                (rules.iter().map(|rule| said(&r.controls, &rule.name)).collect(), r.at)
            };
            looks += 1;
            let mut acted = false;
            for (rule, i) in rules.iter().zip(0..) {
                let mind: &mut Mind = &mut minds[i];
                if mind.done {
                    continue;
                }
                let now = all[i].clone();
                let is = due(rule, &now, &mind.was);
                let was = mind.was.replace(now.clone());
                if !is {
                    mind.held = false;
                    continue;
                }
                let soon = mind.last.is_some_and(|l| l.elapsed() < REST);
                if mind.held && rule.test != Test::Changes || soon {
                    continue;
                }
                (mind.held, mind.last, mind.done) = (true, Some(Instant::now()), !rule.again);
                let at = start.elapsed().as_secs_f64();
                let shown = now.clone().or(was.flatten()).unwrap_or_default();
                if rule.acts.is_empty() {
                    told.push(format!("{at:.1}s {}: it was {shown:?}", rule.line));
                    break 'all "that is where you wanted to look".into();
                }
                for (line, a) in &rule.acts {
                    if let Err(e) = self.perform(line, a) {
                        told.push(format!("{at:.1}s {}: it was {shown:?}, but {line}: {e}", rule.line));
                        break 'all "an action did not work".into();
                    }
                }
                let took = read.elapsed().as_millis();
                told.push(format!("{at:.1}s {}: it was {shown:?}, done {took} ms after it was read", rule.line));
                self.release();
                if minds.iter().all(|m| m.done) {
                    break 'all "all of it is done".into();
                }
                acted = true;
                break;
            }
            // What was read before it acted is old now, so the next reading is a new one.
            if acted {
                (last, parts) = (None, None)
            } else if parts.is_some() {
                person::await_change(program, heard, SOON);
            }
        };
        self.sure.agreed = false;
        self.note(format!("reflex: {ended}, {looks} readings in {:.1}s", start.elapsed().as_secs_f64()));
        if let Some(question) = self.needs_yes.take() {
            self.meanwhile = format!("REFLEX STOPPED at a press that needs their yes.\n{}\n", told.join("\n"));
            return Err(Outcome::Asks(question));
        }
        let kept = told.len().saturating_sub(30);
        let told = if told.is_empty() { "nothing was due".into() } else { told[kept..].join("\n") };
        Ok(format!("REFLEX over: {ended}. {looks} readings.\n{told}\n"))
    }
}

/// The rules as the person reads them before they say yes.
fn rules_told(rules: &[Rule]) -> String {
    rules.iter().filter(|r| !r.acts.is_empty()).map(|r| format!("- {}", r.line)).collect::<Vec<_>>().join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers_are_read_as_people_write_them() {
        let all = [("1.1043", 1.1043), ("$1,234.50", 1234.5), ("1.234,50 €", 1234.5), ("−3.2%", -3.2), ("12,5", 12.5)];
        for (s, n) in all.into_iter().chain([("1,234", 1234.0), ("TZS 2.500.000", 2_500_000.0), ("P/L: -20", -20.0)]) {
            assert_eq!(number(s), Some(n), "{s}");
        }
        assert_eq!(number("none"), None);
        assert_eq!(number("EUR-USD 1.1"), Some(1.1));
    }
    #[test]
    fn rules_say_when_and_what() {
        let (all, time) = read("when \"Bid\" > 1.105 press \"Close\"\nwhenever \"P/L\" below -20 press \"Close\" ; key \"enter\"\nwhen \"Status\" is \"Filled\" stop\nuntil 90m").unwrap();
        assert_eq!((all.len(), time.as_secs()), (3, 5400));
        assert_eq!((all[0].test.clone(), all[1].test.clone()), (Test::Above(1.105), Test::Below(-20.0)));
        assert!(all[1].again && all[1].acts.len() == 2 && all[2].acts.is_empty());
        assert!(read("press \"Close\"").is_err() && read("when \"Bid\" > 1 done \"x\"").is_err());
    }
    #[test]
    fn it_is_due_when_it_becomes_so() {
        let one = |line: &str| rule(line).unwrap();
        let now = |s: &str| Some(s.to_string());
        assert!(due(&one("when \"A\" > 5 stop"), &now("5.01"), &None));
        assert!(!due(&one("when \"A\" > 5 stop"), &now("no price"), &None));
        assert!(!due(&one("when \"A\" changes stop"), &now("1"), &None));
        assert!(due(&one("when \"A\" changes stop"), &now("2"), &Some(now("1"))));
        assert!(
            due(&one("when \"A\" gone stop"), &None, &None)
                && due(&one("when \"A\" has \"fill\" stop"), &now("Filled"), &None)
        );
    }
}
