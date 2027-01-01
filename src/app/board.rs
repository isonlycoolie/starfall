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

/// Pictures until a window has its new size.
const SETTLES: u32 = 20;
/// Where a window loses what it is drawn on, this often it gets another size, by less than anyone sees.
const RENEWED: Duration = Duration::from_secs(2);
const UNSEEN: f32 = 0.5;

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
    /// Where the window should stand, and for how many pictures more that is seen to.
    stands: Cell<Option<(Rect, u32)>>,
    /// Its place, and whether it was put away when it was last looked at.
    place: Cell<Rect>,
    minimised: Cell<bool>,
    /// When it last got another size, if it needs that.
    renewed: Cell<Option<Instant>>,
    lower: Cell<Lower>,
    /// They choose where to keep it, in a window that must not lie behind this one.
    saving: Cell<bool>,
    opened: Cell<Instant>,
    /// Said for a moment at the lower edge.
    note: RefCell<Option<(String, Instant)>>,
    saved: Cell<Option<Instant>>,
}

impl Teaching {
    pub fn new() -> Result<Teaching, slint::PlatformError> {
        let window = Board::new()?;
        let (rows, places) = (Rc::new(VecModel::default()), Rc::new(VecModel::default()));
        window.set_tiles(ModelRc::from(rows.clone()));
        window.set_places(ModelRc::from(places.clone()));
        Ok(Teaching {
            window,
            boards: Boards::default(),
            rows,
            places,
            timer: Timer::default(),
            last: Cell::new(Instant::now()),
            scale: Cell::new(1.0),
            dark: Default::default(),
            tiles: Default::default(),
            drawn: Default::default(),
            low: Default::default(),
            to: Default::default(),
            away: Default::default(),
            turned: Default::default(),
            turn: Default::default(),
            open: Default::default(),
            beside: Default::default(),
            large: Default::default(),
            stands: Default::default(),
            place: Default::default(),
            minimised: Default::default(),
            renewed: Cell::new(window::loses_surface().then(Instant::now)),
            saving: Default::default(),
            opened: Cell::new(Instant::now()),
            lower: Default::default(),
            note: Default::default(),
            saved: Default::default(),
        })
    }
}

fn picture(t: &Tile) -> Image {
    let pixels = SharedPixelBuffer::<Rgba8Pixel>::clone_from_slice(&t.pixels, t.wide as u32, t.high as u32);
    Image::from_rgba8_premultiplied(pixels)
}
fn clock(seconds: u64) -> String {
    match seconds / 3600 {
        0 => format!("{}:{:02}", seconds / 60, seconds % 60),
        h => format!("{h}:{:02}:{:02}", seconds / 60 % 60, seconds % 60),
    }
}
fn many(n: usize, one: &str) -> String {
    format!("{n} {one}{}", if n == 1 { "" } else { "s" })
}
/// Where the sheet has to stand so that this can be seen, `None` if it can already. Everything in units.
fn follows(at: f32, high: f32, area: &Area, aside: bool) -> Option<f32> {
    let (top, low) = (area.y - at, area.bottom() - at);
    let fits = |to: f32| Some(to.min(area.y - 24.0).max(0.0)).filter(|to| (to - at).abs() > 1.0);
    if aside {
        return if top < 20.0 || low > high - 20.0 { fits(area.middle().1 - high * 0.42) } else { None };
    }
    match () {
        // A teacher leaves room under what they write, and does not move the board with every line.
        _ if low > high * 0.8 => fits(area.bottom() - high * 0.56),
        _ if top < 10.0 => fits(area.y - high * 0.2),
        _ => None,
    }
}

