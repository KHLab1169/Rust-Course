use std::sync::mpsc;
use std::thread;
use std::time::Duration;

fn main() {
    let (tx, rx) = mpsc::channel();
    let tx2 = tx.clone();

    thread::spawn(move || {
        for word in ["hi", "from", "the", "thread"] {
            tx.send(format!("A: {word}")).unwrap();
            thread::sleep(Duration::from_millis(5));
        }
    });
    thread::spawn(move || {
        for word in ["more", "messages"] {
            tx2.send(format!("B: {word}")).unwrap();
            thread::sleep(Duration::from_millis(5));
        }
    });

    let mut got: Vec<String> = rx.iter().collect(); // ends when all senders drop
    got.sort();
    println!("{got:?}");
}