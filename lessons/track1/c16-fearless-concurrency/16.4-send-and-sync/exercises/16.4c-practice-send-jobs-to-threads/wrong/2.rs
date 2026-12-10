use std::thread;

pub type Job = Box<dyn FnOnce() -> i32 + Send>;

pub fn run_jobs(jobs: Vec<Job>) -> Vec<Option<i32>> {
    let handles: Vec<_> = jobs.into_iter().map(thread::spawn).collect();
    handles.into_iter().map(|h| Some(h.join().unwrap_or(0))).collect()
}
