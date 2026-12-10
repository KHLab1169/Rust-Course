# Examples for W1.1

## Worked example: The API contract

Writing the contract first lets you write API tests before handlers and agree the shapes with anyone building a front end. Every error uses the same JSON shape, so clients handle failures in one place.

## Example 1: Pagination parameters parsed, defaulted and clamped

Missing parameters took their defaults, a page of 0 became 1, and a request for 5,000 items per page was capped at 100. An unknown status value was rejected with a clear message, which the API returns as a 422 in its standard error format. axum's `Query` extractor uses this same `serde_urlencoded` parsing.

## Example 2: Layers you can test separately

The service enforces the rules (trimmed titles, non-empty, a length limit, existing ids) without knowing anything about HTTP or SQL, and here it runs on an in-memory repository. In the real app the routes translate `ServiceError::Validation` into 422 and `NotFound` into 404, and a SQLite repository implements the same trait.
