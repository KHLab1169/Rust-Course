# Examples for A11.3

## Worked example: Calling a JSON API

Reuse one Client for many requests, since it pools connections. error_for_status is easy to forget; without it a 404 response is treated as success. reqwest is built on hyper, the low-level HTTP library that also powers axum. reqwest::blocking exists for simple scripts without async.

## Example 1: Calling a JSON API (served locally for the demo)

A small axum server on a random local port stood in for a real API, so the example runs without internet access. The client decoded JSON into `Vec<Book>`, sent a JSON body, and showed that a 404 is a normal response until `error_for_status` converts it, while the slow endpoint produced a timeout error thanks to the client-wide timeout.

## Example 2: Retrying only what's worth retrying

Client errors such as 404 won't succeed on a second attempt, so only timeouts, refused connections, 429 and 5xx responses are retried, with exponential backoff capped at five seconds. With reqwest you'd map `e.is_timeout()`, `e.is_connect()` and `resp.status()` into this decision; crates like `reqwest-retry` package the same policy.
