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
        self.jobs.lock().unwrap().push_back(job.to_string());
        self.posted.notify_one();
    }

    fn take(&self) -> String {
        let mut jobs = self.jobs.lock().unwrap();
        while jobs.is_empty() {
            jobs = self.posted.wait(jobs).unwrap(); // releases the lock while waiting
        }
        jobs.pop_front().unwrap()
    }
}

fn run(workers: usize, jobs: &[&str]) -> Vec<String> {
    let board = Board::new();
    let done = Mutex::new(Vec::new());
    thread::scope(|s| {
        for _ in 0..workers {
            s.spawn(|| {
                loop {
                    let job = board.take();
                    if job == "stop" {
                        break;
                    }
                    done.lock().unwrap().push(job);
                }
            });
        }
        for job in jobs {
            board.post(job);
        }
        for _ in 0..workers {
            board.post("stop");
        }
    });
    done.into_inner().unwrap()
}

fn main() {
    let mut done = run(2, &["job 1", "job 2", "job 3", "job 4", "job 5"]);
    done.sort();
    println!("{done:?}");
}
