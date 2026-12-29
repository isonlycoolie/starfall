//! What was asked before, in the window: by day, searched, opened again, deleted with a way back.
use super::home::{on_window, Home};
use super::over::Act;
use super::{Message, Page, Past as Row};
use crate::brain::{Kind, Trouble};
use crate::history::{now, when, History, Past, Said};
use slint::{Model, ModelRc, VecModel};
use std::cell::{Cell, OnceCell, RefCell};
use std::sync::{mpsc, Mutex};
use std::thread::JoinHandle;

#[derive(Default)]
pub struct Before {
    /// Read from the disk only when it is needed.
    kept: OnceCell<RefCell<History>>,
    /// The one that is open, or 0.
    pub open: Cell<u64>,
    search: RefCell<String>,
    writer: OnceCell<Writer>,
}

/// Writes it on a thread of its own, since it can be long. Only the newest counts.
struct Writer(Mutex<Option<mpsc::Sender<History>>>, Mutex<Option<JoinHandle<()>>>);

impl Writer {
    fn start() -> Writer {
        let (send, coming) = mpsc::channel::<History>();
        let thread = std::thread::spawn(move || {
            while let Ok(first) = coming.recv() {
                let newest = coming.try_iter().last().unwrap_or(first);
                if let Err(e) = newest.save() {
                    on_window(move |h| h.notice(Trouble::new(Kind::Unsaved, e.to_string())))
                }
            }
        });
        Writer(Mutex::new(Some(send)), Mutex::new(Some(thread)))
    }
}

fn row(p: &Past, now: u64, open: u64) -> (&'static str, Row) {
    let (day, time) = when(p.at, now);
    let note = if p.agent.is_empty() { time } else { format!("@{} · {time}", p.agent) };
    let row = Row { id: p.id as i32, title: p.title.as_str().into(), note: note.into(), open: p.id == open, ..Row::default() };
    (day, row)
}
/// Under the day each belongs to. The newest come first, so every day is there once.
fn rows(all: Vec<&Past>, now: u64, open: u64) -> Vec<Row> {
    let (mut rows, mut last) = (vec![], "");
    for (day, row) in all.into_iter().map(|p| row(p, now, open)) {
        if day != last {
            rows.push(Row { day: day.into(), ..Row::default() });
            last = day
        }
        rows.push(row)
    }
    rows
}

impl Home {
    fn history(&self) -> &RefCell<History> {
        self.before.kept.get_or_init(|| RefCell::new(History::load()))
    }
    pub fn connect_past(&self) {
        let app = &self.app;
        app.on_flip_history(|| {
            on_window(|h| {
                h.app.set_history(!h.app.get_history());
                h.show_past();
                if !h.app.get_history() {
                    h.app.invoke_take_keyboard()
                }
            })
        });
        app.on_search_past(|words| {
            on_window(move |h| {
                *h.before.search.borrow_mut() = words.into();
                h.show_past()
            })
        });
        app.on_open_past(|id| on_window(move |h| h.open_past(id as u64)));
        app.on_delete_past(|id| on_window(move |h| h.delete_past(id as u64)));
        app.on_flip_keeps(|| on_window(|h| h.change(|s| s.keeps = !s.keeps)));
        app.on_forget_past(|| {
            on_window(|h| {
                let answers: [(&str, Act); 2] =
                    [("Keep them", Box::new(|_| {})), ("Delete all", Box::new(|h| h.forget_past()))];
                h.question("Delete all conversations?", "Your agents keep what they learned.", answers)
            })
        })
    }

