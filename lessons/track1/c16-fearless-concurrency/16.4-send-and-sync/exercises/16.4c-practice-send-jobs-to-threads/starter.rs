use std::thread;

pub type Job = Box<dyn FnOnce() -> i32 + Send>;

pub fn run_jobs(jobs: Vec<Job>) -> Vec<Option<i32>> {
    todo!()
}
