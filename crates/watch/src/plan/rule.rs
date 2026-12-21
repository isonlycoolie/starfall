//! Reading `keep` and `when`: what is kept, and the rules checked every frame.
use super::parse::*;
use crate::memory::keep::Keep;
use Token::{Quoted, Word};

fn word(t: Option<&Token>) -> Option<&str> {
    match t {
        Some(Word(w)) => Some(w),
        _ => None,
    }
}

fn quoted(t: Option<&Token>) -> Option<String> {
    match t {
        Some(Quoted(q)) => Some(q.clone()),
        _ => None,
    }
}

pub(super) fn keep(t: &[Token]) -> Result<Keep, String> {
    let w: Vec<&str> = t.iter().filter_map(|t| word(Some(t))).collect();
    let times: Vec<f64> = w.iter().filter_map(|s| duration(s)).collect();
    Ok(match w.first().copied() {
        Some("pointer") => Keep::Pointer,
        Some("data") => Keep::Data,
        Some("low") => Keep::Low,
        Some("stills") => Keep::Stills,
        Some("crops") => {
            Keep::Crops { before: times.first().copied().unwrap_or(2.0), after: times.get(1).copied().unwrap_or(2.0) }
        }
        Some("clips") => Keep::Clips(times.first().copied().unwrap_or(3.0)),
        Some("state") => Keep::State(quoted(t.get(1)).ok_or("keep state \"what\"")?),
        Some(d) => Keep::For(duration(d).ok_or("keep pointer, data, crops, clips, low, stills, state or a time")?),
        None => return Err("keep what".into()),
    })
}

const ACTS: [&str; 5] = ["note", "say", "stop", "key", "then"];

pub(super) fn rule(t: &[Token]) -> Result<Rule, String> {
    let at = t.iter().position(|t| word(Some(t)).is_some_and(|w| ACTS.contains(&w)));
    let (mut c, acts_t) = t.split_at(at.ok_or("when ... needs note, say, key or stop")?);
    let mut hold = 0.0;
    if let Some(p) = c.iter().position(|t| *t == Word("for".into())) {
        hold = word(c.get(p + 1)).and_then(duration).ok_or("for 0.5s")?;
        c = &c[..p];
    } else if let Some(h) = word(c.last()).filter(|w| w.ends_with(['s', 'm', 'h'])).and_then(duration) {
        (hold, c) = (h, &c[..c.len() - 1]);
    }
    let (when, mut acts, mut i) = (cond(c)?, vec![], 0);
    while i < acts_t.len() {
        let (one, two) = (quoted(acts_t.get(i + 1)), quoted(acts_t.get(i + 2)));
        match word(acts_t.get(i)) {
            Some("then") => i += 1,
            Some("stop") => {
                acts.push(Act::Stop);
                i += 1
            }
            Some("note") => {
                let kind = one.ok_or("note \"kind\" [\"words\"]")?;
                i += if two.is_some() { 3 } else { 2 };
                acts.push(Act::Note { words: two.unwrap_or(kind.clone()), kind });
            }
            Some(w @ ("say" | "key")) => {
                let text = one.ok_or("say \"words\" or key \"keys\"")?;
                acts.push(if w == "say" { Act::Say(text) } else { Act::Key(text) });
                i += 2
            }
            _ => return Err("after the condition: note, say, key or stop".into()),
        }
    }
    Ok(Rule { when, hold, acts })
}

fn cond(t: &[Token]) -> Result<Cond, String> {
    if let Some(p) = t.iter().position(|t| *t == Word("and".into())) {
        return Ok(Cond::And(Box::new(cond(&t[..p])?), Box::new(cond(&t[p + 1..])?)));
    }
    let named = quoted(t.first());
    Ok(match (word(t.first()), word(t.get(1)), named) {
        (Some("cut"), ..) => Cond::Cut,
        (Some("loud"), ..) => Cond::Loud,
        (Some("sound"), ..) => Cond::Sound(quoted(t.get(1)).ok_or("sound \"name\"")?),
        (_, Some("changes"), Some(q)) => Cond::Changes(q),
        (_, Some("appears"), Some(q)) => Cond::Appears(q),
        (_, Some("gone"), Some(q)) => Cond::Gone(q),
        (_, Some("near"), Some(a)) => {
            let b = quoted(t.get(2)).ok_or("\"a\" near \"b\" distance")?;
            let distance = word(t.get(3)).and_then(|w| w.parse().ok()).ok_or("near needs a distance")?;
            Cond::Near { a, b, distance }
        }
        (_, Some(_), Some(who)) => {
            Cond::State { who, what: t[1..].iter().filter_map(|t| word(Some(t))).collect::<Vec<_>>().join(" ") }
        }
        _ => return Err("a condition is \"who\" state, \"area\" changes, sound \"name\", cut or loud".into()),
    })
}
