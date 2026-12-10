# Guarded constructor

In mod user, create pub struct Email(String) whose field is private and pub fn parse(s: &str) -> Option<Email> that only accepts strings containing @. Add pub fn as_str(&self) -> &str.

## Hints

- A tuple struct field is private unless you write pub before it.
- parse returns Some(Email(s.to_string())) when s.contains('@').
- Outside the module, Email("x".into()) will not compile, so parse is the only way in.

## Explanation

Any Email value in the program is now guaranteed to contain @, because the module is the only place one can be built. This "parse, don't validate" idea is one of Rust's most useful design habits.

## Checklist

- In mod user, create pub struct Email(String) whose field is private and pub fn parse(s: &str) -> Option<Email> that only accepts strings containing @
- Add pub fn as_str(&self) -> &str
- cargo build shows no warnings
- cargo clippy has nothing to report
- Bad input is handled with Result and ? (or a clear message), not unwrap or a panic
- cargo test passes
