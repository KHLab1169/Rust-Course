# Parse a key=value line

Write parse_line(line: &str) -> Option<(String, i32)> that reads lines like "timeout=30" using let...else for each step that could fail.

## Hints

- split_once('=') returns Option<(&str, &str)>.
- let Some((key, value)) = line.split_once('=') else { return None; };
- Use let...else again for value.trim().parse::<i32>().

## Explanation

Each let...else either binds the value or returns early, so by the last line every piece is known to be valid. Chapter 9 shows the ? operator, which shortens this even more.

## Checklist

- Write parse_line(line: &str) -> Option<(String, i32)> that reads lines like "timeout=30" using let...else for each step that could fail
- cargo build shows no warnings
- cargo clippy has nothing to report
- Bad input is handled with Result and ? (or a clear message), not unwrap or a panic
- cargo test passes
