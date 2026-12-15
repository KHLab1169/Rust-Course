use std::thread::{self, JoinHandle};

fn spawn_all(names: &[&str]) -> Vec<JoinHandle<usize>> {
    names
        .iter()
        .map(|name| {
            thread::spawn(move || name.len())
        })
        .collect()
}

fn main() {
    let hs = spawn_all(&["ada", "grace"]);
    let lens: Vec<usize> = hs.into_iter().map(|h| h.join().unwrap()).collect();
    println!("{lens:?}");
}
