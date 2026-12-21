//! Reading a watch plan, statement by statement. Several may share a line; `when` takes the rest of its line.
use super::parse::*;
use crate::frame::Area;
use super::rule::{keep, rule};
use Token::{Quoted, Word};

const STARTS: [&str; 8] = ["watch", "mark", "track", "area", "until", "keep", "name", "when"];

fn word(t: Option<&Token>) -> Option<&str> {
    match t {
        Some(Word(w)) => Some(w),
        _ => None,
    }
}

fn quoted(t: Option<&Token>) -> Option<&str> {
    match t {
        Some(Quoted(q)) => Some(q),
        _ => None,
    }
}

fn is(t: &Token, w: &str) -> bool {
    matches!(t, Word(x) if x == w)
}

pub fn parse(text: &str) -> Result<Plan, String> {
    let mut plan = Plan::default();
    for (n, line) in text.lines().enumerate().filter(|(_, l)| !l.trim_start().starts_with('#')) {
        let t = tokens(line);
        let mut i = 0;
        while i < t.len() {
            let next = (i + 1..t.len()).find(|&j| STARTS.iter().any(|s| is(&t[j], s)));
            let end = if is(&t[i], "when") { t.len() } else { next.unwrap_or(t.len()) };
            statement(&mut plan, &t[i..end]).map_err(|e| format!("line {}: {e}", n + 1))?;
            i = end;
        }
    }
    Ok(plan)
}

fn statement(plan: &mut Plan, t: &[Token]) -> Result<(), String> {
    let (head, rest) = (word(t.first()).ok_or("a statement starts with a word")?, &t[1..]);
    match head {
        "watch" => {
            plan.source = Some(match rest.first() {
                Some(Quoted(f)) => Source::File(f.clone()),
                Some(Word(w)) if w == "camera" => Source::Camera,
                Some(Word(w)) if w == "window" => Source::Window,
                _ => return Err("watch camera, window or \"file\"".into()),
            })
        }
        "mark" => {
            let name = quoted(rest.first()).ok_or("mark \"name\" where")?;
            let at = match word(rest.get(1)).ok_or("mark needs a place")? {
                "left" => Place::Left,
                "right" => Place::Right,
                "top" => Place::Top,
                "bottom" => Place::Bottom,
                p => point(p).map(|(x, y)| Place::Spot(x, y)).ok_or("a place is left, right, top, bottom or x,y")?,
            };
            plan.marks.push((name.into(), at))
        }
        "track" => plan.track.extend(rest.iter().filter_map(|t| word(Some(t)).map(String::from))),
        "area" => {
            const HOW: &str = "area \"name\" x,y x,y [counts]";
            let name = quoted(rest.first()).ok_or(HOW)?;
            let (Some(a), Some(b)) = (word(rest.get(1)).and_then(point), word(rest.get(2)).and_then(point)) else {
                return Err(HOW.into());
            };
            let (l, t, r, b) = (a.0.min(b.0), a.1.min(b.1), a.0.max(b.0), a.1.max(b.1));
            let area = Area { left: l as usize, top: t as usize, right: r as usize, bottom: b as usize };
            plan.areas.push((name.into(), area, word(rest.get(3)) == Some("counts")))
        }
        "until" => {
            plan.until = Some(match rest.first() {
                Some(Quoted(w)) => Until::Words(w.clone()),
                Some(Word(w)) if w == "stop" => Until::Stop,
                Some(Word(w)) => Until::Time(duration(w).ok_or("until 5m, until \"words\" or until stop")?),
                None => return Err("until what".into()),
            })
        }
        "keep" => plan.keep.push(keep(rest)?),
        "name" => {
            let n = word(rest.first()).and_then(|w| w.parse().ok()).ok_or("name 7 \"what\"")?;
            plan.names.push((n, quoted(rest.get(1)).ok_or("name 7 \"what\"")?.into()))
        }
        "when" => plan.rules.push(rule(rest)?),
        other => return Err(format!("{other:?} is not part of a watch plan")),
    }
    Ok(())
}
