use std::fmt;

struct Money {
    cents: i64,
}

impl fmt::Display for Money {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let sign = if self.cents < 0 { "-" } else { "" };
        let c = self.cents.abs();
        write!(f, "{sign}${}.{:02}", c / 100, c % 100)
    }
}

fn main() {
    println!("{}", Money { cents: 1205 });
    println!("{}", Money { cents: -310 });
}