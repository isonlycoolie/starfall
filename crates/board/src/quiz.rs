//! Questions on the board, and whether what the person answered is right.
use crate::pen::Rect;

#[derive(Clone, Debug, PartialEq)]
pub enum Kind {
    /// What there is to choose from, and which are right. None right: it only asks what they want.
    Choose(Vec<String>, Vec<usize>),
    /// What is right in each gap, in all its forms.
    Fill(Vec<Vec<String>>),
    /// Their own words, on so many lines, and what a full answer holds. Only the AI can judge those.
    Write(usize, String),
}

#[derive(Clone, Debug, PartialEq)]
pub struct Question {
    pub kind: Kind,
    pub words: String,
    /// All of it on the board, and the places one answers in.
    pub area: Rect,
    pub places: Vec<Rect>,
    /// How large the letters of an answer are.
    pub size: f32,
    /// Of an exam: so much is it worth.
    pub worth: Option<f32>,
    /// Where the points are written.
    pub margin: (f32, f32),
    pub answer: Option<Vec<String>>,
    /// The points it got, or 1 for right and 0 for wrong where it has none.
    pub got: Option<f32>,
}

fn letters(s: &str) -> String {
    let s = s.to_lowercase().replace(['’', '‘'], "'").replace('−', "-");
    let kept = |c: char| if c.is_alphanumeric() || "+-*/=<>%^.,'°".contains(c) { c } else { ' ' };
    let s: String = s.chars().map(kept).collect();
    let words = s.split_whitespace().map(|w| w.trim_end_matches(['.', ',', '\'']).trim_start_matches('\''));
    let words: Vec<&str> = words.filter(|w| !matches!(*w, "" | "a" | "an" | "the")).collect();
    words.join(" ")
}
/// How many letters one would have to change to make the other of it.
fn apart(a: &str, b: &str) -> usize {
    let b: Vec<char> = b.chars().collect();
    let mut row: Vec<usize> = (0..=b.len()).collect();
    for (i, x) in a.chars().enumerate() {
        let mut last = std::mem::replace(&mut row[0], i + 1);
        for (j, y) in b.iter().enumerate() {
            let next = (last + usize::from(x != *y)).min(row[j] + 1).min(row[j + 1] + 1);
            last = std::mem::replace(&mut row[j + 1], next)
        }
    }
    row[b.len()]
}
/// The same, but for how it is written.
pub fn same(said: &str, right: &str) -> bool {
    let (a, b) = (letters(said), letters(right));
    if a.is_empty() || b.is_empty() {
        return a == b && said.trim() == right.trim();
    }
    let number = |s: &str| s.replace([',', ' '], "").parse::<f64>().ok();
    if let (Some(a), Some(b)) = (number(&a), number(&b)) {
        return (a - b).abs() <= 1e-6 * b.abs().max(1.0);
    }
    a == b
}
/// Perhaps only a slip of the pen. In a number there are none.
fn close(said: &str, right: &str) -> bool {
    let (a, b) = (letters(said), letters(right));
    let plain = a.chars().chain(b.chars()).all(|c| c.is_alphabetic() || c == ' ' || c == '\'');
    plain && b.chars().count() >= 5 && apart(&a, &b) <= 2
}

