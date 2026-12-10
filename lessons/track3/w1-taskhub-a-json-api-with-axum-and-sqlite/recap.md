# Recap: taskhub: a JSON API with axum and SQLite

## Summary

- Design the API contract, status codes and error shape before writing handlers.
- Layer the code into routes, handlers, model validation and a repository, each testable on its own.
- One ApiError type implementing IntoResponse keeps errors consistent and hides internal details.
- Parameterised SQL with fixed queries handles filters and pagination safely.
- TraceLayer logs, environment configuration, graceful shutdown and a distroless Docker image make it deployable.

## Functions

| Call | What it does |
| --- | --- |
| impl IntoResponse for ApiError | Map errors to HTTP responses. |
| State<Arc<Mutex<..>>> | Share state with handlers. |
| LIMIT ?1 OFFSET ?2 | Paginate in SQL. |
| app.oneshot(req) | Test a router in-process. |
| TraceLayer::new_for_http() | Log every request. |
| serve(..).with_graceful_shutdown(..) | Finish in-flight requests on shutdown. |
| Multi-stage Dockerfile + distroless | A small, secure image. |

## Next

W2 builds a persistent key-value store from scratch.

## Explore further

- Swap rusqlite for sqlx with Postgres and compile-time checked queries.
- Add API key authentication as a tower middleware layer.

## Repository

taskhub

## For your CV

- Built taskhub, a REST API in Rust (axum, SQLite) with validation, pagination, consistent error responses and [N] unit, HTTP and end-to-end tests run in CI.
- Packaged it as a [X] MB distroless container with graceful shutdown and structured request logging.
