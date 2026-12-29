//! The request goes out: the button is pressed, one hears a soft click, the window clears away, and the button itself
//! leaves along one curve and is the bubble.
use super::bubble::MIDDLE;
use super::click::CLICK;
use super::home::{on_window, Home};
use super::star::{Flight, CLEARED, PRESS};
use super::Theme;
use crate::machine::{own_window as window, sound};
use slint::{Color, ComponentHandle, Model, ModelRc, Timer, VecModel};
use std::time::{Duration, Instant};

fn colour(c: Color) -> [f32; 3] {
    [c.red(), c.green(), c.blue()].map(f32::from)
}

impl Home {
    /// It leaves, and what the window shows stays as it is until it is gone.
    pub fn send_off(&self) {
        let (app, bubble) = (&self.app, &self.bubble);
        self.flying.set(true);
        app.set_messages(ModelRc::new(VecModel::from(self.said.iter().collect::<Vec<_>>())));
        self.place_bubble();
        bubble.invoke_fly();
        let (from, unit) = window::spot(app.window(), app.get_go_x(), app.get_go_y());
        let (to, _) = window::spot(bubble.window(), MIDDLE.0, MIDDLE.1);
        let theme = app.global::<Theme>();
        let (ink, on_ink) = (colour(theme.get_strong()), colour(theme.get_on_strong()));
        self.star.send_off(Flight { from, to, unit, ink, on_ink, born: Instant::now() });
        if self.settings.borrow().sound {
            sound::play(&CLICK)
        }
        let after = |ms: f32, act: fn(&Home)| {
            let act = move || {
                on_window(move |h| {
                    if h.flying.get() {
                        act(h)
                    }
                })
            };
            Timer::single_shot(Duration::from_millis(ms as u64), act)
        };
        after(PRESS, |h| h.app.set_flies(true));
        after(CLEARED, |h| {
            let _ = h.app.hide();
            h.app.set_words("".into());
            h.stay()
        })
    }
    /// The button is painted over the one in the window, which may go now.
    pub fn it_flies() {
        on_window(|h| {
            if h.flying.get() {
                h.app.set_pressed(true)
            }
        })
    }
    /// The window shows again what there is.
    pub fn stay(&self) {
        if self.flying.replace(false) {
            self.app.set_messages(ModelRc::from(self.said.clone()));
            self.app.set_flies(false);
            self.app.set_pressed(false);
            self.show_state()
        }
    }
}
