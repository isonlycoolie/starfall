//! Level 0.5: the AI writes the answer with holes, and they are filled from the data. Each hole is a question of a
//! shape level 0 knows, so the AI never reads the data itself and a question costs about as much as its words.
use super::shapes::{understand, value};
use crate::memory::timeline::{clock, Timeline};

/// The answer with every {hole} filled, or the holes that did not fit exactly one thing, for the AI to try again.
pub fn fill(answer: &str, t: &Timeline, areas: &[String]) -> Result<String, Vec<String>> {
    let kinds: Vec<String> = t.kinds().into_iter().map(|(k, _)| k).filter(|k| k != "value").collect();
    let (mut out, mut wrong, mut rest) = (String::new(), vec![], answer);
    while let Some(open) = rest.find('{') {
        let Some(close) = rest[open..].find('}').map(|c| open + c) else { break };
        out.push_str(&rest[..open]);
        let hole = &rest[open + 1..close];
        match understand(hole, &kinds, areas).and_then(|q| value(&q, t)) {
            Some(v) => out.push_str(v.trim_end()),
            None => wrong.push(hole.to_string()),
        }
        rest = &rest[close + 1..];
    }
    out.push_str(rest);
    if wrong.is_empty() {
        Ok(out)
    } else {
        Err(wrong)
    }
}

/// What the data holds, for the AI: its names, how often each happened, and how to ask for a lookup. About 300 tokens.
pub fn schema(t: &Timeline, areas: &[String], people: &[String]) -> String {
    let end = t.events.last().map_or(0.0, |e| e.time);
    let kinds: Vec<String> =
        t.kinds().into_iter().filter(|(k, _)| k != "value").map(|(k, n)| format!("{k} ({n})")).collect();
    let mut s = format!("DATA 0:00 to {}\nevents: {}\n", clock(end), kinds.join(", "));
    if !areas.is_empty() {
        s += &format!("values: {}\n", areas.join(", "));
    }
    if !people.is_empty() {
        s += &format!("people: {}\n", people.join(", "));
    }
    s + "Answer with done \"...\". Put each fact in braces as a lookup, in one of these shapes:\n\
         {how many EVENT}  {time of the first|second|...|last EVENT}  {who got the first EVENT}\n\
         {VALUE at m:ss}  {what happened at m:ss}\n\
         Lookups that do not fit come back to you.\n"
}
