//! Level 0: questions of a known shape, answered from the data in milliseconds. It understands shapes, not
//! language: how many, when, who, a value at a time, what happened at a time. The names are this video's own,
//! from its watch plan. A question that does not fit exactly goes up to the AI; nothing is guessed.
use crate::memory::timeline::{clock, parse_clock, Event, Timeline};

#[derive(Clone, Debug, PartialEq)]
pub enum Nth {
    Number(usize),
    Last,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Query {
    Count(String),
    When(String, Nth),
    Who(String, Nth),
    Value(String, f64),
    Around(f64),
}

const ORDINALS: [&str; 10] = ["first", "second", "third", "fourth", "fifth", "sixth", "seventh", "eighth", "ninth", "tenth"];
const WHO_VERBS: [&str; 7] = ["got", "had", "made", "did", "scored", "won", "took"];

fn nth(w: &str) -> Option<Nth> {
    if w == "last" {
        return Some(Nth::Last);
    }
    let digits = w.trim_end_matches(|c: char| c.is_alphabetic());
    ORDINALS.iter().position(|&o| o == w).map(|i| Nth::Number(i + 1)).or_else(|| digits.parse().ok().filter(|_| digits != w).map(Nth::Number))
}

/// The one known name these words are, allowing a plural; none if they are not exactly one.
fn name(words: &[&str], known: &[String]) -> Option<String> {
    let said = words.join(" ");
    let fits: Vec<&String> = known.iter().filter(|k| [k.to_string(), format!("{k}s"), format!("{k}es")].contains(&said)).collect();
    (fits.len() == 1).then(|| fits[0].clone())
}

/// "at 63:10", "at minute 63", "at 63 minutes".
fn time(words: &[&str]) -> Option<f64> {
    match words {
        ["at", t] => parse_clock(t).filter(|_| t.contains(':')),
        ["at", "minute", m] | ["at", m, "minutes" | "minute"] => m.parse::<f64>().ok().map(|m| m * 60.0),
        _ => None,
    }
}

pub fn understand(question: &str, kinds: &[String], areas: &[String]) -> Option<Query> {
    let clean: String = question.to_lowercase().chars().filter(|c| !"?!.,".contains(*c)).collect();
    let mut w: Vec<&str> = clean.split_whitespace().collect();
    if w.first() == Some(&"how") {
        w.retain(|x| !["were", "there", "are", "in", "total"].contains(x))
    }
    match &w[..] {
        ["how", "many", rest @ ..] => name(rest, kinds).map(Query::Count),
        ["when" | "time", "was" | "of", "the", n, rest @ ..] | ["when", "did", "the", n, rest @ .., "happen"] => {
            Some(Query::When(name(rest, kinds)?, nth(n)?))
        }
        ["who", verb, "the", n, rest @ ..] if WHO_VERBS.contains(verb) => Some(Query::Who(name(rest, kinds)?, nth(n)?)),
        ["what", "happened", rest @ ..] => time(rest).map(Query::Around),
        ["what", "was", "the", rest @ ..] | ["the", rest @ ..] | rest => {
            let at = rest.iter().position(|&x| x == "at")?;
            Some(Query::Value(name(&rest[..at], areas)?, time(&rest[at..])?))
        }
    }
}

