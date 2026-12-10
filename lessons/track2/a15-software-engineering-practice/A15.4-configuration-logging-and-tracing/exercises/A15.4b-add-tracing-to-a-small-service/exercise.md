# Add tracing to a small service

Take a small program of yours (the CLI or the axum service from earlier modules). Add tracing and tracing-subscriber, read the log level from an environment variable, add #[instrument] to two functions, and include at least one field (such as a request or record id) on an event. Run it at info and at debug level and paste three lines of each output. Note one thing you logged that you would remove, and why.

## Hints

- tracing_subscriber::fmt().with_env_filter(EnvFilter::from_default_env()).init(); then RUST_LOG=debug cargo run.
- #[tracing::instrument] on a function records a span with its arguments; skip(...) leaves out large or secret ones.
- info!(user_id, "shift saved") attaches a field.

## Explanation

Logs are the only view you have into a running service. Levels, fields and spans decide whether an incident takes five minutes or five hours.

## Checklist

- The level comes from the environment, not from code
- Two functions are instrumented and an event carries a field
- Output at two levels is shown
- One log line is identified as noise or as a privacy risk
