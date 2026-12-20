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

