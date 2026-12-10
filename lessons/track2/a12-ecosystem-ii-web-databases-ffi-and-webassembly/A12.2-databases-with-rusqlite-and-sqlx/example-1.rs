use rusqlite::{params, Connection, Result};

#[derive(Debug)]
struct Bug {
    id: i64,
    title: String,
    severity: u8,
    assignee: Option<String>,
}

fn main() -> Result<()> {
    let mut conn = Connection::open_in_memory()?;
    conn.execute_batch(
        "CREATE TABLE bugs (
            id INTEGER PRIMARY KEY,
            title TEXT NOT NULL,
            severity INTEGER NOT NULL CHECK (severity BETWEEN 1 AND 4),
            assignee TEXT
        );",
    )?;

    let tx = conn.transaction()?;
    for (title, sev, who) in [("Crash on save", 1, Some("ada")), ("Typo in menu", 4, None), ("Slow search", 2, Some("bo"))] {
        tx.execute("INSERT INTO bugs (title, severity, assignee) VALUES (?1, ?2, ?3)", params![title, sev, who])?;
    }
    tx.commit()?;

    let mut stmt = conn.prepare("SELECT id, title, severity, assignee FROM bugs WHERE severity <= ?1 ORDER BY severity")?;
    let urgent: Vec<Bug> = stmt
        .query_map(params![2], |row| Ok(Bug { id: row.get(0)?, title: row.get(1)?, severity: row.get(2)?, assignee: row.get(3)? }))?
        .collect::<Result<_>>()?;
    for b in &urgent {
        println!("{b:?}");
    }

    let unassigned: i64 = conn.query_row("SELECT COUNT(*) FROM bugs WHERE assignee IS NULL", [], |r| r.get(0))?;
    println!("unassigned: {unassigned}");

    let bad = conn.execute("INSERT INTO bugs (title, severity) VALUES (?1, ?2)", params!["Bad", 9]);
    println!("severity 9 rejected: {}", bad.unwrap_err());
    Ok(())
}