# Read-mostly configuration

Store a Config in Arc<RwLock<Config>>. Spawn three reader threads that read it in a loop and one writer that updates a field once. Make sure no reader holds the lock while printing.

## Hints

- Clone the needed value out of the guard, then drop the guard before printing.
- let level = { cfg.read().unwrap().log_level.clone() };
- The writer uses cfg.write().unwrap().log_level = ...

## Explanation

The guard is a temporary that ends with the statement, so the lock is released before the slow println. Holding locks during I/O is a common cause of contention that only shows up under load.

## Checklist

- Store a Config in Arc<RwLock<Config>>
- Spawn three reader threads that read it in a loop and one writer that updates a field once
- Make sure no reader holds the lock while printing
- cargo build shows no warnings
- cargo clippy has nothing to report
- Bad input is handled with Result and ? (or a clear message), not unwrap or a panic
