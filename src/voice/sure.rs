//! What was heard, and how sure every word of it is. The recogniser always writes down something, also of a cough or of
//! people talking across the room. Nothing may be done that nobody said, so what it is not sure of is never hidden.
use std::ops::AddAssign;

/// Stands right after a word that may well be another one.
const MARK: &str = "(?)";
/// A word is marked if it is less likely than this to be what was said.
const SURE: f32 = 0.6;
/// A sentence with fewer of its words likely right than this was not understood.
const HEARD: f32 = 0.5;

/// Words, each with how likely it is what was said, from 0 to 1.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Spoken(Vec<(String, f32)>);

/// How often a word was right that the recogniser gave so much for, measured on 2457 words of people with many accents.
/// Where a sentence begins it always gives less, as it chooses between "open" and "Open" too.
fn right(given: f32, begins: bool) -> f32 {
    let p = given.clamp(0.001, 0.999);
    let (base, slope) = if begins { (0.1, 1.2) } else { (-0.39, 0.75) };
    1.0 / (1.0 + (-base - slope * (p / (1.0 - p)).ln()).exp())
}

impl Spoken {
    /// From parts of words, each with the logarithm of its probability. A part that begins a word has a space before it.
    pub fn of<'a>(parts: impl Iterator<Item = (&'a str, f32)>) -> Spoken {
        let mut words: Vec<(String, f32)> = vec![];
        for (part, log) in parts {
            let text = part.trim_start_matches([' ', '▁']);
            // Where a sentence ends says nothing about its words.
            let given = if text.contains(char::is_alphanumeric) { log.exp() } else { 1.0 };
            match words.last_mut() {
                Some(word) if text.len() == part.len() => {
                    word.0 += text;
                    word.1 = word.1.min(given)
                }
                _ => words.push((text.into(), given)),
            }
        }
        words.retain(|w| !w.0.is_empty());
        let mut begins = true;
        for (word, given) in &mut words {
            *given = right(*given, begins);
            begins = word.ends_with(['.', '?', '!'])
        }
        Spoken(words)
    }
    pub fn is_empty(&self) -> bool {
        !self.0.iter().any(|w| w.0.contains(char::is_alphanumeric))
    }
    pub fn text(&self) -> String {
        join(self.0.iter().map(|w| w.0.clone()))
    }
    /// The same for the AI: what may be another word is marked.
    pub fn marked(&self) -> String {
        join(self.0.iter().map(|(word, right)| if *right < SURE { format!("{word}{MARK}") } else { word.clone() }))
    }
    /// As far as every word is sure.
    pub fn beginning(&self) -> String {
        join(self.0.iter().take_while(|w| w.1 >= SURE).map(|w| w.0.clone()))
    }
    /// Is most of it likely what was said?
    pub fn is_heard(&self) -> bool {
        let sum: f32 = self.0.iter().map(|w| w.1).sum();
        sum >= HEARD * self.0.len() as f32
    }
}

impl AddAssign for Spoken {
    fn add_assign(&mut self, more: Spoken) {
        self.0.extend(more.0)
    }
}
/// Every word of it is sure.
impl From<&str> for Spoken {
    fn from(words: &str) -> Spoken {
        Spoken(words.split_whitespace().map(|w| (w.into(), 1.0)).collect())
    }
}

fn join(words: impl Iterator<Item = String>) -> String {
    words.collect::<Vec<_>>().join(" ")
}

/// Is there a word in it that may be another one?
pub fn is_unsure(words: &str) -> bool {
    words.contains(MARK)
}
/// For the person, who knows what they said.
pub fn plain(words: &str) -> String {
    words.replace(MARK, "")
}
