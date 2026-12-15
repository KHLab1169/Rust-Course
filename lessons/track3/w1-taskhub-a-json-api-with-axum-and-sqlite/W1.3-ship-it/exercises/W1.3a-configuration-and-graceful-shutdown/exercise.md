# Configuration and graceful shutdown

Read the bind address and database path from TASKHUB_ADDR and TASKHUB_DB with defaults, add TraceLayer for request logs, and make axum::serve stop gracefully on Ctrl+C.

## Hints

- std::env::var("TASKHUB_ADDR").unwrap_or_else(|_| "127.0.0.1:3000".into())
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
