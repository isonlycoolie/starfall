//! Teaching on the board: what the AI writes there, and what it hears when it is drawn or answered.
use super::action::Action;
use super::{team::*, worker::*};
use crate::desk::{self, Desk};
use crate::hand::person;
use crate::machine::desktop::exists;
use std::time::{Duration, Instant};

/// Somebody who left the board alone for so long comes back when they like. It wakes the AI again then.
const PATIENCE: Duration = Duration::from_secs(15 * 60);
/// So much of a board from before is told to an AI that goes on with it.
const TOLD: usize = 6000;
const AWAY: &str = "I'm here when you are. Answer on the board and we go on.";

/// How the AI teaches. Told only when it does.
fn guide() -> String {
    include_str!("teaching.txt").replace("ICONS", &starfall_board::icon::names().join(" "))
}

fn told() -> String {
    let guide = guide();
    match desk::with(|d| d.sheet.told(TOLD)) {
        there if there.is_empty() => format!("{guide}The board is empty.\n"),
        there => format!("{guide}ON THE BOARD ALREADY, from before. Go on below it, and refer to it:\n{there}"),
    }
}

/// The lines of a piece, between board and end board.
#[derive(Default)]
pub struct Piece {
    /// Those the board did not take, with the reason.
    pub wrong: Vec<String>,
}

/// It was wiped: the ones the pen had not come to.
pub(super) fn not_drawn() -> String {
    let lines = desk::with(|d| if d.open { d.stop() } else { vec![] });
    match lines.is_empty() {
        true => String::new(),
        false => format!("NOT DRAWN, they are not on the board now\n{}\n", lines.join("\n")),
    }
}

impl Worker {
    /// The board opens, beside the window the AI is in if that holds what is taught.
    pub(super) fn lesson(&mut self, title: &str, notes: bool) -> String {
        let beside = Some(self.window).filter(|w| notes && *w != 0 && exists(*w));
        self.release();
        (self.team.tell)(Event::Board { beside, title: title.into() });
        let opened = desk::wait(|d| d.open.then_some(()), {
            let since = Instant::now();
            move || person::stopped() || since.elapsed() > Duration::from_secs(8)
        });
        if opened.is_none() {
            return "The board did not open. Teach in words instead.\n".into();
        }
        self.taught = true;
        if beside.is_none() {
            return told();
        }
        format!(
            "{}THEIR NOTES stand beside the board. First make them large and whole there, then board:\n{}",
            told(),
            self.state(None, false)
        )
    }
    /// For an AI that takes over in the middle of it.
    pub(super) fn lesson_so_far(&self, last: &str) -> String {
        if self.taught {
            format!("YOU ARE IN THE MIDDLE OF A LESSON. {}{last}", told())
        } else {
            String::new()
        }
    }

    /// One line of the board. A mark on their page is made here, since only here is there a hand for it.
    pub(super) fn chalk(&mut self, piece: &mut Piece, line: &str) {
        self.taught = true;
        if let Err(why) =
            desk::with(|d| if d.open { d.write(line) } else { Err("the board is not open: begin with lesson".into()) })
        {
            piece.wrong.push(format!("{line}: {why}"))
        }
        self.mark_page()
    }
    fn mark_page(&mut self) {
        let Some(words) = desk::with(|d| d.page.take()) else { return };
        // What cannot be shown is no reason to stop a lesson.
        if let Ok(Some(a @ Action::Show(Some(_)))) = Action::read(&format!("show {words}")) {
            if let Err(e) = self.act(&a) {
                self.note(format!("page {words}: {e}"));
                self.unmarked.push(format!("NOT MARKED page {words}: {e}\n"))
            }
        }
        desk::with(|d| d.player.held = false)
    }

    /// The marks nobody saw, with the way that works on a picture too.
    fn unmarked(&mut self) -> String {
        let all = std::mem::take(&mut self.unmarked).concat();
        if all.is_empty() {
            return all;
        }
        format!("{all}Their page shows these words only as a picture. Mark there with page @x,y @x,y underline from now on, two corners in the last picture of it.\n")
    }

    /// Until there is something to say to the AI. `None` when they went away.
    pub(super) fn at_board(&mut self, piece: &Piece) -> Option<String> {
        self.release();
        let since = Instant::now();
        enum Next {
            Page,
            News(String),
            Shut,
        }
        loop {
            let look = |d: &mut Desk| match () {
                _ if !d.open => Some(Next::Shut),
                _ if d.page.is_some() => Some(Next::Page),
                _ => d.news().map(Next::News),
            };
            // An exam and a break last as long as they last.
            let busy = || desk::with(|d| d.exam().is_some_and(|e| e.began.is_some()) || d.rest.is_some());
            let over = || person::stopped() || since.elapsed() > PATIENCE;
            let heard = loop {
                match desk::wait(look, over) {
                    None if !person::stopped() && busy() => std::thread::sleep(Duration::from_millis(200)),
                    other => break other,
                }
            };
            match heard {
                Some(Next::Page) => self.mark_page(),
                Some(Next::Shut) => return Some("They closed the board. The lesson is over for now: done.\n".into()),
                Some(Next::News(told)) => {
                    let wrong: String = piece.wrong.iter().map(|w| format!("NOT WRITTEN {w}\n")).collect();
                    let unmarked = self.unmarked();
                    let minutes = desk::with(|d| d.minutes());
                    return Some(format!("{wrong}{unmarked}{told}LESSON {minutes} min since the last break\n"));
                }
                // What they said, or stop, is handled where every action is.
                None if person::stopped() => return Some(String::new()),
                None => return None,
            }
        }
    }
    pub(super) fn they_went(&self) -> Outcome {
        Outcome::Done(AWAY.into())
    }
    /// The last words of a lesson come when the pen lies still.
    pub(super) fn let_it_dry(&mut self) {
        let since = Instant::now();
        let over = move || person::stopped() || since.elapsed() > Duration::from_secs(5 * 60);
        // The hand for the marks on their page is needed until the end.
        while let Some(true) = desk::wait(
            |d| match () {
                _ if d.open && d.page.is_some() => Some(true),
                _ => (!d.open || d.rests() || d.exam().is_some()).then_some(false),
            },
            over,
        ) {
            self.mark_page()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use starfall_board::Sheet;

    #[test]
    fn everything_the_guide_shows_can_be_drawn() {
        let guide = guide();
        let piece = guide.split("board\n").nth(1).unwrap().split("end board").next().unwrap();
        let mut sheet = Sheet::new();
        piece.lines().filter(|l| *l != "end ").for_each(|l| sheet.add(l).unwrap_or_else(|e| panic!("{l}: {e}")));
        assert!(sheet.script.len() > 9 && !guide.contains("ICONS"));
        for line in [
            r#"math "\frac{a}{b} + \sqrt{x} = \alpha \sum x_1""#,
            r#"mark "Waiter" strike "API""#,
            r#"back "What is an API?""#,
            r#"fill "Water boils at ___ degrees at sea level" "100""#,
            r#"write "Why?" "Because" lines 3"#,
        ] {
            sheet.add(line).unwrap_or_else(|e| panic!("{line}: {e}"))
        }
    }
}
