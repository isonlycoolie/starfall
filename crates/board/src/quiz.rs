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

impl Question {
    /// How much of it is right, from 0 to 1. None if only the AI can say, or if nothing is right or wrong.
    pub fn share(&self) -> Option<f32> {
        let said = self.answer.as_ref()?;
        match &self.kind {
            Kind::Choose(_, right) if right.is_empty() => None,
            Kind::Choose(all, right) => {
                let chosen: Vec<usize> = said.iter().filter_map(|s| all.iter().position(|a| a == s)).collect();
                let hits = chosen.iter().filter(|c| right.contains(c)).count();
                let wrong = chosen.len() - hits;
                Some(hits.saturating_sub(wrong) as f32 / right.len() as f32)
            }
            Kind::Fill(gaps) => {
                let is = |how: fn(&str, &str) -> bool, (i, forms): (usize, &Vec<String>)| {
                    said.get(i).is_some_and(|s| forms.iter().any(|f| how(s, f)))
                };
                let right = |g| is(same, g);
                // Hypothermia is no slip for hyperthermia. That is for the AI to say.
                if gaps.iter().enumerate().any(|g| !right(g) && is(close, g)) {
                    return None;
                }
                Some(gaps.iter().enumerate().filter(|g| right(*g)).count() as f32 / gaps.len().max(1) as f32)
            }
            Kind::Write(..) if said.iter().all(|s| s.trim().is_empty()) => Some(0.0),
            Kind::Write(..) => None,
        }
    }
    pub fn takes_many(&self) -> bool {
        matches!(&self.kind, Kind::Choose(_, right) if right.len() > 1)
    }
    /// The answer that is right, as one says it.
    pub fn right(&self) -> String {
        match &self.kind {
            Kind::Choose(all, right) => {
                right.iter().filter_map(|i| all.get(*i)).cloned().collect::<Vec<_>>().join(" and ")
            }
            Kind::Fill(gaps) => gaps.iter().filter_map(|g| g.first()).cloned().collect::<Vec<_>>().join(", "),
            Kind::Write(_, holds) => holds.clone(),
        }
    }
    pub fn said(&self) -> String {
        let said = self.answer.clone().unwrap_or_default().join(", ");
        if said.trim().is_empty() {
            "nothing".into()
        } else {
            format!("{said:?}")
        }
    }
}

/// Points as they are written on a paper.
pub fn points(n: f32) -> String {
    let half = (n * 2.0).round() / 2.0;
    if half.fract() == 0.0 {
        format!("{half:.0}")
    } else {
        format!("{half:.1}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn asked(kind: Kind, said: &[&str]) -> Option<f32> {
        let answer = Some(said.iter().map(|s| s.to_string()).collect());
        let none = Rect::default();
        let (words, places, margin) = Default::default();
        Question { kind, words, area: none, places, size: 34.0, worth: None, margin, answer, got: None }.share()
    }
    #[test]
    fn small_slips_are_forgiven_and_numbers_are_not() {
        assert!(same(" The Mitochondrion. ", "mitochondrion") && close("fotosynthesis", "photosynthesis"));
        assert!(!same("photosyntesis", "photosynthesis") && same("1,000", "1000") && same("0.50", ".5"));
        assert!(!same("81", "80") && !close("cat", "car") && !same("", "x") && !close("1000", "1001"));
    }
    #[test]
    fn each_kind_is_marked() {
        let s = |v: &[&str]| v.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        let choose = |right: Vec<usize>| Kind::Choose(s(&["A", "B", "C"]), right);
        assert_eq!(asked(choose(vec![1]), &["B"]), Some(1.0));
        assert_eq!(asked(choose(vec![1]), &["C"]), Some(0.0));
        assert_eq!(asked(choose(vec![0, 1]), &["A"]), Some(0.5));
        assert_eq!(asked(choose(vec![0, 1]), &["A", "C"]), Some(0.0));
        assert_eq!(asked(choose(vec![]), &["A"]), None);
        let gaps = Kind::Fill(vec![s(&["80", "eighty"]), s(&["443"])]);
        assert_eq!(asked(gaps, &["eighty", "80"]), Some(0.5));
        assert_eq!(asked(Kind::Fill(vec![s(&["hyperthermia"])]), &["hypothermia"]), None);
        assert_eq!(asked(Kind::Write(3, "x".into()), &["because"]), None);
        assert_eq!(asked(Kind::Write(3, "x".into()), &[" "]), Some(0.0));
    }
    #[test]
    fn points_are_whole_or_half() {
        assert_eq!((points(2.0), points(1.5), points(0.98)), ("2".into(), "1.5".into(), "1".into()));
    }
}
