# Examples for A12.2

## Worked example: Bugs in SQLite with rusqlite

Parameters (?1, ?2) are sent separately from the SQL, so input can never change the query, which is how SQL injection is prevented. The bundled feature compiles SQLite into your program, so there is nothing to install. For servers, sqlx gives async access to Postgres, MySQL and SQLite, and its query! macro checks your SQL against a real database at compile time.

## Example 1: Bugs in SQLite with rusqlite

The inserts ran inside one transaction, so either all three rows were saved or none would have been. Query results mapped into structs, with the nullable `assignee` column as `Option<String>`. The `CHECK` constraint in the schema rejected an invalid severity, showing that the database enforces rules too.

## Example 2: Why parameters, never format!

Pasting user input into SQL let the `OR '1'='1'` fragment rewrite the query, so it matched every user. As a parameter, the same text was treated purely as a value and matched nobody. Parameters also handle quoting, so names like O'Brien need no escaping.
