# Escape HTML only when needed

Write escape_html(s), which returns the input borrowed when there's nothing to escape, and an owned escaped String otherwise.

Specification:
- fn escape_html(s: &str) -> Cow<'_, str> returns Cow::Borrowed(s) when s contains none of < > & and ".
- Otherwise it returns Cow::Owned with < as &lt;, > as &gt;, & as &amp; and " as &quot;, and every other character as it is.
- Test both paths yourself: your tests aren't graded.

Examples:
- escape_html("plain text") is Cow::Borrowed("plain text").
- escape_html("a<b") is "a&lt;b".

Edge cases: escape_html("") is borrowed. Characters such as é and ' are left alone.

## Hints

- Check first with s.contains(['<', '>', '&', '"']): a char array matches any of its chars.
- Build the escaped string char by char into a String with capacity s.len().
- In tests, use matches!(result, Cow::Borrowed(_)).

## Explanation

Most strings need no escaping, so Cow avoids an allocation on the common path. Callers can treat the result like a &str thanks to Deref, and call into_owned only when they need a String.