impl Home {
    pub fn connect_board(&self) {
        let b = &self.teaching.window;
        b.on_drag(|| {
            on_window(|h| {
                if let Some(w) = window::handle(h.teaching.window.window()) {
                    window::drag(w)
                }
            })
        });
        b.on_leave(|| on_window(|h| h.close_board()));
        b.on_minimise(|| on_window(|h| h.teaching.window.window().set_minimized(true)));
        b.on_resize(|| {
            on_window(|h| {
                h.teaching.large.set(!h.teaching.large.get());
                h.arrange_board()
            })
        });
        b.on_keep(|| on_window(|h| h.save_board()));
        b.on_scrolled(|| {
            on_window(|h| {
                h.teaching.to.set(None);
                h.teaching.away.set(true)
            })
        });
        b.on_choose(|id, part| on_window(move |h| h.choose_on_board(id as usize, part as usize)));
        b.on_write(|id, part, words| {
            desk::with(|d| {
                let mut said = d.draft(id as usize).to_vec();
                said.resize(said.len().max(part as usize + 1), String::new());
                said[part as usize] = words.into();
                d.set_draft(id as usize, said)
            })
        });
        b.on_enter(|| {
            on_window(|h| {
                if h.teaching.lower.get() == Lower::Check {
                    h.act_on_board()
                }
            })
        });
        b.on_act(|| on_window(|h| h.act_on_board()));
        b.on_other(|| {
            on_window(|h| {
                h.teaching.lower.set(Lower::HandIn);
                h.refresh_lower()
            })
        });
        self.app.on_open_board(|| on_window(|h| h.open_board(None)))
    }

    /// The AI begins to teach, or they want to see it again.
    pub fn open_board(&self, beside: Option<Window>) {
        let t = &self.teaching;
        if let Some(w) = beside.filter(|w| t.beside.get().is_none_or(|b| b.0 != *w)) {
            self.put_page_back();
            t.beside.set(Some((w, None)))
        }
        let (app, b) = (&self.app, &t.window);
        b.global::<Theme>().set_dark(app.global::<Theme>().get_dark());
        self.arrange_board();
        if b.window().is_minimized() {
            b.window().set_minimized(false)
        }
        // In front only once it is there, which draw_board sees to: a Mac stops drawing a window that begins with both.
        t.opened.set(Instant::now());
        if !b.window().is_visible() {
            let _ = b.show();
        }
        desk::with(|d| d.begin());
        self.show_board_there();
        t.away.set(false);
        t.turn.set(Whose::Nobodys);
        t.last.set(Instant::now());
        t.timer.start(TimerMode::Repeated, FRAME, || on_window(|h| h.draw_board()));
        self.place_bubble()
    }
    /// The board shuts. What is on it is kept, and their page goes back to where it was.
    pub fn close_board(&self) {
        let t = &self.teaching;
        if !desk::with(|d| std::mem::take(&mut d.open)) {
            return;
        }
        t.timer.stop();
        self.keep_board();
        let _ = t.window.hide();
        t.window.set_front(false);
        OURS[2].store(0, SeqCst);
        self.put_page_back();
        // It was empty when it opened.
        self.show_board_there();
        self.place_bubble()
    }
    fn put_page_back(&self) {
        if let Some((w, Some(stood))) = self.teaching.beside.take().filter(|b| exists(b.0)) {
            put_back(w, &stood)
        }
    }
    /// Another conversation has another board, or none.
    pub fn turn_board(&self, id: u64) {
        self.close_board();
        let t = &self.teaching;
        let script = t.boards.load(id);
        desk::with(|d| *d = Desk::from(&script));
        t.drawn.set((0, 0));
        self.wipe_tiles();
        self.show_board_there()
    }
    pub fn show_board_there(&self) {
        self.app.set_board(desk::with(|d| !d.is_empty()))
    }

    /// Their page on the left and the board on the right, or the board alone in the middle.
    fn arrange_board(&self) {
        let t = &self.teaching;
        let page = t.beside.get().filter(|b| exists(b.0) && !t.large.get());
        let area = window::free(page.map(|b| frame(b.0)));
        let unit = t.window.window().scale_factor();
        let (wide, high) = (area.right - area.left, area.bottom - area.top);
        let at = if let Some((w, stood)) = page {
            let cut = area.right - (wide as f32 * SHARE) as i32;
            let now = put(w, Rect { right: cut, ..area });
            t.beside.set(Some((w, stood.or(now))));
            Rect { left: cut, ..area }
        } else {
            let most = ((WIDE * LARGEST + 2.0 * EDGE) * unit) as i32;
            let room = wide.min(most);
            let left = area.left + (wide - room) / 2;
            Rect { left, right: left + room, bottom: area.top + high - (BUBBLE * unit) as i32, ..area }
        };
        let (wide, tall) = window::fill(t.window.window(), at);
        t.stands.set(Some((at, SETTLES)));
        t.place.set(at);
        t.window.set_wide(wide);
        t.window.set_tall(tall);
        t.window.set_large(t.large.get());
        t.window.set_paired(t.beside.get().is_some_and(|b| exists(b.0)));
        self.wipe_tiles()
    }
    /// While a page stands beside the board, the bubble stands under the page.
    pub fn under_page(&self) -> Option<Rect> {
        let t = &self.teaching;
        let there = t.window.window().is_visible() && !t.large.get();
        t.beside.get().filter(|b| there && exists(b.0)).map(|b| frame(b.0))
    }
    fn wipe_tiles(&self) {
        self.teaching.tiles.borrow_mut().clear();
        self.teaching.rows.clear();
        self.teaching.open.borrow_mut().clear();
        self.teaching.places.clear()
    }
    /// Pixels of the interface for one unit of the board.
    fn zoom(&self) -> f32 {
        ((self.teaching.window.get_wide() - 2.0 * EDGE) / WIDE).min(LARGEST)
    }

