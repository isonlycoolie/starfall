//! The last look before a press that cannot be taken back, and what an agent may spend.
use super::{consent::*, kept::site_of, team::Question, worker::Worker};
use crate::feed::{cut, Control, Kind};
use crate::machine::desktop::{program_of, title};
use crate::schedule;
use crate::spending::{self, price, Money, Paid, Verdict, Where, Why};

const OFF: &str = "agents cannot pay: the person has not turned spending on. Do not look for a way around it. Tell them in done how far you came, and that they can turn it on in Settings, under Spending";

/// Does this combination press what has the keyboard?
pub(super) fn presses(combo: &str) -> bool {
    let one = |k: &str| matches!(k, "enter" | "return" | "space");
    combo.to_lowercase().split_whitespace().any(one)
}

fn costs(price: &Option<Money>) -> String {
    price.as_ref().map(|p| format!("It costs {p}. ")).unwrap_or_default()
}
fn why(w: &Why) -> String {
    match w {
        Why::Elsewhere => "It is not one of the places where agents pay by themselves.".into(),
        Why::NoPrice => "I can't see what it costs.".into(),
        Why::Over(left) if left.cents == 0 => "Today's limit is used up.".into(),
        Why::Over(left) => format!("Only {left} of today's limit is left."),
    }
}

/// Before something is watched that ends in such a press: the moment itself leaves no time to ask.
pub(super) fn ask_first(w: &Worker, name: &str, risk: Risk, rules: &str) -> Question {
    w.team.consent.lock().unwrap().ask_about(risk);
    let place = cut(&title(w.window), 60);
    Question::new(
        format!("Shall I press {:?} by myself as soon as it is due?\n{rules}\nIn {place}", cut(name, 40)),
        risk.answers(),
    )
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
        self.look_first(name)?;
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
    /// None if it may, and then it is written down already: a payment that is not counted must not be made. Or else
    /// what the person has to know to decide.
    fn may_pay(&mut self, button: &str, yes: bool, agent: String) -> Result<Option<String>, String> {
        let all = self.here();
        let site = all.iter().filter(|c| c.kind == Kind::Doc).map(|c| site_of(&c.value)).find(|s| !s.is_empty());
        let site = site.unwrap_or_default();
        let shown: Vec<String> = all.iter().flat_map(|c| [c.name.clone(), c.value.clone()]).collect();
        let price = price(button, self.price.take().as_deref(), &shown);
        let (program, title) = (program_of(self.window), title(self.window));
        let at = Where { program: &program, title: &title, site: &site };
        let (now, rules) = (schedule::now(), spending::now());
        let price = match rules.judge(&at, button, price.clone(), now.day()) {
            Verdict::Off => return Err(OFF.into()),
            // It may have been paid just before everything went off.
            Verdict::Goes(price) if !yes && self.team.consent.lock().unwrap().careful => {
                return Ok(Some(costs(&price) + "I was cut off in the middle of this, so it may be paid already."))
            }
            Verdict::Goes(price) => price,
            Verdict::Asks(_) if yes => price,
            Verdict::Asks(reason) => {
                return Ok(Some(costs(&price) + &*why(&reason)));
            }
        };
        let elsewhere = if site.is_empty() { program.trim_end_matches(".exe") } else { &site };
        let place = rules.app_at(&at).map_or(elsewhere, |a| &a.name).to_string();
        let paid = Paid { day: now.day(), minute: now.minute(), agent, place, price };
        let written = spending::change(|s| s.add(paid));
        written.map_err(|e| format!("this payment could not be written down, so it was not made: {e}"))?;
        Ok(None)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn enter_presses_what_has_the_keyboard() {
        assert!(presses("enter") && presses("tab tab Enter") && presses("space"));
        assert!(!presses("ctrl+enter") && !presses("tab") && !presses("ctrl+shift+n"));
    }
}
