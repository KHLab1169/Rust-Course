# Shared configuration

Write make_workers, which gives every Worker a share of one Rc<Config>. In main, print the strong count, drop one worker, and print it again.

Specification:
- struct Config { server: String } and struct Worker { id: u32, config: Rc<Config> } are written for you.
- fn make_workers(cfg: &Rc<Config>, n: u32) -> Vec<Worker> returns n workers with ids 1 to n. Each holds a share of the same Config: an Rc::clone, not a copy of the Config.
- In main, make three workers, print Rc::strong_count(&cfg), drop one worker, and print it again.

Examples:
- After make_workers(&cfg, 3), Rc::strong_count(&cfg) is 4: cfg plus three workers. After dropping one worker it is 3.

Edge cases: make_workers(&cfg, 0) returns no workers and leaves the count at 1.

## Hints

- (1..=n).map(|id| Worker { id, config: Rc::clone(cfg) }).collect() makes them all.
- Rc::clone copies only the pointer and adds one to the count.
- Remove one with workers.remove(0) and drop it with drop(w).

## Explanation

Each worker owns a share of the same Config, so nobody has to decide who is the "real" owner. When all workers and cfg are gone, the Config is freed exactly once.
