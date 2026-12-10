# A bank account

Create an Account struct with owner (String) and balance (i64). Add new(owner: &str) -> Self, deposit(&mut self, amount), withdraw(&mut self, amount) -> bool that refuses to overdraw, and balance(&self).

## Hints

- new returns Self { owner: owner.to_string(), balance: 0 }.
- withdraw checks amount <= self.balance before subtracting.
- Return true when the withdrawal happens and false otherwise.

## Explanation

A method and a field can share a name (balance); acc.balance() calls the method and acc.balance reads the field. Keeping the field private and exposing a method is how Rust does encapsulation, which Chapter 7 makes enforceable with pub.

## Checklist

- Create an Account struct with owner (String) and balance (i64)
- Add new(owner: &str) -> Self, deposit(&mut self, amount), withdraw(&mut self, amount) -> bool that refuses to overdraw, and balance(&self)
- cargo build shows no warnings
- cargo clippy has nothing to report
- Bad input is handled with Result and ? (or a clear message), not unwrap or a panic
- cargo test passes
