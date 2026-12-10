# Shared configuration

Create an Rc<Config> and give it to three Worker structs. Print the strong count, drop one worker, and print it again.

## Hints

- struct Worker { id: u32, config: Rc<Config> }
- Create workers in a Vec with Rc::clone(&cfg).
- Remove one with workers.pop() or drop(workers.remove(0)).

## Explanation

Each worker owns a share of the same Config, so nobody has to decide who is the "real" owner. When all workers and cfg are gone, the Config is freed exactly once.

## Checklist

- Create an Rc<Config> and give it to three Worker structs
- Print the strong count, drop one worker, and print it again
- cargo build shows no warnings
- cargo clippy has nothing to report
- Bad input is handled with Result and ? (or a clear message), not unwrap or a panic
