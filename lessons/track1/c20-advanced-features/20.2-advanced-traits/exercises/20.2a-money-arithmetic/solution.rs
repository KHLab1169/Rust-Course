use std::fmt;
use std::ops::{Add, Mul, Sub};

#[derive(Debug, Clone, Copy, PartialEq)]
struct Money(i64);

impl Add for Money {
    type Output = Money;
    fn add(self, o: Money) -> Money { Money(self.0 + o.0) }
}
impl Sub for Money {
    type Output = Money;
    fn sub(self, o: Money) -> Money { Money(self.0 - o.0) }
}
impl Mul<i64> for Money {
    type Output = Money;
    fn mul(self, n: i64) -> Money { Money(self.0 * n) }
}
impl fmt::Display for Money {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let sign = if self.0 < 0 { "-" } else { "" };
        write!(f, "{sign}${}.{:02}", self.0.abs() / 100, self.0.abs() % 100)
    }
}

fn main() {
    let total = Money(1999) * 3 + Money(500) - Money(97);
    println!("{total}");
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn arithmetic() {
        assert_eq!(Money(1999) * 3 + Money(500), Money(6497));
        assert_eq!((Money(100) - Money(250)).to_string(), "-$1.50");
    }
}