//! On some systems the person has to allow things first. They see what for, and what is still missing.
use super::home::{on_window, Home};
use super::{Page, Wanted};
use crate::machine::permissions::ALL;
use slint::{Model, ModelRc, VecModel};

/// Nothing works yet.
pub fn are_missing() -> bool {
    ALL.iter().any(|p| p.needed && !(p.given)())
}

impl Home {
    pub fn connect_permissions(&self) {
        self.app.on_allow(|i| {
            if let Some(p) = ALL.get(i as usize) {
                (p.ask)();
                if p.needed {
                    on_window(|h| h.app.set_asked(true))
                }
            }
        });
        // The system does not always tell a program that runs already.
        self.app.on_reopen(|| on_window(|h| h.restart()));
        self.refresh_permissions()
    }
    /// The person allows things in the system's own settings, and comes back.
    pub fn refresh_permissions(&self) {
        if ALL.is_empty() || self.app.get_page() != Page::Hello {
            return;
        }
        let row = |p: &crate::machine::Permission| Wanted {
            name: p.name.into(),
            why: p.why.into(),
            needed: p.needed,
            given: (p.given)(),
        };
        let now: Vec<Wanted> = ALL.iter().map(row).collect();
        if self.app.get_wanted().iter().ne(now.iter().cloned()) {
            self.app.set_wanted(ModelRc::new(VecModel::from(now)));
            self.app.set_allowed(!are_missing())
        }
    }
    /// What was started before it was allowed could not work.
    pub fn begin_allowed(&self) {
        if !ALL.is_empty() {
            self.engine.start_over()
        }
    }
}
