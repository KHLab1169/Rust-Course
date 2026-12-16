use std::collections::VecDeque;
use std::sync::{Condvar, Mutex};
use std::thread;

struct Board {
    jobs: Mutex<VecDeque<String>>,
    posted: Condvar,
}

impl Board {
    fn new() -> Board {
        Board { jobs: Mutex::new(VecDeque::new()), posted: Condvar::new() }
    }

    fn post(&self, job: &str) {
        todo!()
    }

    fn take(&self) -> String {
        todo!()
    }
}

fn run(workers: usize, jobs: &[&str]) -> Vec<String> {
    todo!()
}

fn main() {
    let mut done = run(2, &["job 1", "job 2", "job 3", "job 4", "job 5"]);
    done.sort();
    println!("{done:?}");
}
