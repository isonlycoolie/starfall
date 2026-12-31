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
}

impl Line {
    /// What stands in quotes.
    pub fn words(&self) -> Vec<&str> {
        self.bits.iter().filter_map(|b| if let Bit::Quoted(w) = b { Some(w.as_str()) } else { None }).collect()
    }
    pub fn first(&self) -> Result<&str, String> {
        self.words().first().copied().ok_or(format!("{} needs its words in quotes", self.verb))
    }
    pub fn spots(&self) -> Vec<P> {
        self.bits.iter().filter_map(|b| if let Bit::Spot(p) = b { Some(*p) } else { None }).collect()
    }
    pub fn size(&self) -> Option<P> {
        self.bits.iter().find_map(|b| if let Bit::Size(p) = b { Some(*p) } else { None })
    }
    pub fn numbers(&self) -> Vec<f32> {
        self.bits.iter().filter_map(|b| if let Bit::Number(n) = b { Some(*n) } else { None }).collect()
    }
    /// A number right behind the verb.
    pub fn leading(&self) -> Option<f32> {
        self.bits.first().and_then(|b| if let Bit::Number(n) = b { Some(*n) } else { None })
    }
    pub fn has(&self, word: &str) -> bool {
        self.bits.iter().any(|b| matches!(b, Bit::Word(w) if w == word))
    }
    fn after(&self, word: &str) -> Option<&Bit> {
        let at = self.bits.iter().position(|b| matches!(b, Bit::Word(w) if w == word))?;
        self.bits.get(at + 1)
    }
    /// The number behind a word, as in size 12.
    pub fn number(&self, word: &str) -> Option<f32> {
        self.after(word).and_then(|b| if let Bit::Number(n) = b { Some(*n) } else { None })
    }
    /// From a to b, behind a word.
    pub fn span(&self, word: &str) -> Option<P> {
        self.after(word).and_then(|b| if let Bit::Span(n) = b { Some(*n) } else { None })
    }
    pub fn ink(&self) -> Option<Ink> {
        self.bits.iter().find_map(|b| match b {
            Bit::Word(w) => match w.as_str() {
                "blue" => Some(Ink::Blue),
                "red" => Some(Ink::Red),
                "green" => Some(Ink::Green),
                "yellow" => Some(Ink::Marker),
                "black" | "white" => Some(Ink::Black),
                _ => None,
            },
            _ => None,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_parts_of_a_line_come_in_any_order() {
        let l = read(r#"box client 20,30 "My app" 24x14 blue size 8"#);
        assert_eq!((l.verb.as_str(), l.words(), l.spots()), ("box", vec!["My app"], vec![(20.0, 30.0)]));
        assert_eq!((l.size(), l.ink(), l.number("size")), (Some((24.0, 14.0)), Some(Ink::Blue), Some(8.0)));
        assert!(l.has("client"));
    }
    #[test]
    fn words_keep_the_quotes_they_have_inside() {
        assert_eq!(read(r#"text "She said "no" to it" red"#).words(), ["She said \"no\" to it"]);
        assert_eq!(read(r#"text "a \"b\" \\frac{1}{2} \pi""#).words(), [r#"a "b" \frac{1}{2} \pi"#]);
        assert_eq!(read(r#"choose "Which?" ["A", "B"]"#).words(), ["Which?", "A", "B"]);
        assert_eq!(read("axes x 0..10 y -1..1").span("y"), Some((-1.0, 1.0)));
        assert_eq!(read("arrow you > shop").bits[1], Bit::To);
    }
}
