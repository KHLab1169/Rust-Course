use std::thread;
use std::time::Duration;

fn main() {
    let handle = thread::spawn(|| {
        for i in 1..4 {
            println!("hi number {i} from the spawned thread!");
            thread::sleep(Duration::from_millis(1));
        }
    });
    handle.join().unwrap();             // wait for it to finish

    let v = vec![1, 2, 3];
    let h = thread::spawn(move || {     // v moves into the thread
        println!("vector: {v:?}");
        v.len()
    });
    println!("thread returned {}", h.join().unwrap());

    let mut data = vec![1, 2, 3, 4];
    thread::scope(|s| {                  // scoped threads may borrow
        let (left, right) = data.split_at_mut(2);
        s.spawn(|| left.iter_mut().for_each(|x| *x *= 10));
        s.spawn(|| right.iter_mut().for_each(|x| *x += 1));
    });
    println!("{data:?}");
}