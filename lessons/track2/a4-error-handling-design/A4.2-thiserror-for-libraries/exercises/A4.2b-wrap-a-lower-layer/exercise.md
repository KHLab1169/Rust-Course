# Wrap a lower layer

Build a two-layer library, a storage module with StorageError (thiserror) and a service module with ServiceError that wraps it with #[from], plus a NotAuthorized variant. Show that ? converts storage errors in service code.

## Hints

- ServiceError::Storage(#[from] StorageError)
- The service function calls a storage function with ? directly.
- Test that the source of a ServiceError::Storage is the StorageError.

## Explanation

Each layer describes failures in its own terms while keeping the lower cause reachable through source. This layering is what large Rust services do.

## Checklist

- Build a two-layer library, a storage module with StorageError (thiserror) and a service module with ServiceError that wraps it with #[from], plus a NotAuthorized variant
- The service code uses ? on a storage call, with no map_err
- A test checks that source() returns the StorageError
- Show that ? converts storage errors in service code
- cargo test passes
- cargo build shows no warnings
- cargo clippy has nothing to report
