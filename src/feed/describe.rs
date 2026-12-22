//! One control in a few words.
use super::{Control, Kind};
use crate::machine::Rect;

pub(crate) fn cut(s: &str, most: usize) -> String {
    let s = s.split_whitespace().collect::<Vec<_>>().join(" ");
    if s.chars().count() > most {
        s.chars().take(most).collect::<String>() + "…"
    } else {
        s
    }
}

/// `frame` is the window's own rectangle: points are told from its corner.
pub(super) fn describe(c: &Control, frame: Rect) -> String {
    let mut line = format!("{} {}", c.kind.word(), cut(&c.name, 110));
    if c.kind == Kind::Link {
        // Where a link leads is long and rarely needed; its words say what it is.
        if c.name.is_empty() {
            line += &format!(" = {}", cut(c.value.split('?').next().unwrap_or(""), 60))
        }
    } else if !c.value.is_empty() && c.value != c.name {
        line += &format!(" = {}", cut(&c.value, 1500))
    }
    let states = [c.state, if c.disabled { "disabled" } else { "" }];
    states.iter().filter(|s| !s.is_empty()).for_each(|s| line += &format!(" [{s}]"));
    if c.focused {
        line += " [focus]"
    }
    if !c.shortcut.is_empty() {
        line += &format!(" {{{}}}", c.shortcut)
    }
    if c.name.is_empty() && !c.help.is_empty() {
        line += &format!(" ({})", cut(&c.help, 60))
    }
    if is_surface(c) {
        let (r, f) = (c.rect, frame);
        line += &format!(" <{},{} {},{}>", r.left - f.left, r.top - f.top, r.right - f.left, r.bottom - f.top)
    }
    line
}

/// Big enough to draw on or drag over, so its edges matter.
pub fn is_surface(c: &Control) -> bool {
    let (wide, high) = (c.rect.right - c.rect.left, c.rect.bottom - c.rect.top);
    !c.out_of_view && matches!(c.kind, Kind::Area | Kind::Image | Kind::Doc) && wide > 200 && high > 150
}
