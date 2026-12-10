# Databases with rusqlite and sqlx

Open a SQLite database, create tables, insert with parameters (never string formatting), query rows into structs, use transactions, and how sqlx offers async and compile-time checked queries for Postgres and others.

## Idea

**rusqlite** gives synchronous access to **SQLite**, a full SQL database stored in a single file (or in memory), which is perfect for CLIs, desktop apps and small services. With the `bundled` feature, SQLite is compiled into your program, so there's nothing to install. Open with `Connection::open("app.db")` or `open_in_memory()`, run schema statements with `execute_batch`, and insert with **`execute(sql, params![...])`**.

Always pass values as **parameters** (`?1`, `?2` or `:name` placeholders), never by formatting them into the SQL string. Parameters can't change the query's structure, which makes SQL injection impossible and handles quoting correctly. Query rows with `prepare` and **`query_map`**, mapping each row into a struct with `row.get(index or "name")`; `query_row` fetches exactly one. Use `Option<T>` for nullable columns.

**Transactions** group statements so they all succeed or none do: `let tx = conn.transaction()?; ... tx.commit()?;` (dropping without commit rolls back). They are also much faster for bulk inserts. For async services and other databases, **sqlx** offers async connection pools for PostgreSQL, MySQL and SQLite, and its `query!` macro checks SQL against a real database **at compile time**, catching typos and type mismatches before you run anything. **Diesel** and **SeaORM** are popular ORMs.

## How

- `Connection::open_in_memory()?` / `open(path)?`; `execute_batch` for schema.
- `conn.execute("INSERT ... VALUES (?1, ?2)", params![a, b])?`; never `format!` SQL.
- `prepare(...)?.query_map(params, |row| Ok(T { x: row.get(0)? }))?`.
- `let tx = conn.transaction()?; ...; tx.commit()?;`
- sqlx for async and compile-time-checked queries; Diesel/SeaORM for ORMs.

## Common mistakes

**Building SQL with `format!`.** SQL injection and quoting bugs. Always use parameters.

**Bulk inserts without a transaction.** Each insert syncs to disk; a transaction is many times faster.

**Non-Option types for nullable columns.** `row.get` fails on NULL; use `Option<T>`.

## Key points

- rusqlite with `bundled` embeds SQLite; no setup needed.
- Parameters prevent injection and handle quoting.
- `query_map` maps rows into structs; transactions make changes atomic.
- sqlx adds async pools and compile-time-checked SQL.
