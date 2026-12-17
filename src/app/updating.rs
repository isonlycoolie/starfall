//! A new version is found and fetched without a word. The person only says when, and starfall is back in a moment.
use super::home::{on_window, Home};
use super::{News, Page};
use crate::machine::{replace, run::show_page};
use crate::update::{look, Update, NOW, PAGE};
use slint::{ModelRc, SharedString, VecModel};
use std::cell::{Cell, RefCell};
use std::time::{Duration, Instant};

const OFTEN: Duration = Duration::from_secs(6 * 3600);
/// Who said "Later" is left alone this long.
const LATER: Duration = Duration::from_secs(24 * 3600);

#[derive(Default)]
pub struct Updating {
    found: RefCell<Option<Update>>,
    later: Cell<Option<Instant>>,
    /// The new version is in place: begin again once this one has ended.
    pub again: Cell<bool>,
}

impl Home {
    pub fn connect_updates(&self) {
        let app = &self.app;
        app.set_version(NOW.into());
        app.on_look_for_update(|| {
            on_window(|h| {
                h.app.set_version_says("Looking".into());
                h.updating.later.set(None);
                std::thread::spawn(find);
            })
        });
        app.on_update_later(|| {
            on_window(|h| {
                h.updating.later.set(Some(Instant::now()));
                h.app.set_update_offered(false);
                h.app.set_update_wrong("".into());
                if h.app.get_page() == Page::Home {
                    h.app.invoke_take_keyboard()
                }
            })
        });
        app.on_update_now(|| on_window(|h| h.update()));
        std::thread::spawn(|| {
            replace::tidy();
            loop {
                find();
                std::thread::sleep(OFTEN)
            }
        });
    }

    fn offer(&self, update: Update) {
        self.app.set_version_says(format!("{} is out", update.version).into());
        if self.updating.later.get().is_some_and(|l| l.elapsed() < LATER) || self.app.get_update_busy() {
            return;
        }
        let lines: Vec<SharedString> = update.news.iter().map(SharedString::from).collect();
        let ready = update.is_ours_to_do();
        self.app.set_news(News {
            version: update.version.clone().into(),
            lines: ModelRc::new(VecModel::from(lines)),
            note: if ready { replace::NOTE } else { "" }.into(),
            ready,
        });
        *self.updating.found.borrow_mut() = Some(update);
        self.app.set_update_offered(true)
    }

    fn update(&self) {
        let Some(update) = self.updating.found.borrow().clone() else { return };
        if !update.is_ours_to_do() || !self.app.get_update_wrong().is_empty() {
            show_page(PAGE);
            return self.app.invoke_update_later();
        }
        self.app.set_update_busy(true);
        std::thread::spawn(move || {
            let done = update.install();
            on_window(move |h| {
                h.app.set_update_busy(false);
                match done {
                    Ok(()) => {
                        h.updating.again.set(true);
                        let _ = slint::quit_event_loop();
                    }
                    Err(e) => {
                        eprintln!("the update did not work: {e}");
                        h.app.set_update_wrong("That did not work. You can download it instead.".into())
                    }
                }
            })
        });
    }
}

fn find() {
    let found = look().and_then(|u| u.map(|u| u.prepare().map(|_| u)).transpose());
    on_window(|h| match found {
        Ok(Some(update)) => h.offer(update),
        Ok(None) => h.app.set_version_says("The newest there is".into()),
        Err(_) => h.app.set_version_says("Could not look for a new one".into()),
    })
}
