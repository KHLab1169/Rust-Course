use std::thread;

fn main() {
    let scores = vec![1, 2, 3];
    let handle = thread::spawn(|| {
        println!("{scores:?}");
    });
    handle.join().unwrap();
}