//! The watch plan, written once by the AI in the style of its actions: what to watch, who is who, what counts.
use crate::frame::Area;
use crate::memory::keep::Keep;

#[derive(Clone, Debug, PartialEq)]
pub enum Token {
    Word(String),
    Quoted(String),
}

/// Words, and "quoted text" with \" inside it.
pub fn tokens(line: &str) -> Vec<Token> {
    let (mut out, mut chars) = (vec![], line.chars().peekable());
    while let Some(&c) = chars.peek() {
        if c.is_whitespace() {
            chars.next();
        } else if c == '"' {
            chars.next();
            let mut s = String::new();
            while let Some(c) = chars.next() {
                match c {
                    '\\' => s.extend(chars.next()),
                    '"' => break,
                    c => s.push(c),
                }
            }
            out.push(Token::Quoted(s));
        } else {
            let mut s = String::new();
            while let Some(&c) = chars.peek().filter(|c| !c.is_whitespace() && **c != '"') {
                s.push(c);
                chars.next();
            }
            out.push(Token::Word(s.to_lowercase()));
        }
    }
    out
}

/// "0.5s", "2m", "1h", or plain seconds.
pub fn duration(s: &str) -> Option<f64> {
    let (n, unit) = s.find(|c: char| c.is_alphabetic()).map_or((s, ""), |i| s.split_at(i));
    let n: f64 = n.parse().ok()?;
    Some(n * match unit {
        "" | "s" => 1.0,
        "m" => 60.0,
        "h" => 3600.0,
        _ => return None,
    })
}

pub fn point(s: &str) -> Option<(f64, f64)> {
    let (x, y) = s.split_once(',')?;
    Some((x.parse().ok()?, y.parse().ok()?))
}

