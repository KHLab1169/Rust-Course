use std::rc::Rc;

struct Config {
    server: String,
}

struct Worker {
    id: u32,
    config: Rc<Config>,
}

fn make_workers(cfg: &Rc<Config>, n: u32) -> Vec<Worker> {
    (1..=n).map(|id| Worker { id, config: Rc::new(Config { server: cfg.server.clone() }) }).collect()
}

fn main() {
    let cfg = Rc::new(Config { server: "api.example.com".into() });
    let mut workers = make_workers(&cfg, 3);
    println!("count = {}", Rc::strong_count(&cfg));
    let w = workers.remove(0);
    println!("worker {} used {}", w.id, w.config.server);
    drop(w);
    println!("count = {}", Rc::strong_count(&cfg));
    println!("{} workers left", workers.len());
}
