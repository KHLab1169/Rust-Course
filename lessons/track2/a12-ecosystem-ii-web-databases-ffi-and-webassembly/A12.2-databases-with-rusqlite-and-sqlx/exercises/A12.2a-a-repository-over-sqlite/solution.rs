use rusqlite::{params, Connection, Result};

#[derive(Debug, PartialEq)]
pub struct Bug { pub id: i64, pub title: String, pub closed: bool }

pub struct BugRepo { conn: Connection }

impl BugRepo {
    pub fn new(conn: Connection) -> Result<Self> {
        conn.execute_batch(
            "CREATE TABLE IF NOT EXISTS bugs (
                id INTEGER PRIMARY KEY,
                title TEXT NOT NULL,
                severity TEXT NOT NULL,
                closed INTEGER NOT NULL DEFAULT 0
            );",
        )?;
        Ok(BugRepo { conn })
    }
    pub fn add(&self, title: &str, severity: &str) -> Result<i64> {
        self.conn.execute("INSERT INTO bugs (title, severity) VALUES (?1, ?2)", params![title, severity])?;
        Ok(self.conn.last_insert_rowid())
    }
    pub fn by_severity(&self, sev: &str) -> Result<Vec<Bug>> {
        let mut stmt = self.conn.prepare("SELECT id, title, closed FROM bugs WHERE severity = ?1 ORDER BY id")?;
        let rows = stmt.query_map([sev], |r| Ok(Bug { id: r.get(0)?, title: r.get(1)?, closed: r.get(2)? }))?;
        rows.collect()
    }
    pub fn close(&self, id: i64) -> Result<bool> {
        Ok(self.conn.execute("UPDATE bugs SET closed = 1 WHERE id = ?1 AND closed = 0", [id])? == 1)
    }
}

fn main() -> Result<()> {
    let repo = BugRepo::new(Connection::open_in_memory()?)?;
    let id = repo.add("Login loop", "high")?;
    repo.close(id)?;
    println!("{:?}", repo.by_severity("high")?);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn add_query_close() {
        let repo = BugRepo::new(Connection::open_in_memory().unwrap()).unwrap();
        let id = repo.add("a", "low").unwrap();
        repo.add("b", "high").unwrap();
        assert_eq!(repo.by_severity("low").unwrap().len(), 1);
        assert!(repo.close(id).unwrap());
        assert!(!repo.close(id).unwrap(), "closing twice changes nothing");
        assert!(repo.by_severity("low").unwrap()[0].closed);
    }
}