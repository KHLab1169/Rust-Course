# A JSON API client

Write an async function that fetches https://httpbin.org/get?course=rust with a custom header X-Student, parses the JSON echo into a struct, and returns the header value the server saw. Handle a timeout of 5 seconds.

## Hints

- .query(&[("course", "rust")]) adds query parameters safely.
- httpbin echoes request headers under "headers" and query values under "args".
- Use a HashMap<String, String> for headers in the response struct.

## Explanation

Using .query instead of formatting the URL yourself handles escaping correctly. Checking e.is_timeout() lets a tool give a specific message, or retry, only for timeouts.

## Checklist

- Write an async function that fetches https://httpbin.org/get?course=rust with a custom header X-Student, parses the JSON echo into a struct, and returns the header value the server saw
- The query is added with .query, not by building the URL by hand
- A timeout gives its own message, different from other failures
- Handle a timeout of 5 seconds
- cargo build shows no warnings
- cargo clippy has nothing to report
- Bad input is handled with Result and ? (or a clear message), not unwrap or a panic
