//! The last look before a press that cannot be taken back, and what an agent may spend.
use super::{consent::*, kept::site_of, team::Question, worker::Worker};
use crate::feed::{cut, Control, Kind};
use crate::machine::desktop::{program_of, title};
use crate::schedule::{self, When};
use crate::spending::{self, price, Paid, Verdict, Where, Why};

const OFF: &str = "agents cannot pay: the person has not turned spending on. Do not look for a way around it. Tell them in done how far you came, and that they can turn it on in Settings, under Spending";

/// Does this combination press what has the keyboard?
pub(super) fn presses(combo: &str) -> bool {
    let one = |k: &str| matches!(k, "enter" | "return" | "space");
    combo.to_lowercase().split_whitespace().any(one)
}

fn why(w: &Why) -> String {
    match w {
        Why::Elsewhere => "It is not one of the places where agents pay by themselves.".into(),
        Why::NoPrice => "I can't see what it costs.".into(),
        Why::Over(left) if left.cents == 0 => "Today's limit is used up.".into(),
        Why::Over(left) => format!("Only {left} of today's limit is left."),
    }
}

impl Worker {
    fn here(&self) -> Vec<Control> {
        let r = self.eye.latest().filter(|r| r.window == self.window);
        r.map(|r| r.controls.clone()).unwrap_or_default()
    }
    /// What Enter would press right now.
    pub(super) fn may_press_focused(&mut self) -> Result<Option<Risk>, String> {
        let button = |c: &&Control| c.focused && matches!(c.kind, Kind::Button | Kind::Link | Kind::Menu);
        let name = self.here().iter().rfind(button).map(|c| c.name.clone());
        name.map_or(Ok(None), |n| self.may(&n))
    }
    /// Without the person's yes, or a rule of theirs that covers it, a button with this name is not pressed.
    pub(super) fn may(&mut self, name: &str) -> Result<Option<Risk>, String> {
        let Some(risk) = risk_of(name) else { return Ok(None) };
        // Deleting in new work that this job opened is editing it.
        let opened_here = !self.team.theirs.lock().unwrap().contains(&self.window);
        if risk == Risk::Delete && opened_here && is_new_work(&title(self.window)) {
            return Ok(None);
        }
        let (yes, agent) = {
            let consent = self.team.consent.lock().unwrap();
            (consent.allows(risk), consent.agent.clone())
        };
        let place = cut(&title(self.window), 60);
        // The button by its own name, and then where it is.
        let mut question = format!("Shall I press {:?}?\nIn {place}", cut(name, 40));
        let mut may = yes;
        if let (Risk::Pay, Some(agent)) = (risk, agent) {
            match self.may_pay(name, yes, agent)? {
                None => may = true,
                Some(reason) => {
                    may = false;
                    question += &format!("\n{reason}")
                }
            }
        }
        if may {
            return Ok(Some(risk));
        }
        self.team.consent.lock().unwrap().ask_about(risk);
        self.needs_yes = Some(Question::new(question, risk.answers()));
        Err("it needs their yes".into())
    }
}