    /// One picture of it.
    fn draw_board(&self) {
        let t = &self.teaching;
        let b = &t.window;
        if let Some(w) = window::handle(b.window()) {
            if OURS[2].swap(w, SeqCst) != w {
                super::drawing::never_wait(b.window());
                if std::env::var("STARFALL_BOARD").as_deref() == Ok("depth") {
                    window::eight_bits(w, true);
                }
            }
            let minimised = window::is_away(w);
            if t.minimised.replace(minimised) && !minimised {
                // It comes back with the size of what it was put away to.
                t.stands.set(Some((t.place.get(), SETTLES)))
            }
        }
        // A Mac takes the new size only now, and moves the upper edge with it.
        if let Some((at, more)) = t.stands.take().filter(|_| !t.minimised.get()) {
            window::fill(b.window(), at);
            let size = slint::LogicalSize::new(b.get_wide(), b.get_tall()).to_physical(b.window().scale_factor());
            if b.window().size() != size {
                b.window().set_size(size)
            }
            t.stands.set((more > 1).then_some((at, more - 1)))
        }
        if t.renewed.get().is_some_and(|last| last.elapsed() >= RENEWED) && !t.minimised.get() {
            t.renewed.set(Some(Instant::now()));
            // Only in the trial: say what it is drawn on, and with "depth" keep it at eight bits.
            if let Some(w) = window::handle(b.window()) {
                let set = std::env::var("STARFALL_BOARD").as_deref() == Ok("depth");
                eprintln!("{:.0} s {}", t.opened.get().elapsed().as_secs_f32(), window::eight_bits(w, set));
            }
        }
        if false {
            let tall = b.get_tall();
            b.set_tall(if tall.fract() == 0.0 { tall - UNSEEN } else { tall.ceil() })
        }
        let front = self.board_in_front();
        if front != b.get_front() && !t.minimised.get() {
            b.set_front(front)
        }
        let zoom = self.zoom();
        let (scale, dark) = (zoom * b.window().scale_factor(), self.app.global::<Theme>().get_dark());
        if scale != t.scale.replace(scale) || dark != t.dark.replace(dark) {
            b.global::<Theme>().set_dark(dark);
            self.wipe_tiles()
        }
        let now = Instant::now();
        let ms = now.duration_since(t.last.replace(now)).as_secs_f32() * 1000.0;
        let high = (b.get_tall() - 2.0 * EDGE - HEAD) / zoom;
        let at = -b.get_at() / zoom;
        let busy = self.busy();
        let happened = desk::with(|d| {
            d.look_at_clock();
            let area = d.sheet.items.get(d.player.at).map(|i| (i.area, i.aside));
            let seen = |a: &Area| a.y < at + high && a.bottom() > at;
            // Whoever looks something up misses nothing: the pen waits for them.
            let hidden = t.minimised.get() || t.saving.get();
            let waits = hidden || t.away.get() && area.as_ref().is_some_and(|a| !seen(&a.0));
            if t.away.get() && !waits && area.is_some() {
                t.away.set(false)
            }
            // Nobody is there to mark something on their page. That is no reason to stop.
            if !busy && d.page.take().is_some() {
                d.player.held = false
            }
            let happened = if waits { vec![] } else { d.advance(ms.min(60.0)) };
            if !t.away.get() {
                self.follow_pen(d, at, high, &happened)
            }
            self.turn_paper(d);
            self.ink(d, at, high);
            self.show_pen(d, zoom);
            happened
        });
        self.scroll_board(ms, zoom);
        self.say_whose_turn();
        for h in happened {
            match h {
                Happens::Say(words) if self.busy() => self.set_step(&words),
                Happens::Save => self.save_board(),
                _ => {}
            }
        }
        self.show_answers(zoom);
        self.refresh_lower();
        self.go_on_from_board();
        let due = t.saved.get().is_none_or(|s| s.elapsed() > Duration::from_secs(5));
        if due && desk::with(|d| d.unsaved) {
            t.saved.set(Some(now));
            self.keep_board()
        }
    }

