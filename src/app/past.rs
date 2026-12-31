//! What was asked before, in the window: by day, searched, opened again, deleted with a way back.
use super::answer::parts_of;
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

fn row(p: &Past, now: u64, open: u64, board: bool) -> (&'static str, Row) {
    let (day, time) = when(p.at, now);
    let note = if p.agent.is_empty() { time } else { format!("@{} · {time}", p.agent) };
    let row = Row {
        id: p.id as i32,
        title: p.title.as_str().into(),
        note: note.into(),
        open: p.id == open,
        board,
        ..Row::default()
    };
    (day, row)
}
/// Under the day each belongs to. The newest come first, so every day is there once.
fn rows(all: Vec<&Past>, now: u64, open: u64, drawn: impl Fn(u64) -> bool) -> Vec<Row> {
    let (mut rows, mut last) = (vec![], "");
    for (day, row) in all.into_iter().map(|p| row(p, now, open, drawn(p.id))) {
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

    pub fn show_past(&self) {
        let h = self.history().borrow();
        self.app.set_past_count(h.all.len() as i32);
        if self.app.get_history() {
            let boards = &self.teaching.boards;
            let rows = rows(h.with(&self.before.search.borrow()), now(), self.before.open.get(), |id| boards.has(id));
            self.app.set_past(ModelRc::new(VecModel::from(rows)))
        }
    }
    fn save_past(&self) {
        let writer = self.before.writer.get_or_init(Writer::start);
        if let Some(to) = &*writer.0.lock().unwrap() {
            let _ = to.send(self.history().borrow().clone());
        }
        self.show_past()
    }
    /// The last of it is written before starfall ends.
    pub fn end_past(&self) {
        // Only if it could be read at all.
        if let Some(h) = self.before.kept.get().map(|h| h.borrow()).filter(|h| h.can_be_kept()) {
            self.teaching.boards.keep_only(&h.all.iter().map(|p| p.id).collect())
        }
        self.teaching.boards.finish();
        if let Some(Writer(to, thread)) = self.before.writer.get() {
            to.lock().unwrap().take();
            if let Some(thread) = thread.lock().unwrap().take() {
                let _ = thread.join();
            }
        }
    }

    /// Something was said, or liked. Without history the conversation is only on the screen.
    pub fn keep_past(&self) {
        let open = &self.before.open;
        if open.get() == 0 {
            let first = self.said.iter().find(|m| m.mine);
            let Some(first) = first.filter(|_| self.settings.borrow().keeps) else { return };
            let agent = self.run.borrow().name.clone();
            open.set(self.history().borrow_mut().begin(&first.text, &agent));
            // A number that is used again must not bring back somebody else's board.
            self.teaching.boards.forget(open.get())
        }
        let line = |m: Message| Said {
            mine: m.mine,
            text: m.text.into(),
            note: m.note.into(),
            who: m.who.into(),
            look: m.look as usize,
            liked: m.liked,
        };
        let said = self.said.iter().filter(|m| !m.failed && !m.text.is_empty()).map(line).collect();
        self.history().borrow_mut().keep(open.get(), said);
        self.save_past()
    }
    fn open_past(&self, id: u64) {
        if id == self.before.open.get() {
            return self.app.invoke_take_keyboard();
        }
        if self.busy() {
            return self.toast_with("It is still at work", "Stop", move |h| {
                h.stop();
                h.open_past(id)
            });
        }
        let Some(past) = self.history().borrow().get(id).cloned() else { return };
        self.begin_anew();
        self.engine.turn_to(past.told());
        let line = |s: &Said| Message {
            mine: s.mine,
            text: s.text.as_str().into(),
            parts: if s.mine { Default::default() } else { parts_of(&s.text) },
            note: s.note.as_str().into(),
            who: s.who.as_str().into(),
            look: s.look as i32,
            liked: s.liked,
            ..Message::default()
        };
        self.said.set_vec(past.said.iter().map(line).collect::<Vec<_>>());
        self.turn_board(id);
        self.before.open.set(id);
        self.call_by_name(&past.agent);
        self.show_past();
        self.app.set_page(Page::Home);
        self.app.invoke_take_keyboard()
    }
    fn delete_past(&self, id: u64) {
        let at = self.history().borrow().all.iter().position(|p| p.id == id);
        let Some(at) = at else { return };
        let gone = self.history().borrow_mut().all.remove(at);
        if self.before.open.get() == id {
            self.stop();
            self.begin_anew();
            self.engine.start_over()
        }
        self.save_past();
        self.toast_with("Deleted", "Undo", move |h| {
            let mut history = h.history().borrow_mut();
            let at = at.min(history.all.len());
            history.all.insert(at, gone);
            drop(history);
            h.save_past()
        })
    }
    fn forget_past(&self) {
        self.history().borrow_mut().all.clear();
        self.stop();
        self.begin_anew();
        self.engine.start_over();
        self.save_past()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_day_stands_there_once() {
        let day = 86_400;
        let past = |id, at| Past { id, title: id.to_string(), at, ..Past::default() };
        let now = now();
        let mut all = vec![past(4, now), past(3, now), past(2, now - 40 * day), past(1, now - 80 * day)];
        all[1].agent = "Writer".into();
        let rows = rows(all.iter().collect(), now, 3, |id| id == 4);
        let told: Vec<String> = rows.iter().map(|r| format!("{}{}", r.day, r.title)).collect();
        assert_eq!(told, ["Today", "4", "3", "Earlier", "2", "1"]);
        assert!(rows[2].note.starts_with("@Writer · ") && rows[2].open && !rows[1].open);
    }
}
