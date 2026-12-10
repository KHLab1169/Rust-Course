# Examples for A8.3

## Worked example: A semaphore and a shutdown signal

A Semaphore hands out a fixed number of permits, a simple and robust rate limiter. A watch channel broadcasts the latest value to every receiver, ideal for a shutdown flag; select! lets each task react immediately. In a server, replace the sleep with tokio::signal::ctrl_c().await. The exact call count varies slightly from run to run.

## Example 1: A semaphore, a oneshot reply and a graceful shutdown

The semaphore capped concurrent "API calls" at two even though six tasks were spawned. The oneshot channel carried a single reply from one task to another. For shutdown, a `watch` channel told every worker to stop; each was in a `select!` between its work and the signal, finished its loop, and was awaited before the program ended.

## Example 2: Holding a std MutexGuard across an await

`std::sync::MutexGuard` is not `Send`, and keeping it alive across `.await` makes the whole future non-Send, so `tokio::spawn` rejects it ("future cannot be sent between threads safely"). Copy the value out and drop the guard before awaiting, or use `tokio::sync::Mutex` if the lock really must be held across the await.
