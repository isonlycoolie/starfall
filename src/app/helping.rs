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

pub(super) fn labels(t: &Trouble, fixes: &[Fix]) -> ModelRc<SharedString> {
    ModelRc::new(VecModel::from(fixes.iter().map(|f| t.label(*f).into()).collect::<Vec<_>>()))
}

impl Home {
    pub fn connect_helping(&self) {
        self.app.on_help(|i| {
            on_window(move |h| {
                if h.asks.borrow().is_some() {
                    return h.answer_question(i as usize);
                }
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
            (Fix::Microphone, _) => self.ask_for_microphone(),
            (Fix::Sound, _) => permissions::show_sound(),
            (Fix::Listen, _) => self.listen(),
            (Fix::Download, _) => show_page(PAGE),
            (Fix::Restart, _) => self.restart(),
            (Fix::Details, _) => self.app.invoke_copy(details(t).into()),
            // Without a question of its own to ask again.
            (Fix::Again, _) => self.look_for_ai(true),
            _ => self.show_settings(usize::MAX),
        }
    }

    /// A question that did not work out, as part of the conversation.
    pub fn show_trouble(&self, t: Trouble, words: String) {
        let fixes = t.fixes().to_vec();
        let text = t.sentence().into();
        self.said.push(Message { failed: true, text, fixes: labels(&t, &fixes), ..Default::default() });
        *self.helping.last.borrow_mut() = Some((t, fixes, words))
    }
    /// The AI works now: what they asked before can be asked again.
    pub fn offer_again(&self) {
        use Kind::*;
        let mut last = self.helping.last.borrow_mut();
        let Some((t, fixes, _)) = last.as_mut() else { return };
        if !matches!(t.kind, Unset | Missing | Broken | SignedOut | LocalOff | BadKey) || *fixes == [Fix::Again] {
            return;
        }
        *fixes = vec![Fix::Again];
        let at = self.said.row_count().wrapping_sub(1);
        if let Some(m) = self.said.row_data(at).filter(|m| m.failed) {
            self.said.set_row_data(at, Message { fixes: labels(t, fixes), ..m })
        }
    }
    fn ask_again(&self, words: String) {
        // Its answer takes the place of the failure.
        let at = self.said.row_count().wrapping_sub(1);
        if self.said.row_data(at).is_some_and(|m| m.failed) {
            self.said.remove(at);
        }
        self.begin(&words, "")
    }
    pub fn forget_trouble(&self) {
        *self.helping.last.borrow_mut() = None
    }

    /// Something to know that belongs to no question. It stays until it is closed.
    pub fn notice(&self, t: Trouble) {
        self.app.set_notice(t.sentence().lines().next().unwrap_or("").into());
        self.app.set_notice_fixes(labels(&t, t.fixes()));
        *self.helping.notice.borrow_mut() = Some(t);
        if self.app.get_page() != Page::Hello {
            self.open()
        }
    }
    pub fn close_notice(&self) {
        self.app.set_notice("".into());
        *self.helping.notice.borrow_mut() = None
    }
}
