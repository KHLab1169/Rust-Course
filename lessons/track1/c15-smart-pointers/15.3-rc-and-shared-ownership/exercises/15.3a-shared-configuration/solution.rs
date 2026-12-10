use std::rc::Rc;

struct Config {
    server: String,
}

struct Worker {
    id: u32,
    config: Rc<Config>,
}

fn main() {
    let cfg = Rc::new(Config { server: "api.example.com".into() });
    let mut workers: Vec<Worker> = (1..=3).map(|id| Worker { id, config: Rc::clone(&cfg) }).collect();
    println!("count = {}", Rc::strong_count(&cfg));
    let w = workers.remove(0);
    println!("worker {} used {}", w.id, w.config.server);
    drop(w);
    println!("count = {}", Rc::strong_count(&cfg));
    println!("{} workers left", workers.len());
}