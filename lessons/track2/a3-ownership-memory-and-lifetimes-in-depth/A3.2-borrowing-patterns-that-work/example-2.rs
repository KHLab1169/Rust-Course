struct Job {
    log: Vec<String>,
}

impl Job {
    fn finish(&mut self) -> Vec<String> {
        self.log
    }
}

fn main() {}