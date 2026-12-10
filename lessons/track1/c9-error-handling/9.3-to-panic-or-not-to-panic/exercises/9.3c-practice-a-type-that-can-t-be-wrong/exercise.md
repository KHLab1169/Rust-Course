# Practice: A type that can't be wrong

Write a Percentage type that can only hold values from 0 to 100.

Specification:
- pub struct Percentage(u8) with a private field.
- Percentage::new(value: i32) returns Ok(Percentage) for 0 to 100, otherwise Err(format!("{value} is not between 0 and 100")).
- value(&self) returns the u8.
- of(&self, amount: f64) returns that percentage of amount.

Examples:
- Percentage::new(15)?.of(200.0) returns 30.0
- Percentage::new(120) returns Err("120 is not between 0 and 100")

Edge cases: 0 and 100 are valid; -1 is not.

## Hints

- Check the range in new; it is the only way to build a Percentage outside this module.
- (0..=100).contains(&value) includes both ends.
- self.0 is the first (and only) field of a tuple struct.

## Explanation

Validating once in the constructor means every Percentage in the program is known to be valid, so no other function needs to check again. This is "parse, don't validate", and it is how the book suggests deciding between panics and Result for values that cross a boundary.
