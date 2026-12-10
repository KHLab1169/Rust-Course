# Summaries for a list

Using the Summary trait idea, write fn digest<T: Summary>(items: &[T]) -> String that joins every summary with newlines, and implement Summary for a struct Email { from: String, subject: String }.

## Hints

- Define the trait with fn summarize(&self) -> String.
- Walk the items with enumerate and push a newline before every summary except the first.
- Print the digest of two emails from main.

## Explanation

Because T is a single type parameter, digest accepts a slice of one type at a time. Mixing emails and tweets in one list needs trait objects, which chapter 18 covers.

## Checklist

- Using the Summary trait idea, write fn digest<T: Summary>(items: &[T]) -> String that joins every summary with newlines, and implement Summary for a struct Email { from: String, subject: String }
- cargo build shows no warnings
- cargo clippy has nothing to report
- Bad input is handled with Result and ? (or a clear message), not unwrap or a panic
- cargo test passes
