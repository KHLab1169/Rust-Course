struct Logger {
    pending: Vec<String>,
}

impl Logger {
    fn log(&mut self, msg: &str) {
        self.pending.push(msg.to_string());
    }
    fn drain_to(&mut self, sink: &mut Vec<String>) {
        sink.extend(self.pending.iter().cloned());
        self.pending.clear();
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

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn moves_all() {
        let mut l = Logger { pending: vec!["x".into()] };
        let mut s = vec!["old".to_string()];
        l.drain_to(&mut s);
        assert_eq!(s, vec!["old", "x"]);
        assert!(l.pending.is_empty());
    }
}
