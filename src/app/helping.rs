//! When something does not work: what the person reads, and the buttons that help.
use super::home::{on_window, Home};
use super::{Message, Page};
use crate::brain::trouble::details;
use crate::brain::{program, Fix, Kind, Trouble};
use crate::machine::{permissions, run::show_page};
use crate::update::PAGE;
use slint::{Model, ModelRc, SharedString, VecModel};
use std::cell::RefCell;

#[derive(Default)]
pub struct Helping {
    /// What the last question ended with, its buttons, and the question.
    last: RefCell<Option<(Trouble, Vec<Fix>, String)>>,
    /// Something that belongs to no question.
    notice: RefCell<Option<Trouble>>,
}

fn labels(t: &Trouble, fixes: &[Fix]) -> ModelRc<SharedString> {
    ModelRc::new(VecModel::from(fixes.iter().map(|f| t.label(*f).into()).collect::<Vec<_>>()))
}

impl Home {
    pub fn connect_helping(&self) {
        self.app.on_help(|i| {
            on_window(move |h| {
                let last = h.helping.last.borrow().clone();
                let Some((t, fixes, words)) = last else { return };
                match fixes.get(i as usize) {
                    Some(Fix::Again) => h.ask_again(words),
                    Some(fix) => h.help(*fix, &t),
                    None => {}
                }
            })
        });
        self.app.on_notice_help(|i| {
            on_window(move |h| {
                let Some(t) = h.helping.notice.borrow().clone() else { return };
                h.close_notice();
                if let Some(fix) = t.fixes().get(i as usize) {
                    h.help(*fix, &t)
                }
            })
        });
        self.app.on_notice_close(|| on_window(|h| h.close_notice()));
    }

    pub fn help(&self, fix: Fix, t: &Trouble) {
        match (fix, t.plan) {
            (Fix::SignIn, Some(plan)) => self.sign_in(plan),
            (Fix::Get, Some(plan)) => show_page(program::page(plan)),
            (Fix::Choose, _) => self.choose_program(),
            (Fix::Microphone, _) => permissions::show_microphone(),
            (Fix::Download, _) => show_page(PAGE),
            (Fix::Restart, _) => self.restart(),
            (Fix::Details, _) => self.app.invoke_copy(details(t).into()),
            // Without a question of its own to ask again.
            (Fix::Again, _) => self.look_for_ai(true),
            _ => self.show_settings(usize::MAX),
        }
    }

