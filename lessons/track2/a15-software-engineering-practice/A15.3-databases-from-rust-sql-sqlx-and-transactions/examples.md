# Examples for A15.3

## Worked example: rusqlite: parameters, a join and a transaction

Values travel as parameters (?1, ?2), never inside the SQL text, which is what stops SQL injection. A Transaction rolls back when it is dropped without commit, so an early return with ? can never leave half the work behind: ownership enforces all-or-nothing. sqlx does the same with async and can check your SQL against the real database at compile time (query! macros); Diesel and SeaORM build the queries from Rust types.

## Example 1: Parameters keep data out of the SQL text

With formatting, the second input turns the WHERE clause into a condition that is always true and the third ends the statement and starts a new one. With a parameter, the SQL text never changes and the input is only ever compared as a string. Database drivers send the two parts separately, so there is nothing to escape and nothing to get wrong.

## Example 2: A transaction that rolls back on drop

This toy has the same shape as rusqlite's and sqlx's `Transaction`: changes go to a draft, `commit` consumes the transaction and makes them real, and `Drop` handles every other way out, including the early `return Err`. Because the rollback lives in `Drop`, no code path can forget it.