    /// Nothing comes over the board while somebody is taught, but for our own windows, which they open themselves.
    fn board_in_front(&self) -> bool {
        let t = &self.teaching;
        let taught = self.busy() || t.opened.get().elapsed() < Duration::from_secs(2);
        taught && !self.window_open() && !t.saving.get()
    }

    /// Where the pen goes, the eye goes.
    fn follow_pen(&self, d: &Desk, at: f32, high: f32, happened: &[Happens]) {
        let mut area = d.sheet.items[..d.sheet.ready()].get(d.player.at).map(|i| (i.area, i.aside));
        for h in happened {
            match h {
                Happens::Look(i) => area = Some((d.sheet.items[*i].area, true)),
                Happens::Open(id) => area = Some((d.sheet.questions[*id].area, false)),
                _ => {}
            }
        }
        let at = self.teaching.to.get().unwrap_or(at);
        if let Some(to) = area.and_then(|(a, aside)| follows(at, high, &a, aside)) {
            self.teaching.to.set(Some(to))
        }
    }
    /// Under the bubble, until the teacher says something there.
    fn say_whose_turn(&self) {
        let (t, writes) = (&self.teaching, self.teaching.window.get_writes());
        let now = match () {
            _ if writes => Whose::Pens,
            _ if !t.open.borrow().is_empty() => Whose::Theirs,
            _ => return,
        };
        if t.turn.replace(now) != now && self.busy() {
            self.set_step(if now == Whose::Pens { "Watch the board" } else { "Your turn, on the board" })
        }
    }
    /// Nobody begins an exam with its last question.
    fn turn_paper(&self, d: &Desk) {
        let first = d.exam().filter(|e| e.began.is_some() && d.player.idle(&d.sheet)).map(|e| e.from);
        if !self.teaching.turned.replace(first.is_some()) {
            if let Some(q) = first.and_then(|id| d.sheet.questions.get(id)) {
                self.teaching.to.set(Some((q.area.y - 120.0).max(0.0)))
            }
        }
    }
    fn scroll_board(&self, ms: f32, zoom: f32) {
        let t = &self.teaching;
        let high = (t.window.get_tall() - 2.0 * EDGE - HEAD) / zoom;
        // There is always half a board of white below.
        t.window.set_whole((t.low.get() + high * 0.5) * zoom);
        let side = (t.window.get_wide() - 2.0 * EDGE - WIDE * zoom) / 2.0;
        t.window.set_sheet(side.max(0.0));
        let Some(to) = t.to.get() else { return };
        let now = -t.window.get_at() / zoom;
        let next = now + (to - now) * (1.0 - (-ms / 170.0).exp());
        if (to - next).abs() < 0.4 {
            t.to.set(None);
            return t.window.set_at(-to * zoom);
        }
        t.window.set_at(-next * zoom)
    }

