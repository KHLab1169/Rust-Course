# Configuration and graceful shutdown

Read the bind address and database path from TASKHUB_ADDR and TASKHUB_DB with defaults, add TraceLayer for request logs, and make axum::serve stop gracefully on Ctrl+C.

Write the configuration here first, as a function that is handed the lookup, so the tests can try it without changing real environment variables. Then, in your own project, call it from main with std::env::var, and add TraceLayer and the graceful shutdown.

Specification:
- struct Config, with addr and db_path, is written for you.
- pub fn config_from(lookup: impl Fn(&str) -> Option<String>) -> Config asks lookup for "TASKHUB_ADDR" and "TASKHUB_DB". A variable that isn't set (None) gets its default: 127.0.0.1:3000 for the address, taskhub.db for the database path.

Examples:
- config_from(|_| None) is Config { addr: "127.0.0.1:3000", db_path: "taskhub.db" }.
- In main: config_from(|name| std::env::var(name).ok()).

Edge cases: when only one of the two is set, the other keeps its default.

## Hints

- Here: lookup("TASKHUB_ADDR").unwrap_or_else(|| "127.0.0.1:3000".into())
- .layer(tower_http::trace::TraceLayer::new_for_http()) after adding tower-http with the trace feature.
- axum::serve(listener, app).with_graceful_shutdown(async { tokio::signal::ctrl_c().await.ok(); })

## Explanation

Graceful shutdown lets in-flight requests finish before the process exits, which matters during deployments. Configuration from environment variables is the convention containers and platforms expect.

## Checklist

- Read the bind address and database path from TASKHUB_ADDR and TASKHUB_DB with defaults, add TraceLayer for request logs, and make axum::serve stop gracefully on Ctrl+C
- With neither variable set it starts on the defaults, and setting TASKHUB_ADDR moves it
- A request in progress when you press Ctrl+C still gets its reply
- cargo build shows no warnings
- cargo clippy has nothing to report
- Bad input is handled with Result and ? (or a clear message), not unwrap or a panic
