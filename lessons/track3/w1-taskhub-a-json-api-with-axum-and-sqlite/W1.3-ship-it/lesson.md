# Ship it

Add request logging with tower-http's TraceLayer, configuration from environment variables, graceful shutdown, a multi-stage Dockerfile, CI, and an OpenAPI-style README.

## Idea

Shipping a web service adds operational features. **Configuration** comes from environment variables (`TASKHUB_ADDR`, `TASKHUB_DB`, `RUST_LOG`), the convention for containers and the twelve-factor app; parse them once at start-up into a typed `Config` with defaults, and **fail fast** with a clear message if a value is invalid, rather than discovering it on the first request.

**Request logging** with `tower_http::trace::TraceLayer` records the method, path, status and latency of every request through `tracing`, and a request-id layer lets you follow one request through the logs. **Graceful shutdown** matters for deployments: on SIGTERM (what Docker and Kubernetes send), the server stops accepting new connections, lets in-flight requests finish, and exits; `axum::serve(listener, app).with_graceful_shutdown(signal)` does this.

The **Dockerfile** uses a multi-stage build: compile in a full Rust image, then copy only the binary into a minimal runtime image (distroless or debian-slim) running as a non-root user, typically under 30 MB. CI builds and tests on every push, and an **OpenAPI-style README** documents each endpoint with example requests and responses. Together, they show employers you understand the whole life of a service, not just the handlers.

## How

- Typed `Config` from env vars with defaults; exit early on invalid values.
- `TraceLayer::new_for_http()` for request logs; `RUST_LOG` filters them.
- `axum::serve(..).with_graceful_shutdown(shutdown_signal())` for SIGTERM/Ctrl+C.
- Multi-stage Dockerfile, minimal runtime image, non-root user, volume for the database.
- CI and a README with every endpoint, example requests and status codes.

## Common mistakes

**Reading environment variables all over the code.** Load one typed Config at start-up.

**Killing the process on deploy.** Handle SIGTERM with graceful shutdown.

**Shipping the build image.** Multi-stage builds give small, non-root runtime images.

## Key points

- Typed configuration from env vars, validated at start-up.
- TraceLayer gives per-request logs through tracing.
- Graceful shutdown finishes in-flight requests.
- Multi-stage Docker images, CI and a clear README complete the service.
