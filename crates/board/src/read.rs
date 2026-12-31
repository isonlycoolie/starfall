//! One line of what goes on the board: a verb, then in any order words in quotes, spots, sizes and plain words.
use crate::pen::{Ink, P};

#[derive(Clone, Debug, PartialEq)]
pub enum Bit {
    Quoted(String),
    Word(String),
    Number(f32),
    /// x,y
    Spot(P),
    /// 30x20
    Size(P),
    /// 0..10
    Span(P),
    /// > or ->
    To,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Line {
    pub verb: String,
    pub bits: Vec<Bit>,
}

fn quoted(s: &str) -> (String, &str) {
    let (mut out, mut chars, mut inside) = (String::new(), s.char_indices(), false);
    while let Some((i, c)) = chars.next() {
        match c {
            '\\' => match chars.next() {
                Some((_, 'n')) => out.push('\n'),
                Some((_, q @ ('"' | '\\'))) => out.push(q),
                Some((_, other)) => out.extend(['\\', other]),
                None => {}
            },
            // A quote in the middle of the words is one of the words, and so is the one that ends it.
            '"' if s[i + 1..].starts_with(|n: char| !n.is_whitespace()) && out.ends_with([' ', '(']) => {
                inside = true;
                out.push(c)
            }
            '"' if std::mem::take(&mut inside) => out.push(c),
            '"' if s[i + 1..].starts_with(|n: char| n.is_whitespace() || ",])>".contains(n)) || i + 1 == s.len() => {
                return (out, &s[i + 1..])
            }
            c => out.push(c),
        }
    }
    (out, "")
}

fn two(w: &str, by: &str) -> Option<P> {
    let (a, b) = w.split_once(by)?;
    Some((a.parse().ok()?, b.parse().ok()?))
}

fn bit(w: &str) -> Bit {
    match w {
        ">" | "->" | "→" | "to" => return Bit::To,
        _ => {}
    }
    let w = w.trim_matches(['(', ')', '[', ']', ';']);
    let spot = two(w.trim_end_matches(','), ",").map(Bit::Spot);
    let more = || two(w, "x").map(Bit::Size).or_else(|| two(w, "..").map(Bit::Span));
    let number = || w.trim_end_matches(',').parse().ok().map(Bit::Number);
    spot.or_else(more).or_else(number).unwrap_or(Bit::Word(w.trim_end_matches(',').to_lowercase()))
}

pub fn read(s: &str) -> Line {
    let (verb, mut rest) = s.trim().split_once(char::is_whitespace).unwrap_or((s.trim(), ""));
    let mut bits = vec![];
    loop {
        rest = rest.trim_start_matches(|c: char| c.is_whitespace() || c == ',' || c == '[' || c == ']');
        if rest.is_empty() {
            return Line { verb: verb.trim_end_matches(':').to_lowercase(), bits };
        }
        if let Some(more) = rest.strip_prefix('"') {
            let (words, after) = quoted(more);
            bits.push(Bit::Quoted(words));
            rest = after;
            continue;
        }
        let end = rest.find(|c: char| c.is_whitespace()).unwrap_or(rest.len());
        bits.push(bit(&rest[..end]));
        rest = &rest[end..]
    }
