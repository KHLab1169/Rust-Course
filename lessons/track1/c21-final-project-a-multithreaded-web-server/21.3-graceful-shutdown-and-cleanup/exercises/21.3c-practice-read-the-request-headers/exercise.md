# Practice: Read the request headers

Write parse_headers(raw) that reads the headers of an HTTP request into a map.

Specification:
- raw is the request text, with lines ending in \r\n (accept plain \n too).
- Skip the first line (the request line); read "Name: value" lines until the first empty line.
- Return a HashMap<String, String> with header names in lower case and values trimmed.
- Return Err("bad header: LINE") for a header line without a colon.
- If a header appears twice, join the values with ", ".

Examples:
- "GET / HTTP/1.1\r\nHost: example.com\r\nAccept: */*\r\n\r\n" gives host example.com and accept */*

Edge cases: lines after the blank line (the body) are ignored, even if they contain colons.

## Hints

- lines() splits on \n; trim_end_matches('\r') removes the \r from \r\n endings.
- split_once(':') splits at the first colon only, so values like */* or times with colons survive.
- entry(...).and_modify(...).or_insert_with(...) handles first and repeated headers.

## Explanation

Header names are case-insensitive, so lower-casing them once makes every lookup simple. Stopping at the blank line matters for security: a body line that looks like a header must never be treated as one.
