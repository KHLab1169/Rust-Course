# Escape HTML only when needed

Write escape_html(s: &str) -> Cow<str> that returns the input borrowed when it contains none of < > & " and an owned escaped String otherwise. Test both paths.

## Hints

- Check first with s.contains(|c| matches!(c, '<' | '>' | '&' | '"')).
- Build the escaped string char by char into a String with capacity s.len().
- In tests, use matches!(result, Cow::Borrowed(_)).

## Explanation

Most strings need no escaping, so Cow avoids an allocation on the common path. Callers can treat the result like a &str thanks to Deref, and call into_owned only when they need a String.

## Checklist

- Write escape_html(s: &str) -> Cow<str> that returns the input borrowed when it contains none of < > & " and an owned escaped String otherwise
- Test both paths
- cargo build shows no warnings
- cargo clippy has nothing to report
- Bad input is handled with Result and ? (or a clear message), not unwrap or a panic
- cargo test passes
