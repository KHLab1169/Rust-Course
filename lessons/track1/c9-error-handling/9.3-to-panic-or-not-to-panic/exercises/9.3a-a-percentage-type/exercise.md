# A Percentage type

Create Percentage(u8) with a private field, Percentage::new(v: u8) -> Result<Percentage, String> that rejects values over 100, and a method of(&self, amount: f64) -> f64.

## Hints

- Put the struct in a module so the field is truly private.
- new returns Err(format!(...)) when v > 100.
- of returns amount * self.0 as f64 / 100.0.

## Explanation

The unwrap in main is fine because 15 is a literal you can see is valid. Once a value has passed through new, the rest of the program can trust it, so the checks live in one place.

## Checklist

- Create Percentage(u8) with a private field, Percentage::new(v: u8) -> Result<Percentage, String> that rejects values over 100, and a method of(&self, amount: f64) -> f64
- cargo build shows no warnings
- cargo clippy has nothing to report
- Bad input is handled with Result and ? (or a clear message), not unwrap or a panic
- cargo test passes
