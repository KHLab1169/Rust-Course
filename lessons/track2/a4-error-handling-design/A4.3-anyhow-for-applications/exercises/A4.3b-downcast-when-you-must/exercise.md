# Downcast when you must

Return an anyhow::Error from a function that can fail with either an io::Error or your own ValidationError, then in main use downcast_ref to print a special message for ValidationError only.

## Hints

- #[derive(Debug, thiserror::Error)] #[error("invalid: {0}")] struct ValidationError(String);
- Return Err(ValidationError(...).into()) or use ? on it.
- if let Some(v) = err.downcast_ref::<ValidationError>() { ... }

## Explanation

Downcasting recovers the concrete type when an application genuinely needs to react differently. If you find yourself downcasting often, a typed error enum is probably the better design.

## Checklist

- Return an anyhow::Error from a function that can fail with either an io::Error or your own ValidationError
- In main use downcast_ref to print a special message for ValidationError only
- cargo build shows no warnings
- cargo clippy has nothing to report
- Bad input is handled with Result and ? (or a clear message), not unwrap or a panic
- cargo test passes
