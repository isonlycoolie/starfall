//! The window with the board: what the pen drew as tiles, the page beside it, and what the person does there.
use super::boards::Boards;
use super::home::{on_window, Home, OURS};
use super::{Board, Place, Theme, Tile as Row};
use crate::desk::{self, Desk};
use crate::machine::desktop::{exists, frame, put, put_back, Stood, Window};
use crate::machine::{own_window as window, run::choose_place, Rect};
use slint::{ComponentHandle, Image, Model, ModelRc, Rgba8Pixel, SharedPixelBuffer, Timer, TimerMode, VecModel};
use starfall_board::ink::{Colours, Tile};
use starfall_board::pen::{Ink, Rect as Area};
use starfall_board::player::Happens;
use starfall_board::{pdf, Does, Kind, WIDE};
use std::cell::{Cell, RefCell};
use std::collections::BTreeMap;
use std::rc::Rc;
use std::sync::atomic::Ordering::SeqCst;
use std::time::{Duration, Instant};

const FRAME: Duration = Duration::from_millis(16);
/// Units of the board in one tile.
const TILE: f32 = 128.0;
/// Around the card in board.slint, and its upper edge.
const EDGE: f32 = 9.0;
const HEAD: f32 = 44.0;
/// Of the screen for the board when their page stands beside it, and the most it is made larger.
const SHARE: f32 = 0.4;
const LARGEST: f32 = 1.3;
/// The bubble stands under a board that has no page beside it.
const BUBBLE: f32 = 116.0;
/// A letter of the pen's font is so much lower than its lines.
const LINE: f32 = 1.26;
/// The last minute of an exam.
const HURRY: u64 = 60;
const NOTED: Duration = Duration::from_secs(4);
const GO_ON: &str = "Go on with the lesson on the board.";

#[derive(Clone, Copy, PartialEq, Default)]
enum Lower {
    #[default]
    Nothing,
    Start,
    Rest,
    Return,
    Check,
    HandIn,
    Sure,
}

#[derive(Clone, Copy, PartialEq, Default)]
enum Whose {
    #[default]
    Nobodys,
    Pens,
    Theirs,
}

pub struct Teaching {
    pub window: Board,
    pub boards: Boards,
    rows: Rc<VecModel<Row>>,
    places: Rc<VecModel<Place>>,
    timer: Timer,
    last: Cell<Instant>,
    /// Pixels of the screen for one unit of the board.
    scale: Cell<f32>,
    dark: Cell<bool>,
    tiles: RefCell<BTreeMap<usize, Tile>>,
    /// The item and the stroke up to which the tiles are drawn.
    drawn: Cell<(usize, usize)>,
    /// The end of what was ever drawn, in units.
    low: Cell<f32>,
    /// Where it scrolls to, in units, unless they scrolled away.
    to: Cell<Option<f32>>,
    away: Cell<bool>,
    /// The paper of an exam lies ready, and was turned back to its beginning.
    turned: Cell<bool>,
    /// Whose turn it is, as the bubble says it.
    turn: Cell<Whose>,
    /// Questions one can answer now, as the window shows them.
    open: RefCell<Vec<usize>>,
    /// Their page, and how it stood before.
    beside: Cell<Option<(Window, Option<Stood>)>>,
    large: Cell<bool>,
    lower: Cell<Lower>,
    /// Said for a moment at the lower edge.
    note: RefCell<Option<(String, Instant)>>,
    saved: Cell<Option<Instant>>,
}
