use std::sync::{mpsc, Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

fn main() {
    let (tx, rx) = mpsc::channel::<Box<dyn FnOnce() + Send>>();
    let rx = Arc::new(Mutex::new(rx));
    let workers: Vec<_> = (0..4).map(|_| {
        let rx = Arc::clone(&rx);
        thread::spawn(move || {
            while let Ok(job) = rx.lock().unwrap().recv() {   // the guard lives for the whole loop body
                job();
            }
        })
    }).collect();
    let start = Instant::now();
    for _ in 0..4 {
        tx.send(Box::new(|| thread::sleep(Duration::from_millis(100)))).unwrap();
    }
    drop(tx);
    for w in workers {
        w.join().unwrap();
    }
    let rounds = (start.elapsed().as_millis() as f64 / 100.0).round();
    println!("4 jobs on 4 workers took about {rounds} rounds: one at a time");
}