//! What lies over a page: a small word that something was done, with the way back, and a question that has to be
//! answered first.
use super::home::{on_window, Home};
use super::{Note, Page, Question};
use slint::{ModelRc, SharedString, Timer, TimerMode, VecModel};
use std::cell::RefCell;
use std::rc::Rc;
use std::time::Duration;

const SEEN: Duration = Duration::from_secs(6);

pub type Act = Box<dyn FnOnce(&Rc<Home>)>;

#[derive(Default)]
pub struct Over {
    toast: RefCell<Option<Act>>,
    gone: Timer,
    answers: RefCell<Vec<Act>>,
}

impl Home {
    pub fn connect_over(&self) {
        self.app.on_press_toast(|| {
            on_window(|h| {
                let act = h.over.toast.take();
                h.hide_toast();
                if let Some(act) = act {
                    act(h)
                }
            })
        });
        self.app.on_answer_question(|i| {
            on_window(move |h| {
                let mut acts = h.over.answers.take();
                h.close_question();
                if (i as usize) < acts.len() {
                    acts.swap_remove(i as usize)(h)
                }
            })
        });
        self.app.on_close_question(|| on_window(|h| h.close_question()))
    }

    pub fn toast(&self, text: &str) {
        self.toast_with(text, "", |_| {})
    }
    pub fn toast_with(&self, text: &str, button: &str, act: impl FnOnce(&Rc<Home>) + 'static) {
        self.app.set_toast(Note { text: text.into(), button: button.into() });
        *self.over.toast.borrow_mut() = Some(Box::new(act));
        self.over.gone.start(TimerMode::SingleShot, SEEN, || on_window(|h| h.hide_toast()))
    }
    fn hide_toast(&self) {
        self.over.gone.stop();
        self.over.toast.take();
        self.app.set_toast(Note::default())
    }

    /// The last answer is the one that does it. Closing the question does nothing at all.
    pub fn question(&self, title: &str, text: &str, answers: [(&str, Act); 2]) {
        let names: Vec<SharedString> = answers.iter().map(|(name, _)| (*name).into()).collect();
        *self.over.answers.borrow_mut() = answers.into_iter().map(|(_, act)| act).collect();
        let answers = ModelRc::new(VecModel::from(names));
        self.app.set_question(Question { title: title.into(), text: text.into(), answers })
    }
    fn close_question(&self) {
        self.over.answers.take();
        self.app.set_question(Question::default());
        if self.app.get_page() == Page::Home {
            self.app.invoke_take_keyboard()
        }
    }
}
