# Implement Display

Implement std::fmt::Display for Money so it prints like $12.05, and like -$3.10 for negative amounts.

Specification:
- struct Money { cents: i64 } is given, and so is the impl fmt::Display for Money block: fill in fmt.
- Show a dollar sign, the whole dollars, a dot and always two digits of cents. A negative amount starts with -, before the $.
- main is written for you: it prints two amounts with println!("{}", ...).

Examples:
- Money { cents: 1205 } displays as "$12.05"
- Money { cents: -310 } displays as "-$3.10"

Edge cases: Money { cents: 5 } is "$0.05", and Money { cents: 0 } is "$0.00".

## Hints

- Work out the sign first, then use the absolute value: self.cents.abs().
- Dollars are c / 100 and cents c % 100; {:02} pads the cents to two digits.
- write!(f, "{sign}${}.{:02}", c / 100, c % 100) writes into the formatter.

## Explanation

Implementing Display once gives you println!("{}", m), format! and to_string() for free. Using the absolute value keeps the sign in one place: -310 / 100 is -3 and -310 % 100 is -10, which would print $-3.-10.