    /// What was finished since the last picture goes into the tiles, and tiles that came into view are drawn.
    fn ink(&self, d: &Desk, at: f32, high: f32) {
        let t = &self.teaching;
        let (scale, colours) = (t.scale.get(), Colours { dark: t.dark.get() });
        let now = (d.player.at.min(d.sheet.items.len()), d.player.stroke);
        let from = t.drawn.replace(now);
        let mut tiles = t.tiles.borrow_mut();
        let mut changed = vec![];
        for i in from.0..=now.0 {
            let Some(item) = d.sheet.items.get(i) else { break };
            if i < now.0 || now.1 > 0 {
                t.low.set(t.low.get().max(item.area.bottom()))
            }
            let Does::Ink(strokes, _) = &item.does else { continue };
            let first = if i == from.0 { from.1 } else { 0 };
            let last = if i == now.0 { now.1 } else { strokes.len() };
            for s in strokes.iter().take(last).skip(first) {
                let a = s.area();
                let (one, other) = ((a.y.max(0.0) / TILE) as usize, (a.bottom().max(0.0) / TILE) as usize);
                for n in one..=other {
                    if let Some(tile) = tiles.get_mut(&n) {
                        tile.draw(s, 1.0, scale, colours);
                        changed.push(n)
                    }
                }
            }
        }
        // One more on each side, so that nothing is missing while it scrolls.
        let seen = (at.max(0.0) / TILE) as usize;
        let seen = seen.saturating_sub(1)..=((at + high) / TILE) as usize + 1;
        let had = tiles.len();
        tiles.retain(|n, _| seen.contains(n));
        let mut anew = tiles.len() != had;
        for n in seen {
            tiles.entry(n).or_insert_with(|| {
                anew = true;
                let (top, end) = ((n as f32 * TILE * scale).round(), ((n + 1) as f32 * TILE * scale).round());
                let mut tile = Tile::new((WIDE * scale) as usize, (end - top) as usize, (0, top as i32));
                tile.fill(&d.sheet, now, scale, colours);
                tile
            });
        }
        let unit = t.window.window().scale_factor();
        let row = |tile: &Tile| Row {
            y: tile.top as f32 / unit,
            w: tile.wide as f32 / unit,
            h: tile.high as f32 / unit,
            image: picture(tile),
        };
        if anew {
            return t.rows.set_vec(tiles.values().map(row).collect::<Vec<_>>());
        }
        for (i, (n, tile)) in tiles.iter().enumerate() {
            if changed.contains(n) {
                t.rows.set_row_data(i, row(tile))
            }
        }
    }
    /// The stroke that is being drawn, and the pen at the end of it.
    fn show_pen(&self, d: &Desk, zoom: f32) {
        let (t, p) = (&self.teaching, &d.player);
        let b = &t.window;
        let stroke = d.sheet.items.get(p.at).and_then(|i| match &i.does {
            Does::Ink(all, _) => all.get(p.stroke),
            _ => None,
        });
        let live = stroke.filter(|_| p.part > 0.0).map(|s| {
            let mut tile = Tile::around(s, t.scale.get());
            tile.draw(s, p.part, t.scale.get(), Colours { dark: t.dark.get() });
            (tile, s.ink == Ink::Marker)
        });
        let unit = b.window().scale_factor();
        match live {
            Some((tile, under)) => {
                b.set_live(picture(&tile));
                b.set_live_x(tile.left as f32 / unit);
                b.set_live_y(tile.top as f32 / unit);
                b.set_live_h(tile.high as f32 / unit);
                b.set_live_under(under);
                b.set_live_w(tile.wide as f32 / unit)
            }
            None => b.set_live_w(0.0),
        }
        if b.get_writes() != p.writes {
            b.set_writes(p.writes)
        }
        if p.writes {
            b.set_pen_x(p.pen.0 * zoom);
            b.set_pen_y(p.pen.1 * zoom);
            let ([r, g, bl], _) = Colours { dark: t.dark.get() }.of(stroke.map(|s| s.ink).unwrap_or_default());
            b.set_ink(slint::Color::from_rgb_u8(r, g, bl))
        }
    }

