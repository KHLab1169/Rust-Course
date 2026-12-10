use rusqlite::{params, Connection, OptionalExtension, Result};

#[derive(Debug, Clone, PartialEq)]
pub struct Task { pub id: i64, pub title: String, pub done: bool }

pub struct TaskRepo { conn: Connection }

impl TaskRepo {
    pub fn new(conn: Connection) -> Result<Self> {
        conn.execute_batch("CREATE TABLE IF NOT EXISTS tasks (id INTEGER PRIMARY KEY, title TEXT NOT NULL, done INTEGER NOT NULL DEFAULT 0);")?;
        Ok(TaskRepo { conn })
    }
    pub fn create(&self, title: &str) -> Result<Task> {
        self.conn.execute("INSERT INTO tasks (title) VALUES (?1)", [title])?;
        Ok(Task { id: self.conn.last_insert_rowid(), title: title.into(), done: false })
    }
    pub fn get(&self, id: i64) -> Result<Option<Task>> {
        self.conn
            .query_row("SELECT id, title, done FROM tasks WHERE id = ?1", [id], |r| Ok(Task { id: r.get(0)?, title: r.get(1)?, done: r.get(2)? }))
            .optional()
    }
    pub fn list(&self, done: Option<bool>, page: u32, per_page: u32) -> Result<(Vec<Task>, i64)> {
        let offset = (page.max(1) - 1) * per_page;
        let mut stmt = self.conn.prepare("SELECT id, title, done FROM tasks WHERE (?1 IS NULL OR done = ?1) ORDER BY id LIMIT ?2 OFFSET ?3")?;
        let items = stmt
            .query_map(params![done, per_page, offset], |r| Ok(Task { id: r.get(0)?, title: r.get(1)?, done: r.get(2)? }))?
            .collect::<Result<Vec<_>>>()?;
        let total = self.conn.query_row("SELECT COUNT(*) FROM tasks WHERE (?1 IS NULL OR done = ?1)", params![done], |r| r.get(0))?;
        Ok((items, total))
    }
    pub fn update_done(&self, id: i64, done: bool) -> Result<bool> {
        Ok(self.conn.execute("UPDATE tasks SET done = ?1 WHERE id = ?2", params![done, id])? == 1)
    }
    pub fn delete(&self, id: i64) -> Result<bool> {
        Ok(self.conn.execute("DELETE FROM tasks WHERE id = ?1", [id])? == 1)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn repo() -> TaskRepo { TaskRepo::new(Connection::open_in_memory().unwrap()).unwrap() }

    #[test]
    fn pagination_and_filter() {
        let r = repo();
        for i in 1..=25 {
            let t = r.create(&format!("task {i}")).unwrap();
            if i % 5 == 0 { r.update_done(t.id, true).unwrap(); }
        }
        let (page2, total) = r.list(None, 2, 10).unwrap();
        assert_eq!((page2.len(), total, page2[0].id), (10, 25, 11));
        let (done, total_done) = r.list(Some(true), 1, 10).unwrap();
        assert_eq!((done.len(), total_done), (5, 5));
        let (empty, _) = r.list(None, 99, 10).unwrap();
        assert!(empty.is_empty());
    }

    #[test]
    fn get_and_delete() {
        let r = repo();
        let t = r.create("x").unwrap();
        assert_eq!(r.get(t.id).unwrap(), Some(t.clone()));
        assert!(r.delete(t.id).unwrap());
        assert!(!r.delete(t.id).unwrap());
        assert_eq!(r.get(t.id).unwrap(), None);
    }
}