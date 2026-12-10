use std::sync::{mpsc, Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

type Job = Box<dyn FnOnce() + Send + 'static>;

pub struct ThreadPool {
    sender: mpsc::Sender<Job>,
    workers: Vec<thread::JoinHandle<()>>,
}

impl ThreadPool {
    pub fn new(size: usize) -> ThreadPool {
        assert!(size > 0, "a pool needs at least one thread");
        let (sender, receiver) = mpsc::channel::<Job>();
        let receiver = Arc::new(Mutex::new(receiver));
        let workers = (0..size)
            .map(|_| {
                let receiver = Arc::clone(&receiver);
                thread::spawn(move || loop {
                    let message = receiver.lock().unwrap().recv();   // guard dropped at the semicolon
                    match message {
                        Ok(job) => job(),                             // run without holding the lock
                        Err(_) => break,                              // channel closed: stop
                    }
                })
            })
            .collect();
        ThreadPool { sender, workers }
    }

    pub fn execute<F: FnOnce() + Send + 'static>(&self, f: F) {
        self.sender.send(Box::new(f)).unwrap();
    }

    pub fn finish(self) {
        drop(self.sender);                                            // close the channel
        for w in self.workers {
            w.join().unwrap();
        }
    }
}

fn main() {
    let pool = ThreadPool::new(4);
    let (done_tx, done_rx) = mpsc::channel();
    let start = Instant::now();
    for id in 0..8 {
        let done_tx = done_tx.clone();
        pool.execute(move || {
            thread::sleep(Duration::from_millis(100));                 // a "slow request"
            done_tx.send(id).unwrap();
        });
    }
    drop(done_tx);
    let mut finished: Vec<i32> = done_rx.iter().collect();
    finished.sort();
    let rounds = (start.elapsed().as_millis() as f64 / 100.0).round();
    println!("finished {finished:?} in about {rounds} rounds of 100 ms (4 workers, 8 jobs)");
    pool.finish();
}