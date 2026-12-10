# Examples for A12.1

## Worked example: A notes API

Handlers are plain async functions whose parameters are extractors; axum parses and validates the request before your code runs, and a malformed JSON body gets a 4xx automatically. Anything implementing IntoResponse can be returned, including a (StatusCode, Json) tuple or a Result. oneshot sends a request straight to the router, so tests need no open port.

## Example 1: A notes API, exercised without a network

Every request went straight into the router with `oneshot`, so the whole API was tested without opening a port. The handlers stayed small because extractors did the parsing: a body with the wrong field and a non-numeric id were rejected automatically with 422 and 400 responses, while the empty-text check and the 404 came from the handlers' own `Result` returns.

## Example 2: An error type that becomes a response

Handlers can now return `Result<Json<T>, AppError>` and use `?`; each error variant maps to a status code and a consistent JSON body. Internal errors are logged in full but shown to clients only as a generic message, so database details never leak.
