# Read-mostly configuration

Store a Config in Arc<RwLock<Config>>. Spawn three reader threads that read it in a loop and one writer that updates a field once. Make sure no reader holds the lock while printing.

Specification:
- struct Config { log_level: String } and a main that uses your functions are written for you. main is the writer.
- fn set_level(cfg: &RwLock<Config>, level: &str) changes log_level.
- fn read_levels(cfg: &RwLock<Config>, times: usize, show: impl FnMut(&str)) reads log_level and calls show with it, and does so as many times as times says, reading the level again each time. The lock must be free while show runs.
- fn start_readers(cfg: &Arc<RwLock<Config>>, readers: usize, times: usize) -> Vec<JoinHandle<Vec<String>>> spawns one thread for each reader and returns their handles. Each thread uses read_levels to print the level, sleep for 10 ms and keep a copy, and returns the levels it saw, in order.

Examples:
- With log_level "info", joining the handles from start_readers(&cfg, 3, 2) gives ["info", "info"] three times.

Edge cases: when the level changes while a reader is running, the reader shows the old value first and the new one from then on. With times 0, show is never called.

## Hints

- Clone the value out of the guard: let level = cfg.read().unwrap().log_level.clone(); the guard is dropped at the end of that statement.
- The writer uses cfg.write().unwrap().log_level = ...
- In start_readers, give each thread its own Arc::clone(cfg) and move it into the closure.

## Explanation

The guard is a temporary that ends with the statement, so the lock is released before the slow println. Holding locks during I/O is a common cause of contention that only shows up under load.
