# Parallel requests with a limit

Fetch the status codes of 10 URLs concurrently with at most 3 requests in flight, using futures::stream::iter(...).buffer_unordered(3), and print a status line per URL.

## Hints

- Map each URL to an async block that returns (url, Result<StatusCode, Error>).
- buffer_unordered(3) runs at most three of those futures at once.
- Collect with .collect::<Vec<_>>().await.

## Explanation

buffer_unordered is the stream equivalent of a semaphore-limited JoinSet, and a compact way to be polite to the server you are calling. Cloning a reqwest Client is cheap because it shares one connection pool.

## Checklist

- Fetch the status codes of 10 URLs concurrently with at most 3 requests in flight, using futures::stream::iter(...).buffer_unordered(3), and print a status line per URL
- A URL that fails still gets its own line, and the others carry on
- cargo build shows no warnings
- cargo clippy has nothing to report
- Bad input is handled with Result and ? (or a clear message), not unwrap or a panic
