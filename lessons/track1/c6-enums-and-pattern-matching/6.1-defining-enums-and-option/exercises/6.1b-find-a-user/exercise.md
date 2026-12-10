# Find a user

Write find_age(name: &str) -> Option<u32> that knows three people's ages and returns None for anyone else. Print the result for a known and an unknown name.

## Hints

- Use match name with string literal patterns such as "ada" => Some(36).
- The catch-all _ => None handles everyone else.
- Print with {:?} to see Some(36) or None.

## Explanation

Returning Option makes "not found" part of the function's type. Callers must decide what to do with None, so there is no equivalent of a null pointer exception waiting to happen.

## Checklist

- Write find_age(name: &str) -> Option<u32> that knows three people's ages and returns None for anyone else
- Print the result for a known and an unknown name
- cargo build shows no warnings
- cargo clippy has nothing to report
- Bad input is handled with Result and ? (or a clear message), not unwrap or a panic
