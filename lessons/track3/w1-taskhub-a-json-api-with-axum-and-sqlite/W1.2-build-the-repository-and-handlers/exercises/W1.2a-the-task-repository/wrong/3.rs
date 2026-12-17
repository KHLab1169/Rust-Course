#[derive(Debug, Clone, PartialEq)]
pub struct Task {
    pub id: i64,
    pub title: String,
    pub done: bool,
}

/// The tasks, kept in memory in the order they were created. In your project, SQLite keeps them.
#[derive(Default)]
pub struct TaskRepo {
    tasks: Vec<Task>,
    last_id: i64,
}

impl TaskRepo {
    pub fn new() -> TaskRepo {
        TaskRepo::default()
    }

    pub fn create(&mut self, title: &str) -> Task {
        self.last_id += 1;
        let task = Task { id: self.last_id, title: title.to_string(), done: false };
        self.tasks.push(task.clone());
        task
    }

    pub fn get(&self, id: i64) -> Option<Task> {
        self.tasks.iter().find(|task| task.id == id).cloned()
    }

    /// One page of the tasks that match the filter, and how many match in all. Pages count from 1.
    pub fn list(&self, done: Option<bool>, page: u32, per_page: u32) -> (Vec<Task>, usize) {
        let skip = (page.max(1) as usize - 1) * per_page as usize;
        let on_page: Vec<&Task> = self.tasks.iter().skip(skip).take(per_page as usize).collect();
        let items: Vec<Task> = on_page.iter().filter(|task| done.is_none_or(|wanted| task.done == wanted)).map(|task| (*task).clone()).collect();
        let total = self.tasks.iter().filter(|task| done.is_none_or(|wanted| task.done == wanted)).count();
        (items, total)
    }

    pub fn update_done(&mut self, id: i64, done: bool) -> bool {
        match self.tasks.iter_mut().find(|task| task.id == id) {
            Some(task) => {
                task.done = done;
                true
            }
            None => false,
        }
    }

    pub fn delete(&mut self, id: i64) -> bool {
        let before = self.tasks.len();
        self.tasks.retain(|task| task.id != id);
        self.tasks.len() < before
    }
}

/* The rest of your project, with rusqlite (the same repository over SQLite, and its tests):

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
*/
