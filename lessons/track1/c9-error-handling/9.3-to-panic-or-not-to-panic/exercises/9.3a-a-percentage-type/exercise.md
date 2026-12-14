# A percentage type

Fill in a Percentage type that can only hold 0 to 100: new checks the value and returns a Result, and of applies the percentage to an amount.

Specification:
- In mod money, pub struct Percentage(u8) is given, with a private field, so new is the only way to make one.
- Percentage::new(v: u8) -> Result<Percentage, String> returns Ok for 0 to 100, and Err("V is more than 100%") above 100.
- of(&self, amount: f64) -> f64 returns that percentage of amount.

Examples:
- Percentage::new(15) is Ok, and its of(80.0) returns 12.0
- Percentage::new(150) is Err("150 is more than 100%")

Edge cases: 100 is allowed, and Percentage::new(0) gives 0.0 of anything.

## Hints

- In new, check v > 100 and return Err(format!("{v} is more than 100%")), otherwise Ok(Percentage(v)).
- In of, self.0 is the number inside: amount * self.0 as f64 / 100.0.
- Convert before dividing: 15 / 100 in integers is 0.

## Explanation

Because the field is private, every Percentage went through new, so of never has to check the value again. The type carries the guarantee: a function that takes a Percentage knows it's 0 to 100 without looking.
