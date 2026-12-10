use std::collections::BTreeMap;

#[derive(Debug, Clone, PartialEq)]
struct Task { id: u64, title: String, done: bool }

trait TaskRepo {
    fn insert(&mut self, title: &str) -> Task;
    fn get(&self, id: u64) -> Option<Task>;
    fn set_done(&mut self, id: u64, done: bool) -> Option<Task>;
}

#[derive(Default)]
struct MemoryRepo { rows: BTreeMap<u64, Task> }

impl TaskRepo for MemoryRepo {
    fn insert(&mut self, title: &str) -> Task {
        let id = self.rows.len() as u64 + 1;
        let t = Task { id, title: title.into(), done: false };
        self.rows.insert(id, t.clone());
        t
    }
    fn get(&self, id: u64) -> Option<Task> { self.rows.get(&id).cloned() }
    fn set_done(&mut self, id: u64, done: bool) -> Option<Task> {
        let t = self.rows.get_mut(&id)?;
        t.done = done;
        Some(t.clone())
    }
}

#[derive(Debug, PartialEq)]
enum ServiceError { Validation(String), NotFound(u64) }

struct TaskService<R: TaskRepo> { repo: R }

impl<R: TaskRepo> TaskService<R> {
    fn create(&mut self, title: &str) -> Result<Task, ServiceError> {
        let title = title.trim();
        if title.is_empty() {
            return Err(ServiceError::Validation("title must not be empty".into()));
        }
        if title.chars().count() > 200 {
            return Err(ServiceError::Validation("title must be at most 200 characters".into()));
        }
        Ok(self.repo.insert(title))
    }
    fn complete(&mut self, id: u64) -> Result<Task, ServiceError> {
        self.repo.set_done(id, true).ok_or(ServiceError::NotFound(id))
    }
}

fn main() {
    let mut svc = TaskService { repo: MemoryRepo::default() };
    println!("{:?}", svc.create("  Write the README  "));
    println!("{:?}", svc.create("   "));
    println!("{:?}", svc.create(&"x".repeat(201)).map(|t| t.id));
    println!("{:?}", svc.complete(1));
    println!("{:?}", svc.complete(42));
    println!("stored: {:?}", svc.repo.get(1));
}