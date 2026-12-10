// Cargo.toml: rusqlite = { version = "0.32", features = ["bundled"] }
use rusqlite::{params, Connection, Result};

#[derive(Debug)]
struct Total {
    name: String,
    shifts: i64,
    hours: i64,
}

fn main() -> Result<()> {
    let mut conn = Connection::open_in_memory()?;
    conn.execute_batch(
        "CREATE TABLE staff (id INTEGER PRIMARY KEY, name TEXT NOT NULL);
         CREATE TABLE shifts (id INTEGER PRIMARY KEY, staff_id INTEGER REFERENCES staff(id), hours INTEGER CHECK (hours > 0));",
    )?;

    // A transaction: both inserts are kept, or neither is.
    let tx = conn.transaction()?;
    for name in ["Ada", "Grace", "Linus"] {
        tx.execute("INSERT INTO staff (name) VALUES (?1)", params![name])?;
    }
    for (staff_id, hours) in [(1, 6), (1, 8), (2, 4)] {
        tx.execute("INSERT INTO shifts (staff_id, hours) VALUES (?1, ?2)", params![staff_id, hours])?;
    }
    tx.commit()?;

    // LEFT JOIN keeps Linus, who has no shifts; rows are mapped to a struct.
    let mut stmt = conn.prepare(
        "SELECT s.name, COUNT(sh.id), COALESCE(SUM(sh.hours), 0)
         FROM staff s LEFT JOIN shifts sh ON sh.staff_id = s.id
         GROUP BY s.id ORDER BY 3 DESC",
    )?;
    let totals = stmt.query_map([], |row| Ok(Total { name: row.get(0)?, shifts: row.get(1)?, hours: row.get(2)? }))?;
    for total in totals {
        println!("{:?}", total?);
    }
    drop(stmt); // stmt borrows conn; end it before conn.transaction() needs &mut conn

    // The CHECK constraint refuses bad data, and the failed transaction leaves no trace.
    let tx = conn.transaction()?;
    tx.execute("INSERT INTO shifts (staff_id, hours) VALUES (3, 5)", [])?;
    let bad = tx.execute("INSERT INTO shifts (staff_id, hours) VALUES (3, 0)", []);
    println!("second insert: {}", if bad.is_err() { "refused" } else { "ok" });
    drop(tx); // dropped without commit: rolled back
    let count: i64 = conn.query_row("SELECT COUNT(*) FROM shifts", [], |r| r.get(0))?;
    println!("shifts stored: {count}");
    Ok(())
}