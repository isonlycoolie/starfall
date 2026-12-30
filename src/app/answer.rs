//! An answer as it is drawn: its paragraphs and points, with bold words that are bold.
use super::Part;
use slint::{ModelRc, StyledText, VecModel};
use starfall_answer::{parts, Kind};

/// Between two points of a list, between paragraphs, and above a title.
const GAPS: (f32, f32, f32) = (5.0, 9.0, 14.0);

pub fn parts_of(text: &str) -> ModelRc<Part> {
    let all = parts(text);
    let gap = |i: usize| match i.checked_sub(1).map(|before| (&all[before], &all[i])) {
        None => 0.0,
        Some((_, now)) if now.kind == Kind::Title => GAPS.2,
        Some((before, _)) if before.kind == Kind::Title => GAPS.0,
        Some((before, now)) if !before.mark.is_empty() && !now.mark.is_empty() => GAPS.0,
        // More about the same point.
        Some((before, now)) if !before.mark.is_empty() && now.depth > 0 => GAPS.0,
        _ => GAPS.1,
    };
    let one = |(i, p): (usize, &starfall_answer::Part)| Part {
        styled: StyledText::from_markdown(&p.styled).unwrap_or_else(|_| StyledText::from_plain_text(&p.plain)),
        plain: p.plain.as_str().into(),
        mark: p.mark.as_str().into(),
        depth: p.depth as i32,
        code: p.kind == Kind::Code,
        gap: gap(i),
    };
    ModelRc::new(VecModel::from(all.iter().enumerate().map(one).collect::<Vec<_>>()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use slint::Model;

    #[test]
    fn every_mark_that_is_kept_can_be_drawn() {
        let text = "# A title\n**Bold: 1.06** & *soft*, `a_b*`, [page](https://a.b/c_d?e=1&f=(2)), <b>x</b>, C:\\_x_ #1 $5\n1. One\n- **Two**\n\n| a | b |\n|---|---|\n| 1 | *2* |\n\n```\n**x**\n```";
        for p in parts(text).iter().filter(|p| p.kind != Kind::Code) {
            assert!(StyledText::from_markdown(&p.styled).is_ok(), "{}", p.styled);
        }
        let all: Vec<Part> = parts_of("**One**\n\n- Two\n- Three\n\nFour").iter().collect();
        assert_eq!(all.iter().map(|p| p.gap).collect::<Vec<_>>(), [0.0, 9.0, 5.0, 9.0]);
    }
}
