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

fn lay(nodes: &[Node], size: f32) -> Laid {
    let mut all = Laid { up: size * 0.55, down: size * 0.12, ..Laid::default() };
    let mut after_small = 0.0;
    for (i, node) in nodes.iter().enumerate() {
        let x = all.wide;
        match node {
            Node::Text(t) => {
                let one = Laid {
                    wide: width(t, size),
                    up: size * 0.55,
                    down: size * 0.12,
                    letters: vec![(t.clone(), (0.0, 0.0), size)],
                    ..Laid::default()
                };
                all.put(one, x, 0.0)
            }
            Node::Above(n) | Node::Below(n) => {
                let above = matches!(node, Node::Above(_));
                let small = lay(n, (size * 0.64).max(20.0));
                // One above and one below the same letter stand over each other.
                let pair = i > 0 && matches!((&nodes[i - 1], above), (Node::Above(_), false) | (Node::Below(_), true));
                let from = if pair { after_small } else { x };
                after_small = from;
                all.put(small, from, if above { -size * 0.36 } else { size * 0.2 })
            }
            Node::Over(a, b) => {
                let (a, b) = (lay(a, size * 0.82), lay(b, size * 0.82));
                let (wide, bar) = (a.wide.max(b.wide) + size * 0.3, -size * 0.22);
                let (ax, bx) = ((wide - a.wide) / 2.0, (wide - b.wide) / 2.0);
                let (ay, by) = (bar - a.down - size * 0.08, bar + b.up + size * 0.1);
                all.put(a, x + ax, ay);
                all.put(b, x + bx, by);
                all.lines.push(((x + size * 0.04, bar), (x + wide - size * 0.04, bar)));
                all.wide = x + wide + size * 0.08
            }
            Node::Root(n) => {
                let inner = lay(n, size);
                let (top, w) = (-inner.up - size * 0.1, inner.wide);
                let foot = x + size * 0.24;
                all.lines.push(((x + size * 0.02, -size * 0.24), (foot, inner.down)));
                all.lines.push(((foot, inner.down), (x + size * 0.42, top)));
                all.lines.push(((x + size * 0.42, top), (x + size * 0.52 + w, top)));
                all.up = all.up.max(-top + 4.0);
                all.put(inner, x + size * 0.46, 0.0);
                all.wide += size * 0.12
            }
        }
    }
    all
}

pub fn formula(s: &str, size: f32) -> Laid {
    let nodes = Reader { chars: s.chars().peekable() }.all(false);
    lay(&nodes, size)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn small_ones_and_fractions_are_read() {
        let read = |s: &str| Reader { chars: s.chars().peekable() }.all(false);
        let t = |s: &str| Node::Text(s.into());
        assert_eq!(read("x^2+1"), [t("x"), Node::Above(vec![t("2")]), t("+1")]);
        assert_eq!(read(r"\frac{a}{b}"), read("{a}/{b}"));
        assert_eq!(read(r"\pi r"), [t("π r")]);
        assert_eq!(read(r"\sqrt{x}"), [Node::Root(vec![t("x")])]);
    }
    #[test]
    fn a_fraction_is_higher_than_a_line() {
        let (line, over) = (formula("a+b", 40.0), formula("{a}/{b}", 40.0));
        assert!(over.up + over.down > 1.5 * (line.up + line.down));
        assert!(formula("x^{10}", 40.0).wide < formula("x10", 40.0).wide);
        assert!(!over.ink((0.0, 0.0), Ink::Black, 2.6, &mut Chance(7)).is_empty());
    }
}
