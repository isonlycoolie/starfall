//! Formulas as they are written by hand: small numbers above, fractions with a line between, roots with a roof.
use crate::pen::{width, write, Chance, Ink, Stroke, P};
use crate::shape::straight;

#[derive(Debug, PartialEq)]
enum Node {
    Text(String),
    Above(Vec<Node>),
    Below(Vec<Node>),
    Over(Vec<Node>, Vec<Node>),
    Root(Vec<Node>),
}

/// Others write formulas with these names.
const SIGNS: [(&str, &str); 52] = [
    ("alpha", "α"),
    ("beta", "β"),
    ("gamma", "γ"),
    ("delta", "δ"),
    ("epsilon", "ε"),
    ("varepsilon", "ε"),
    ("theta", "θ"),
    ("lambda", "λ"),
    ("mu", "μ"),
    ("pi", "π"),
    ("rho", "ρ"),
    ("sigma", "σ"),
    ("tau", "τ"),
    ("phi", "φ"),
    ("omega", "ω"),
    ("Delta", "Δ"),
    ("Sigma", "Σ"),
    ("Omega", "Ω"),
    ("Pi", "Π"),
    ("times", "×"),
    ("cdot", "·"),
    ("div", "÷"),
    ("pm", "±"),
    ("leq", "≤"),
    ("le", "≤"),
    ("geq", "≥"),
    ("ge", "≥"),
    ("neq", "≠"),
    ("ne", "≠"),
    ("approx", "≈"),
    ("infty", "∞"),
    ("sum", "Σ"),
    ("prod", "Π"),
    ("int", "∫"),
    ("partial", "∂"),
    ("nabla", "∇"),
    ("in", "∈"),
    ("to", "→"),
    ("rightarrow", "→"),
    ("Rightarrow", "→"),
    ("leftarrow", "←"),
    ("sin", "sin"),
    ("cos", "cos"),
    ("tan", "tan"),
    ("log", "log"),
    ("ln", "ln"),
    ("max", "max"),
    ("min", "min"),
    ("lim", "lim"),
    ("exp", "exp"),
    ("quad", " "),
    ("ldots", "…"),
];

struct Reader<'a> {
    chars: std::iter::Peekable<std::str::Chars<'a>>,
}

impl Reader<'_> {
    /// What stands in braces, or else the next sign alone.
    fn group(&mut self) -> Vec<Node> {
        if self.chars.next_if_eq(&'{').is_some() {
            return self.all(true);
        }
        match self.chars.next() {
            Some('\\') => self.named(),
            Some(c) => vec![Node::Text(c.into())],
            None => vec![],
        }
    }
