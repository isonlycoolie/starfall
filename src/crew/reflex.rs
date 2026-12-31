//! Reflex: what the AI decided beforehand, done the moment it is due. The AI writes once what is to happen when a price,
//! a word or a state in the window is so, and it is watched and done here, without asking it again. A thought of the AI
//! takes seconds; this takes about as long as the window needs to say that something changed.
use super::{action::Action, consent::risk_of, pay::ask_first, team::*, worker::*};
use crate::feed::{Control, Kind, Reading};
use crate::hand::person;
use crate::machine::desktop::exists;
use std::sync::Arc;
use std::time::{Duration, Instant};

const USUAL: Duration = Duration::from_secs(600);
const LONGEST: Duration = Duration::from_secs(3 * 3600);
/// A window that announces nothing is read this often anyway.
const ANYWAY: Duration = Duration::from_millis(400);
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

