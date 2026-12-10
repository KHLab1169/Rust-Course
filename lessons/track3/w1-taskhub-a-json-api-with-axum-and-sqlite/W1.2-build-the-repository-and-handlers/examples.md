# Examples for W1.2

## Worked example: Errors that become responses

Internal errors are logged in full but returned to clients as a generic message, so database details never leak. The From impl means repository calls can use ? inside handlers.

## Example 1: The SQLite repository with pagination and partial updates

Page 2 with two items per page returned tasks 3 and 4 along with the total of five, which is all the API needs to build its pagination response. `COALESCE` let one PATCH statement update only the fields that were sent, and an update touching zero rows became `None`, which the handler turns into a 404. `.optional()` turns "no rows" into `None` for single-row lookups.

## Example 2: The full HTTP stack tested with oneshot on an in-memory database

Each request went through routing, extraction, the handler, SQLite and error conversion, without a network or a database file, so a test suite like this runs in milliseconds. Because `ApiError` converts from `rusqlite::Error`, handlers use `?` on database calls, and every error response shares the `{"error": ...}` format promised in the contract.
