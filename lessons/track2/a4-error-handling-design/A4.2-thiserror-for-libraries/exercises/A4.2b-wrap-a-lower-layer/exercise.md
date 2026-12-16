# Wrap a lower layer

Build a two-layer library, a storage module with StorageError and a service module with ServiceError that wraps it, plus a NotAuthorized variant. Show that ? converts storage errors in service code.

Write ServiceError by hand here first, where it can be checked without a crate. Then, in your own project, let thiserror write both error types with #[error] and #[from]. The profile function stays the same.

Specification:
- The storage module with StorageError and load(id), and enum ServiceError { Storage(StorageError), NotAuthorized }, are written for you.
- ServiceError displays as "storage failure" or "not authorised".
- source() returns the StorageError for Storage, and None for NotAuthorized.
- A From impl turns a StorageError into ServiceError::Storage.
- fn profile(id: u32, admin: bool) -> Result<String, ServiceError> returns NotAuthorized when admin is false, whatever the id. Otherwise it loads the name with storage::load(id)? and returns "profile of " and the name.

Examples:
- profile(1, true) is Ok("profile of Noor").
- profile(9, true) is an error that displays as "storage failure", and its source displays as "record 9 not found".

## Hints

- In source, match self: Storage(e) gives Some(e), NotAuthorized gives None.
- ? calls From::from on the error, so the service function can use storage::load(id)? directly.
- In your project: #[error("storage failure")] Storage(#[from] StorageError) replaces all three impls.

## Explanation

Each layer describes failures in its own terms while keeping the lower cause reachable through source. This layering is what large Rust services do.

## Checklist

- In your project, both error types are written with thiserror, and ServiceError wraps StorageError with #[from]
- The service code uses ? on a storage call, with no map_err
- A test checks that source() returns the StorageError
- cargo test passes
- cargo build shows no warnings
- cargo clippy has nothing to report
