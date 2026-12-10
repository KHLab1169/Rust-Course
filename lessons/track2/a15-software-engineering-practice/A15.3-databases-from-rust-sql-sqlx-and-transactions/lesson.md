# Databases from Rust: SQL, sqlx and transactions

Query a relational database from Rust with parameters, map rows to structs, use JOIN and GROUP BY, wrap related writes in a transaction, and manage the schema with migrations.

## Idea

Most services keep their data in a relational database, and Rust talks to it through a few well-known crates. **rusqlite** is a synchronous SQLite driver; **sqlx** is async and supports PostgreSQL, MySQL and SQLite, and its `query!` macros can check your SQL against the real schema at compile time; **Diesel** and **SeaORM** build queries from Rust types. Whichever you choose, the SQL ideas are the same: **JOIN** to combine tables (LEFT JOIN to keep rows without a match), **GROUP BY** with `COUNT` and `SUM` to summarise, **indexes** on the columns you filter and join on, and **constraints** (`NOT NULL`, `CHECK`, foreign keys) so the database rejects bad data itself.

Two rules matter most. First, values always travel as **bound parameters** (`?1`, `$1`), never inside the SQL text, which is what makes SQL injection impossible. Table and column names cannot be parameters, so if they come from users they must be checked against an allow-list. Second, related writes go in a **transaction** so they happen all together or not at all. Rust makes this pleasant: a `Transaction` rolls back when it is dropped without `commit()`, so an early return with `?` can never leave half the work behind.

Rows map naturally to structs: rusqlite's `query_map` takes a closure that reads columns into your type, sqlx's `query_as!` and `#[derive(FromRow)]` do it for you. The schema itself evolves through **migrations**, numbered SQL files applied in order (`sqlx migrate run`, refinery), so every environment has the same tables. A connection **pool** (built into sqlx, r2d2 or deadpool for others) shares a few connections between many requests.

## How

- Parameters for every value: `conn.execute("... WHERE id = ?1", params![id])`.
- Identifiers from outside: check against an allow-list; never format them into SQL unchecked.
- `let tx = conn.transaction()?; ...; tx.commit()?;` — dropped without commit means rollback.
- Map rows to structs with `query_map` (rusqlite) or `query_as` / `FromRow` (sqlx).
- Schema changes as migrations; a pool for concurrent access.

## Common mistakes

**`format!` to put values into SQL.** That is SQL injection; bind parameters.

**Several related writes without a transaction.** A failure in the middle leaves the data half-changed.

**A new connection per request.** Use a pool.

**Changing the schema by hand on a server.** Use migrations so every environment matches.

## Key points

- Values are parameters; identifiers need an allow-list.
- Transactions are all-or-nothing; Rust's roll back on drop.
- JOIN, GROUP BY, indexes and constraints work the same in every SQL database.
- Migrations keep schemas in step; pools share connections.
