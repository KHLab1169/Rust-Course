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
        todo!()
    }

    pub fn create(&mut self, title: &str) -> Task {
        todo!()
    }

    pub fn get(&self, id: i64) -> Option<Task> {
        todo!()
    }

    /// One page of the tasks that match the filter, and how many match in all. Pages count from 1.
    pub fn list(&self, done: Option<bool>, page: u32, per_page: u32) -> (Vec<Task>, usize) {
        todo!()
    }

    pub fn update_done(&mut self, id: i64, done: bool) -> bool {
        todo!()
    }

    pub fn delete(&mut self, id: i64) -> bool {
        todo!()
    }
}
