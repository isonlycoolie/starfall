//! Cuts what someone said into the single things they ask for.

/// How a piece follows the one before it. "Save and close" may be one button; "save, then close" is not.
#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) enum Joint {
    And,
    Then,
}

#[derive(PartialEq, Debug)]
pub(super) struct Piece<'a> {
    pub text: &'a str,
    pub joint: Joint,
}

const ENDS: [char; 6] = [',', ';', '.', '!', '?', ':'];

/// Each word, with where it begins.
fn words(s: &str) -> impl Iterator<Item = (usize, &str)> {
    s.split_whitespace().map(|w| (w.as_ptr() as usize - s.as_ptr() as usize, w))
}

/// What is in quotes stays in one piece.
pub(super) fn pieces<'a>(said: &'a str) -> Vec<Piece<'a>> {
    let all: Vec<(usize, &str)> = words(said).collect();
    let plain = |i: usize| all.get(i).map(|w| w.1.trim_end_matches(ENDS).to_lowercase()).unwrap_or_default();
    let (mut found, mut begun, mut joint, mut quoted, mut i) = (vec![], None::<usize>, Joint::And, false, 0);
    let end = |from: &mut Option<usize>, to: usize, joint: &mut Joint, next: Joint, found: &mut Vec<Piece<'a>>| {
        let text = from.take().map_or("", |from| said[from..to].trim().trim_end_matches(ENDS));
        if !text.is_empty() {
            found.push(Piece { text, joint: std::mem::replace(joint, Joint::And) })
        }
        if next == Joint::Then {
            *joint = next
        }
    };
    while let Some(&(at, word)) = all.get(i) {
        // How many words say no more than that something follows, and how.
        let link = match (plain(i).as_str(), plain(i + 1).as_str()) {
            _ if quoted => None,
            ("and", "then") => Some((2, Joint::Then)),
            ("after", "that" | "this") => Some((2, Joint::Then)),
            ("then", _) => Some((1, Joint::Then)),
            ("and", _) => Some((1, Joint::And)),
            _ => None,
        };
        if let Some((many, how)) = link {
            end(&mut begun, at, &mut joint, how, &mut found);
            i += many;
            continue;
        }
        begun.get_or_insert(at);
        quoted ^= word.matches('"').count() % 2 == 1;
        if !quoted && word.ends_with(ENDS) {
            end(&mut begun, at + word.len(), &mut joint, Joint::Then, &mut found)
        }
        i += 1
    }
    end(&mut begun, said.len(), &mut joint, Joint::And, &mut found);
    found
}

/// What is left after these words, if it begins with one of them. Nothing may be left.
pub(super) fn after<'a>(said: &'a str, starts: &[&str]) -> Option<&'a str> {
    starts.iter().find_map(|start| {
        let begins = said.get(..start.len())?.eq_ignore_ascii_case(start);
        let rest = said.get(start.len()..).filter(|r| begins && (r.is_empty() || r.starts_with([' ', ','])))?;
        Some(rest.trim_start_matches([' ', ',']))
    })
}

/// The same from the other side.
pub(super) fn before<'a>(said: &'a str, ends: &[&str]) -> Option<&'a str> {
    ends.iter().find_map(|end| {
        let at = said.len().checked_sub(end.len())?;
        let is_it = said.get(at..)?.eq_ignore_ascii_case(end);
        let rest = said.get(..at).filter(|r| is_it && (r.is_empty() || r.ends_with(' ')))?;
        Some(rest.trim_end())
    })
}

