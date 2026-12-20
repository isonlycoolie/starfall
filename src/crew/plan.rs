//! The steps of a long job, held by starfall so that neither the AI nor the person loses their place.
use crate::feed::cut;

#[derive(Default, Clone)]
pub(super) struct Plan {
    steps: Vec<(String, bool)>,
}

impl Plan {
    /// A new plan keeps what was already finished, step by step.
    pub fn set(&mut self, steps: Vec<String>) {
        let was_done = |s: &String| self.steps.iter().any(|(old, done)| *done && old == s);
        self.steps = steps.into_iter().map(|s| (s.clone(), was_done(&s))).collect()
    }
    /// A step finished. Counted from 1, as the AI writes them.
    pub fn tick(&mut self, n: usize) -> Result<(), String> {
        let total = self.steps.len();
        let step =
            self.steps.get_mut(n.wrapping_sub(1)).ok_or(format!("there is no step {n}, the plan has {total}"))?;
        step.1 = true;
        Ok(())
    }
    pub fn change(&mut self, n: usize, words: String) -> Result<(), String> {
        let total = self.steps.len();
        let step =
            self.steps.get_mut(n.wrapping_sub(1)).ok_or(format!("there is no step {n}, the plan has {total}"))?;
        step.0 = words;
        Ok(())
    }
    pub fn is_empty(&self) -> bool {
        self.steps.is_empty()
    }
    pub fn done(&self) -> usize {
        self.steps.iter().filter(|s| s.1).count()
    }
    pub fn total(&self) -> usize {
        self.steps.len()
    }
    /// The first step not finished, counted from 1.
    pub fn now(&self) -> Option<(usize, &str)> {
        self.steps.iter().position(|s| !s.1).map(|i| (i + 1, self.steps[i].0.as_str()))
    }
    /// Steps not finished, by number.
    pub fn open(&self) -> Vec<usize> {
        (1..=self.steps.len()).filter(|n| !self.steps[n - 1].1).collect()
    }
    /// One line for every turn.
    pub fn header(&self) -> String {
        match self.now() {
            _ if self.is_empty() => String::new(),
            Some((n, step)) => {
                format!("PLAN {}/{} done, NOW step {n}: {}\n", self.done(), self.total(), cut(step, 160))
            }
            None => format!("PLAN all {} steps done\n", self.total()),
        }
    }
    /// All of it, for an AI that takes over.
    pub fn whole(&self) -> String {
        let line = |(i, (s, done)): (usize, &(String, bool))| {
            format!("{} {}. {s}\n", if *done { "[x]" } else { "[ ]" }, i + 1)
        };
        format!("PLAN\n{}", self.steps.iter().enumerate().map(line).collect::<String>())
    }
}

#[cfg(test)]
mod tests {
    use super::Plan;

    fn plan(steps: &[&str]) -> Plan {
        let mut p = Plan::default();
        p.set(steps.iter().map(|s| s.to_string()).collect());
        p
    }

    #[test]
    fn it_says_where_the_job_stands() {
        let mut p = plan(&["Set the tempo", "Add drums", "Export"]);
        assert_eq!(p.header(), "PLAN 0/3 done, NOW step 1: Set the tempo\n");
        p.tick(1).unwrap();
        p.tick(3).unwrap();
        assert_eq!(p.header(), "PLAN 2/3 done, NOW step 2: Add drums\n");
        assert_eq!(p.open(), vec![2]);
        assert!(p.tick(4).is_err() && p.tick(0).is_err());
        p.tick(2).unwrap();
        assert_eq!(p.header(), "PLAN all 3 steps done\n");
    }
    #[test]
    fn a_new_plan_keeps_what_was_finished() {
        let mut p = plan(&["Set the tempo", "Add drums"]);
        p.tick(1).unwrap();
        p.set(vec!["Set the tempo".into(), "Add bass".into(), "Add drums".into()]);
        assert_eq!((p.done(), p.now().unwrap().0), (1, 2));
        assert!(p.whole().contains("[x] 1. Set the tempo\n[ ] 2. Add bass"));
    }
    #[test]
    fn no_plan_says_nothing() {
        assert_eq!(Plan::default().header(), "");
    }
}
