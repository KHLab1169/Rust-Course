use std::collections::VecDeque;
use std::sync::{Arc, Condvar, Mutex};
use std::thread;

fn main() {
    let board = Arc::new((Mutex::new(VecDeque::<String>::new()), Condvar::new()));
    let workers: Vec<_> = (0..2)
        .map(|id| {
            let board = Arc::clone(&board);
            thread::spawn(move || {
                let (lock, cvar) = &*board;
                loop {
                    let job = {
                        let mut q = lock.lock().unwrap();
                        while q.is_empty() {
                            q = cvar.wait(q).unwrap(); // releases the lock while waiting
                        }
                        q.pop_front().unwrap()
                    };
                    if job == "stop" {
                        break;
                    }
                    println!("worker {id} did {job}");
                }
            })
        })
        .collect();

    let (lock, cvar) = &*board;
    for j in (1..=5).map(|n| format!("job {n}")).chain(["stop".into(), "stop".into()]) {
        lock.lock().unwrap().push_back(j);
        cvar.notify_one();
    }
    for w in workers {
        w.join().unwrap();
    }
}