# Transactions keep data consistent

Write transfer(conn: &mut Connection, from: i64, to: i64, amount: i64) -> Result<()> over an accounts table that debits and credits inside one transaction and rolls back if the balance would go negative. Test that a failed transfer changes nothing.

## Hints

- let tx = conn.transaction()?; then run both UPDATEs on tx and tx.commit()?
- Read the balance inside the transaction first and return an error if it is too low.
- Returning early drops tx, which rolls back automatically.
- execute returns the number of rows it changed: 0 for the credit means there is no such account.

## Explanation

rusqlite's Transaction rolls back in its Drop unless commit is called, so every early return is safe. This RAII behaviour makes it very hard to leave half-finished updates in the database.

## Checklist

- Write transfer(conn: &mut Connection, from: i64, to: i64, amount: i64) -> Result<()> over an accounts table that debits and credits inside one transaction and rolls back if the balance would go negative
- The balance is read inside the transaction, before either UPDATE
- Test that a failed transfer changes nothing
- cargo test passes
- cargo build shows no warnings
- cargo clippy has nothing to report
