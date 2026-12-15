# The real HTTP target

Implement Target for an HttpTarget holding a reqwest::Client and a URL, mapping responses to Outcome::Response and failures to Outcome::Error with a kind of "timeout", "connect" or "other".

## Hints

- Time each request with Instant::now() before send and elapsed() after.
- reqwest::Error has is_timeout() and is_connect().
- Build the client once with a timeout and reuse it.

## Explanation

The response body is not read here, which keeps memory flat; add an option to read and discard bodies if you need full transfer times. Classifying errors makes the report actionable, since timeouts and refused connections point at very different problems.

## Checklist

- Implement Target for an HttpTarget holding a reqwest::Client and a URL, mapping responses to Outcome::Response and failures to Outcome::Error with a kind of "timeout", "connect" or "other"
- One client with a timeout is built once and reused for every request
- A closed port gives the kind "connect", and a slow server gives "timeout"
- cargo build shows no warnings
- cargo clippy has nothing to report
