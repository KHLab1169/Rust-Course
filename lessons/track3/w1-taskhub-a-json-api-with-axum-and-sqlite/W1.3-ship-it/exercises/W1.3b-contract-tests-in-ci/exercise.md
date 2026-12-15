# Contract tests in CI

Add tests/api.rs that starts the real app on a random port and drives a full create, list, patch and delete flow with reqwest, then add it to the CI workflow. Write the two CV bullets.

## Hints

- Bind a TcpListener to 127.0.0.1:0 and read local_addr() to get the port.
- Spawn axum::serve in a background task, then use reqwest against the address.
- Use a fresh in-memory or temporary-file database per test.

## Explanation

This end-to-end test exercises real HTTP, JSON and SQLite together, catching wiring mistakes unit tests miss, while still running in well under a second.

## Checklist

- Add tests/api.rs that starts the real app on a random port and drives a full create, list, patch and delete flow with reqwest
- Each test starts its own app on port 0 with its own database, so tests can run together
- Add it to the CI workflow
- Write the two CV bullets
- cargo test passes
- cargo build shows no warnings
- cargo clippy has nothing to report
