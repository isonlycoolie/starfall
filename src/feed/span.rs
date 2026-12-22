//! Finding what is to be marked in a text.
use std::ops::Range;

/// From the first of these words to the last, in letters as programs count them (UTF-16). Words that stand there more
/// than once could mean the wrong place, so they are refused.
pub(crate) fn span(text: &str, from: &str, to: Option<&str>) -> Result<Range<usize>, String> {
    if from.is_empty() || to.is_some_and(str::is_empty) {
        return Err("it needs words to select".into());
    }
    let start = text.find(from).ok_or(format!("{from:?} is not in the text exactly like that"))?;
    let next = start + text[start..].chars().next().map_or(1, char::len_utf8);
    if text[next..].contains(from) {
        return Err(format!("{from:?} is there more than once: give more of the words around it"));
    }
    let end = start + from.len();
    let end = match to {
        Some(to) => end + text[end..].find(to).ok_or(format!("{to:?} does not come after {from:?}"))? + to.len(),
        None => end,
    };
    let count = |s: &str| s.encode_utf16().count();
    let first = count(&text[..start]);
    Ok(first..first + count(&text[start..end]))
}

#[cfg(test)]
mod tests {
    use super::span;

    const LETTER: &str = "Mpendwa Asha,\nkaribu 🎉 nyumbani.\nAsante sana, Juma";

    #[test]
    fn words_are_found_with_what_is_between_them() {
        assert_eq!(span(LETTER, "Asha", None), Ok(8..12));
        // The little picture counts as two.
        assert_eq!(span(LETTER, "nyumbani", None), Ok(24..32));
        assert_eq!(span(LETTER, "karibu", Some("sana")), Ok(14..45));
    }

    #[test]
    fn a_wrong_place_is_never_marked() {
        assert!(span(LETTER, "As", None).unwrap_err().contains("more than once"));
        assert!(span("aaa", "aa", None).is_err());
        assert!(span(LETTER, "Barua", None).unwrap_err().contains("not in the text"));
        assert!(span(LETTER, "Asante", Some("karibu")).unwrap_err().contains("does not come after"));
        assert!(span(LETTER, "", None).is_err());
    }
}
