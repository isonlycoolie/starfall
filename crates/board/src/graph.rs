//! Reckons what a curve is to show, such as 2*sin(x) or x^2 - 3.
use std::iter::Peekable;
use std::str::Chars;

struct Reckoner<'a> {
    chars: Peekable<Chars<'a>>,
    x: f64,
}

impl Reckoner<'_> {
    fn next_is(&mut self, c: char) -> bool {
        while self.chars.next_if(|c| c.is_whitespace()).is_some() {}
        self.chars.next_if_eq(&c).is_some()
    }
    fn peek(&mut self) -> Option<char> {
        while self.chars.next_if(|c| c.is_whitespace()).is_some() {}
        self.chars.peek().copied()
    }
    fn sum(&mut self) -> Option<f64> {
        let mut v = self.product()?;
        loop {
            if self.next_is('+') {
                v += self.product()?
            } else if self.next_is('-') || self.next_is('−') {
                v -= self.product()?
            } else {
                return Some(v);
            }
        }
    }
    fn product(&mut self) -> Option<f64> {
        let mut v = self.power()?;
        loop {
            if self.next_is('*') || self.next_is('·') || self.next_is('×') {
                v *= self.power()?
            } else if self.next_is('/') {
                v /= self.power()?
            } else if self.peek().is_some_and(|c| c.is_alphanumeric() || c == '(') {
                // 2x and 3(x + 1)
                v *= self.power()?
            } else {
                return Some(v);
            }
        }
    }
    fn power(&mut self) -> Option<f64> {
        if self.next_is('-') || self.next_is('−') {
            return Some(-self.power()?);
        }
        let v = self.one()?;
        Some(if self.next_is('^') { v.powf(self.power()?) } else { v })
    }
    fn one(&mut self) -> Option<f64> {
        if self.next_is('(') {
            let v = self.sum()?;
            return self.next_is(')').then_some(v);
        }
        let mut word = String::new();
        let first = self.peek()?;
        let same = |c: &char| if first.is_ascii_digit() { c.is_ascii_digit() || *c == '.' } else { c.is_alphabetic() };
        while let Some(c) = self.chars.next_if(same) {
            word.push(c)
        }
        match word.as_str() {
            "x" | "t" => return Some(self.x),
            "pi" | "π" => return Some(std::f64::consts::PI),
            "e" => return Some(std::f64::consts::E),
            w if first.is_ascii_digit() => return w.parse().ok(),
            _ => {}
        }
        let of = if self.peek() == Some('(') { self.one()? } else { self.power()? };
        Some(match word.as_str() {
            "sin" => of.sin(),
            "cos" => of.cos(),
            "tan" => of.tan(),
            "exp" => of.exp(),
            "ln" => of.ln(),
            "log" => of.log10(),
            "sqrt" => of.sqrt(),
            "abs" => of.abs(),
            _ => return None,
        })
    }
}

/// What it comes to for this x. None if it does not read.
pub fn reckon(what: &str, x: f64) -> Option<f64> {
    let what = what.split_once('=').map_or(what, |(_, right)| right);
    let mut r = Reckoner { chars: what.chars().peekable(), x };
    let v = r.sum()?;
    r.peek().is_none().then_some(v)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_reckons_as_written() {
        let near = |s: &str, x: f64, v: f64| assert!((reckon(s, x).unwrap() - v).abs() < 1e-9, "{s}");
        near("2x^2 - 3", 2.0, 5.0);
        near("y = sin(x)*2 + 1", 0.0, 1.0);
        near("-x^2", 3.0, -9.0);
        near("3(x+1)/2", 1.0, 3.0);
        near("sqrt(x) + e^0", 4.0, 3.0);
        assert!(reckon("drop tables", 1.0).is_none() && reckon("x +", 1.0).is_none());
    }
}
