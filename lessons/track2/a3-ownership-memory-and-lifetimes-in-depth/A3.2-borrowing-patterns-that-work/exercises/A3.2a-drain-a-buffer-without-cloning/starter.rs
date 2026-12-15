struct Logger {
    pending: Vec<String>,
}

impl Logger {
    fn log(&mut self, msg: &str) {
        self.pending.push(msg.to_string());
    }
    fn drain_to(&mut self, sink: &mut Vec<String>) {
        todo!()
    }
}

fn main() {
    let mut l = Logger { pending: vec![] };
    l.log("start");
    l.log("done");
    let mut file = Vec::new();
    l.drain_to(&mut file);
    println!("{file:?} {}", l.pending.len());
}
