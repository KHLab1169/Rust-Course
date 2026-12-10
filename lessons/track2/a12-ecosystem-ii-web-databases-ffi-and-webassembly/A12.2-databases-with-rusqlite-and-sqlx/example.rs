use rusqlite::{params, Connection, Result};

#[derive(Debug)]
struct Bug { id: i64, title: String, severity: String }

fn main() -> Result<()> {
    let conn = Connection::open_in_memory()?;      // or Connection::open("bugs.db")
    conn.execute_batch(
        "CREATE TABLE bugs (id INTEGER PRIMARY KEY, title TEXT NOT NULL, severity TEXT NOT NULL);",
    )?;

    let mut tx = conn.unchecked_transaction()?;
    for (t, s) in [("Crash on login", "high"), ("Typo on page", "low"), ("Robert'); DROP TABLE bugs;--", "low")] {
        tx.execute("INSERT INTO bugs (title, severity) VALUES (?1, ?2)", params![t, s])?; // safe parameters
    }
    tx.commit()?;
    tx = conn.unchecked_transaction()?;
    tx.rollback()?;

    let mut stmt = conn.prepare("SELECT id, title, severity FROM bugs WHERE severity = ?1 ORDER BY id")?;
    let low: Vec<Bug> = stmt
        .query_map(["low"], |r| Ok(Bug { id: r.get(0)?, title: r.get(1)?, severity: r.get(2)? }))?
        .collect::<Result<_>>()?;
    println!("{low:#?}");
    let n: i64 = conn.query_row("SELECT COUNT(*) FROM bugs", [], |r| r.get(0))?;
    println!("{n} bugs total; the table survived the injection attempt");
    Ok(())
}