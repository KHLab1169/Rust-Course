# Deref for a wrapper

Create struct Name(String) with Deref to str, so a Name can be passed to functions taking &str and can call str methods like len and to_uppercase directly.

## Hints

- type Target = str;
- fn deref(&self) -> &str { &self.0 }
- Then name.len() and takes_str(&name) both work.

## Explanation

Implementing Deref is meant for smart-pointer-like wrappers. Using it to fake inheritance between unrelated types is discouraged, because method lookups become surprising.

## Checklist

- Create struct Name(String) with Deref to str, so a Name can be passed to functions taking &str and can call str methods like len and to_uppercase directly
- cargo build shows no warnings
- cargo clippy has nothing to report
- Bad input is handled with Result and ? (or a clear message), not unwrap or a panic
- cargo test passes
