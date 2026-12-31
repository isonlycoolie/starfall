//! Nobody types a long dash. A comma says the same.

const LONG: [char; 2] = ['—', '―'];
const SHORT: char = '–';

/// The same words without long dashes. Code stays as it is.
pub fn tidy(text: &str) -> String {
    let mut fenced = false;
    let mut line = |l: &str| {
        let fence = l.trim_start().starts_with("```");
        fenced ^= fence;
        if fence || fenced {
            l.to_string()
        } else {
            tidy_line(l)
        }
    };
    text.split('\n').map(&mut line).collect::<Vec<_>>().join("\n")
}

fn tidy_line(line: &str) -> String {
    let letters: Vec<char> = line.chars().collect();
    let (mut out, mut i, mut code) = (String::new(), 0, false);
    while i < letters.len() {
        code ^= letters[i] == '`';
        let Some(long) = dash(&letters, i).filter(|_| !code) else {
            out.push(letters[i]);
            i += 1;
            continue;
        };
        let after = letters[i + long..].iter().position(|c| *c != ' ').map(|n| i + long + n);
        let next = after.map(|n| letters[n]);
        let before = out.trim_end().chars().rfind(|c| !"*_".contains(*c));
        let digits = |c: Option<char>| c.is_some_and(|c| c.is_ascii_digit());
        match (before, next) {
            // At the start of a line it is a point of a list.
            (None, Some(_)) => out.push_str("- "),
            (_, None) => out.truncate(out.trim_end().len()),
            // "9–17" is from one to the other.
            _ if letters[i] == SHORT && digits(before) && digits(next) => {
                out.truncate(out.trim_end().len());
                out.push('-')
            }
            (Some(b), Some(n)) => {
                out.truncate(out.trim_end().len());
                let stops = ",.;:!?(".contains(b) || ",.;:!?)".contains(n);
                out.push_str(if stops { " " } else { ", " })
            }
        }
        i = after.unwrap_or(letters.len())
    }
    out
}

/// How many letters the dash here has, if it stands between words.
fn dash(all: &[char], i: usize) -> Option<usize> {
    let at = |n: usize| all.get(n).copied();
    let open = |n: Option<char>| n.is_none_or(|c| c == ' ');
    let before = i.checked_sub(1).and_then(at);
    let digit = |c: Option<char>| c.is_some_and(|c| c.is_ascii_digit());
    match all[i] {
        c if LONG.contains(&c) => Some(1),
        SHORT if open(before) && open(at(i + 1)) || digit(before) && digit(at(i + 1)) => Some(1),
        // Not a line, not the edge of a table and not an option such as --help.
        '-' if before == Some(' ') && at(i + 1) == Some('-') && at(i + 2) == Some(' ') => {
            let table = all.contains(&'|');
            (!table).then_some(2)
        }
        _ => None,
    }
}
