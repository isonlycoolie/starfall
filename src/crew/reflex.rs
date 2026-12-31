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

