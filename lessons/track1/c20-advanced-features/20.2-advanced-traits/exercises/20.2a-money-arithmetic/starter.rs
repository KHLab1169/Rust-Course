use std::fmt;
use std::ops::{Add, Mul, Sub};

#[derive(Debug, Clone, Copy, PartialEq)]
struct Money(i64);

impl Add for Money {
    type Output = Money;
    fn add(self, o: Money) -> Money { todo!() }
}
impl Sub for Money {
    type Output = Money;
    fn sub(self, o: Money) -> Money { todo!() }
}
impl Mul<i64> for Money {
    type Output = Money;
    fn mul(self, n: i64) -> Money { todo!() }
}
impl fmt::Display for Money {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        todo!()
    }
}

fn main() {
    let total = Money(1999) * 3 + Money(500) - Money(97);
    println!("{total}");
}
