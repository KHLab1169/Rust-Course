# A tiny key-value server

Extend the echo server into a key-value server with commands SET key value, GET key and DEL key, storing data in an Arc<Mutex<HashMap<String, String>>> shared by all connections. Test it with a client in the same program.

Write the function that runs one command here first. Then, in your own project, have the server call it for each line a client sends.

Specification:
- type Db = Arc<Mutex<HashMap<String, String>>> is written for you.
- fn execute(db: &Db, line: &str) -> String runs the command in line and returns the reply, without a newline.
- SET key value stores the value, replacing an old one, and replies OK.
- GET key replies with the value, or NOT_FOUND.
- DEL key removes the key and replies OK, or NOT_FOUND if there was no such key.
- Anything else, including a command with a missing key or value, changes nothing and gets a reply that starts with ERR.

Examples:
- After "SET lang rust", "GET lang" replies rust.

Edge cases: extra spaces between the words, or a newline at the end, don't matter. An empty line replies with ERR.

## Hints

- Split the line with split_whitespace into a Vec and match on it as a slice: ["SET", key, value] => ...
- A std::sync::Mutex is fine in the server because the lock is never held across an await.
- Reply with OK, the value, NOT_FOUND or a text that starts with ERR.

## Explanation

Keeping the command logic in a plain execute function makes it testable without sockets. Using std's Mutex in async code is fine as long as the guard is never held across an .await; otherwise use tokio::sync::Mutex.

## Checklist

- In your project, a Tokio server calls execute for each line, and all connections share one Arc<Mutex<HashMap<String, String>>>
- An unknown command gets a reply instead of a dropped connection
- A value set by one client can be read by another
- Test it with a client in the same program
- cargo test passes
- cargo build shows no warnings
- cargo clippy has nothing to report
- Bad input is handled with Result and ? (or a clear message), not unwrap or a panic
