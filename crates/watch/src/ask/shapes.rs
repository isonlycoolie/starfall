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

const ORDINALS: [&str; 10] =
    ["first", "second", "third", "fourth", "fifth", "sixth", "seventh", "eighth", "ninth", "tenth"];
const WHO_VERBS: [&str; 7] = ["got", "had", "made", "did", "scored", "won", "took"];

fn nth(w: &str) -> Option<Nth> {
    if w == "last" {
        return Some(Nth::Last);
    }
    let digits = w.trim_end_matches(|c: char| c.is_alphabetic());
    ORDINALS
        .iter()
        .position(|&o| o == w)
        .map(|i| Nth::Number(i + 1))
        .or_else(|| digits.parse().ok().filter(|_| digits != w).map(Nth::Number))
}

/// The one known name these words are, allowing a plural; none if they are not exactly one.
fn name(words: &[&str], known: &[String]) -> Option<String> {
    let said = words.join(" ");
    let fits: Vec<&String> =
        known.iter().filter(|k| [k.to_string(), format!("{k}s"), format!("{k}es")].contains(&said)).collect();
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

/// The bare value a query asks for: a number, a time, a name, a value, or the events around a time.
pub fn value(q: &Query, t: &Timeline) -> Option<String> {
    let pick = |kind: &str, n: &Nth| {
        let all: Vec<&Event> = t.events.iter().filter(|e| e.kind == kind).collect();
        match n {
            Nth::Last => all.last().copied(),
            Nth::Number(i) => all.get(i - 1).copied(),
        }
    };
    match q {
        Query::Count(k) => Some(t.of(k).count().to_string()),
        Query::When(k, n) => pick(k, n).map(|e| clock(e.time)),
        Query::Who(k, n) => pick(k, n)?.who.clone(),
        Query::Value(a, at) => t.value_at(a, *at).map(String::from),
        Query::Around(at) => Some(t.text(at - 30.0, at + 30.0)).filter(|s| !s.is_empty()),
    }
}

/// A whole answer for the person, or nothing, and the question goes up a level.
pub fn ask(question: &str, t: &Timeline, areas: &[String]) -> Option<String> {
    let kinds: Vec<String> = t.kinds().into_iter().map(|(k, _)| k).filter(|k| k != "value").collect();
    let q = understand(question, &kinds, areas)?;
    let v = value(&q, t)?;
    Some(match &q {
        Query::Count(k) => format!("{k}: {v}"),
        Query::When(k, n) => {
            let which = match n {
                Nth::Last => "last".to_string(),
                Nth::Number(i) => ORDINALS.get(i - 1).map_or(format!("number {i}"), |o| o.to_string()),
            };
            format!("The {which} {k} was at {v}.")
        }
        Query::Who(k, _) => format!("{v} ({k})."),
        Query::Value(a, at) => format!("The {a} at {} was {v}.", clock(*at)),
        Query::Around(_) => v,
    })
}
