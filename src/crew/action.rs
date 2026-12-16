//! The words the AI acts with.
use serde_json::Deserializer;

#[derive(Debug, PartialEq, Clone)]
pub enum Target {
    Name(String),
    Id(usize),
    /// Counted from the window's corner.
    At(i32, i32),
}

#[derive(Debug, PartialEq, Clone)]
pub enum Action {
    Open(String),
    Use(String),
    Press(Target),
    Double(Target),
    Right(Target),
    Hover(Target),
    Set(Target, String),
    Check(Target, bool),
    Pick(Target, String),
    Type(String),
    Key(String),
    Drag(Vec<(i32, i32)>),
    Scroll(i32),
    Pause(u64),
    Wait(String),
    /// The control, and what must be true of it. Nothing means it must be there.
    Expect(Target, Option<String>),
    Find(String),
    Look,
    Also(String),
    Join,
    Ask(String),
    Done(String),
}

/// Reads a leading "quoted" string and returns it with the rest.
fn quoted(s: &str) -> Option<(String, &str)> {
    let s = s.trim_start();
    if !s.starts_with('"') {
        return None;
    }
    let mut words = Deserializer::from_str(s).into_iter::<String>();
    match words.next() {
        Some(Ok(w)) => Some((w, s[words.byte_offset()..].trim())),
        _ => Some((s.trim_matches('"').into(), "")),
    }
}

fn text(s: &str) -> String {
    quoted(s).map(|q| q.0).unwrap_or_else(|| s.trim().into())
}

/// An answer in full, whatever quotes it has inside.
fn whole(s: &str) -> String {
    let s = s.trim();
    let s = s.strip_prefix('"').unwrap_or(s);
    s.strip_suffix('"').unwrap_or(s).replace("\\n", "\n").replace("\\\"", "\"")
}

fn point(s: &str) -> Result<(i32, i32), String> {
    let number = |v: &str| v.trim().parse::<f64>().map(|v| v as i32).map_err(|_| format!("{s:?} is not a point"));
    let (x, y) = s.split_once(',').ok_or(format!("{s:?} is not a point"))?;
    Ok((number(x)?, number(y)?))
}

fn target(s: &str) -> Result<(Target, &str), String> {
    if let Some((name, rest)) = quoted(s) {
        return Ok((Target::Name(name), rest));
    }
    let (first, rest) = s.trim().split_once(' ').unwrap_or((s.trim(), ""));
    if first.contains(',') {
        let (x, y) = point(first)?;
        return Ok((Target::At(x, y), rest.trim()));
    }
    match first.parse() {
        Ok(id) => Ok((Target::Id(id), rest.trim())),
        // A name that lost its quotes.
        Err(_) if !s.trim().is_empty() => Ok((Target::Name(s.trim().into()), "")),
        Err(_) => Err("this needs a name, an id or x,y".into()),
    }
}
