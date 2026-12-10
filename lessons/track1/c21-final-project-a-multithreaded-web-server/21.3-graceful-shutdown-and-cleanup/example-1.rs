use std::sync::{mpsc, Arc, Mutex};
use std::thread;

type Job = Box<dyn FnOnce() + Send + 'static>;

struct Worker {
    id: usize,
    thread: thread::JoinHandle<()>,
}

pub struct ThreadPool {
    workers: Vec<Worker>,
    sender: Option<mpsc::Sender<Job>>,
}

impl ThreadPool {
    pub fn new(size: usize) -> ThreadPool {
        let (sender, receiver) = mpsc::channel::<Job>();
        let receiver = Arc::new(Mutex::new(receiver));
        let workers = (0..size)
            .map(|id| {
                let receiver = Arc::clone(&receiver);
                let thread = thread::spawn(move || loop {
                    let message = receiver.lock().unwrap().recv();
                    match message {
                        Ok(job) => job(),
                        Err(_) => break,
                    }
                });
                Worker { id, thread }
            })
            .collect();
        ThreadPool { workers, sender: Some(sender) }
    }

    pub fn execute<F: FnOnce() + Send + 'static>(&self, f: F) {
        self.sender.as_ref().unwrap().send(Box::new(f)).unwrap();
    }
}

impl Drop for ThreadPool {
    fn drop(&mut self) {
        drop(self.sender.take());                      // 1. close the channel
        println!("channel closed; waiting for {} workers", self.workers.len());
        let mut ids = Vec::new();
        for worker in self.workers.drain(..) {         // 2. join every worker
            worker.thread.join().unwrap();
            ids.push(worker.id);
        }
        println!("joined workers {ids:?}");
    }
}

fn main() {
    let results = Arc::new(Mutex::new(Vec::new()));
    {
        let pool = ThreadPool::new(3);
        for request in ["/", "/sleep", "/about", "/"] {
            let results = Arc::clone(&results);
            pool.execute(move || {
                thread::sleep(std::time::Duration::from_millis(if request == "/sleep" { 80 } else { 10 }));
                results.lock().unwrap().push(request);
            });
        }
        println!("all jobs submitted; leaving the scope drops the pool");
    }
    let mut done = results.lock().unwrap().clone();
    done.sort();
    println!("every in-flight request finished before shutdown: {done:?}");
}