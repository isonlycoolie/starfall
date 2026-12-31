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
    fn named(&mut self) -> Vec<Node> {
        let mut name = String::new();
        while let Some(c) = self.chars.next_if(|c| c.is_ascii_alphabetic()) {
            name.push(c)
        }
        match name.as_str() {
            "frac" | "dfrac" | "tfrac" => vec![Node::Over(self.group(), self.group())],
            "sqrt" => vec![Node::Root(self.group())],
            "text" | "mathrm" | "mathbf" | "left" | "right" if self.chars.peek() == Some(&'{') => self.group(),
            "left" | "right" => vec![],
            // A space of some kind.
            "" => self.chars.next().map(|_| Node::Text(" ".into())).into_iter().collect(),
            _ => {
                let sign = SIGNS.iter().find(|s| s.0 == name).map_or(name.as_str(), |s| s.1);
                vec![Node::Text(sign.into())]
            }
        }
    }
    fn all(&mut self, inside: bool) -> Vec<Node> {
        let mut out: Vec<Node> = vec![];
        while let Some(c) = self.chars.next() {
            match c {
                '}' if inside => break,
                '^' => out.push(Node::Above(self.group())),
                '_' => out.push(Node::Below(self.group())),
                '√' if self.chars.peek() == Some(&'{') => out.push(Node::Root(self.group())),
                '\\' => out.extend(self.named()),
                '{' => {
                    let one = self.all(true);
                    // {a}/{b} is a fraction.
                    if self.chars.next_if_eq(&'/').is_some() {
                        out.push(Node::Over(one, self.group()))
                    } else {
                        out.extend(one)
                    }
                }
                '$' => {}
                c => match out.last_mut() {
                    Some(Node::Text(t)) => t.push(c),
                    _ => out.push(Node::Text(c.into())),
                },
            }
        }
        out
    }
}

/// A formula with its size: how wide, and how far above and below the line.
#[derive(Default)]
pub struct Laid {
    pub wide: f32,
    pub up: f32,
    pub down: f32,
    letters: Vec<(String, P, f32)>,
    lines: Vec<(P, P)>,
}

impl Laid {
    fn put(&mut self, o: Laid, x: f32, y: f32) {
        self.up = self.up.max(o.up - y);
        self.down = self.down.max(o.down + y);
        self.wide = self.wide.max(x + o.wide);
        self.letters.extend(o.letters.into_iter().map(|(s, p, z)| (s, (p.0 + x, p.1 + y), z)));
        self.lines.extend(o.lines.into_iter().map(|(a, b)| ((a.0 + x, a.1 + y), (b.0 + x, b.1 + y))))
    }
    pub fn ink(&self, at: P, ink: Ink, wide: f32, c: &mut Chance) -> Vec<Stroke> {
        let mut all: Vec<Stroke> = vec![];
        for (s, p, z) in &self.letters {
            all.extend(write(s, (at.0 + p.0, at.1 + p.1), *z, ink, wide * (z / 44.0).clamp(0.75, 1.0), c))
        }
        for (a, b) in &self.lines {
            all.push(Stroke::free(straight((at.0 + a.0, at.1 + a.1), (at.0 + b.0, at.1 + b.1), 0.0, c), ink, wide))
        }
        all
    }
}

