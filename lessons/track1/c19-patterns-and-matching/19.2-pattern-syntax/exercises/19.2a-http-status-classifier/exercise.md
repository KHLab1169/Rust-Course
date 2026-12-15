# HTTP status classifier

Write describe(code), which names an HTTP status code using ranges, |, and @ bindings in one match.

Specification:
- fn describe(code: u16) -> String returns:
- "OK" for 200, and "success CODE" for 201 to 299, for example "success 204".
- "redirect" for 301 or 302, and "other redirect" for any other code from 300 to 399.
- "not found" for 404, and "client error" for any other code from 400 to 499.
- "server error CODE" for 500 to 599, and "unknown" for anything else.

Examples:
- describe(204) is "success 204", describe(418) is "client error" and describe(503) is "server error 503".

Edge cases: 200 is "OK", not "success 200". 600 and 99 are "unknown".

## Hints

- Put the specific codes before the ranges that contain them.
- c @ 201..=299 => format!("success {c}")
- The last arm _ handles everything else.

## Explanation

Ordering matters, because 404 also falls in 400..=499. The compiler warns about unreachable arms if you put a broad range before a specific value, a free bug check.