    /// Everything that can be answered now.
    fn show_answers(&self, zoom: f32) {
        let t = &self.teaching;
        desk::with(|d| {
            let written = |id: usize| {
                let at = d.sheet.items.iter().position(|i| i.does == Does::Open(id));
                at.is_some_and(|at| at < d.player.at)
            };
            let open: Vec<usize> = (0..d.sheet.questions.len()).filter(|id| d.is_open(*id) && written(*id)).collect();
            if *t.open.borrow() == open {
                return;
            }
            let mut all = vec![];
            for id in &open {
                let (q, said) = (&d.sheet.questions[*id], d.draft(*id));
                for (part, r) in q.places.iter().enumerate() {
                    let (kind, size, text) = match &q.kind {
                        Kind::Choose(a, _) => (0, 40.0, a[part].clone()),
                        Kind::Fill(_) => (1, q.size, said.get(part).cloned().unwrap_or_default()),
                        Kind::Write(..) => (2, 40.0 / LINE, said.first().cloned().unwrap_or_default()),
                    };
                    all.push(Place {
                        id: *id as i32,
                        part: part as i32,
                        kind,
                        x: r.x * zoom,
                        y: r.y * zoom,
                        w: r.w * zoom,
                        h: r.h * zoom,
                        size: size * zoom,
                        chosen: kind == 0 && said.contains(&text),
                        many: matches!(&q.kind, Kind::Choose(_, right) if right.len() > 1),
                        text: text.into(),
                    })
                }
            }
            *t.open.borrow_mut() = open;
            t.places.set_vec(all)
        })
    }
    fn choose_on_board(&self, id: usize, part: usize) {
        let answered = desk::with(|d| {
            let Some(Kind::Choose(all, right)) = d.sheet.questions.get(id).map(|q| q.kind.clone()) else {
                return false;
            };
            let one = all[part].clone();
            // In a lesson the first press is the answer. In an exam one may think again until the end.
            if right.len() < 2 && d.exam().is_none() {
                d.answer(id, vec![one]);
                return true;
            }
            let mut said = d.draft(id).to_vec();
            if right.len() < 2 {
                said = vec![one]
            } else if said.contains(&one) {
                said.retain(|s| *s != one)
            } else {
                said.push(one)
            }
            d.set_draft(id, said);
            false
        });
        if answered {
            return;
        }
        let said = desk::with(|d| d.draft(id).to_vec());
        for (i, mut p) in self.teaching.places.iter().enumerate().filter(|(_, p)| p.id == id as i32) {
            p.chosen = said.iter().any(|s| *s == p.text.as_str());
            self.teaching.places.set_row_data(i, p)
        }
    }

    /// The line at the lower edge: the one thing there is to do now.
    fn refresh_lower(&self) {
        let (t, b) = (&self.teaching, &self.teaching.window);
        let seconds = |until: Instant| until.saturating_duration_since(Instant::now()).as_secs();
        let (left, rest, begins, open) = desk::with(|d| {
            let begins = d.player.held && d.rest.is_none() && d.exam().is_some_and(|e| e.began.is_none());
            let begins = begins.then(|| (d.sheet.size_of_exam(), d.exam().map_or(0.0, |e| e.minutes)));
            (d.time_left(), d.rest.map(seconds), begins, d.exam().map(|e| (e.from, e.to)))
        });
        let empty = |id: usize| desk::with(|d| d.draft(id).iter().all(|s| s.trim().is_empty()));
        let time = left.or(rest).map(clock).unwrap_or_default();
        if b.get_clock() != time.as_str() {
            b.set_clock(time.as_str().into());
            b.set_hurry(left.is_some_and(|l| l < HURRY))
        }
        let name = desk::with(|d| d.sheet.title.clone());
        if b.get_name() != name.as_str() {
            b.set_name(name.as_str().into())
        }
        let noted = t.note.borrow().as_ref().filter(|n| n.1.elapsed() < NOTED).map(|n| n.0.clone());
        let hidden = t.away.get() && desk::with(|d| !d.player.idle(&d.sheet));
        let (lower, says, does) = match () {
            _ if noted.is_some() => (Lower::Nothing, noted.unwrap_or_default(), ""),
            _ if begins.is_some() => {
                let ((n, points), minutes) = begins.unwrap_or_default();
                let points = starfall_board::points(points);
                let says = format!("{}, {points} points, {} min", many(n, "question"), minutes);
                (Lower::Start, says, "Start")
            }
            _ if hidden => (Lower::Return, String::new(), "Back to where we are"),
            _ if rest.is_some() => (Lower::Rest, "Stand up, drink some water".into(), "Go on now"),
            _ if left.is_some() => {
                let (from, to) = open.unwrap_or_default();
                let left = (from..to).filter(|id| empty(*id)).count();
                if t.lower.get() == Lower::Sure && left > 0 {
                    (Lower::Sure, format!("{} still empty", many(left, "answer")), "Hand in anyway")
                } else {
                    (Lower::HandIn, format!("{} of {} answered", to - from - left, to - from), "Hand in")
                }
            }
            _ if t.open.borrow().iter().any(|id| !empty(*id)) => (Lower::Check, String::new(), "Check"),
            _ => (Lower::Nothing, String::new(), ""),
        };
        t.lower.set(lower);
        let or = if lower == Lower::Sure { "Keep going" } else { "" };
        if b.get_says() != says.as_str() || b.get_does() != does || b.get_or() != or {
            b.set_says(says.into());
            b.set_does(does.into());
            b.set_or(or.into())
        }
    }
    fn act_on_board(&self) {
        let t = &self.teaching;
        match t.lower.get() {
            Lower::Start => desk::with(|d| d.start_exam()),
            Lower::Rest => desk::with(|d| d.end_rest()),
            Lower::Return => {
                let high = (t.window.get_tall() - 2.0 * EDGE - HEAD) / self.zoom();
                let area = desk::with(|d| d.sheet.items.get(d.player.at).map(|i| i.area));
                t.away.set(false);
                t.to.set(area.map(|a| (a.y - high * 0.35).max(0.0)))
            }
            Lower::Check => {
                let open = t.open.borrow().clone();
                desk::with(|d| {
                    for id in open {
                        let said = d.draft(id).to_vec();
                        d.answer(id, said)
                    }
                })
            }
            Lower::HandIn => {
                let (from, to) = desk::with(|d| d.exam().map_or((0, 0), |e| (e.from, e.to)));
                let empty = |id: usize| desk::with(|d| d.draft(id).iter().all(|s| s.trim().is_empty()));
                if (from..to).any(empty) {
                    t.lower.set(Lower::Sure);
                    self.refresh_lower()
                } else {
                    desk::with(|d| d.hand_in())
                }
            }
            Lower::Sure => desk::with(|d| d.hand_in()),
            Lower::Nothing => {}
        }
    }

