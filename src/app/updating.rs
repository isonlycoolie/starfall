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
}
