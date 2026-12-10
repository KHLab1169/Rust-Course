# HTTP clients with reqwest

Make GET and POST requests with reqwest, decode JSON responses into structs, set headers, timeouts and query parameters, handle HTTP errors with error_for_status, and know what hyper does underneath.

## Idea

**reqwest** is the most popular HTTP client. Its async API (on Tokio) starts with a **`Client`**, which holds a connection pool, so create one and reuse it for many requests. Build requests with `client.get(url)` or `.post(url)`, add `.query(&[("q", "rust")])`, `.header(...)`, `.bearer_auth(token)`, `.json(&body)` (serialises with serde and sets the content type) and `.timeout(Duration)`, then `.send().await`.

The **response** has a `status()`, `headers()`, and body methods: `.text().await`, `.bytes().await`, or **`.json::<T>().await`** to deserialise straight into your serde types. An important detail: reqwest treats any **HTTP status** as a successful request; a 404 or 500 is still `Ok(response)`. Call **`.error_for_status()?`** to turn 4xx/5xx into errors when that's what you want. Network failures (DNS, refused connection, timeout) are `Err`, and `e.is_timeout()`, `e.is_connect()` and `e.status()` tell them apart.

Set **timeouts** on every client used in production (`Client::builder().timeout(...)`), because the default is to wait forever. Underneath, reqwest uses **hyper**, a lower-level HTTP library that also powers axum; you rarely need hyper directly. A `blocking` feature offers a synchronous API for scripts.

## How

- `let client = Client::builder().timeout(Duration::from_secs(10)).build()?;` and reuse it.
- `client.get(url).query(&[..]).bearer_auth(t).send().await?`.
- `.json(&body)` to send; `.json::<T>().await?` to receive.
- `.error_for_status()?` to treat 4xx/5xx as errors.
- Distinguish errors with `is_timeout()`, `is_connect()`, `status()`.

## Common mistakes

**A new Client per request.** It throws away the connection pool. Create one and reuse it.

**Assuming `Ok` means success.** Check the status or call `error_for_status`.

**No timeout.** A stuck server can hang your program forever.

## Key points

- Reuse one Client; build requests fluently and `send().await`.
- `.json()` sends and receives serde types.
- HTTP error statuses are responses; `error_for_status` makes them errors.
- Always set timeouts; retry only transient failures.
