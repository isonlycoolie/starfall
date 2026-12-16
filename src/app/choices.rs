//! The settings screen: shows what is chosen and takes up changes at once.
use super::home::{on_window, Home};
use super::settings::Settings;
use super::Mode;
use crate::brain::{label, Choice, Plan};
use crate::sight;
use slint::{ModelRc, SharedString, VecModel};
use std::rc::Rc;

const EFFORTS: [&str; 3] = ["low", "medium", "high"];

impl Home {
    pub fn connect_settings(self: &Rc<Home>) {
        let app = &self.app;
        app.on_open_settings(|| {
            on_window(|h| {
                *h.before.borrow_mut() = h.app.get_mode();
                h.show(Mode::Settings)
            })
        });
        app.on_close_settings(|| {
            on_window(|h| {
                let before = *h.before.borrow();
                h.show(before)
            })
        });
        app.on_choose_plan(|i| {
            on_window(move |h| {
                let plan = if i == 0 { Plan::Claude } else { Plan::ChatGpt };
                h.change(|s| s.choice = Choice::of(plan))
            })
        });
        app.on_choose_model(|i| {
            on_window(move |h| {
                if let Some(model) = h.models.borrow().get(i as usize).cloned() {
                    h.change(|s| s.choice.model = model)
                }
            })
        });
        app.on_choose_effort(|i| on_window(move |h| h.change(|s| s.choice.effort = EFFORTS[i as usize % 3].into())));
        app.on_flip_pictures(|| on_window(|h| h.change(|s| s.pictures = !s.pictures)));
        app.on_flip_star(|| on_window(|h| h.change(|s| s.star = !s.star)));
    }

    fn change(&self, how: impl FnOnce(&mut Settings)) {
        how(&mut self.settings.borrow_mut());
        let now = self.settings.borrow().clone();
        now.save();
        self.star.show(now.star);
        sight::allow(now.pictures);
        self.engine.choose(now.choice);
        self.refresh_settings()
    }

    pub fn refresh_settings(&self) {
        let (s, app) = (self.settings.borrow().clone(), &self.app);
        let plan = s.choice.plan;
        let (ai, program) = if plan == Plan::Claude { ("Claude", "Claude Code") } else { ("ChatGPT", "Codex") };
        let installed = plan.installed();
        app.set_ai(ai.into());
        app.set_plan((plan == Plan::ChatGpt) as i32);
        app.set_plan_wrong(!installed);
        app.set_plan_note(match installed {
            true => format!("Uses your {program}").into(),
            false => format!("Install {program} and sign in to it first").into(),
        });
        app.set_effort(EFFORTS.iter().position(|e| *e == s.choice.effort).unwrap_or(0) as i32);
        app.set_star(s.star);
        app.set_pictures(s.pictures);
        self.show_models(plan.usual_models());
        std::thread::spawn(move || {
            let models = plan.models();
            on_window(move |h| {
                if h.settings.borrow().choice.plan == plan {
                    h.show_models(models)
                }
            })
        });
    }
    fn show_models(&self, mut models: Vec<String>) {
        let chosen = self.settings.borrow().choice.model.clone();
        if !models.contains(&chosen) {
            models.insert(0, chosen.clone())
        }
        models.truncate(4);
        let shown = |m: &String| SharedString::from(label(m));
        let app = &self.app;
        app.set_model(models.iter().position(|m| *m == chosen).unwrap_or(0) as i32);
        app.set_model_name(shown(&chosen));
        app.set_models(ModelRc::new(VecModel::from(models.iter().map(shown).collect::<Vec<_>>())));
        *self.models.borrow_mut() = models
    }
}
