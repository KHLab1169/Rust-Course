# Configuration, logging and tracing

Read settings from the environment into a typed struct at start-up, log with levels and fields using the log and tracing crates, and know what makes logs useful when something breaks at night.

## Idea

A service has to be configured and observed. **Configuration** (database address, port, log level, feature switches) comes from environment variables, so the same binary runs everywhere and secrets stay out of the repository. Read it once at start-up into a **typed struct** (a `u16` port, a `bool` flag), validate everything, and refuse to start with a clear list of problems. The envy, figment and config crates do this with serde; taking a map instead of calling `std::env::var` directly keeps the function testable.

**Logging** is how you see what a running program did. The **log** crate is a facade with macros (`error!`, `warn!`, `info!`, `debug!`, `trace!`) that libraries call; the application picks a backend such as env_logger. **tracing** is the modern choice for services: the same macros plus **fields** (`info!(user_id, hours, "shift saved")`) and **spans** that group every event of one request, written as text or JSON by tracing-subscriber. `RUST_LOG=info,my_app=debug` sets levels per module without recompiling.

Good logs answer the questions you will have at 3 a.m.: what happened, to which record, and why. Log identifiers and counts rather than whole payloads, never log secrets or personal data, use WARN for things someone should look at and ERROR for failures, and keep DEBUG for detail you switch on when needed. Beyond logs, **metrics** (counters and timings, via the metrics crate or OpenTelemetry) show trends, and a health endpoint tells the platform whether the service works.

## How

- Parse settings into a struct at start-up; collect every problem; exit non-zero with the list.
- Libraries use `log` or `tracing` macros; the binary installs the subscriber once.
- `tracing_subscriber::fmt().with_env_filter(EnvFilter::from_default_env()).init()`, then `RUST_LOG=debug`.
- Add fields: `info!(order_id, total, "order placed")`; `#[instrument]` makes a span per call.
- No secrets or personal data in logs; ids and counts instead.

## Common mistakes

**Reading environment variables all over the code.** Parse once into a typed struct.

**Failing on the first bad setting.** Report every problem together.

**`println!` instead of a logger.** No levels, no fields, no way to turn it down.

**Logging secrets, tokens or whole request bodies.** Log ids and counts.

## Key points

- Config from the environment, validated at start-up into types.
- log is the facade; tracing adds fields and spans.
- RUST_LOG sets levels without recompiling.
- Logs answer what, to which record, and why.
