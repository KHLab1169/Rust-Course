# A tiny key-value server

Extend the echo server into a key-value server with commands SET key value, GET key and DEL key, storing data in an Arc<Mutex<HashMap<String, String>>> shared by all connections. Test it with a client in the same program.

## Hints

- Parse each line with split_whitespace and a match on a slice pattern.
- A std::sync::Mutex is fine here because the lock is never held across an await.
- Reply with OK, the value, or NOT_FOUND.

## Explanation

Keeping the command logic in a plain execute function makes it testable without sockets. Using std's Mutex in async code is fine as long as the guard is never held across an .await; otherwise use tokio::sync::Mutex.

## Checklist

- Extend the echo server into a key-value server with commands SET key value, GET key and DEL key, storing data in an Arc<Mutex<HashMap<String, String>>> shared by all connections
- GET of a missing key replies NOT_FOUND, and an unknown command gets a reply instead of a dropped connection
- A value set by one client can be read by another
- Test it with a client in the same program
- cargo test passes
- cargo build shows no warnings
- cargo clippy has nothing to report
- Bad input is handled with Result and ? (or a clear message), not unwrap or a panic
