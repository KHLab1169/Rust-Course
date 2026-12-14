# Summaries for a list

Implement a Summary trait for an Email, and write digest(items), which joins every item's summary with newlines.

Specification:
- trait Summary { fn summarize(&self) -> String; } and struct Email { from, subject } are given.
- An Email summarizes as "FROM: SUBJECT".
- fn digest<T: Summary>(items: &[T]) -> String returns the summaries, one per line, with no newline after the last.
- main is written for you: it prints the digest of a two-email inbox.

Examples:
- For emails from Alice, "Invoice received", and GitHub, "New star", digest returns "Alice: Invoice received\nGitHub: New star".

Edge cases: an empty list gives "", and one item gives its summary with no newline.

## Hints

- summarize is one format!("{}: {}", self.from, self.subject).
- In digest, loop with for (i, item) in items.iter().enumerate(), and push '\n' before every item except the first.
- out.push_str(&item.summarize()) adds a summary to the String.

## Explanation

digest only knows that T implements Summary, so it works for emails today and any other type that implements the trait tomorrow. Putting the newline before every item except the first avoids a trailing newline, which would print an empty line after the digest.
