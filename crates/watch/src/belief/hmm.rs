//! A state that cannot be seen directly (an eye open or closed, who is speaking, the phase of a game), believed
//! from noisy evidence. One noisy frame no longer flips it, and the most likely story gives clean times.

pub struct Hmm {
    pub start: Vec<f64>,
    /// `moves[i][j]`: the chance of going from state `i` to state `j` in one step.
    pub moves: Vec<Vec<f64>>,
}

impl Hmm {
    /// `n` states that each stay as they are with chance `stay`; the rest goes evenly to the others.
    pub fn sticky(n: usize, stay: f64) -> Hmm {
        let other = (1.0 - stay) / (n - 1).max(1) as f64;
        let moves = (0..n).map(|i| (0..n).map(|j| if i == j { stay } else { other }).collect()).collect();
        Hmm { start: vec![1.0 / n as f64; n], moves }
    }
    /// One step of believing: the belief moved on by the model, then weighed by how likely `seen` is in each state.
    pub fn step(&self, belief: &[f64], seen: &[f64]) -> Vec<f64> {
        let n = self.start.len();
        let mut next: Vec<f64> =
            (0..n).map(|j| (0..n).map(|i| belief[i] * self.moves[i][j]).sum::<f64>() * seen[j]).collect();
        let total: f64 = next.iter().sum();
        if total > 0.0 {
            next.iter_mut().for_each(|p| *p /= total)
        } else {
            next = vec![1.0 / n as f64; n]
        }
        next
    }
    /// The most likely sequence of states for a sequence of evidence (Viterbi), in logarithms so nothing underflows.
    pub fn path(&self, seen: &[Vec<f64>]) -> Vec<usize> {
        let (n, ln) = (self.start.len(), |p: f64| p.max(1e-300).ln());
        if seen.is_empty() {
            return vec![];
        }
        let mut score: Vec<f64> = (0..n).map(|j| ln(self.start[j]) + ln(seen[0][j])).collect();
        let mut back: Vec<Vec<usize>> = vec![];
        for s in &seen[1..] {
            let (mut next, mut from) = (vec![0.0; n], vec![0; n]);
            for j in 0..n {
                let (i, best) = (0..n)
                    .map(|i| (i, score[i] + ln(self.moves[i][j])))
                    .max_by(|a, b| a.1.total_cmp(&b.1))
                    .unwrap();
                (next[j], from[j]) = (best + ln(s[j]), i);
            }
            score = next;
            back.push(from);
        }
        let mut state = (0..n).max_by(|&a, &b| score[a].total_cmp(&score[b])).unwrap();
        let mut path = vec![state];
        for from in back.iter().rev() {
            state = from[state];
            path.push(state);
        }
        path.reverse();
        path
    }
}
