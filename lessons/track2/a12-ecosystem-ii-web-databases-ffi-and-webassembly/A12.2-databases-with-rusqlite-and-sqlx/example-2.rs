use rusqlite::{params, Connection};

fn main() -> rusqlite::Result<()> {
    let conn = Connection::open_in_memory()?;
    conn.execute_batch("CREATE TABLE users (name TEXT); INSERT INTO users VALUES ('ada'), ('bo'), ('cy');")?;
    let evil = "nobody' OR '1'='1";

    let unsafe_sql = format!("SELECT COUNT(*) FROM users WHERE name = '{evil}'");
    let leaked: i64 = conn.query_row(&unsafe_sql, [], |r| r.get(0))?;
    println!("format!-built query matched {leaked} users (injection!)");

    let safe: i64 = conn.query_row("SELECT COUNT(*) FROM users WHERE name = ?1", params![evil], |r| r.get(0))?;
    println!("parameterised query matched {safe} users");

    let quoted = "O'Brien";
    conn.execute("INSERT INTO users VALUES (?1)", params![quoted])?;
    let found: String = conn.query_row("SELECT name FROM users WHERE name = ?1", params![quoted], |r| r.get(0))?;
    println!("apostrophes just work: {found}");
    Ok(())
}