use rusqlite::{params, Connection, OptionalExtension, Result, Row};

#[derive(Debug)]
struct Task { id: i64, title: String, done: bool }

fn row_to_task(row: &Row) -> Result<Task> {
    Ok(Task { id: row.get("id")?, title: row.get("title")?, done: row.get("done")? })
}

struct Repo { conn: Connection }

impl Repo {
    fn open_in_memory() -> Result<Self> {
        let conn = Connection::open_in_memory()?;
        conn.execute_batch("CREATE TABLE tasks (id INTEGER PRIMARY KEY, title TEXT NOT NULL, done INTEGER NOT NULL DEFAULT 0);")?;
        Ok(Repo { conn })
    }
    fn create(&self, title: &str) -> Result<Task> {
        self.conn.execute("INSERT INTO tasks (title) VALUES (?1)", params![title])?;
        self.get(self.conn.last_insert_rowid()).map(|t| t.unwrap())
    }
    fn get(&self, id: i64) -> Result<Option<Task>> {
        self.conn.query_row("SELECT id, title, done FROM tasks WHERE id = ?1", params![id], row_to_task).optional()
    }
    fn list(&self, page: u32, per_page: u32) -> Result<(Vec<Task>, i64)> {
        let mut stmt = self.conn.prepare("SELECT id, title, done FROM tasks ORDER BY id LIMIT ?1 OFFSET ?2")?;
        let items = stmt.query_map(params![per_page, (page - 1) * per_page], row_to_task)?.collect::<Result<Vec<_>>>()?;
        let total = self.conn.query_row("SELECT COUNT(*) FROM tasks", [], |r| r.get(0))?;
        Ok((items, total))
    }
    fn patch(&self, id: i64, title: Option<&str>, done: Option<bool>) -> Result<Option<Task>> {
        let changed = self.conn.execute(
            "UPDATE tasks SET title = COALESCE(?1, title), done = COALESCE(?2, done) WHERE id = ?3",
            params![title, done, id],
        )?;
        if changed == 0 { Ok(None) } else { self.get(id) }
    }
}

fn main() -> Result<()> {
    let repo = Repo::open_in_memory()?;
    for t in ["Write tests", "Add pagination", "Dockerfile", "README", "Release"] {
        repo.create(t)?;
    }
    let (page2, total) = repo.list(2, 2)?;
    println!("page 2 of {total}: {page2:?}");
    println!("patch done only:  {:?}", repo.patch(3, None, Some(true))?);
    println!("patch title only: {:?}", repo.patch(3, Some("Multi-stage Dockerfile"), None)?);
    println!("patch missing id: {:?}", repo.patch(99, None, Some(true))?);
    println!("get missing id:   {:?}", repo.get(99)?);
    Ok(())
}