# Build the repository and handlers

Implement the SQLite repository behind a Mutex, the error type with IntoResponse, validated create and patch handlers, pagination, and HTTP tests with oneshot.

## Idea

The repository wraps SQLite. A `rusqlite::Connection` isn't `Sync`, so the simplest correct sharing for a small service is **`Arc<Mutex<Connection>>`** in the app state: each handler locks, runs a short query and unlocks. Because rusqlite is synchronous, heavier services move database calls into `spawn_blocking` or use a pool (r2d2, deadpool) or an async driver like sqlx; for a portfolio API with modest traffic, a mutex is honest and fast enough.

Map rows to structs in one helper (`fn row_to_task(row) -> Result<Task>`) so every query returns the same shape. Use **parameters** everywhere, `LIMIT ?1 OFFSET ?2` for pagination and a separate `COUNT(*)` for the total. For **PATCH**, accept optional fields and update only those present: `UPDATE tasks SET title = COALESCE(?1, title), done = COALESCE(?2, done) WHERE id = ?3`, then check `changes()` (zero rows means 404).

Errors flow through one type: `ApiError` with `From<rusqlite::Error>` so `?` works in handlers, and `IntoResponse` so each variant becomes the right status and the standard JSON body. Finally, test the whole stack with **`oneshot`**: build the router on an in-memory database and send real requests, asserting status codes and bodies.

## How

- State: `Arc<Mutex<Connection>>`; lock briefly, never across `.await`.
- One `row_to_task` mapper; parameters for every value.
- Pagination: `LIMIT ?1 OFFSET ?2` plus `COUNT(*)`.
- PATCH with `COALESCE(?n, column)`; `changes() == 0` means not found.
- `ApiError`: `From<rusqlite::Error>` + `IntoResponse`; test with `oneshot` on `:memory:`.

## Common mistakes

**Holding the Mutex across `.await`.** Lock, query, drop; or use `spawn_blocking` or a pool.

**Reading the inserted row with a second query when not needed.** `last_insert_rowid()` gives the id.

**Testing only the happy path.** Assert 404 and 422 bodies as well.

## Key points

- `Arc<Mutex<Connection>>` is a simple, correct start for SQLite.
- One row mapper; parameters, LIMIT/OFFSET and COUNT for pages.
- PATCH with COALESCE; zero changed rows means 404.
- `ApiError` unifies errors; `oneshot` tests the whole stack.
