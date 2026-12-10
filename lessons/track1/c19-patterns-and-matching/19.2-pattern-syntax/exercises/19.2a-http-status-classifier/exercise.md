# HTTP status classifier

Write fn describe(code: u16) -> String using ranges, |, a guard and @, so 200 gives "OK", 201 to 299 "success CODE", 301 or 302 "redirect", other 3xx "other redirect", 404 "not found", 4xx "client error", 5xx "server error CODE" and anything else "unknown".

## Hints

- Put the specific codes before the ranges that contain them.
- c @ 201..=299 => format!("success {c}")
- The last arm _ handles everything else.

## Explanation

Ordering matters, because 404 also falls in 400..=499. The compiler warns about unreachable arms if you put a broad range before a specific value, a free bug check.

## Checklist

- Write fn describe(code: u16) -> String using ranges, |, a guard and @, so 200 gives "OK", 201 to 299 "success CODE", 301 or 302 "redirect", other 3xx "other redirect", 404 "not found", 4xx "client error", 5xx "server error CODE" and anything else "unknown"
- cargo build shows no warnings
- cargo clippy has nothing to report
- Bad input is handled with Result and ? (or a clear message), not unwrap or a panic
- cargo test passes