    /// They answered when nobody was teaching any more. Then somebody comes back.
    fn go_on_from_board(&self) {
        if self.busy() || self.is_listening() {
            return;
        }
        let Some(news) = desk::with(|d| d.answer_for_nobody()) else { return };
        self.begin(
            GO_ON,
            &format!("\n{news}Write the next piece, or begin with lesson if you do not know the board.\n"),
        )
    }
    /// For the AI: there is a board in this conversation.
    pub fn about_board(&self) -> String {
        desk::with(|d| match d.is_empty() {
            true => String::new(),
            false => format!("\nTHERE IS A BOARD in this conversation, {:?}. lesson goes on with it.\n", d.sheet.title),
        })
    }

    /// With the conversation it belongs to, unless they keep none.
    pub fn keep_board(&self) {
        let id = self.before.open.get();
        if id == 0 {
            return; // it has no name yet, and is kept as soon as it does
        }
        let script = desk::with(|d| std::mem::take(&mut d.unsaved).then(|| d.sheet.script.clone()));
        if let Some(script) = script.filter(|s| !s.is_empty()) {
            self.teaching.boards.save(id, script)
        }
    }
    /// As a PDF, where they like.
    fn save_board(&self) {
        let (title, page) = desk::with(|d| (d.sheet.title.clone(), pdf::pdf(&d.sheet)));
        self.teaching.saving.set(true);
        self.teaching.window.set_front(false);
        std::thread::spawn(move || {
            let place = choose_place(&super::talk::file_name(&title), "pdf");
            on_window(|h| h.teaching.saving.set(false));
            let Some(place) = place else { return };
            let kept = std::fs::write(place, page).is_ok();
            on_window(move |h| {
                let said = if kept { "The lesson is saved" } else { "It could not be saved there" };
                *h.teaching.note.borrow_mut() = Some((said.into(), Instant::now()))
            })
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_eye_follows_the_pen_but_not_every_line() {
        let line = |y: f32| Area::new(44.0, y, 300.0, 40.0);
        assert_eq!(follows(0.0, 700.0, &line(300.0), false), None);
        let to = follows(0.0, 700.0, &line(560.0), false).unwrap();
        assert!(to > 150.0 && follows(to, 700.0, &line(600.0), false).is_none());
        // Back to something from long ago, and down again.
        let up = follows(3000.0, 700.0, &line(400.0), true).unwrap();
        assert!(up < 400.0 && follows(up, 700.0, &line(3300.0), false).unwrap() > 2700.0);
        assert_eq!(clock(3725), "1:02:05");
    }
}
