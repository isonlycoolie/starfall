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
