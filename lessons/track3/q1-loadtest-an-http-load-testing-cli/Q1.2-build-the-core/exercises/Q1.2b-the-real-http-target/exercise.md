# The real HTTP target

Implement Target for an HttpTarget holding a reqwest::Client and a URL, mapping responses to Outcome::Response and failures to Outcome::Error with a kind of "timeout", "connect" or "other".

Write the mapping here first, as a function the tests can call without a network. Then, in your own project, implement Target for HttpTarget with it: time the request, then pass on the status code or the reqwest::Error.

Specification:
- enum Outcome and trait Failure, with is_timeout() and is_connect(), are written for you.
- pub fn outcome<F: Failure>(result: Result<u16, F>, latency: Duration) -> Outcome turns Ok(status) into Outcome::Response, and Err(failure) into Outcome::Error with the kind "timeout", "connect" or "other". Both keep the latency.

Examples:
- outcome(Ok(200), 42 ms) is Outcome::Response { status: 200, latency: 42 ms }.
- A failure whose is_connect() is true gives the kind "connect".

Edge cases: a 404 or a 503 is still a Response, because the server replied. A failure that is neither a time-out nor a connection failure is "other".

## Hints

- Time each request with Instant::now() before send and elapsed() after.
- reqwest::Error has is_timeout() and is_connect(); in your project, write impl Failure for reqwest::Error.
- Build the client once with a timeout and reuse it.

## Explanation

The response body is not read here, which keeps memory flat; add an option to read and discard bodies if you need full transfer times. Classifying errors makes the report actionable, since timeouts and refused connections point at very different problems.

## Checklist

- Implement Target for an HttpTarget holding a reqwest::Client and a URL, mapping responses to Outcome::Response and failures to Outcome::Error with a kind of "timeout", "connect" or "other"
- One client with a timeout is built once and reused for every request
- A closed port gives the kind "connect", and a slow server gives "timeout"
- cargo build shows no warnings
- cargo clippy has nothing to report
