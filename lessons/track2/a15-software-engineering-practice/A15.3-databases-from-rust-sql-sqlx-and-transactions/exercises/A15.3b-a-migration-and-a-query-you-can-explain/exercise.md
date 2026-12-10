# A migration and a query you can explain

Using sqlx-cli or refinery with SQLite (or PostgreSQL in Docker), create two migrations for a small schema with a foreign key (for example staff and shifts), then write one query with a JOIN and GROUP BY and run EXPLAIN QUERY PLAN (EXPLAIN in PostgreSQL) on it before and after adding an index on the foreign key. Note what changed in the plan and why an index speeds up reads but slows writes.

## Hints

- sqlx migrate add create_staff creates a timestamped .sql file; sqlx migrate run applies the pending ones.
- Index the column you join or filter on: CREATE INDEX idx_shifts_staff ON shifts(staff_id).
- SCAN means every row is read; SEARCH ... USING INDEX means the database jumped to the matches.

## Explanation

Migrations keep every environment's schema in step with the code, and reading a query plan is how you find out why a query is slow.

## Checklist

- Two migrations applied with a tool, in order
- A JOIN with GROUP BY that returns the expected rows
- The plan before and after the index, with the difference explained
- The cost of an index on writes is stated
