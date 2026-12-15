# Real HTTP, politely

Implement Checker for a reqwest-based Http struct (HEAD, falling back to GET on 405; 2xx is Ok, other codes Broken, errors Failed). Add a binary that reads URLs from a file or from the links in an HTML page, and give each host its own token bucket from A8.3 so no server gets more than 2 requests per second. Print a summary table of broken links.

## Hints

- reqwest = { version = "0.12", default-features = false, features = ["rustls-tls"] } avoids needing OpenSSL.
- Build one reqwest::Client with .timeout(..) and a user agent, and share it: it keeps a connection pool.
- For politeness, keep a HashMap<host, TokenBucket> behind a Mutex and sleep until the host's next token before each request.

## Explanation

One shared Client reuses connections, which matters when many links point at the same host. HEAD avoids downloading bodies, with a GET fallback for servers that answer 405. Timeouts stay in check_all, so the fake-based tests from part a still cover them. A clear user agent with a contact URL is good manners for any tool that makes requests to other people's servers.

## Checklist

- Http implements Checker with HEAD and a GET fallback on 405
- A 405 reply to HEAD is tried again with GET
- One shared reqwest::Client with a user agent
- No host gets more than 2 requests per second (a token bucket per host)
- The binary prints a summary of broken links
- cargo test passes
- cargo build shows no warnings
- cargo clippy has nothing to report
- Bad input is handled with Result and ? (or a clear message), not unwrap or a panic
