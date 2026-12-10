use std::sync::mpsc;

struct Pool {
    sender: mpsc::Sender<String>,
}

impl Drop for Pool {
    fn drop(&mut self) {
        drop(self.sender);
    }
}

fn main() {
    let (tx, _rx) = mpsc::channel();
    let _pool = Pool { sender: tx };
}