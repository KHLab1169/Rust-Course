use std::sync::mpsc;
use std::thread;
use std::time::Duration;

fn main() {
    let (tx, rx) = mpsc::sync_channel(2);
    let producer = thread::spawn(move || {
        for i in 1..=6 {
            tx.send(i).unwrap(); // blocks while two items are waiting
            println!("sent {i}");
        }
    });
    for item in rx {
        thread::sleep(Duration::from_millis(50));
        println!("  received {item}");
    }
    producer.join().unwrap();
}