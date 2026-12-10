use std::sync::mpsc;
use std::thread;

fn main() {
    let (tx, rx) = mpsc::channel();
    thread::spawn(move || {
        let message = String::from("report ready");
        tx.send(message).unwrap();
        println!("sent: {message}");
    });
    println!("{}", rx.recv().unwrap());
}