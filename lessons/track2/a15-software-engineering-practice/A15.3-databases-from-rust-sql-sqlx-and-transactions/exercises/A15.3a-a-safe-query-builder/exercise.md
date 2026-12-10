# A safe query builder

Database crates such as sqlx and rusqlite take SQL text with placeholders and the values separately, which is what prevents SQL injection. Write the function that builds such a query.

build_select(table, columns, filters, limit) returns Ok((sql, params)) or Err(message).

Specification:
- SELECT lists the columns joined by ", ", or * when columns is empty, then FROM table.
- Each filter (column, value) adds column = ?N, numbered from 1; the first is introduced by WHERE and the rest by AND. The values go into params in the same order and never into the SQL text.
- Some(n) for limit adds LIMIT n at the end.
- Table and column names cannot be parameters, so they are validated: letters, digits and underscores only, not empty, and not starting with a digit. Otherwise return Err("invalid identifier: \"...\"") using {:?} formatting of the name.

Example: build_select("staff", &["name", "hours"], &[("team", "floor")], Some(5)) returns Ok(("SELECT name, hours FROM staff WHERE team = ?1 LIMIT 5", ["floor"])).

## Hints

- Write a small helper that checks one identifier and returns Result<&str, String>; use it for the table and every column with the ? operator.
- Collect the checked columns with .collect::<Result<Vec<_>, _>>()? and join them; an empty list becomes "*".
- Loop over filters.iter().enumerate(): push " WHERE " for the first and " AND " for the others, then column = ?N, and push the value into params.

## Explanation

Placeholders keep data out of the SQL text, so a value like x'; DROP TABLE staff;-- is just a string to compare with. Identifiers cannot be sent as parameters, so they need an allow-list check; that pair of rules is what every query builder (sqlx's QueryBuilder, Diesel, SeaQuery) enforces for you. Collecting an iterator of Results into a Result<Vec<_>, _> stops at the first error, which keeps the validation in one line.
