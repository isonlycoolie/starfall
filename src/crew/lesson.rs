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
        format!("{}THEIR NOTES stand beside the board:\n{}", told(), self.state(None, false))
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
